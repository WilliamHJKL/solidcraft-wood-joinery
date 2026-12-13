#!/usr/bin/env python3
"""Builds the demo designs in examples/: one design per kind of joint, each in two files.

    ./build.sh && python3 examples/build.py <solidcraft-cli> [joint …]

`<joint>-start.sc` has the boards of every variant in place, with no joint: open it and make the
joints yourself with the forms. `<joint>.sc` has every variant made. The sizes of the boards are
design parameters: change one, then run Update joints, and the joints follow.

Each variant is a pair of boards, side by side along X. The script checks that each joint changed
its boards, and that no two bodies overlap once the joints are made.
"""
import json
import subprocess
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
PLUGIN = ROOT / "dist" / "wood-joinery"
OUT = ROOT / "examples"


def box(name, corner, size):
    return {"command": "solid.box", "params": {"corner": corner, "length": size[0], "width": size[1], "height": size[2],
                                               "body_name": name, "operation": "new"}}


def shift(corner, dx):
    """A corner moved `dx` mm along X; an expression stays an expression."""
    x = corner[0]
    return [f"{dx} + ({x})" if isinstance(x, str) else dx + x, *corner[1:]]


# Each joint: its parameters, the spacing of its variants along X, the two boards of a pair (a role,
# a corner and a size, in expressions), and the variants (a name, the entry's settings).
JOINTS = {
    "mortise-tenon": {
        "try": ("Rail_T", "25"),
        "params": {"Stile": "45", "Rail_T": "22", "Rail_W": "70", "H": "400"},
        "spacing": 450,
        "boards": {"rail": ("Rail", ["Stile", "(Stile - Rail_T)/2", "H/2 - Rail_W/2"], [300, "Rail_T", "Rail_W"]),
                   "stile": ("Stile", [0, 0, 0], ["Stile", "Stile", "H"])},
        "top": ["Haunched", "Bridle"],
        "variants": [("Classic", {}), ("Haunched", {"variant": "haunched"}), ("Through", {"variant": "through"}),
                     ("Bridle", {"variant": "bridle"}), ("Double", {"double": True}), ("Pegged", {"pegs": 1}),
                     ("Wedged", {"variant": "through", "wedges": 2, "wedge_thickness": 2.5})],
    },
    "loose-tenon": {
        "try": ("Rail_T", "25"),
        "params": {"Stile": "45", "Rail_T": "22", "Rail_W": "90", "H": "400"},
        "spacing": 450,
        "boards": {"first": ("Rail", ["Stile", "(Stile - Rail_T)/2", "H/2 - Rail_W/2"], [300, "Rail_T", "Rail_W"]),
                   "second": ("Stile", [0, 0, 0], ["Stile", "Stile", "H"])},
        "variants": [("Custom", {}), ("Two tenons", {"count": 2}), ("Domino", {"domino": "6x40"})],
    },
    "groove": {
        "try": ("Bottom_T", "6"),
        "params": {"Side_T": "12", "Side_H": "120", "Bottom_T": "8"},
        "spacing": 400,
        "boards": {"body": ("Side", [0, 0, 0], [300, "Side_T", "Side_H"])},
        "variants": [("Plain", {"face": "+y"}), ("Stopped", {"face": "+y", "stop_start": 30, "stop_end": 30}),
                     ("Rabbet", {"face": "+y", "offset": 0, "width": 10, "depth": 6}),
                     ("Dado", {"face": "+y", "along": "z", "width": 12, "depth": 4}),
                     ("Panel", {"face": "+y", "panel": "Panel"})],
        # Only the Panel variant has a panel: a bottom 6 mm into the side, 10 mm up.
        "extra": {"Panel": [("panel", "Bottom", ["0", "Side_T - 6", "10"], [300, 150, "Bottom_T"])]},
    },
    "tongue-groove": {
        "try": ("Plank_T", "22"),
        "params": {"Plank_T": "18", "Plank_W": "100"},
        "spacing": 700,
        "boards": {"first": ("Tongue plank", [0, 0, 0], [600, "Plank_W", "Plank_T"]),
                   "second": ("Groove plank", [0, "Plank_W", 0], [600, "Plank_W", "Plank_T"])},
        "variants": [("Tongue", {}), ("Spline", {"spline": True})],
    },
    "housing": {
        "try": ("Shelf_T", "22"),
        "params": {"Side_T": "18", "Depth": "250", "H": "400", "Shelf_T": "18"},
        "spacing": 450,
        "boards": {"first": ("Shelf", ["Side_T", 0, "H/2"], [300, "Depth", "Shelf_T"]),
                   "second": ("Side", [0, 0, 0], ["Side_T", "Depth", "H"])},
        "variants": [("Through", {}), ("Stopped", {"stop_end": 20}), ("Clearance", {"clearance": 0.4}),
                     ("Sliding dovetail", {"slope": 6})],
    },
    "half-lap": {
        "try": ("T", "22"),
        "params": {"T": "18", "W": "45"},
        "spacing": 700,
        "pairs": {"Cross": {"first": ("A", [0, 0, 0], [300, "W", "T"]), "second": ("B", [100, -100, 0], ["W", 300, "T"])},
                  "Corner": {"first": ("A", [0, 0, 0], [300, "W", "T"]), "second": ("B", [0, 0, 0], ["W", 300, "T"])},
                  "End to end": {"first": ("A", [0, 0, 0], [300, "W", "T"]), "second": ("B", [300, 0, 0], [300, "W", "T"])}},
        "variants": [("Cross", {}), ("Corner", {}), ("End to end", {})],
    },
    "miter": {
        "try": ("W", "120"),
        "params": {"T": "18", "W": "100"},
        "spacing": 450,
        "boards": {"first": ("A", [0, 0, 0], [300, "T", "W"]), "second": ("B", [0, 0, 0], ["T", 300, "W"])},
        "variants": [("Plain", {}), ("Spline", {"spline": 4}), ("Keys", {"spline": 4, "keys": 2})],
    },
    "scarf": {
        "try": ("T", "22"),
        "params": {"T": "18", "W": "45"},
        "spacing": 0,
        "pairs": {"Overlap": {"first": ("A", [0, 0, 0], [400, "W", "T"]), "second": ("B", [256, 0, 0], [400, "W", "T"])},
                  "Butt": {"first": ("A", [0, 0, 0], [400, "W", "T"]), "second": ("B", [400, 0, 0], [400, "W", "T"])},
                  "Keyed": {"first": ("A", [0, 0, 0], [400, "W", "T"]), "second": ("B", [256, 0, 0], [400, "W", "T"])}},
        "rows": 150,
        "variants": [("Overlap", {}), ("Butt", {}), ("Keyed", {"key": True})],
    },
    "box-joint": {
        "try": ("H", "120"),
        "params": {"T": "18", "H": "100"},
        "spacing": 450,
        "boards": {"first": ("Side", ["T", 0, 0], [300, "T", "H"]), "second": ("Front", [0, 0, 0], ["T", 300, "H"])},
        "variants": [("Square", {}), ("Finger first", {"swap": True}), ("Seven", {"count": 7})],
    },
    "dovetail": {
        "try": ("H", "120"),
        "params": {"T": "18", "H": "100"},
        "spacing": 450,
        "boards": {"first": ("Side", ["T", 0, 0], [300, "T", "H"]), "second": ("Front", [0, 0, 0], ["T", 300, "H"])},
        "variants": [("Through", {}), ("Half blind", {"lap": 5}), ("Joiner", {"style": "joiner"})],
    },
    "dowels": {
        "try": ("Rail_W", "90"),
        "params": {"Stile": "45", "Rail_T": "22", "Rail_W": "70", "H": "400"},
        "spacing": 450,
        "boards": {"first": ("Rail", ["Stile", "(Stile - Rail_T)/2", "H/2 - Rail_W/2"], [300, "Rail_T", "Rail_W"]),
                   "second": ("Stile", [0, 0, 0], ["Stile", "Stile", "H"])},
        "variants": [("Default", {}), ("Three", {"count": 3, "diameter": 8}), ("Holes only", {"dowel_bodies": False})],
    },
    "biscuits": {
        "try": ("Plank_T", "22"),
        "params": {"Plank_T": "18", "Plank_W": "100"},
        "spacing": 700,
        "boards": {"first": ("A", [0, 0, 0], [600, "Plank_W", "Plank_T"]), "second": ("B", [0, "Plank_W", 0], [600, "Plank_W", "Plank_T"])},
        "variants": [("Size 20", {}), ("Size 0", {"size": "0", "count": 3})],
    },
    "screws": {
        "try": ("Cleat_T", "22"),
        "params": {"Cleat_T": "18", "Board_T": "20"},
        "spacing": 450,
        "boards": {"first": ("Cleat", [0, "Board_T", 30], [300, "Cleat_T", 40]), "second": ("Board", [0, 0, 0], [300, "Board_T", 100])},
        "variants": [("Default", {}), ("Three", {"count": 3, "length": 30}), ("Plain heads", {"countersink": False})],
    },
}


