// video/videoEngine.js - Motore riproduzione HTML5 <video>, mutua esclusione audio, WakeLock e sottotitoli
import { getVideoStreamUrl, getVideoSubtitleUrl, saveVideoProgress } from './videoApi.js';

let currentItem = null;
let currentEpisodeQueue = [];
let currentEpisodeIdx = -1;
let wakeLock = null;
let lastSaveTs = 0;
let onProgressUpdatedCb = null;

/** Registra una callback invocata quando il player salva un nuovo progresso (per aggiornare "Continua") */
export function setOnProgressUpdated(cb) {
    onProgressUpdatedCb = cb;
}

/** Richiede il WakeLock schermo per evitare standby durante film lunghi (Desktop + Android TV) */
async function acquireWakeLock() {
    try {
        if ('wakeLock' in navigator && !wakeLock) {
            wakeLock = await navigator.wakeLock.request('screen');
        }
    } catch (_) { /* Ignora se non supportato dalla WebView corrente */ }
}

/** Rilascia il WakeLock quando il video viene messo in pausa o chiuso */
async function releaseWakeLock() {
    try {
        if (wakeLock) { await wakeLock.release(); wakeLock = null; }
    } catch (_) { wakeLock = null; }
}

/** Salva la posizione di visione su backend Rust con debounce di 8 secondi (o immediato su force=true) */
export async function persistCurrentProgress(videoEl, force = false) {
    if (!currentItem || !videoEl || !isFinite(videoEl.duration) || videoEl.duration <= 0) return;
    const now = Date.now();
    if (!force && now - lastSaveTs < 8000) return;
    lastSaveTs = now;
    try {
        await saveVideoProgress(currentItem.uri, videoEl.currentTime, videoEl.duration);
        if (force && onProgressUpdatedCb) onProgressUpdatedCb();
    } catch (_) { /* Salvataggio non critico */ }
}

/** Popola dinamicamente le tracce <track> WebVTT per i sottotitoli del video corrente */
async function loadSubtitles(videoEl, item) {
    videoEl.querySelectorAll('track').forEach(t => t.remove());
    const sel = document.getElementById('videoSubtitleSelect');
    if (sel) sel.innerHTML = '<option value="-1">Sub: Off</option>';
    if (!item.subtitles?.length) return;

    for (let i = 0; i < item.subtitles.length; i++) {
        const sub = item.subtitles[i];
        const url = await getVideoSubtitleUrl(sub.uri);
        const track = document.createElement('track');
        track.kind = 'subtitles';
        track.label = sub.label;
        track.srclang = sub.lang || 'it';
        track.src = url;
        videoEl.appendChild(track);
        if (sel) {
            const opt = document.createElement('option');
            opt.value = String(i);
            opt.textContent = sub.label;
            sel.appendChild(opt);
        }
    }
}

/** Avvia la riproduzione di un film, episodio o altro video nell'overlay fullscreen */
export async function openVideoPlayer(item, episodeQueue = []) {
    const overlay = document.getElementById('videoPlayerOverlay');
    const videoEl = document.getElementById('videoPlayerEl');
    const titleEl = document.getElementById('videoPlayerTitle');
    const subTitleEl = document.getElementById('videoPlayerSubtitle');
    if (!overlay || !videoEl) return;

    // Mutua esclusione: mette in pausa la musica se è in riproduzione
    const audioEl = document.getElementById('audioPlayer');
    if (audioEl && !audioEl.paused) audioEl.pause();

    currentItem = item;
    currentEpisodeQueue = episodeQueue;
    currentEpisodeIdx = episodeQueue.findIndex(e => e.uri === item.uri);

    if (titleEl) titleEl.textContent = item.series_name ? `${item.series_name} — ${item.title}` : item.title;
    if (subTitleEl) {
        const se = item.season && item.episode ? `S${String(item.season).padStart(2, '0')}E${String(item.episode).padStart(2, '0')} • ` : '';
        subTitleEl.textContent = `${se}${(item.genres || []).join(' • ')}`;
    }

    overlay.classList.remove('hidden', 'osd-hidden');
    const streamUrl = await getVideoStreamUrl(item.uri);
    videoEl.src = streamUrl;
    await loadSubtitles(videoEl, item);

    // Ripristina automaticamente il punto esatto lasciato in precedenza ("Continua a guardare")
    const resumePos = item.progress && !item.progress.completed ? item.progress.position_secs : 0;
    const onLoaded = () => {
        if (resumePos > 10 && resumePos < (videoEl.duration - 15)) {
            videoEl.currentTime = resumePos;
        }
        videoEl.play().catch(() => {});
        acquireWakeLock();
    };
    videoEl.addEventListener('loadedmetadata', onLoaded, { once: true });
    videoEl.load();
    window.dispatchEvent(new CustomEvent('video-player-opened'));
}

/** Restituisce l'episodio successivo nella coda della serie TV corrente, se disponibile */
export function getNextEpisode() {
    if (currentEpisodeIdx >= 0 && currentEpisodeIdx + 1 < currentEpisodeQueue.length) {
        return currentEpisodeQueue[currentEpisodeIdx + 1];
    }
    return null;
}

/** Passa all'episodio successivo della serie TV corrente */
export function playNextEpisode() {
    const next = getNextEpisode();
    if (next) openVideoPlayer(next, currentEpisodeQueue);
}

/** Chiude il player fullscreen, salva la posizione esatta e rilascia risorse/WakeLock */
export async function closeVideoPlayer() {
    const overlay = document.getElementById('videoPlayerOverlay');
    const videoEl = document.getElementById('videoPlayerEl');
    if (!overlay || overlay.classList.contains('hidden')) return;

    await persistCurrentProgress(videoEl, true);
    if (document.fullscreenElement) {
        document.exitFullscreen().catch(() => {});
    }
    if (videoEl) {
        videoEl.pause();
        videoEl.removeAttribute('src');
        videoEl.load();
    }
    await releaseWakeLock();
    currentItem = null;
    overlay.classList.add('hidden');
}

/** Gestisce la pausa/ripresa del WakeLock in base allo stato del player */
export function syncWakeLockState(isPlaying) {
    if (isPlaying) acquireWakeLock();
    else releaseWakeLock();
}
