#!/bin/sh
set -eu

here=$(cd "$(dirname "$0")" && pwd)
programs=$HOME/.local/bin
data=${XDG_DATA_HOME:-$HOME/.local/share}
settings=${XDG_CONFIG_HOME:-$HOME/.config}
entry=$data/applications/wincast.desktop
icon=$data/icons/hicolor/scalable/apps/wincast.svg

pkill -x -u "$(id -u)" wincast || true

if [ "${1:-}" = "--remove" ]; then
    rm -f "$programs/wincast" "$entry" "$icon" "$settings/autostart/wincast.desktop"
    echo "WinCast is removed. Your settings are still in $settings/wincast"
    exit
fi

install -Dm755 "$here/wincast" "$programs/wincast"
install -Dm644 "$here/wincast.svg" "$icon"
install -d "$(dirname "$entry")"
sed "s|^Exec=.*|Exec=\"$programs/wincast\"|; s|^Icon=.*|Icon=$icon|" "$here/wincast.desktop" > "$entry"

echo "WinCast is installed. Start it from your apps or with $programs/wincast"
echo "To remove it, run ./install.sh --remove"
