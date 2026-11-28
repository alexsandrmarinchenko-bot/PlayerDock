mod mpris;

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
        .map_err(|error| format!("Задача изменения громкости завершилась с ошибкой: {error}".to_owned()))?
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
