// tv/tvBootstrap.js - Rilevamento automatico Android TV, attivazione Modalità 10-Foot e toggle Desktop
import { ensureValidFocus, startTvFocusObserver } from './tvFocusObserver.js';
import { setupTvSpatialNav } from './tvSpatialNav.js';
import { setupTvBackHandler } from './tvBackHandler.js';
import { injectTvQuickControls, showTvToast } from './tvPanels.js';
import { setupTvDriveIntegration } from './tvDriveSetup.js';

let initialized = false;

/** Verifica se l'app gira su Android TV (via bridge Kotlin) o è forzata via ?tv=1 / localStorage */
export function detectTvMode() {
    try {
        if (window.AndroidMediaBridge?.isTvMode?.()) return true;
    } catch (_) {}
    const params = new URLSearchParams(window.location.search);
    if (params.get('tv') === '1') return true;
    if (params.get('tv') === '0') return false;
    return localStorage.getItem('blas_tv_mode') === '1';
}

/** Attiva o disattiva la classe `tv-mode` e i relativi ausili di navigazione telecomando */
export function setTvModeEnabled(enabled, announce = false) {
    document.body.classList.toggle('tv-mode', enabled);
    if (!enabled) {
        document.body.classList.remove('tv-couch-mode', 'tv-show-queue');
        if (announce) showTvToast('Modalità TV disattivata', 1500);
        return;
    }
    injectTvQuickControls();
    startTvFocusObserver();
    setTimeout(() => ensureValidFocus('#dirList > div, #playPauseBtn'), 120);
    if (announce) showTvToast('Modalità Android TV attiva (Frecce + OK + Esc)', 2200);
}

/** Inizializza l'intero sottosistema Android TV una sola volta all'avvio di app.js */
export function initTvMode(onNavigateToDrive) {
    if (initialized) return;
    initialized = true;

    setupTvSpatialNav();
    setupTvBackHandler();
    setupTvDriveIntegration(onNavigateToDrive);

    // Comunica a Kotlin quando un campo di testo ha il focus (per lasciare libera la tastiera Wi-Fi)
    document.addEventListener('focusin', (e) => {
        const t = e.target;
        const isText = (t?.tagName === 'INPUT' && !['range', 'checkbox', 'button'].includes(t.type)) || t?.tagName === 'TEXTAREA';
        try { window.AndroidMediaBridge?.setTextInputFocused?.(!!isText); } catch (_) {}
    });
    document.addEventListener('focusout', () => {
        setTimeout(() => {
            const t = document.activeElement;
            const isText = (t?.tagName === 'INPUT' && !['range', 'checkbox', 'button'].includes(t.type)) || t?.tagName === 'TEXTAREA';
            try { window.AndroidMediaBridge?.setTextInputFocused?.(!!isText); } catch (_) {}
        }, 30);
    });

    // Scorciatoia Shift+T su Desktop/macOS per testare subito la UI Android TV senza compilare APK
    window.addEventListener('keydown', (e) => {
        const tag = e.target?.tagName;
        if (tag === 'INPUT' || tag === 'TEXTAREA') return;
        if (e.shiftKey && e.code === 'KeyT') {
            e.preventDefault();
            const next = !document.body.classList.contains('tv-mode');
            localStorage.setItem('blas_tv_mode', next ? '1' : '0');
            setTvModeEnabled(next, true);
        }
    });

    if (detectTvMode()) {
        setTvModeEnabled(true, false);
    }
}
