#!/usr/bin/env bash
set -euo pipefail

rm -f "$HOME/.local/share/applications/playerdock.desktop"
rm -f "$HOME/.local/share/icons/hicolor/256x256/apps/playerdock.png"
rm -rf "$HOME/.local/opt/playerdock"

if command -v update-desktop-database >/dev/null 2>&1; then
  update-desktop-database "$HOME/.local/share/applications" >/dev/null 2>&1 || true
fi

echo "PlayerDock удалён. Пользовательские настройки не затронуты."
