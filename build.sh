#!/bin/sh
# Builds the plugin and packs it, once per language:
#   dist/wood-joinery/ and dist/wood-joinery-en.zip       English
#   dist/<lang>/wood-joinery/ and dist/wood-joinery-<lang>.zip   one per file in plugin/locales/
# A .zip is what Preferences > Plugins > Install plugin... takes. Install one language only:
# every package has the same plugin id.
set -eu
cd "$(dirname "$0")"
cargo build --release --target wasm32-unknown-unknown -p wood-joinery
rm -rf dist
mkdir -p dist/wood-joinery
cargo run --release -q -p packager -- target/wasm32-unknown-unknown/release/wood_joinery.wasm dist/wood-joinery/plugin.wasm
# The docked "Joints" panel joins the manifest here: plugin/panel.json is also what the
# component's `describe` returns, so the two cannot differ.
python3 tools/panel_manifest.py plugin/plugin.json plugin/panel.json target/plugin-full.json
# Every message the plugin writes has its French template (tools/messages.py says which do not).
python3 tools/messages.py
# The packed manifest is compact: SolidCraft refuses one over 64 KiB (16 KiB before 0.45).
python3 -c "
import json, sys
data = json.dumps(json.load(open(sys.argv[1], encoding='utf-8')), ensure_ascii=False, separators=(',', ':')) + '\n'
if len(data.encode()) > 64 * 1024:
    raise SystemExit('the manifest is over the 64 KiB limit of SolidCraft')
open(sys.argv[2], 'w', encoding='utf-8').write(data)
" target/plugin-full.json dist/wood-joinery/plugin.json
# The command icons (SolidCraft 0.44 and later draw them; older versions ignore them), and the
# pictures beside some choices (0.50 and later; tools/choice_images.py draws them).
cp -r plugin/icons dist/wood-joinery/icons
cp -r plugin/images dist/wood-joinery/images
pack() { # pack <folder> <zip>
    python3 -c "
import os, sys, zipfile
# Fixed dates and modes: two builds of the same sources give the same zip, byte for byte.
def add(z, src, arc):
    info = zipfile.ZipInfo(arc, date_time=(1980, 1, 1, 0, 0, 0))
    info.compress_type = zipfile.ZIP_DEFLATED
    info.external_attr = 0o644 << 16
    with open(src, 'rb') as f:
        z.writestr(info, f.read())
with zipfile.ZipFile(sys.argv[2], 'w', zipfile.ZIP_DEFLATED) as z:
    for name in ('plugin.json', 'plugin.wasm'):
        add(z, sys.argv[1] + '/' + name, 'wood-joinery/' + name)
    for folder in ('icons', 'images'):
        for name in sorted(os.listdir(sys.argv[1] + '/' + folder)):
            add(z, sys.argv[1] + '/' + folder + '/' + name, 'wood-joinery/' + folder + '/' + name)
" "$1" "$2"
}
pack dist/wood-joinery dist/wood-joinery-en.zip
for locale in plugin/locales/*.json; do
    lang=$(basename "$locale" .json)
    mkdir -p "dist/$lang/wood-joinery"
    python3 tools/localize.py target/plugin-full.json "$locale" "dist/$lang/wood-joinery/plugin.json"
    # A language with its feature in Cargo.toml has the plugin's messages translated too: its
    # package carries a component of its own, built with that feature.
    if grep -q "^$lang = " Cargo.toml; then
        cargo build --release --target wasm32-unknown-unknown -p wood-joinery --features "$lang"
        cargo run --release -q -p packager -- target/wasm32-unknown-unknown/release/wood_joinery.wasm "dist/$lang/wood-joinery/plugin.wasm"
    else
        echo "error: locale $lang has no feature of its own in Cargo.toml" >&2
        exit 1
    fi
    cp -r plugin/icons "dist/$lang/wood-joinery/icons"
    cp -r plugin/images "dist/$lang/wood-joinery/images"
    pack "dist/$lang/wood-joinery" "dist/wood-joinery-$lang.zip"
done
# SolidCraft refuses a manifest over 64 KiB (16 KiB before 0.45; this plugin needs 0.46). Keep an
# eighth of it free for the next joints: a field's rule goes in its title, and the README holds the
# longer explanations.
python3 -c "
import glob, os, sys
worst = max(os.path.getsize(f) for f in glob.glob('dist/**/plugin.json', recursive=True))
print(f'largest manifest: {worst} of 65536 bytes ({100 * worst // 65536} %)')
sys.exit(f'a manifest is over 56 KiB: shorten titles, or move a description to the README' if worst > 56 * 1024 else 0)
"
ls -l dist/*.zip
