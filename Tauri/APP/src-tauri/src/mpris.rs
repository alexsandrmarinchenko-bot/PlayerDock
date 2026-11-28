use std::collections::HashMap;

use serde::Serialize;
use zbus::{
    blocking::{fdo::DBusProxy, Connection, Proxy},
    zvariant::{OwnedObjectPath, OwnedValue},
};

const MPRIS_PREFIX: &str = "org.mpris.MediaPlayer2.";
const OBJECT_PATH: &str = "/org/mpris/MediaPlayer2";
const ROOT_INTERFACE: &str = "org.mpris.MediaPlayer2";
const PLAYER_INTERFACE: &str = "org.mpris.MediaPlayer2.Player";
const MICROS_PER_SECOND: f64 = 1_000_000.0;

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PlayerDescriptor {
    pub service_name: String,
    pub display_name: String,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PlayerState {
    pub title: String,
    pub artist: String,
    pub album: String,
    pub status: String,
    pub volume: f64,
    pub position: f64,
    pub duration: f64,
    pub track_id: Option<String>,
    pub art_url: Option<String>,
}

fn session_connection() -> Result<Connection, String> {
    Connection::session().map_err(|error| {
        format!("Не удалось подключиться к пользовательской D-Bus-сессии: {error}")
    })
}

fn ensure_mpris_service(service_name: &str) -> Result<(), String> {
    if service_name.starts_with(MPRIS_PREFIX) {
        Ok(())
    } else {
        Err("Некорректное имя MPRIS-плеера".to_owned())
    }
}

/// Возвращает все MPRIS-плееры, зарегистрированные в текущей D-Bus-сессии.
pub fn list_players() -> Result<Vec<PlayerDescriptor>, String> {
    let connection = session_connection()?;
    let bus = DBusProxy::new(&connection).map_err(|error| error.to_string())?;
    let names = bus.list_names().map_err(|error| error.to_string())?;

    let mut players = Vec::new();
    for name in names {
        let service_name = name.to_string();
        if !service_name.starts_with(MPRIS_PREFIX) {
            continue;
        }

        let display_name = read_identity(&connection, &service_name)
            .unwrap_or_else(|| display_name_from_service(&service_name));
        players.push(PlayerDescriptor {
            service_name,
            display_name,
        });
    }

    players.sort_by(|left, right| {
        left.display_name
            .to_lowercase()
            .cmp(&right.display_name.to_lowercase())
            .then_with(|| left.service_name.cmp(&right.service_name))
    });
    players.dedup_by(|left, right| left.service_name == right.service_name);
    Ok(players)
}

fn read_identity(connection: &Connection, service_name: &str) -> Option<String> {
    let root = Proxy::new(connection, service_name, OBJECT_PATH, ROOT_INTERFACE).ok()?;
    let identity: String = root.get_property("Identity").ok()?;
    let identity = identity.trim();
    (!identity.is_empty()).then(|| identity.to_owned())
}

fn display_name_from_service(service_name: &str) -> String {
    service_name
        .strip_prefix(MPRIS_PREFIX)
        .unwrap_or(service_name)
        .rsplit('.')
        .next()
        .unwrap_or(service_name)
        .replace('-', " ")
        .replace('_', " ")
}

fn player_proxy<'a>(
    connection: &'a Connection,
    service_name: &'a str,
) -> Result<Proxy<'a>, String> {
    ensure_mpris_service(service_name)?;
    Proxy::new(connection, service_name, OBJECT_PATH, PLAYER_INTERFACE)
        .map_err(|error| error.to_string())
}

