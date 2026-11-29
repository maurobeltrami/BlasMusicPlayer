// tv/tvPanels.js - Side panel stile TV Detox per <select>, toast TV e pulsanti rapidi Divano/Coda
import { ensureValidFocus, getTvFocused, setTvFocus } from './tvFocusObserver.js';

let sideBackdrop = null;
let returnFocusEl = null;
let toastTimer = null;

/** Mostra un messaggio toast ad alta leggibilità nella parte bassa della TV */
export function showTvToast(message, durationMs = 2000) {
    let el = document.getElementById('tvToast');
    if (!el) {
        el = document.createElement('div');
        el.id = 'tvToast';
        el.className = 'tv-toast';
        document.body.appendChild(el);
    }
    el.textContent = message;
    el.style.display = 'block';
    clearTimeout(toastTimer);
    toastTimer = setTimeout(() => { el.style.display = 'none'; }, durationMs);
}

/** Indica se è aperto un pannello laterale di selezione TV */
export function isSidePanelOpen() {
    return !!sideBackdrop;
}

/** Chiude il pannello laterale ripristinando il focus sul controllo che lo aveva aperto */
export function closeSidePanel() {
    if (!sideBackdrop) return false;
    sideBackdrop.remove();
    sideBackdrop = null;
    const back = returnFocusEl;
    returnFocusEl = null;
    if (back) setTvFocus(back);
    else ensureValidFocus();
    return true;
}

/** Apre un pannello laterale destro navigabile con D-pad al posto di un <select> HTML nativo */
export function openSelectSidePanel(selectEl, title = 'Seleziona') {
    if (!selectEl) return;
    closeSidePanel();
    returnFocusEl = selectEl;

    const backdrop = document.createElement('div');
    backdrop.className = 'tv-side-backdrop';
    backdrop.onclick = (e) => { if (e.target === backdrop) closeSidePanel(); };

    const panel = document.createElement('div');
    panel.className = 'tv-side-panel';
    panel.innerHTML = `<h3 class="tv-side-title">${title}</h3><div class="tv-side-list"></div>`;
    const list = panel.querySelector('.tv-side-list');

    let selectedBtn = null;
    Array.from(selectEl.options).forEach((opt, idx) => {
        const btn = document.createElement('button');
        btn.type = 'button';
        btn.className = `tv-side-row${opt.selected ? ' selected' : ''}`;
        btn.innerHTML = `<span>${opt.textContent}</span>${opt.selected ? '<i class="fas fa-check text-green-400"></i>' : ''}`;
        btn.onclick = () => {
            selectEl.selectedIndex = idx;
            selectEl.dispatchEvent(new Event('change', { bubbles: true }));
            closeSidePanel();
        };
        if (opt.selected) selectedBtn = btn;
        list.appendChild(btn);
    });

    backdrop.appendChild(panel);
    document.body.appendChild(backdrop);
    sideBackdrop = backdrop;
    setTimeout(() => setTvFocus(selectedBtn || list.firstElementChild), 20);
}

/** Alterna la vista Coda nella colonna destra del layout TV 2A */
export function toggleTvQueueView(forceState = null) {
    const next = forceState !== null ? forceState : !document.body.classList.contains('tv-show-queue');
    document.body.classList.toggle('tv-show-queue', next);
    const btn = document.getElementById('tvQueueToggleBtn');
    if (btn) btn.classList.toggle('active', next);
    showTvToast(next ? 'Coda di Riproduzione' : 'Player Centrale', 1300);
    setTimeout(() => ensureValidFocus(next ? '#playlist > li' : '#playPauseBtn'), 30);
}

/** Alterna la Modalità Divano (Schermo Intero con copertina gigante e controlli grandi) */
export function toggleTvCouchMode(forceState = null) {
    const next = forceState !== null ? forceState : !document.body.classList.contains('tv-couch-mode');
    if (next) document.body.classList.remove('tv-show-queue');
    document.body.classList.toggle('tv-couch-mode', next);
    const btn = document.getElementById('tvCouchModeBtn');
    if (btn) btn.classList.toggle('active', next);
    showTvToast(next ? 'Modalità Divano (premi Indietro per uscire)' : 'Vista Dashboard TV', 1800);
    setTimeout(() => ensureValidFocus('#playPauseBtn'), 30);
}

/** Inietta nella navbar superiore i pulsanti TV per Coda e Modalità Divano */
export function injectTvQuickControls() {
    if (document.getElementById('tvCouchModeBtn')) return;
    const navRight = document.querySelector('body > nav > div:last-child');
    if (!navRight) return;

    const queueBtn = document.createElement('button');
    queueBtn.id = 'tvQueueToggleBtn';
    queueBtn.type = 'button';
    queueBtn.className = 'tv-pill-btn';
    queueBtn.innerHTML = '<i class="fas fa-list-ol"></i> Coda';
    queueBtn.onclick = () => toggleTvQueueView();

    const couchBtn = document.createElement('button');
    couchBtn.id = 'tvCouchModeBtn';
    couchBtn.type = 'button';
    couchBtn.className = 'tv-pill-btn';
    couchBtn.innerHTML = '<i class="fas fa-expand"></i> Divano';
    couchBtn.onclick = () => toggleTvCouchMode();

    navRight.prepend(couchBtn);
    navRight.prepend(queueBtn);
    // Salva riferimento opzionale per ripristini focus futuri
    void getTvFocused;
}
