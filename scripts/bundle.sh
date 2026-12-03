#!/bin/bash
# Builds lithemux.app (PLAN §3E): the three release binaries side by side in
# Contents/MacOS (the hook is looked for next to the binary that runs), the
# icon, the Info.plist and an ad hoc signature.
#
#   scripts/bundle.sh                      build target/bundle/lithemux.app
#   scripts/bundle.sh --out DIR            build into DIR instead
#   scripts/bundle.sh --install            build it aside and put it in
#                                          /Applications (quit lithemux first),
#                                          link ~/.local/bin/lithemux to its CLI
#                                          and register it with Launch Services
#   scripts/bundle.sh --name "lithemux Dictado" --id dev.lithemux.app.dictation
#                                          a review build: its own name and
#                                          identifier, beside the real one; with
#                                          --install it leaves the CLI link alone
#   scripts/bundle.sh -h                   this help
set -euo pipefail

root=$(cd "$(dirname "$0")/.." && pwd)
name=lithemux
id=dev.lithemux.app
out=""
install=0

usage() {
  sed -n '2,16p' "$0" | sed 's/^# \{0,1\}//'
}

fail() {
  echo "bundle: $*" >&2
  exit 2
}

while [ "$#" -gt 0 ]; do
  case "$1" in
    --name) [ "$#" -ge 2 ] || fail "--name needs a value"; name=$2; shift 2 ;;
    --id) [ "$#" -ge 2 ] || fail "--id needs a value"; id=$2; shift 2 ;;
    --out) [ "$#" -ge 2 ] || fail "--out needs a folder"; out=$2; shift 2 ;;
    --install) install=1; shift ;;
    -h | --help) usage; exit 0 ;;
    *) usage >&2; fail "unknown option $1" ;;
  esac
done

case "$name" in
  "" | */* | .*) fail "the name cannot be empty, start with a dot nor have a /" ;;
esac
[[ "$id" =~ ^dev\.lithemux\.[A-Za-z0-9.-]+$ ]] || fail "the identifier must start with dev.lithemux."
# A copy to keep and the one in /Applications are different things; with
# both, --out /Applications would remove the bundle it just built.
[ "$install" -eq 0 ] || [ -z "$out" ] || fail "--out and --install go apart: --install builds aside"

lowercase() {
  printf '%s' "$1" | tr '[:upper:]' '[:lower:]'
}

# Only one of ours may be replaced: APFS does not tell case apart, so
# `--name Lithemux` is lithemux.app, and `--name Safari` is Safari's.
refuse_unless_ours() {
  local bundle=$1 found
  [ -e "$bundle" ] || return 0
  found=$(plutil -extract CFBundleIdentifier raw -o - "$bundle/Contents/Info.plist" 2>/dev/null || true)
  case "$found" in
    dev.lithemux*) ;;
    *) fail "$bundle is not a lithemux app (${found:-no identifier}): it is left alone" ;;
  esac
}

# Names go into XML: escape what XML would read as markup.
xml() {
  printf '%s' "$1" | sed -e 's/&/\&amp;/g' -e 's/</\&lt;/g' -e 's/>/\&gt;/g'
}

version=$(sed -n '/^\[workspace.package\]/,/^\[/s/^version = "\(.*\)"$/\1/p' "$root/Cargo.toml")
[ -n "$version" ] || fail "no version in Cargo.toml"
# The commit the build comes from; changes not yet committed are not in it.
build=$(git -C "$root" rev-parse --short HEAD 2>/dev/null || echo unknown)

installed="/Applications/$name.app"
if [ "$install" -eq 1 ]; then
  refuse_unless_ours "$installed"
  # The hooks of the sessions that run point into the bundle: replacing it
  # under a running app would leave them without their binary.
  if pgrep -f "$installed/Contents/MacOS/lithemux-app" >/dev/null; then
    fail "quit $name before installing: it is running from $installed"
  fi
fi

# 1. The binaries, without the browser spike, from where cargo puts them.
manifest="$root/Cargo.toml"
cargo build --release --locked --manifest-path "$manifest" \
  -p lithemux-app -p lithemux-cli -p lithemux-hook
target=$(cargo metadata --format-version 1 --no-deps --manifest-path "$manifest" \
  | sed -n 's/.*"target_directory":"\([^"]*\)".*/\1/p')
[ -d "$target/release" ] || fail "cargo did not say where it builds"
release="$target/release"

