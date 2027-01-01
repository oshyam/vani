#!/bin/sh
# Install the latest vani macOS release. Verifies the disk image, copies the app,
# then clears the download quarantine flag so the first open does not need Open Anyway.
set -eu

REPO=oshyam/vani
DMG_NAME=vani-macos.dmg
SUM_NAME=vani-macos.dmg.sha256
BASE=${VANI_DOWNLOAD_BASE:-https://github.com/$REPO/releases/latest/download}

fail() {
  echo "vani install: $*" >&2
  exit 1
}

[ "$(uname -s)" = Darwin ] || fail "this installer is for macOS"
[ "$(uname -m)" = arm64 ] || fail "this build needs an Apple silicon Mac"

if [ -n "${VANI_INSTALL_DIR:-}" ]; then
  DEST=$VANI_INSTALL_DIR
elif [ -w /Applications ]; then
  DEST=/Applications
else
  DEST=$HOME/Applications
fi

TMP=$(mktemp -d)
cleanup() {
  if [ -n "${MNT:-}" ]; then
    hdiutil detach -quiet "$MNT" >/dev/null 2>&1 || hdiutil detach -force -quiet "$MNT" >/dev/null 2>&1 || true
  fi
  rm -rf "$TMP"
}
trap cleanup EXIT

if [ "${1:-}" ]; then
  DMG=$1
  SUM=${2:-}
  [ -f "$DMG" ] || fail "disk image not found: $DMG"
else
  DMG=$TMP/$DMG_NAME
  SUM=$TMP/$SUM_NAME
  curl -fsSL -o "$DMG" "$BASE/$DMG_NAME" || fail "could not download $DMG_NAME"
  curl -fsSL -o "$SUM" "$BASE/$SUM_NAME" || fail "could not download $SUM_NAME"
fi

[ -f "$SUM" ] || fail "checksum file is required"
expected=$(awk '{print tolower($1); exit}' "$SUM")
case "$expected" in
  *[!0-9a-f]* | "") fail "checksum file is malformed" ;;
esac
[ "${#expected}" -eq 64 ] || fail "checksum file is malformed"
actual=$(shasum -a 256 "$DMG" | awk '{print $1}')
[ "$actual" = "$expected" ] || fail "checksum mismatch; nothing was installed"

MNT=$TMP/mnt
mkdir "$MNT"
hdiutil attach -nobrowse -readonly -noautoopen -quiet -mountpoint "$MNT" "$DMG" \
  || fail "could not open the disk image"
[ -d "$MNT/vani.app" ] || fail "vani.app is not in the disk image"

mkdir -p "$DEST"
STAGE=$(mktemp -d "$DEST/.vani.app.installing.XXXXXX")
ditto "$MNT/vani.app" "$STAGE/vani.app"
hdiutil detach -quiet "$MNT" >/dev/null 2>&1 || true
MNT=

if [ -e "$DEST/vani.app" ]; then
  rm -rf "$DEST/vani.app"
fi
mv "$STAGE/vani.app" "$DEST/vani.app"
# Clear quarantine only after the checksum matched.
xattr -dr com.apple.quarantine "$DEST/vani.app" 2>/dev/null || true
# Make Launchpad and Applications pick up this copy, not a leftover disk image.
/System/Library/Frameworks/CoreServices.framework/Frameworks/LaunchServices.framework/Support/lsregister -f "$DEST/vani.app" >/dev/null 2>&1 || true
mdimport "$DEST/vani.app" >/dev/null 2>&1 || true
echo "Installed $DEST/vani.app"

if [ "${VANI_NO_OPEN:-0}" != 1 ]; then
  open "$DEST/vani.app"
fi
