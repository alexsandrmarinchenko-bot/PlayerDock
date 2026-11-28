# PlayerDock

PlayerDock — Linux-приложение для управления музыкальными проигрывателями через MPRIS (D-Bus).

## Сборка на Arch Linux

Установите системные зависимости Tauri 2 и Rust, затем из каталога `Tauri/APP/src-tauri` выполните:

```bash
NO_STRIP=true cargo tauri build --bundles appimage
```

Готовый файл при успешной сборке:
`target/release/bundle/appimage/PlayerDock_0.1.0_amd64.AppImage`.

Если Tauri создал только `PlayerDock.AppDir`, но не создал AppImage, используйте workflow **Build Linux AppImage** на GitHub: он собирает AppImage и проверяет, что итоговый файл действительно существует. Готовый файл доступен в Actions → последний успешный запуск → Artifacts.

## Установка и ярлык в меню

После скачивания AppImage из GitHub Actions запустите из каталога репозитория:

```bash
chmod +x PlayerDock_0.1.0_amd64.AppImage
./Tauri/APP/install.sh ./PlayerDock_0.1.0_amd64.AppImage
```

Установщик копирует приложение в `~/.local/opt/playerdock`, иконку — в `~/.local/share/icons`, а ярлык создаёт в `~/.local/share/applications`. После этого PlayerDock появится в меню приложений. Установка не требует root.

## Удаление

```bash
./Tauri/APP/uninstall.sh
```

Пользовательские настройки при удалении не затрагиваются.
