#!/usr/bin/env bash
# Builds Twin.app: the twin CLI (Rust) and the SwiftUI app, assembled into one bundle.
#
#   ./build.sh                 build both, put the app in mac/build/Twin.app
#   ./build.sh --dest DIR      put Twin.app in DIR instead
#   ./build.sh --cli PATH      bundle this twin binary instead of building one
#   ./build.sh --prebuilt      use the app binary from an earlier `swift build -c release`
#                              (the Homebrew formula builds it with its own flags first)
#
# The app is signed ad hoc: no certificate and no keychain. It is not notarised.
set -euo pipefail
cd "$(dirname "$0")"

DEST=build
CLI=""
PREBUILT=""
while [ $# -gt 0 ]; do
  case "$1" in
    --dest) DEST="$2"; shift 2 ;;
    --cli) CLI="$2"; shift 2 ;;
    --prebuilt) PREBUILT=1; shift ;;
    -h|--help) sed -n '2,10p' "$0" | sed 's/^# \{0,1\}//'; exit 0 ;;
    *) echo "unknown option: $1" >&2; exit 64 ;;
  esac
done

if [ -z "$CLI" ]; then
  ( cd ../core && cargo build --release --locked -p twin )
  CLI=../core/target/release/twin
fi
[ -n "$PREBUILT" ] || swift build -c release

# Assemble in a scratch folder, then move into place, so a failed build never
# leaves a half-made app where the old one was.
STAGE="$(mktemp -d "${TMPDIR:-/tmp}/twin-app.XXXXXX")"
trap 'rm -rf "$STAGE"' EXIT
APP="$STAGE/Twin.app"
mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Resources"
cp .build/release/Twin "$APP/Contents/MacOS/Twin"
cp "$CLI" "$APP/Contents/MacOS/twin-cli"   # not "twin": APFS is case-insensitive and would clobber Twin
cp Info.plist "$APP/Contents/Info.plist"

# Icon: resize the committed 1024 px master (drawn by design/icon.py) into an .icns.
ICONSET="$STAGE/Twin.iconset"
mkdir -p "$ICONSET"
for s in 16 32 128 256 512; do
  sips -z $s $s Resources/AppIcon.png --out "$ICONSET/icon_${s}x${s}.png" >/dev/null
  sips -z $((s * 2)) $((s * 2)) Resources/AppIcon.png --out "$ICONSET/icon_${s}x${s}@2x.png" >/dev/null
done
iconutil -c icns "$ICONSET" -o "$APP/Contents/Resources/Twin.icns"

codesign --force --deep --sign - "$APP"

mkdir -p "$DEST"
rm -rf "$DEST/Twin.app"
mv "$APP" "$DEST/Twin.app"
echo "built $DEST/Twin.app"