pub fn read_player_state(service_name: &str) -> Result<PlayerState, String> {
    ensure_mpris_service(service_name)?;
    let connection = session_connection()?;
    let player = player_proxy(&connection, service_name)?;

    let status: String = player
        .get_property("PlaybackStatus")
        .map_err(|error| format!("Не удалось получить PlaybackStatus: {error}"))?;
    let metadata: HashMap<String, OwnedValue> = player
        .get_property("Metadata")
        .map_err(|error| format!("Не удалось получить Metadata: {error}"))?;

    let title = metadata
        .get("xesam:title")
        .and_then(|value| String::try_from(value.clone()).ok())
        .filter(|value| !value.trim().is_empty())
        .unwrap_or_else(|| "Нет данных о треке".to_owned());
    let artist = metadata
        .get("xesam:artist")
        .and_then(|value| Vec::<String>::try_from(value.clone()).ok())
        .map(|artists| artists.join(", "))
        .unwrap_or_default();
    let album = metadata
        .get("xesam:album")
        .and_then(|value| String::try_from(value.clone()).ok())
        .unwrap_or_default();
    let duration = metadata
        .get("mpris:length")
        .and_then(|value| i64::try_from(value.clone()).ok())
        .unwrap_or(0)
        .max(0) as f64
        / MICROS_PER_SECOND;
    let track_id = metadata
        .get("mpris:trackid")
        .and_then(|value| OwnedObjectPath::try_from(value.clone()).ok())
        .map(|path| path.to_string());
    let art_url = metadata
        .get("mpris:artUrl")
        .and_then(|value| String::try_from(value.clone()).ok());

    // Position и Volume могут не поддерживаться некоторыми реализациями MPRIS.
    let position: i64 = player.get_property("Position").unwrap_or(0);
    let volume: f64 = player.get_property("Volume").unwrap_or(0.0);

    Ok(PlayerState {
        title,
        artist,
        album,
        status,
        volume: if volume.is_finite() { volume.clamp(0.0, 1.0) } else { 0.0 },
        position: (position.max(0) as f64 / MICROS_PER_SECOND).min(duration.max(0.0)),
        duration,
        track_id,
        art_url,
    })
}

pub fn control_player(service_name: &str, method: &str) -> Result<(), String> {
    const ALLOWED_METHODS: &[&str] = &["PlayPause", "Play", "Pause", "Stop", "Next", "Previous"];
    if !ALLOWED_METHODS.contains(&method) {
        return Err("Неподдерживаемая команда управления".to_owned());
    }

    let connection = session_connection()?;
    let player = player_proxy(&connection, service_name)?;
    player
        .call_method(method, &())
        .map(|_| ())
        .map_err(|error| format!("Команда {method} не выполнена: {error}"))
}

pub fn set_player_volume(service_name: &str, volume: f64) -> Result<(), String> {
    if !volume.is_finite() || !(0.0..=1.0).contains(&volume) {
        return Err("Громкость должна быть в диапазоне от 0 до 100%".to_owned());
    }

    let connection = session_connection()?;
    let player = player_proxy(&connection, service_name)?;
    player
        .set_property("Volume", &volume)
        .map_err(|error| format!("Не удалось изменить громкость: {error}"))
}

pub fn seek_player(service_name: &str, track_id: &str, seconds: f64) -> Result<(), String> {
    if !seconds.is_finite() || seconds < 0.0 {
        return Err("Некорректная позиция воспроизведения".to_owned());
    }

    let track_id = OwnedObjectPath::try_from(track_id.to_owned())
        .map_err(|error| format!("Некорректный идентификатор трека: {error}"))?;
    let position = (seconds * MICROS_PER_SECOND).min(i64::MAX as f64) as i64;

    let connection = session_connection()?;
    let player = player_proxy(&connection, service_name)?;
    player
        .call_method("SetPosition", &(track_id, position))
        .map(|_| ())
        .map_err(|error| format!("Не удалось перемотать трек: {error}"))
}

/// Загружает локальную обложку, опубликованную MPRIS. Размер ограничен 8 MiB.
/// Удалённые HTTP(S)-URL возвращаются напрямую для загрузки WebView.
pub fn load_artwork(art_url: String) -> Result<Option<String>, String> {
    let parsed = url::Url::parse(&art_url).map_err(|error| error.to_string())?;
    match parsed.scheme() {
        "http" | "https" => Ok(Some(art_url)),
        "file" => {
            let path = parsed
                .to_file_path()
                .map_err(|_| "Не удалось преобразовать путь обложки".to_owned())?;
            let metadata = std::fs::metadata(&path)
                .map_err(|error| format!("Не удалось открыть файл обложки: {error}"))?;
            const MAX_ARTWORK_SIZE: u64 = 8 * 1024 * 1024;
            if metadata.len() > MAX_ARTWORK_SIZE {
                return Err("Файл обложки слишком большой (лимит 8 MiB)".to_owned());
            }
            let bytes = std::fs::read(&path)
                .map_err(|error| format!("Не удалось прочитать файл обложки: {error}"))?;
            let mime = match path.extension().and_then(|value| value.to_str()).unwrap_or("").to_ascii_lowercase().as_str() {
                "jpg" | "jpeg" => "image/jpeg",
                "webp" => "image/webp",
                "gif" => "image/gif",
                "avif" => "image/avif",
                _ => "image/png",
            };
            use base64::Engine as _;
            let encoded = base64::engine::general_purpose::STANDARD.encode(bytes);
            Ok(Some(format!("data:{mime};base64,{encoded}")))
        }
        _ => Ok(None),
    }
}
