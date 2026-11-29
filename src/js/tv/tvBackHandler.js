// tv/tvBackHandler.js - Gestione gerarchica del tasto Back su Android TV (zero uscite accidentali)
import { navigateTo } from '../ui/router.js';
import { ensureValidFocus, getTvFocused } from './tvFocusObserver.js';
import { closeSidePanel, isSidePanelOpen, showTvToast, toggleTvCouchMode, toggleTvQueueView } from './tvPanels.js';
import { closeTvDriveOverlay, isTvDriveOverlayOpen } from './tvDriveSetup.js';

let lastRootBackAt = 0;

/** Esegue l'azione gerarchica del tasto Indietro del telecomando */
export function handleTvBack() {
    if (!document.body.classList.contains('tv-mode')) return false;

    // 1. Se uno slider/seekbar è in modalità regolazione, esce dalla regolazione
    const focused = getTvFocused();
    if (focused && focused.classList.contains('tv-adjusting')) {
        focused.classList.remove('tv-adjusting');
        showTvToast('Regolazione confermata', 1100);
        return true;
    }

    // 2. Chiude eventuale side-panel (selettori Tema/Visualizer/Playlist)
    if (isSidePanelOpen()) return closeSidePanel();

    // 3. Chiude l'overlay Google Drive TV (e spegne il server LAN temporaneo)
    if (isTvDriveOverlayOpen()) return closeTvDriveOverlay();

    // 4. Chiude eventuali modali standard aperte
    const plModal = document.getElementById('addToPlaylistModal');
    if (plModal && !plModal.classList.contains('hidden')) {
        document.getElementById('closeAddToPlaylistModal')?.click();
        setTimeout(() => ensureValidFocus(), 40);
        return true;
    }
    const gdModal = document.getElementById('gdriveModal');
    if (gdModal && !gdModal.classList.contains('hidden')) {
        document.getElementById('closeGDriveModalBtn')?.click();
        setTimeout(() => ensureValidFocus(), 40);
        return true;
    }

    // 5. Esce dalla Modalità Divano (Schermo Intero)
    if (document.body.classList.contains('tv-couch-mode')) {
        toggleTvCouchMode(false);
        return true;
    }

    // 6. Esce dalla vista Coda tornando al Player
    if (document.body.classList.contains('tv-show-queue')) {
        toggleTvQueueView(false);
        return true;
    }

    // 7. Se siamo in Playlist o Equalizer, torna a Home
    const homeView = document.getElementById('view-home');
    if (homeView && homeView.classList.contains('hidden')) {
        navigateTo('view-home');
        setTimeout(() => ensureValidFocus('.nav-btn[data-target="view-home"]'), 40);
        return true;
    }

    // 8. Se siamo dentro un dettaglio Artista/Album o sottocartella, risale di un livello
    const groupBack = document.getElementById('backBtn');
    if (groupBack && !groupBack.closest('.hidden')) {
        groupBack.click();
        setTimeout(() => ensureValidFocus('#dirList > div'), 60);
        return true;
    }
    const dirDisp = document.getElementById('currentDirDisplay')?.textContent?.trim() || '';
    const isAtRoot = !dirDisp || dirDisp === '/' || dirDisp === '/storage/emulated/0' || !dirDisp.includes(' / ') && dirDisp.startsWith('Google Drive') === false && dirDisp.split('/').filter(Boolean).length <= 1;
    const isDriveSub = dirDisp.includes(' / ');
    const isLocalSub = !dirDisp.startsWith('Google Drive') && !isAtRoot;
    if (isDriveSub || isLocalSub) {
        const before = dirDisp;
        document.getElementById('dirUpBtn')?.click();
        setTimeout(() => {
            const after = document.getElementById('currentDirDisplay')?.textContent?.trim() || '';
            if (after !== before) ensureValidFocus('#dirList > div');
        }, 120);
        return true;
    }

    // 9. Alla radice della Home: richiede doppio Back entro 2.2s per evitare chiusure involontarie
    const now = Date.now();
    if (now - lastRootBackAt < 2200) {
        try { window.AndroidMediaBridge?.exitApp(); } catch (_) {}
        return true;
    }
    lastRootBackAt = now;
    showTvToast('Premi ancora Indietro per uscire', 2100);
    return true;
}

/** Collega l'evento Back nativo da Kotlin (`tv-back-pressed`) */
export function setupTvBackHandler() {
    window.addEventListener('tv-back-pressed', () => handleTvBack());
}
