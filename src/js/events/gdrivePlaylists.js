// events/gdrivePlaylists.js - Caricamento e fusione delle playlist Cloud da Google Drive

let cloudCache = null;

/** Recupera le playlist sincronizzate da `music/_playlists/*.json` sul backend Rust */
export async function fetchCloudPlaylists(forceRefresh = false) {
    if (!forceRefresh && Array.isArray(cloudCache)) return cloudCache;
    if (!window.__TAURI__?.core) return [];
    try {
        const list = await window.__TAURI__.core.invoke('gdrive_get_cloud_playlists');
        cloudCache = Array.isArray(list)
            ? list.map(p => ({ ...p, isCloud: true }))
            : [];
        return cloudCache;
    } catch (_) {
        return [];
    }
}

/** Invalida la cache locale quando la libreria Google Drive viene risincronizzata */
export function invalidateCloudPlaylistsCache() {
    cloudCache = null;
}

window.addEventListener('gdrive-updated', () => {
    invalidateCloudPlaylistsCache();
});
