// video/videoApi.js - Wrapper IPC Tauri per la sezione Cinema/Video (Google Drive 'blastv' + TMDB)

const invoke = (cmd, args = {}) => {
    if (!window.__TAURI__?.core) {
        return Promise.reject(new Error('Backend Tauri non disponibile'));
    }
    return window.__TAURI__.core.invoke(cmd, args);
};

/** Restituisce l'intero catalogo Video dalla cache RAM del backend Rust */
export const getVideoCatalog = () => invoke('video_get_catalog');

/** Salva il nome/link della cartella Drive Video (default 'blastv') e la chiave TMDB opzionale */
export const saveVideoConfig = (videoFolderQuery, tmdbApiKey) =>
    invoke('video_save_config', { videoFolderQuery, tmdbApiKey });

/** Rimuove la chiave TMDB opzionale salvata in locale */
export const clearTmdbKey = () => invoke('video_clear_tmdb_key');

/** Avvia la sincronizzazione paginata della cartella Video su Google Drive */
export const syncVideoDrive = () => invoke('video_sync_drive');

/** Persiste la posizione di visione corrente per la riga "Continua a guardare" */
export const saveVideoProgress = (uri, positionSecs, durationSecs) =>
    invoke('video_save_progress', { uri, positionSecs, durationSecs });

/** Restituisce l'URL locale HTTP 206 del reverse proxy per lo streaming video */
export const getVideoStreamUrl = (uri) => invoke('video_get_stream_url', { uri });

/** Restituisce l'URL locale WebVTT per un file sottotitoli (.srt convertito al volo o .vtt) */
export const getVideoSubtitleUrl = (uri) => invoke('video_get_subtitle_url', { uri });