# 2. The bundle, built aside: with --install in a temporary folder that is
# removed after, so that Launch Services never finds two copies of one id.
if [ "$install" -eq 1 ]; then
  out=$(mktemp -d)
  trap 'rm -rf "$out"' EXIT
fi
out=${out:-"$root/target/bundle"}
mkdir -p "$out"
app="$out/$name.app"
refuse_unless_ours "$app"
work=$(mktemp -d "$out/.bundle.XXXXXX")
cleanup_work() {
  rm -rf "$work"
}
[ "$install" -eq 1 ] || trap cleanup_work EXIT
staged="$work/$name.app"
mkdir -p "$staged/Contents/MacOS" "$staged/Contents/Resources"
for binary in lithemux-app lithemux lithemux-hook; do
  cp "$release/$binary" "$staged/Contents/MacOS/$binary"
done

# 3. The icon, every size macOS asks for, from the 1024 px original.
iconset="$work/AppIcon.iconset"
mkdir -p "$iconset"
source_icon="$root/assets/icon/AppIcon-1024.png"
for size in 16 32 128 256 512; do
  double=$((size * 2))
  sips -z "$size" "$size" "$source_icon" --out "$iconset/icon_${size}x${size}.png" >/dev/null
  sips -z "$double" "$double" "$source_icon" --out "$iconset/icon_${size}x${size}@2x.png" >/dev/null
done
iconutil -c icns "$iconset" -o "$staged/Contents/Resources/AppIcon.icns"

# 4. The Info.plist.
cat >"$staged/Contents/Info.plist" <<EOF
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>CFBundleName</key><string>lithemux</string>
  <key>CFBundleDisplayName</key><string>$(xml "$name")</string>
  <key>CFBundleIdentifier</key><string>$(xml "$id")</string>
  <key>CFBundleExecutable</key><string>lithemux-app</string>
  <key>CFBundleIconFile</key><string>AppIcon</string>
  <key>CFBundlePackageType</key><string>APPL</string>
  <key>CFBundleShortVersionString</key><string>$(xml "$version")</string>
  <key>CFBundleVersion</key><string>$(xml "$build")</string>
  <key>LSMinimumSystemVersion</key><string>13.0</string>
  <key>LSApplicationCategoryType</key><string>public.app-category.developer-tools</string>
  <key>NSHighResolutionCapable</key><true/>
  <key>NSSupportsAutomaticGraphicsSwitching</key><true/>
</dict>
</plist>
EOF
plutil -lint -s "$staged/Contents/Info.plist"

# 5. Signed ad hoc: the binaries inside first, then the bundle. What
# codesign says is shown only if it fails: «replacing existing signature»
# is every run.
sign() {
  local said
  said=$(codesign --force --sign - "$1" 2>&1) || { echo "$said" >&2; return 1; }
}
for binary in lithemux lithemux-hook lithemux-app; do
  sign "$staged/Contents/MacOS/$binary"
done
sign "$staged"
codesign --verify --strict "$staged"

rm -rf "$app"
mv "$staged" "$app"
rm -rf "$work"
echo "bundle: $app ($version, $build)"

[ "$install" -eq 1 ] || exit 0

# 6. Into /Applications: copied next to the old one and checked, then the
# old one is moved aside and the new one put in its place. Until the new
# one is in place, the old one stays where it was.
new="/Applications/.$name.app.new.$$"
old="/Applications/.$name.app.old.$$"
rm -rf "$new"
ditto "$app" "$new"
if ! codesign --verify --strict "$new"; then
  rm -rf "$new"
  fail "the copy in /Applications did not verify; $installed is as it was"
fi
if [ -e "$installed" ]; then
  mv "$installed" "$old"
fi
if ! mv "$new" "$installed"; then
  [ -e "$old" ] && mv "$old" "$installed"
  rm -rf "$new"
  fail "could not put the new app in place; $installed is as it was"
fi
rm -rf "$old"
lsregister=/System/Library/Frameworks/CoreServices.framework/Frameworks/LaunchServices.framework/Support/lsregister
"$lsregister" -f "$installed"
echo "bundle: installed $installed"

# The coordinator's context runs `lithemux status`: the CLI on the PATH is
# the one of the real app, never of a review build.
if [ "$(lowercase "$name")" = lithemux ]; then
  mkdir -p "$HOME/.local/bin"
  ln -sf "$installed/Contents/MacOS/lithemux" "$HOME/.local/bin/lithemux"
  echo "bundle: linked ~/.local/bin/lithemux"
fi
