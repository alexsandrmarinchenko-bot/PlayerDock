# PlayerDock

PlayerDock — Linux-приложение для управления музыкальными проигрывателями через MPRIS (D-Bus).

## Сборка на Arch Linux

Установите системные зависимости Tauri 2 и Rust, затем из каталога `Tauri/APP/src-tauri` выполните:

```bash
NO_STRIP=true cargo tauri build --bundles appimage
```

Готовый файл при успешной сборке:
`target/release/bundle/appimage/PlayerDock_0.1.0_amd64.AppImage`.

Если локальная сборка создала только `PlayerDock.AppDir`, скачайте готовый AppImage из GitHub Actions: **Actions → Build Linux AppImage → последний успешный запуск → Artifacts**. Workflow отдельно проверяет наличие итогового файла.

## Установка и ярлык

При первом запуске AppImage PlayerDock автоматически:
- копирует себя в `~/.local/opt/playerdock`;
- устанавливает иконку в `~/.local/share/icons`;
- создаёт ярлык `~/.local/share/applications/playerdock.desktop`.

После первого запуска приложение появится в меню приложений. Root-права не требуются.

Также можно установить вручную, передав AppImage скрипту:

```bash
./Tauri/APP/install.sh ./PlayerDock_0.1.0_amd64.AppImage
```

## Удаление

```bash
./Tauri/APP/uninstall.sh
```

Пользовательские настройки при удалении не затрагиваются.