class Cli:
    def __init__(self, binary, work):
        self.binary, self.work = binary, work
        self.approval = self.run("inspect", [{"command": "plugin.inspect", "params": {"path": str(PLUGIN)}}])[0]["approval"]

    def run(self, name, commands):
        script, out = self.work / f"{name}.json", self.work / f"{name}.out.json"
        script.write_text(json.dumps(commands))
        r = subprocess.run([self.binary, "run", str(script), "--results", "--json-out", str(out)], capture_output=True, text=True, cwd=self.work)
        if r.returncode != 0:
            raise SystemExit(f"{name}: solidcraft-cli failed\n{r.stdout[-2000:]}\n{r.stderr[-2000:]}")
        return json.loads(out.read_text())

    def joint(self, entry, params):
        return {"command": "plugin.run", "params": {"path": str(PLUGIN), "approval": self.approval, "entry": entry, "params": params}}


def pairs(spec):
    """Each variant's boards: (variant, field, body name, corner, size)."""
    out = []
    for k, (variant, _) in enumerate(spec["variants"]):
        layout = spec["pairs"][variant] if "pairs" in spec else spec["boards"]
        dx, dy = k * spec["spacing"], k * spec.get("rows", 0)
        for field, (role, corner, size) in layout.items():
            corner = shift(corner, dx)
            if dy:
                corner[1] = f"{dy} + ({corner[1]})" if isinstance(corner[1], str) else dy + corner[1]
            if variant in spec.get("top", []) and field == "rail":
                corner[2] = "H - Rail_W"
            out.append((variant, field, f"{variant} {role.lower()}" if field != "panel" else f"{variant} {role.lower()}", corner, size))
        for field, role, corner, size in spec.get("extra", {}).get(variant, []):
            out.append((variant, field, f"{variant} {role.lower()}", shift(corner, dx), size))
    return out


