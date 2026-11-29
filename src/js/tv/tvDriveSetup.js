// tv/tvDriveSetup.js - Schermata Google Drive TV (codici già visibili + QR/PIN LAN) e polling live
import { fetchGDriveStatus, openExternalAuthUrl } from '../events/gdriveHelper.js';
import { navigateTo } from '../ui/router.js';
import { renderQrSvg } from './qrSvg.js';
import { ensureValidFocus, setTvFocus } from './tvFocusObserver.js';
import { showTvToast } from './tvPanels.js';
import { buildTvDriveMarkup, injectDesktopExportTvButton } from './tvDriveTemplate.js';

let overlayEl = null;
let pollTimer = null;
let lastLanMsg = '';
let onOpenDriveCb = null;

export function isTvDriveOverlayOpen() { return !!overlayEl; }

/** Chiude l'overlay Google Drive TV e spegne subito il server LAN effimero */
export function closeTvDriveOverlay() {
    if (!overlayEl) return false;
    clearInterval(pollTimer);
    pollTimer = null;
    overlayEl.remove();
    overlayEl = null;
    try { window.__TAURI__?.core?.invoke('tv_stop_lan_setup'); } catch (_) {}
    setTimeout(() => ensureValidFocus('#openGDriveModalBtn'), 30);
    return true;
}

function updateDriveView(st, lan) {
    if (!overlayEl) return;
    const $ = (s) => overlayEl.querySelector(s);
    if (st) {
        $('#tvDrvStatus').textContent = st.connected
            ? `Collegato • ${st.root_name || st.folder_query} • ${st.tracks_count} brani (${st.folders_count} cartelle)`
            : (st.configured ? 'Codici pronti su questa TV — completa l\'accesso dal telefono' : 'Non collegato — inquadra il QR dal telefono');
        $('#tvDrvCid').textContent = st.client_id || '(non ancora impostato — invia dal telefono →)';
        $('#tvDrvSec').textContent = st.has_client_secret ? '✓ Client Secret salvato e pronto' : 'In attesa dal telefono';
        $('#tvDrvFolder').textContent = st.folder_query || 'Music';
        $('#tvDrvOpenBtn').style.display = (st.connected && st.tracks_count > 0) ? 'block' : 'none';
        $('#tvDrvSyncBtn').style.display = st.connected ? 'block' : 'none';
        $('#tvDrvBrowserBtn').style.display = (st.configured && !st.connected) ? 'block' : 'none';
        $('#tvDrvSaverBtn').textContent = `Risparmio Dati: ${st.data_saver ? 'ON' : 'OFF'}`;
    }
    if (lan && lan.active) {
        $('#tvDrvUrl').textContent = lan.url;
        $('#tvDrvPin').textContent = lan.pin;
        const qr = $('#tvDrvQr');
        if (qr && qr.dataset.url !== lan.url) {
            qr.dataset.url = lan.url;
            qr.innerHTML = renderQrSvg(lan.url);
        }
        if (lan.last_message && lan.last_message !== lastLanMsg) {
            lastLanMsg = lan.last_message;
            $('#tvDrvLanMsg').textContent = lan.last_message;
            showTvToast(lan.last_message, 3000);
            window.dispatchEvent(new CustomEvent('gdrive-updated'));
        }
    }
}

/** Apre l'overlay TV con codici Drive già visibili a schermo + QR Code e PIN LAN */
export async function openTvDriveOverlay() {
    if (overlayEl) return;
    lastLanMsg = '';
    const wrap = document.createElement('div');
    wrap.className = 'tv-drive-backdrop';
    wrap.innerHTML = buildTvDriveMarkup();
    document.body.appendChild(wrap);
    overlayEl = wrap;

    const $ = (s) => wrap.querySelector(s);
    $('#tvDrvCloseBtn').onclick = closeTvDriveOverlay;
    $('#tvDrvOpenBtn').onclick = () => { closeTvDriveOverlay(); navigateTo('view-home'); onOpenDriveCb?.('gdrive://root'); };
    $('#tvDrvSyncBtn').onclick = async () => {
        showTvToast('Sincronizzazione Google Drive...', 2500);
        try {
            const st = await window.__TAURI__.core.invoke('gdrive_sync_library');
            updateDriveView(st, null);
            showTvToast(`Sincronizzati ${st.tracks_count} brani!`, 2500);
            window.dispatchEvent(new CustomEvent('gdrive-updated'));
        } catch (e) { showTvToast(`Errore sync: ${e}`, 3000); }
    };
    $('#tvDrvBrowserBtn').onclick = async () => {
        try {
            const { auth_url, opened_native } = await window.__TAURI__.core.invoke('gdrive_start_login');
            openExternalAuthUrl(auth_url, opened_native);
        } catch (e) { showTvToast(`Errore login: ${e}`, 2500); }
    };
    $('#tvDrvSaverBtn').onclick = async () => {
        const cur = (await fetchGDriveStatus())?.status;
        const st = await window.__TAURI__.core.invoke('gdrive_set_data_saver', { enabled: !cur?.data_saver });
        updateDriveView(st, null);
        window.dispatchEvent(new CustomEvent('gdrive-updated'));
    };

    const stResp = await fetchGDriveStatus();
    let lanInfo = null;
    try { lanInfo = await window.__TAURI__?.core?.invoke('tv_start_lan_setup'); } catch (_) {}
    updateDriveView(stResp?.status, lanInfo);
    setTimeout(() => setTvFocus($('#tvDrvOpenBtn')?.style.display !== 'none' ? $('#tvDrvOpenBtn') : $('#tvDrvCloseBtn')), 40);

    pollTimer = setInterval(async () => {
        const [r, l] = await Promise.all([
            fetchGDriveStatus(),
            window.__TAURI__?.core?.invoke('tv_get_lan_setup_status').catch(() => null),
        ]);
        updateDriveView(r?.status, l);
    }, 1500);
}

/** Collega il tasto Google Drive in modalità TV e aggiunge il tasto Export TV su Desktop/Mobile */
export function setupTvDriveIntegration(onNavigateToDrive) {
    onOpenDriveCb = onNavigateToDrive;
    const navBtn = document.getElementById('openGDriveModalBtn');
    if (navBtn) {
        navBtn.addEventListener('click', (e) => {
            if (!document.body.classList.contains('tv-mode')) return;
            e.preventDefault();
            e.stopImmediatePropagation();
            openTvDriveOverlay();
        }, true);
    }
    injectDesktopExportTvButton();
}
