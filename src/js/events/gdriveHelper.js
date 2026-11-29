// events/gdriveHelper.js - Utility condivise per URI gdrive://, breadcrumb e pulsante scorciatoia

/** Verifica se un percorso appartiene allo schema virtuale Google Drive */
export function isGDrivePath(path) {
    return typeof path === 'string' && path.startsWith('gdrive://');
}

/** Recupera lo stato attuale del collegamento Google Drive dal backend Rust */
export async function fetchGDriveStatus() {
    if (!window.__TAURI__?.core) return null;
    try {
        return await window.__TAURI__.core.invoke('gdrive_get_status');
    } catch (_) {
        return null;
    }
}

/** Ottiene il percorso leggibile (breadcrumb) e la cartella padre per un URI gdrive:// */
export async function getGDriveNavInfo(dirPath) {
    if (!window.__TAURI__?.core || !isGDrivePath(dirPath)) {
        return { breadcrumb: dirPath, parent_path: null };
    }
    try {
        return await window.__TAURI__.core.invoke('gdrive_get_nav_info', { dirPath });
    } catch (_) {
        return { breadcrumb: 'Google Drive', parent_path: null };
    }
}

/** Apre l'URL OAuth nel browser esterno su Android (via bridge Kotlin) o fallback web */
export function openExternalAuthUrl(url, openedNative) {
    if (openedNative) return;
    if (window.AndroidMediaBridge?.openExternalUrl) {
        window.AndroidMediaBridge.openExternalUrl(url);
        return;
    }
    window.open(url, '_blank', 'noopener');
}

/** Crea il pulsante rapido "Google Drive" da inserire nella barra scorciatoie cartelle */
export function createGDriveShortcutBtn(onNavigateDrive, onOpenModal) {
    const btn = document.createElement('button');
    btn.className = 'px-2.5 py-1 bg-box-bg hover:bg-theme-accent hover:text-white border border-box-border rounded text-xs font-bold transition-all flex items-center gap-1 shadow-sm active:scale-95 touch-manipulation';
    btn.innerHTML = '<i class="fab fa-google-drive text-acid-green"></i> Google Drive';
    btn.title = 'Apri la cartella musica su Google Drive o configura il collegamento';
    btn.onclick = async () => {
        const resp = await fetchGDriveStatus();
        const st = resp?.status;
        if (st?.connected && st?.tracks_count > 0) {
            onNavigateDrive('gdrive://root');
        } else if (onOpenModal) {
            onOpenModal();
        }
    };
    return btn;
}
