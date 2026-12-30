#!/bin/bash
# Updates a real copy of the app twice, once to a version that works and once to one that does not.
# Then chooses 立即更新 in an old copy, which fetches the latest release from GitHub.
set -euo pipefail
cd "$(dirname "$0")/../.."
python3 macos/tests/swap_transaction.py
place=$(mktemp -d); app="$place/QuotaGlass.app"
swiftc macos/ReleasePages.swift macos/tests/release_pages.swift -o "$place/release-pages"
"$place/release-pages"
cp -R build/QuotaGlass.app "$app"
version() { plutil -extract CFBundleShortVersionString raw "$app/Contents/Info.plist"; }
running() { pgrep -f "$app/Contents/MacOS/QuotaGlass" || true; }
pack() {
  rm -rf "$place/new"; mkdir "$place/new"; cp -R build/QuotaGlass.app "$place/new/"
  plutil -replace CFBundleShortVersionString -string "$1" "$place/new/QuotaGlass.app/Contents/Info.plist"
  if [ -n "${2:-}" ]; then printf '#!/bin/sh\nexit 1\n' > "$place/new/QuotaGlass.app/Contents/MacOS/QuotaGlass"; fi
  codesign --force --sign - "$place/new/QuotaGlass.app" 2>/dev/null
  ditto -c -k --keepParent "$place/new/QuotaGlass.app" "$place/$1.zip"
}
update() { env -u GH_TOKEN "$app/Contents/MacOS/QuotaGlass" --update "$place/$1.zip" "$1" & sleep "$2"; }

pack 9.0.0; update 9.0.0 15
echo "after a good update: $(version), running: $(running)"
[ "$(version)" = 9.0.0 ]; [ -n "$(running)" ]
[ ! -e "$HOME/Library/Application Support/QuotaGlass/update/previous.app" ]
pkill -f "$app/Contents/MacOS/QuotaGlass"; sleep 1

pack 9.1.0 broken; update 9.1.0 35
echo "after a broken one: $(version), running: $(running), refused: $(defaults read com.quotaglass.desktop refusedUpdate)"
[ "$(version)" = 9.0.0 ]; [ -n "$(running)" ]; [ "$(defaults read com.quotaglass.desktop refusedUpdate)" = 9.1.0 ]
pkill -f "$app/Contents/MacOS/QuotaGlass"
sleep 1

# Automatic updates are off, and the menu item is chosen while the look at launch is still under way.
rm -rf "$app"; cp -R build/QuotaGlass.app "$app"
plutil -replace CFBundleShortVersionString -string 0.0.1 "$app/Contents/Info.plist"
codesign --force --sign - "$app" 2>/dev/null
defaults write com.quotaglass.desktop automaticallyInstallsUpdates -bool false
# The latest global release can be Windows-only. Compute the independent
# expectation from the platform asset on the official release API. CI's
# read-only token is only for this assertion, not passed to the production app.
if [ -n "${GH_TOKEN:-}" ]; then
  releases=$(gh api 'repos/Jay1023CN/QuotaGlass/releases?per_page=12')
else
  releases=$(curl -fsSL 'https://api.github.com/repos/Jay1023CN/QuotaGlass/releases?per_page=12')
fi
latest=$(printf '%s' "$releases" | node -e '
const fs=require("fs");
const rs=JSON.parse(fs.readFileSync(0,"utf8"));
const versions=rs.filter(r=>!r.draft&&!r.prerelease&&/^v[0-9]+\.[0-9]+\.[0-9]+$/.test(r.tag_name)&&
  r.assets.some(a=>a.name==="QuotaGlass-macOS-arm64.zip"&&/^sha256:[a-f0-9]{64}$/.test(a.digest??"")))
  .map(r=>r.tag_name.slice(1)).sort((a,b)=>b.localeCompare(a,undefined,{numeric:true}));
if(!versions.length)process.exit(1);process.stdout.write(versions[0]);')
[ -n "$latest" ]
env -u GH_TOKEN "$app/Contents/MacOS/QuotaGlass" --update-now & # Prints what the menu bar says.
for second in $(seq 180); do [ "$(version 2>/dev/null)" = "$latest" ] && break; sleep 1; done
curl -sS -o /dev/null -w "GitHub answers %{http_code}\n" "https://api.github.com/repos/Jay1023CN/QuotaGlass/releases?per_page=12"
sleep 8
echo "after 立即更新: $(version) in ${second} s, latest: $latest, running: $(running)"
[ "$(version)" = "$latest" ]; [ -n "$(running)" ]
pkill -f "$app/Contents/MacOS/QuotaGlass"
