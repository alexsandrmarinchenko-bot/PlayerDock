const { invoke } = window.__TAURI__.core;

const elements = {
  playerName: document.querySelector("#player-name .player-name-label"),
  playerCount: document.querySelector("#player-count"),
  connection: document.getElementById("connection-status"),
  title: document.getElementById("track-title"),
  artist: document.getElementById("track-artist"),
  cover: document.getElementById("cover-art"),
  playButton: document.getElementById("play-pause"),
  playIcon: document.getElementById("play-icon"),
  seek: document.getElementById("seek"),
  seekProgress: document.getElementById("seek-progress"),
  seekThumb: document.getElementById("seek-thumb"),
  volume: document.getElementById("volume"),
  volumeLevel: document.getElementById("volume-level"),
  volumeKnob: document.getElementById("volume-knob"),
};

const state = {
  players: [],
  serviceName: null,
  player: null,
  seeking: false,
  previousVolume: 0.5,
  lastArtworkUrl: null,
  discoveryBusy: false,
  refreshBusy: false,
};

function showStatus(message = "") {
  elements.connection.textContent = message;
  elements.connection.title = message;
}

function formatTime(seconds) {
  const safe = Number.isFinite(seconds) ? Math.max(0, Math.floor(seconds)) : 0;
  const minutes = Math.floor(safe / 60);
  const remainder = safe % 60;
  return `${minutes}:${String(remainder).padStart(2, "0")}`;
}

function setPlayerName(player) {
  elements.playerName.textContent = player?.displayName ?? "Murglar не найден";
  elements.playerCount.textContent = state.players.length > 1 ? `▾ ${state.players.length}` : "";
  document.getElementById("player-name").title = state.players.length > 1
    ? "Нажми, чтобы переключить плеер"
    : (player?.displayName ?? "Нет активного медиаплеера");
}

function chooseInitialPlayer(players) {
  const murglar = players.find((item) =>
    `${item.displayName} ${item.serviceName}`.toLowerCase().includes("murglar")
  );
  return murglar ?? players[0] ?? null;
}

async function discoverPlayers() {
  if (state.discoveryBusy) return;
  state.discoveryBusy = true;
  try {
    const players = await invoke("list_mpris_players");
    state.players = players;

    const stillAvailable = players.find((item) => item.serviceName === state.serviceName);
    if (!stillAvailable) {
      const selected = chooseInitialPlayer(players);
      state.serviceName = selected?.serviceName ?? null;
      state.player = null;
      state.lastArtworkUrl = null;
    }

    const selected = players.find((item) => item.serviceName === state.serviceName) ?? null;
    setPlayerName(selected);

    if (!selected) {
      elements.title.textContent = "Запусти Murglar";
      elements.artist.textContent = "Ожидание медиаплеера с поддержкой MPRIS";
      elements.cover.removeAttribute("src");
      elements.cover.hidden = true;
      elements.playIcon.src = "pause0.svg";
      elements.playButton.title = "Нет подключённого плеера";
      elements.playButton.setAttribute("aria-label", "Нет подключённого плеера");
      elements.seek.value = "0";
      elements.seek.max = "1";
      drawSeek(0);
      showStatus("MPRIS-плееры не найдены. Запусти Murglar и начни воспроизведение.");
      return;
    }

    showStatus(`Подключено: ${selected.displayName}`);
    await refreshPlayer();
  } catch (error) {
    showStatus(`Ошибка обнаружения MPRIS: ${String(error)}`);
  } finally {
    state.discoveryBusy = false;
  }
}

function drawSeek(position) {
  const duration = Math.max(1, Number(state.player?.duration) || 1);
  const percent = Math.min(100, Math.max(0, (position / duration) * 100));
  elements.seekProgress.style.width = `${percent}%`;
  elements.seekThumb.style.left = `${percent}%`;
  elements.seekThumb.style.right = "auto";
}

function drawVolume(volume) {
  const percent = Math.round(Math.min(1, Math.max(0, Number(volume) || 0)) * 100);
  elements.volume.value = String(percent);
  elements.volumeLevel.style.width = `${percent}%`;
  elements.volumeKnob.style.left = `${percent}%`;
  if (percent > 0) state.previousVolume = percent / 100;
}

async function refreshArtwork(artUrl) {
  if (!artUrl || artUrl === state.lastArtworkUrl) return;
  state.lastArtworkUrl = artUrl;
  try {
    const source = await invoke("load_artwork", { artUrl });
    if (source) {
      elements.cover.src = source;
      elements.cover.hidden = false;
    } else {
      elements.cover.removeAttribute("src");
      elements.cover.hidden = true;
    }
  } catch (error) {
    console.warn("Не удалось загрузить обложку:", error);
    elements.cover.removeAttribute("src");
    elements.cover.hidden = true;
  }
}

