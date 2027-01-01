#!/bin/sh
# Remove vani from this Mac. By default the app and its login item are removed,
# and local models plus transcript history are kept. Pass --purge to delete those too.
set -eu

fail() {
  echo "vani uninstall: $*" >&2
  exit 1
}

[ "$(uname -s)" = Darwin ] || fail "this uninstaller is for macOS"

PURGE=0
for arg in "$@"; do
  case "$arg" in
    --purge) PURGE=1 ;;
    -h | --help)
      echo "Usage: sh uninstall.sh [--purge]"
      echo "Removes vani.app and its login item. Keeps local models and history unless --purge is set."
      exit 0
      ;;
    *) fail "unknown option: $arg" ;;
  esac
done

if pgrep -x vani >/dev/null 2>&1 || pgrep -x vani-desktop >/dev/null 2>&1; then
  osascript -e 'quit app "vani"' >/dev/null 2>&1 || true
  sleep 1
  pkill -x vani >/dev/null 2>&1 || true
  pkill -x vani-desktop >/dev/null 2>&1 || true
fi

removed=0
for app in /Applications/vani.app "$HOME/Applications/vani.app"; do
  if [ -e "$app" ]; then
    rm -rf "$app"
    echo "Removed $app"
    removed=1
  fi
done
[ "$removed" -eq 1 ] || echo "vani.app was not installed in Applications."

# Remove only login items that start vani.
if [ -d "$HOME/Library/LaunchAgents" ]; then
  for plist in "$HOME/Library/LaunchAgents/"*.plist; do
    [ -f "$plist" ] || continue
    if grep -q 'vani' "$plist" 2>/dev/null; then
      launchctl unload "$plist" >/dev/null 2>&1 || true
      rm -f "$plist"
      echo "Removed login item $plist"
    fi
  done
fi

DATA="$HOME/Library/Application Support/vani"
if [ "$PURGE" -eq 1 ]; then
  for path in \
    "$DATA" \
    "$HOME/Library/Caches/app.vani.desktop" \
    "$HOME/Library/WebKit/app.vani.desktop" \
    "$HOME/Library/HTTPStorages/app.vani.desktop"
  do
    if [ -e "$path" ]; then
      rm -rf "$path"
      echo "Removed $path"
    fi
  done
  echo "Uninstalled vani and deleted local models and history."
else
  echo "Uninstalled vani. Local models and history were kept in:"
  echo "  $DATA"
  echo "To delete those too, run the same command with --purge."
fi
