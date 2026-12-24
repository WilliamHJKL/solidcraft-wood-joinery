#!/bin/sh
# Downloads SolidCraft's command-line app from its GitHub releases, checks it against the release's
# SHA256SUMS.txt, unpacks it and prints the path of the binary:
#   tools/get_solidcraft_cli.sh 0.55.0 <folder>
#   tools/get_solidcraft_cli.sh latest <folder>    the latest release that is not a pre-release
#   tools/get_solidcraft_cli.sh minimum <folder>   the manifest's min_host_version
# Needs gh (GH_TOKEN in CI). Linux x86_64 only, as the CI runners.
set -eu
want=$1
dir=$2
repo=tangency-labs/solidcraft
if [ "$want" = minimum ]; then
    want=$(python3 -c "import json, sys; print(json.load(open(sys.argv[1]))['min_host_version'])" \
        "$(dirname "$0")/../plugin/plugin.json")
fi
if [ "$want" = latest ]; then
    tag=$(gh release view -R "$repo" --json tagName -q .tagName)
else
    tag="v$want"
fi
v=${tag#v}
asset="solidcraft-cli-$v-linux-x86_64.tar.gz"
mkdir -p "$dir/$v"
cd "$dir/$v"
gh release download "$tag" -R "$repo" -p "$asset" -p SHA256SUMS.txt --clobber >&2
grep " $asset\$" SHA256SUMS.txt | sha256sum -c - >&2
tar xzf "$asset"
cli=$(find "$PWD" -name solidcraft-cli -type f | head -1)
[ -x "$cli" ] || { echo "no solidcraft-cli in $asset" >&2; exit 1; }
echo "$cli"