def build(cli, entry, spec):
    setup = [{"command": "parameters.add", "params": {"name": n, "expression": e}} for n, e in spec["params"].items()]
    boards = pairs(spec)
    setup += [box(name, corner, size) for _, _, name, corner, size in boards]
    start = OUT / f"{entry}-start.sc"
    done = OUT / f"{entry}.sc"
    measure = {"command": "inspect.measure", "params": {}}
    joints = []
    for variant, settings in spec["variants"]:
        named = {field: [name] for v, field, name, _, _ in boards if v == variant}
        if "panel" in settings:
            settings = {**settings, "panel": named["panel"]}
        joints.append(cli.joint(entry, {**{f: n for f, n in named.items() if f != "panel"}, **settings}))
    got = cli.run(entry, [*setup, {"command": "file.save_as", "params": {"path": str(start)}}, measure, *joints, measure,
                          {"command": "inspect.interference", "params": {}},
                          {"command": "file.save_as", "params": {"path": str(done)}}])
    before = {b["name"]: b["volume_mm3"] for b in got[len(setup) + 1]["bodies"]}
    after = {b["name"]: b["volume_mm3"] for b in got[-3]["bodies"]}
    problems = []
    for variant, _ in spec["variants"]:
        mine = [name for v, field, name, _, _ in boards if v == variant and field != "panel"]
        same = [n for n in mine if abs(after.get(n, 0) - before[n]) < 0.5]
        if same:
            problems.append(f"{variant}: {same} unchanged")
    clash = got[-2]
    overlaps = clash.get("interferences") or clash.get("pairs") or []
    if overlaps:
        problems.append(f"overlaps: {json.dumps(overlaps)[:300]}")
    # The promise of the files: change a size, update the joints, and they still fit.
    name, value = spec["try"]
    tried = cli.run(f"{entry}-try", [{"command": "doc.open", "params": {"path": str(done)}},
                                     {"command": "parameters.change", "params": {"name": name, "expression": value}},
                                     cli.joint("update-joints", {}), {"command": "inspect.interference", "params": {}}])
    updated = (tried[-2].get("result") or {}).get("updated")
    if updated != len(spec["variants"]) or tried[-1].get("interferences"):
        problems.append(f"{name} = {value}: {updated} updated, overlaps {json.dumps(tried[-1].get('interferences'))[:200]}")
    print(f"{entry}: {len(spec['variants'])} variants, {len(after)} bodies, {name} = {value} then update: {updated}"
          + (f"  PROBLEM {problems}" if problems else "  ok"), flush=True)
    return not problems


def main():
    if len(sys.argv) < 2:
        raise SystemExit(__doc__)
    if not (PLUGIN / "plugin.wasm").exists():
        raise SystemExit("run ./build.sh first")
    binary = Path(sys.argv[1]).resolve()
    wanted = sys.argv[2:] or list(JOINTS)
    with tempfile.TemporaryDirectory() as tmp:
        cli = Cli(binary, Path(tmp))
        ok = all([build(cli, entry, JOINTS[entry]) for entry in wanted])
    sys.exit(0 if ok else 1)


if __name__ == "__main__":
    main()
