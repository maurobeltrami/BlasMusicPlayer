// tv/tvFocusObserver.js - Gestione focus deterministico, MutationObserver e memoria focus TV

let currentFocused = null;
let lastListId = null;
let observer = null;

const FOCUSABLE_SEL = [
    'button:not(:disabled)',
    'a[href]',
    'input:not(:disabled):not([type="hidden"])',
    'select:not(:disabled)',
    '[tabindex="0"]'
].join(',');

/** Verifica se un elemento è realmente visibile e raggiungibile sullo schermo */
export function isVisible(el) {
    if (!el || !el.isConnected) return false;
    if (el.closest('.hidden')) return false;
    const st = window.getComputedStyle(el);
    if (st.display === 'none' || st.visibility === 'hidden' || parseFloat(st.opacity) === 0) return false;
    const rect = el.getBoundingClientRect();
    return rect.width > 2 && rect.height > 2;
}

/** Restituisce tutti gli elementi focusabili visibili dentro un contenitore (o l'intero documento) */
export function getFocusableElements(scope = document) {
    return Array.from(scope.querySelectorAll(FOCUSABLE_SEL)).filter(isVisible);
}

/** Applica il focus TV visivo + focus DOM reale con scroll fluido dentro le liste */
export function setTvFocus(el) {
    if (!el || !isVisible(el)) return false;
    if (currentFocused && currentFocused !== el) {
        currentFocused.classList.remove('tv-focused', 'tv-adjusting');
    }
    currentFocused = el;
    const listBox = el.closest('#playlist, #dirList, #savedPlaylistsList, #plDirList');
    lastListId = listBox ? listBox.id : null;
    el.classList.add('tv-focused');
    try { el.focus({ preventScroll: true }); } catch (_) {}
    try { el.scrollIntoView({ block: 'nearest', inline: 'nearest', behavior: 'smooth' }); } catch (_) {}
    return true;
}

/** Restituisce l'elemento attualmente focalizzato dal motore TV */
export function getTvFocused() {
    if (currentFocused && isVisible(currentFocused)) return currentFocused;
    return null;
}

/** Rende focusabili le righe dinamiche di libreria, coda, playlist e la barra di avanzamento */
export function enhanceDynamicRows() {
    const rowSelectors = [
        '#dirList > div',
        '#playlist > li',
        '#savedPlaylistsList > li',
        '#plDirList > div',
        '#modalPlaylistsList > div',
        '#modalPlaylistsList > label',
    ];
    document.querySelectorAll(rowSelectors.join(',')).forEach(el => {
        if (!el.hasAttribute('tabindex') && !el.classList.contains('italic')) {
            el.setAttribute('tabindex', '0');
        }
    });
    const prog = document.getElementById('progressControl');
    if (prog && !prog.hasAttribute('tabindex')) prog.setAttribute('tabindex', '0');
}

/** Determina il contenitore attivo in primo piano (side panel > drive overlay > modali > vista) */
export function getActiveScope() {
    const side = document.querySelector('.tv-side-panel');
    if (side && isVisible(side)) return side;
    const drive = document.querySelector('.tv-drive-card');
    if (drive && isVisible(drive)) return drive;
    const plModal = document.getElementById('addToPlaylistModal');
    if (plModal && !plModal.classList.contains('hidden')) return plModal;
    const gdModal = document.getElementById('gdriveModal');
    if (gdModal && !gdModal.classList.contains('hidden')) return gdModal;
    return document.body;
}

/** Garantisce che esista sempre un elemento focalizzato valido dopo un re-render o cambio vista */
export function ensureValidFocus(preferredSelector = null) {
    if (!document.body.classList.contains('tv-mode')) return;
    const scope = getActiveScope();
    if (currentFocused && isVisible(currentFocused) && scope.contains(currentFocused)) return;
    if (preferredSelector) {
        const pref = scope.querySelector(preferredSelector);
        if (pref && setTvFocus(pref)) return;
    }
    // Se il re-render ha rigenerato la coda o la libreria, mantiene il focus nella stessa lista
    if (lastListId === 'playlist') {
        const target = scope.querySelector('#playlist > li.active') || scope.querySelector('#playlist > li[tabindex="0"]');
        if (target && setTvFocus(target)) return;
    } else if (lastListId) {
        const target = scope.querySelector(`#${lastListId} > [tabindex="0"]`);
        if (target && setTvFocus(target)) return;
    }
    const list = getFocusableElements(scope);
    if (list.length > 0) setTvFocus(list[0]);
}

/** Avvia il MutationObserver per aggiornare automaticamente tabindex e recuperare focus persi */
export function startTvFocusObserver() {
    enhanceDynamicRows();
    if (observer) return;
    let timer = null;
    observer = new MutationObserver(() => {
        if (!document.body.classList.contains('tv-mode')) return;
        clearTimeout(timer);
        timer = setTimeout(() => {
            enhanceDynamicRows();
            ensureValidFocus();
        }, 40);
    });
    observer.observe(document.body, { childList: true, subtree: true });
}