async function refreshPlayer() {
  if (!state.serviceName || state.refreshBusy) return;
  state.refreshBusy = true;
  try {
    const player = await invoke("get_player_state", { serviceName: state.serviceName });
    state.player = player;
    elements.title.textContent = player.title || "Без названия";
    elements.title.title = player.title || "";
    elements.artist.textContent = player.artist || player.album || "Неизвестный исполнитель";
    elements.artist.title = player.artist || "";

    const playing = player.status === "Playing";
    elements.playIcon.src = playing ? "pause-playing.svg" : "pause0.svg";
    elements.playButton.title = playing ? "Пауза" : "Воспроизвести";
    elements.playButton.setAttribute("aria-label", elements.playButton.title);

    const duration = Math.max(1, Number(player.duration) || 1);
    elements.seek.max = String(duration);
    if (!state.seeking) {
      const position = Math.min(duration, Math.max(0, Number(player.position) || 0));
      elements.seek.value = String(position);
      drawSeek(position);
    }
    drawVolume(player.volume);
    await refreshArtwork(player.artUrl);
    showStatus(`Подключено: ${state.players.find((item) => item.serviceName === state.serviceName)?.displayName ?? "медиаплеер"}`);
  } catch (error) {
    showStatus(`Плеер недоступен: ${String(error)}`);
    await discoverPlayers();
  } finally {
    state.refreshBusy = false;
  }
}

async function runControl(method) {
  if (!state.serviceName) {
    showStatus("Сначала запусти Murglar.");
    return;
  }
  try {
    await invoke("control_player", { serviceName: state.serviceName, method });
    await refreshPlayer();
  } catch (error) {
    showStatus(`Не удалось выполнить команду: ${String(error)}`);
  }
}

async function switchPlayer() {
  if (state.players.length < 2) {
    showStatus(state.players.length === 0 ? "Запусти Murglar." : "Найден только один медиаплеер.");
    return;
  }
  const currentIndex = state.players.findIndex((item) => item.serviceName === state.serviceName);
  const next = state.players[(currentIndex + 1) % state.players.length];
  state.serviceName = next.serviceName;
  state.lastArtworkUrl = null;
  setPlayerName(next);
  await refreshPlayer();
}

async function setVolume(percent) {
  if (!state.serviceName) return showStatus("Нет подключённого плеера.");
  const normalized = Math.min(1, Math.max(0, Number(percent) / 100));
  try {
    await invoke("set_player_volume", { serviceName: state.serviceName, volume: normalized });
    drawVolume(normalized);
    showStatus("");
  } catch (error) {
    showStatus(`Изменение громкости не поддерживается или не удалось: ${String(error)}`);
  }
}

async function seekTo(seconds) {
  if (!state.serviceName || !state.player?.trackId) {
    showStatus("Этот плеер не передал идентификатор трека для перемотки.");
    return;
  }
  try {
    await invoke("seek_player", {
      serviceName: state.serviceName,
      trackId: state.player.trackId,
      seconds: Math.max(0, Number(seconds) || 0),
    });
    showStatus("");
  } catch (error) {
    showStatus(`Не удалось перемотать: ${String(error)}`);
  }
}

document.getElementById("previous").addEventListener("click", () => runControl("Previous"));
elements.playButton.addEventListener("click", () => runControl("PlayPause"));
document.getElementById("next").addEventListener("click", () => runControl("Next"));
document.getElementById("player-switch").addEventListener("click", switchPlayer);
document.getElementById("player-name").addEventListener("click", switchPlayer);
document.getElementById("settings").addEventListener("click", () => {
  showStatus("Настройки PlayerDock пока находятся в разработке.");
});
elements.seek.addEventListener("pointerdown", () => { state.seeking = true; });
elements.seek.addEventListener("input", () => {
  const position = Number(elements.seek.value) || 0;
  drawSeek(position);
});
elements.seek.addEventListener("change", async () => {
  await seekTo(elements.seek.value);
  state.seeking = false;
  await refreshPlayer();
});
elements.seek.addEventListener("pointerup", () => { state.seeking = false; });
elements.volume.addEventListener("input", () => {
  const percent = Number(elements.volume.value) || 0;
  elements.volumeLevel.style.width = `${percent}%`;
  elements.volumeKnob.style.left = `${percent}%`;
});
elements.volume.addEventListener("change", () => setVolume(elements.volume.value));
document.getElementById("mute").addEventListener("click", async () => {
  const currentlyMuted = Number(elements.volume.value) === 0;
  await setVolume(currentlyMuted ? Math.round(state.previousVolume * 100) : 0);
});

await discoverPlayers();
window.setInterval(discoverPlayers, 4000);
window.setInterval(refreshPlayer, 1000);
