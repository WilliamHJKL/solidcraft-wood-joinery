#!/usr/bin/env python3
"""Draws the pictures the forms show beside some choices (SolidCraft 0.50 and later).

Usage: tools/choice_images.py <solidcraft-cli> [only-this-name]

Each picture is a SolidCraft snapshot of the joint as the plugin makes it, the boards drawn a
little apart so that both halves show: plugin/images/<entry>-<value>.png, 256 pixels square on a
transparent background. build.sh copies the folder into each package.
"""
import json
import subprocess
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
OUT = ROOT / "plugin" / "images"
WOOD, PALE = "#c98d4b", "#e3c9a0"
# The second board is drawn see-through, so the joint shows inside it, as in the README.
SEE = 0.35


def box(name, corner, size, first=False):
    params = {"corner": list(corner), "length": size[0], "width": size[1], "height": size[2], "body_name": name}
    if not first:
        params["operation"] = "new"
    return {"command": "solid.box", "params": params}


# name: (boards, entry, params, the board drawn see-through, camera). The first board is made
# first; the params name the boards.
LEG = ("Stile", (0, 0, 0), (35, 35, 170))
def rail(z):
    return ("Rail", (35, 8.5, z), (75, 18, 55))
CAM = {"target": [40, 17, 110], "yaw": 0.5, "pitch": 0.45, "distance": 330, "fov": 0.6}
MT = {"rail": ["Rail"], "stile": ["Stile"]}
# A drawer corner: the side's tails in the front, seen from the front so the tails show.
DRAWER = [("Side", (18, 0, 0), (80, 18, 100)), ("Front", (0, 0, 0), (18, 80, 100))]
SF = {"first": ["Side"], "second": ["Front"]}
TAILS = {"target": [20, 20, 50], "yaw": 0.9, "pitch": 0.35, "distance": 300, "fov": 0.6}
SHOTS = {
    "mortise-tenon-classic": ([LEG, rail(70)], "mortise-tenon", {**MT, "variant": "classic"}, "Stile", {**CAM, "target": [45, 17, 95]}),
    "mortise-tenon-haunched": ([LEG, rail(115)], "mortise-tenon", {**MT, "variant": "haunched"}, "Stile", CAM),
    "mortise-tenon-through": ([LEG, rail(70)], "mortise-tenon", {**MT, "variant": "through"}, "Stile", {**CAM, "target": [45, 17, 95]}),
    "mortise-tenon-bridle": ([LEG, rail(115)], "mortise-tenon", {**MT, "variant": "bridle"}, "Stile", CAM),
    "dovetail-cabinetmaker": (DRAWER, "dovetail", {**SF, "style": "cabinetmaker"}, None, TAILS),
    "dovetail-joiner": (DRAWER, "dovetail", {**SF, "style": "joiner"}, None, TAILS),
}


def main():
    cli = sys.argv[1]
    only = sys.argv[2] if len(sys.argv) > 2 else None
    package = ROOT / "dist" / "wood-joinery"
    OUT.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory() as tmp:
        work = Path(tmp)
        inspect = work / "inspect.json"
        inspect.write_text(json.dumps([{"command": "plugin.inspect", "params": {"path": str(package)}}]))
        out = work / "inspect.out.json"
        subprocess.run([cli, "run", str(inspect), "--results", "--json-out", str(out)], check=True, capture_output=True)
        approval = json.loads(out.read_text())[0]["approval"]
        for name, (boards, entry, params, through, camera) in SHOTS.items():
            if only and name != only:
                continue
            script = [box(*b, first=i == 0) for i, b in enumerate(boards)]
            script.append({"command": "plugin.run", "params": {"path": str(package), "approval": approval, "entry": entry, "params": params}})
            # The joint's first board in a darker wood than the second, which is see-through when named.
            first = next(iter(params.values()))[0]
            looks = [f"{b[0]}:color={WOOD}" if b[0] == first else f"{b[0]}:color={PALE}" + (f",opacity={SEE}" if b[0] == through else "") for b in boards]
            path = work / f"{name}.json"
            path.write_text(json.dumps(script))
            shot = OUT / f"{name}.png"
            r = subprocess.run([cli, "snapshot", str(path), "--out", str(shot), "--width", "256", "--height", "256",
                                "--camera", json.dumps(camera), "--no-grid", "--no-axes", "--transparent", "--quality", "fine",
                                *[x for look in looks for x in ("--body", look)]], capture_output=True, text=True)
            if r.returncode != 0:
                raise SystemExit(f"{name}: {r.stdout}{r.stderr}")
            print(shot.relative_to(ROOT), shot.stat().st_size, "bytes")


if __name__ == "__main__":
    main()
