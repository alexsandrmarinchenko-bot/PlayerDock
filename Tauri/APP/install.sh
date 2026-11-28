#!/usr/bin/env bash
set -euo pipefail

APPIMAGE_INPUT="${1:-}"
if [[ -z "$APPIMAGE_INPUT" ]]; then
  echo "Использование: $0 /путь/к/PlayerDock.AppImage" >&2
  exit 2
fi
if [[ ! -f "$APPIMAGE_INPUT" ]]; then
  echo "Файл не найден: $APPIMAGE_INPUT" >&2
  exit 1
fi

APPIMAGE="$(realpath "$APPIMAGE_INPUT")"
APP_DIR="$HOME/.local/opt/playerdock"
APPS_DIR="$HOME/.local/share/applications"
ICONS_DIR="$HOME/.local/share/icons/hicolor/256x256/apps"
DEST="$APP_DIR/PlayerDock.AppImage"
ICON="$ICONS_DIR/playerdock.png"
DESKTOP="$APPS_DIR/playerdock.desktop"

mkdir -p "$APP_DIR" "$APPS_DIR" "$ICONS_DIR"
install -m 0755 "$APPIMAGE" "$DEST"

tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT
if (cd "$tmp" && "$DEST" --appimage-extract >/dev/null 2>&1); then
  if [[ -f "$tmp/squashfs-root/PlayerDock.png" ]]; then
    install -m 0644 "$tmp/squashfs-root/PlayerDock.png" "$ICON"
  fi
fi

if [[ ! -s "$ICON" ]]; then
  echo "Не удалось извлечь иконку из AppImage." >&2
  echo "Приложение установлено, но ярлык не создан. Проверьте AppImage." >&2
  exit 1
fi

cat > "$DESKTOP" <<EOF
[Desktop Entry]
Type=Application
Name=PlayerDock
Comment=Управление музыкальным плеером через MPRIS
Exec="$DEST" %U
Icon=$ICON
Terminal=false
Categories=AudioVideo;Audio;Player;
StartupNotify=true
StartupWMClass=playerdock
EOF
chmod 0644 "$DESKTOP"

if command -v update-desktop-database >/dev/null 2>&1; then
  update-desktop-database "$APPS_DIR" >/dev/null 2>&1 || true
fi

echo "PlayerDock установлен."
echo "Ярлык создан: $DESKTOP"
echo "Ищи PlayerDock в меню приложений."
