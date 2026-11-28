# PlayerDock

PlayerDock — Linux-приложение для управления музыкальными проигрывателями через MPRIS (D-Bus).

## Запуск на Linux

Скачайте один файл `PlayerDock_0.1.0_amd64.AppImage`, сделайте его исполняемым и запустите:

```bash
chmod +x PlayerDock_0.1.0_amd64.AppImage
./PlayerDock_0.1.0_amd64.AppImage
```

При первом запуске приложение автоматически задаёт совместимые настройки GTK/WebKit, копирует себя в `~/.local/opt/playerdock`, устанавливает иконку и создаёт ярлык `~/.local/share/applications/playerdock.desktop`. Окно PlayerDock открывается сразу же. После этого приложение доступно в меню приложений. Root-права и отдельный установщик не нужны.

## Сборка на Arch Linux

Из каталога `Tauri/APP/src-tauri`:

```bash
NO_STRIP=true cargo tauri build --bundles appimage
```

Готовый файл:
`target/release/bundle/appimage/PlayerDock_0.1.0_amd64.AppImage`.

Если локальная сборка создала только `PlayerDock.AppDir`, скачайте готовый AppImage из GitHub Actions: **Actions → Build Linux AppImage → последний успешный запуск → Artifacts**.

## Удаление

```bash
./Tauri/APP/uninstall.sh
```

Пользовательские настройки при удалении не затрагиваются.
