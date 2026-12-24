#!/usr/bin/env python3
"""Runs the plugin's test cases with SolidCraft's own tool, `solidcraft-cli plugin test`.

    python3 tools/plugin_test.py <solidcraft-cli> [package folder] [-- extra arguments]

The cases are plugin/tests/*.json, one or more for each entry of the manifest; `--require-cases`
fails the run when an entry has none. Each case names its starting design, one of examples/*.sc.
The package (default dist/wood-joinery, made by ./build.sh) is copied to a temporary folder with
a tests/ folder holding the cases and the designs they name: the zips that build.sh makes, and
that a release publishes, carry no tests.

tests/check.py goes much further (every variant, refusals, volumes, undo); these cases are the
ones SolidCraft knows how to read, and a quick check that a package installs and runs.
"""
import json
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent


def main():
    args = sys.argv[1:]
    extra = []
    if "--" in args:
        at = args.index("--")
        args, extra = args[:at], args[at + 1:]
    if not args:
        raise SystemExit(__doc__)
    cli = Path(args[0]).resolve()
    package = Path(args[1]) if len(args) > 1 else ROOT / "dist" / "wood-joinery"
    if not (package / "plugin.wasm").exists():
        raise SystemExit(f"no package in {package}: run ./build.sh first")
    cases = sorted((ROOT / "plugin" / "tests").glob("*.json"))
    if not cases:
        raise SystemExit("no case in plugin/tests")
    with tempfile.TemporaryDirectory() as tmp:
        folder = Path(tmp) / "wood-joinery"
        shutil.copytree(package, folder)
        tests = folder / "tests"
        tests.mkdir()
        for case in cases:
            shutil.copy(case, tests / case.name)
            design = json.loads(case.read_text(encoding="utf-8")).get("design")
            if design and not (tests / design).exists():
                source = ROOT / "examples" / design
                if not source.exists():
                    raise SystemExit(f"{case.name}: no design examples/{design}")
                shutil.copy(source, tests / design)
        run = subprocess.run([str(cli), "plugin", "test", str(folder), "--require-cases", *extra])
    sys.exit(run.returncode)


if __name__ == "__main__":
    main()
