#!/bin/sh
# Checks the packages that build.sh made in a real SolidCraft, given its command-line app:
#   tools/solidcraft_checks.sh /path/to/solidcraft-cli
# 1. `plugin check` on the English and the French package: manifest, limits, component;
# 2. the test cases of plugin/tests, with `plugin test --require-cases` (tools/plugin_test.py);
# 3. tests/check.py: every joint and its variants, refusals, undo, inches.
set -eu
cli=$1
cd "$(dirname "$0")/.."
"$cli" --version
for package in dist/wood-joinery dist/fr/wood-joinery; do
    echo "== plugin check $package"
    "$cli" plugin check "$package"
done
echo "== plugin test"
python3 tools/plugin_test.py "$cli"
echo "== tests/check.py"
python3 tests/check.py "$cli"
