#!/bin/sh
# Installs SyncBridge for the person who runs this: the program, its entry in the app menu and
# its icons, all under their home folder. No sudo needed.
#
#   ./install.sh            Install, or update
#   ./install.sh --remove   Take it away again. What SyncBridge remembers stays
set -eu

here=$(cd "$(dirname "$0")" && pwd)
data="${XDG_DATA_HOME:-$HOME/.local/share}"
program="$HOME/.local/bin/syncbridge-desktop"
entry="$data/applications/com.nascent.syncbridge.desktop"
icons="$data/icons/hicolor"

# The menu and the icons are read from lists that some desktops only make again when asked.
refresh() {
  if command -v update-desktop-database >/dev/null 2>&1; then
    update-desktop-database "$data/applications" || true
  fi
  if command -v gtk-update-icon-cache >/dev/null 2>&1; then
    gtk-update-icon-cache -q -t "$icons" || true
  fi
}

if [ "${1:-}" = "--remove" ]; then
  rm -f "${program:?}" "${entry:?}"
  for icon in "${icons:?}"/*/apps/com.nascent.syncbridge.png; do
    [ -f "$icon" ] && rm -f "$icon"
  done
  # In case "Open when the computer starts" was on.
  rm -f "${XDG_CONFIG_HOME:-$HOME/.config}/autostart/syncbridge.desktop"
  refresh
  echo "SyncBridge is removed. What it remembers is still in $data/syncbridge."
  exit 0
fi

mkdir -p "$(dirname "$program")" "$(dirname "$entry")"
install -m 755 "$here/syncbridge-desktop" "$program"

# The menu entry names the program by its whole path, so it's found even where ~/.local/bin
# isn't searched. The path is written so that sed takes none of it as an instruction.
path=$(printf '%s' "$program" | sed 's/[&|\\]/\\&/g')
sed "s|^Exec=syncbridge-desktop|Exec=\"$path\"|" "$here/com.nascent.syncbridge.desktop" > "$entry"

for icon in "$here"/icons/*.png; do
  size=$(basename "$icon" .png)
  mkdir -p "$icons/${size}x${size}/apps"
  cp "$icon" "$icons/${size}x${size}/apps/com.nascent.syncbridge.png"
done
refresh

echo "SyncBridge is installed. Look for it in your app menu, or run: $program"
