mod mpris;

#[cfg(target_os = "linux")]
fn integrate_appimage() {
    use std::{env, fs, path::PathBuf};

    // Set WebKit/GTK defaults before Tauri initializes the webview.
    unsafe {
        if env::var_os("WEBKIT_DISABLE_DMABUF_RENDERER").is_none() {
            env::set_var("WEBKIT_DISABLE_DMABUF_RENDERER", "1");
        }
        if env::var_os("GDK_BACKEND").is_none() {
            env::set_var("GDK_BACKEND", "x11");
        }
    }

    let Some(source) = env::var_os("APPIMAGE").map(PathBuf::from) else {
        return;
    };
    let Some(home) = env::var_os("HOME").map(PathBuf::from) else {
        eprintln!("PlayerDock: HOME не задан, ярлык не создан");
        return;
    };

    let app_dir = home.join(".local/opt/playerdock");
    let applications_dir = home.join(".local/share/applications");
    let icons_dir = home.join(".local/share/icons/hicolor/256x256/apps");
    let installed_app = app_dir.join("PlayerDock.AppImage");
    let desktop_file = applications_dir.join("playerdock.desktop");
    let icon_file = icons_dir.join("playerdock.png");

    let result = (|| -> std::io::Result<()> {
        fs::create_dir_all(&app_dir)?;
        fs::create_dir_all(&applications_dir)?;
        fs::create_dir_all(&icons_dir)?;

        let source_meta = fs::metadata(&source)?;
        let copy_needed = match fs::metadata(&installed_app) {
            Ok(installed_meta) => {
                installed_meta.len() != source_meta.len()
                    || source_meta.modified().ok() > installed_meta.modified().ok()
            }
            Err(_) => true,
        };
        if copy_needed {
            fs::copy(&source, &installed_app)?;
        }

        fs::write(&icon_file, include_bytes!("../icons/icon.png"))?;

        let escaped_exec = installed_app
            .to_string_lossy()
            .replace('\\', "\\\\")
            .replace('"', "\\\"");
        let desktop = format!(
            "[Desktop Entry]\nType=Application\nName=PlayerDock\nComment=Управление музыкальным плеером через MPRIS\nExec=\"{}\" %U\nIcon={}\nTerminal=false\nCategories=AudioVideo;Audio;Player;\nStartupNotify=true\nStartupWMClass=playerdock\n",
            escaped_exec,
            icon_file.display()
        );
        fs::write(&desktop_file, desktop)?;
        Ok(())
    })();

    if let Err(error) = result {
        eprintln!("PlayerDock: не удалось установить приложение/создать ярлык: {error}");
    } else {
        eprintln!("PlayerDock: установлен; ярлык создан в меню приложений");
    }
}

#[tauri::command]
async fn list_mpris_players() -> Result<Vec<mpris::PlayerDescriptor>, String> {
    tauri::async_runtime::spawn_blocking(mpris::list_players)
        .await
        .map_err(|error| format!("Задача обнаружения MPRIS завершилась с ошибкой: {error}"))?
}

#[tauri::command]
async fn get_player_state(service_name: String) -> Result<mpris::PlayerState, String> {
    tauri::async_runtime::spawn_blocking(move || mpris::read_player_state(&service_name))
        .await
        .map_err(|error| format!("Задача чтения состояния плеера завершилась с ошибкой: {error}"))?
}

#[tauri::command]
async fn control_player(service_name: String, method: String) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || mpris::control_player(&service_name, &method))
        .await
        .map_err(|error| format!("Задача управления плеером завершилась с ошибкой: {error}"))?
}

#[tauri::command]
async fn set_player_volume(service_name: String, volume: f64) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || mpris::set_player_volume(&service_name, volume))
        .await
        .map_err(|error| format!("Задача изменения громкости завершилась с ошибкой: {error}"))?
}

#[tauri::command]
async fn seek_player(service_name: String, track_id: String, seconds: f64) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || {
        mpris::seek_player(&service_name, &track_id, seconds)
    })
    .await
    .map_err(|error| format!("Задача перемотки завершилась с ошибкой: {error}"))?
}

#[tauri::command]
async fn load_artwork(art_url: String) -> Result<Option<String>, String> {
    tauri::async_runtime::spawn_blocking(move || mpris::load_artwork(art_url))
        .await
        .map_err(|error| format!("Задача загрузки обложки завершилась с ошибкой: {error}"))?
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    #[cfg(target_os = "linux")]
    integrate_appimage();

    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![
            list_mpris_players,
            get_player_state,
            control_player,
            set_player_volume,
            seek_player,
            load_artwork
        ])
        .run(tauri::generate_context!())
        .expect("Не удалось запустить PlayerDock");
}
