// events/gdriveModal.js - Gestione modale BYOK, login OAuth 2.0 PKCE e sincronizzazione Google Drive
import { fetchGDriveStatus, openExternalAuthUrl } from './gdriveHelper.js';
import { navigateTo } from '../ui/router.js';

let pollTimer = null;
let openModalHandler = null;

/** Apre la modale di configurazione Google Drive da qualsiasi punto dell'app */
export function openGDriveModal() {
    if (openModalHandler) openModalHandler();
}

/** Inizializza la modale Google Drive, il pulsante in navbar e il polling OAuth */
export function setupGDriveModal(onNavigateToDrive) {
    const $ = (id) => document.getElementById(id);
    const modal = $('gdriveModal');
    if (!modal) return;
    const [openBtn, closeBtn, navDot, statusBox] = [$('openGDriveModalBtn'), $('closeGDriveModalBtn'), $('gdriveNavDot'), $('gdriveStatusBox')];
    const [clientIdEl, clientSecretEl, folderEl] = [$('gdriveClientId'), $('gdriveClientSecret'), $('gdriveFolderQuery')];
    const [feedbackEl, fallbackBox, authAnchor, copyUrlBtn] = [$('gdriveFeedback'), $('gdriveFallbackLinkBox'), $('gdriveAuthAnchor'), $('gdriveCopyUrlBtn')];
    const [loginBtn, syncBtn, openLibBtn, disconnectBtn] = [$('gdriveLoginBtn'), $('gdriveSyncBtn'), $('gdriveOpenLibBtn'), $('gdriveDisconnectBtn')];
    const [dataSaverEl, dataSaverHint] = [$('gdriveDataSaverToggle'), $('gdriveDataSaverHint')];

    const stopPolling = () => { if (pollTimer) { clearInterval(pollTimer); pollTimer = null; } };

    const showFeedback = (msg, type = 'info') => {
        if (!feedbackEl) return;
        const css = { info: 'bg-box-bg border-box-border text-theme-text', ok: 'bg-green-900/40 border-green-500 text-green-300', err: 'bg-red-900/40 border-red-500 text-red-300' };
        feedbackEl.className = `mt-3 p-2 rounded text-xs font-semibold border ${css[type] || css.info}`;
        feedbackEl.textContent = msg;
        feedbackEl.classList.remove('hidden');
    };

    const renderStatus = (st) => {
        if (!st) return;
        if (clientIdEl && !clientIdEl.value && st.client_id) clientIdEl.value = st.client_id;
        if (folderEl && st.folder_query) folderEl.value = st.folder_query;
        if (clientSecretEl) clientSecretEl.placeholder = st.has_client_secret ? '(gia\' salvato - lascia vuoto per mantenerlo)' : 'GOCSPX-...';
        if (navDot) navDot.className = `w-2 h-2 rounded-full ${st.connected ? (st.tracks_count > 0 ? 'bg-green-400' : 'bg-yellow-400') : 'bg-gray-500'}`;
        if (statusBox) {
            statusBox.textContent = st.connected
                ? `Collegato • ${st.root_name || st.folder_query} • ${st.tracks_count} brani in ${st.folders_count} cartelle`
                : 'Stato: Non collegato (inserisci le tue chiavi Google OAuth)';
        }
        if (dataSaverEl) dataSaverEl.checked = !!st.data_saver;
        if (dataSaverHint) {
            const extra = st.heavy_tracks_count > 0 ? ` (${st.heavy_tracks_count} brani pesanti)` : '';
            dataSaverHint.textContent = `Salta file pesanti (> 20 MB o FLAC/WAV)${extra}`;
        }
        syncBtn?.classList.toggle('hidden', !st.connected);
        openLibBtn?.classList.toggle('hidden', !(st.connected && st.tracks_count > 0));
        disconnectBtn?.classList.toggle('hidden', !st.connected);
        if (loginBtn) {
            loginBtn.innerHTML = st.connected
                ? '<i class="fas fa-key"></i> Salva Config / Ricollega Google'
                : '<i class="fas fa-sign-in-alt"></i> Salva e Accedi con Google';
        }
    };

    const refreshStatus = async () => {
        const resp = await fetchGDriveStatus();
        if (resp?.status) renderStatus(resp.status);
        return resp;
    };

    const saveFields = () => window.__TAURI__.core.invoke('gdrive_save_config', {
        clientId: clientIdEl?.value || '',
        clientSecret: clientSecretEl?.value || '',
        folderQuery: folderEl?.value || 'Music',
    });

    const runSync = async () => {
        if (!window.__TAURI__?.core) return;
        showFeedback('Sincronizzazione cartella Google Drive in corso (3000 brani ~2-3 sec)...', 'info');
        if (syncBtn) syncBtn.disabled = true;
        try {
            await saveFields();
            const st = await window.__TAURI__.core.invoke('gdrive_sync_library');
            renderStatus(st);
            showFeedback(`Sincronizzazione completata! Trovati ${st.tracks_count} brani in "${st.root_name}".`, 'ok');
            window.dispatchEvent(new CustomEvent('gdrive-updated'));
        } catch (err) {
            showFeedback(`Errore sincronizzazione: ${err}`, 'err');
        } finally {
            if (syncBtn) syncBtn.disabled = false;
        }
    };

    openModalHandler = async () => {
        feedbackEl?.classList.add('hidden');
        fallbackBox?.classList.add('hidden');
        modal.classList.remove('hidden');
        await refreshStatus();
    };

    const closeModal = () => { stopPolling(); modal.classList.add('hidden'); };
    openBtn?.addEventListener('click', openModalHandler);
    closeBtn?.addEventListener('click', closeModal);
    modal.addEventListener('click', (e) => { if (e.target === modal) closeModal(); });

    loginBtn?.addEventListener('click', async () => {
        if (!window.__TAURI__?.core) return;
        stopPolling();
        if (!(clientIdEl?.value || '').trim()) return showFeedback('Inserisci prima il tuo Google OAuth Client ID.', 'err');
        try {
            await saveFields();
            const { auth_url, opened_native } = await window.__TAURI__.core.invoke('gdrive_start_login');
            openExternalAuthUrl(auth_url, opened_native);
            if (authAnchor) authAnchor.href = auth_url;
            if (copyUrlBtn) copyUrlBtn.onclick = () => navigator.clipboard?.writeText(auth_url);
            fallbackBox?.classList.remove('hidden');
            showFeedback('Completa l\'accesso nel browser aperto e poi torna qui...', 'info');

            let ticks = 0;
            pollTimer = setInterval(async () => {
                if (++ticks > 120) { stopPolling(); return showFeedback('Timeout accesso OAuth. Riprova.', 'err'); }
                const resp = await refreshStatus();
                if (resp?.last_error) { stopPolling(); return showFeedback(resp.last_error, 'err'); }
                if (resp?.status?.connected) { stopPolling(); fallbackBox?.classList.add('hidden'); await runSync(); }
            }, 1500);
        } catch (err) {
            showFeedback(`Errore avvio login: ${err}`, 'err');
        }
    });

    syncBtn?.addEventListener('click', runSync);
    dataSaverEl?.addEventListener('change', async () => {
        if (!window.__TAURI__?.core) return;
        try {
            const st = await window.__TAURI__.core.invoke('gdrive_set_data_saver', { enabled: !!dataSaverEl.checked });
            renderStatus(st);
            showFeedback(st.data_saver ? 'Risparmio Dati attivo: file pesanti (> 20 MB / FLAC-WAV) saltati.' : 'Risparmio Dati disattivato: visibili tutti i brani.', 'info');
            window.dispatchEvent(new CustomEvent('gdrive-updated'));
        } catch (err) { showFeedback(`Errore salvataggio opzione: ${err}`, 'err'); }
    });
    openLibBtn?.addEventListener('click', () => {
        closeModal();
        navigateTo('view-home');
        if (onNavigateToDrive) onNavigateToDrive('gdrive://root');
    });
    disconnectBtn?.addEventListener('click', async () => {
        if (!window.__TAURI__?.core) return;
        const st = await window.__TAURI__.core.invoke('gdrive_disconnect', { clearCredentials: false });
        renderStatus(st);
        showFeedback('Account Google Drive scollegato e cache rimossa.', 'info');
    });

    refreshStatus();
}
