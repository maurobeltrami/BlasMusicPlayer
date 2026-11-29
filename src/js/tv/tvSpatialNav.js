// tv/tvSpatialNav.js - Motore di navigazione spaziale 2D per D-pad, slider/seekbar e side-panel
import { ensureValidFocus, getActiveScope, getFocusableElements, getTvFocused, setTvFocus } from './tvFocusObserver.js';
import { openSelectSidePanel, showTvToast, toggleTvQueueView } from './tvPanels.js';
import { handleTvBack } from './tvBackHandler.js';

const SELECT_TITLES = {
    themeSelector: 'Scegli Tema Grafico',
    visualizerSelector: 'Modalità Visualizzatore',
    savedPlaylistSelector: 'Seleziona Playlist',
};

/** Calcola il miglior candidato vicino nella direzione richiesta (punteggio geometrico assiale) */
function findBestCandidate(current, candidates, dir) {
    const r = current.getBoundingClientRect();
    const [cx, cy] = [r.left + r.width / 2, r.top + r.height / 2];
    let best = null;
    let bestScore = Infinity;

    for (const el of candidates) {
        if (el === current || current.contains(el)) continue;
        if (el.contains(current) && (dir === 'ArrowUp' || dir === 'ArrowDown')) continue;
        const t = el.getBoundingClientRect();
        const [dx, dy] = [t.left + t.width / 2 - cx, t.top + t.height / 2 - cy];

        let primary = 0;
        let secondary = 0;
        if (dir === 'ArrowRight') { if (dx <= 6) continue; primary = dx; secondary = Math.abs(dy); }
        else if (dir === 'ArrowLeft') { if (dx >= -6) continue; primary = -dx; secondary = Math.abs(dy); }
        else if (dir === 'ArrowDown') { if (dy <= 6) continue; primary = dy; secondary = Math.abs(dx); }
        else if (dir === 'ArrowUp') { if (dy >= -6) continue; primary = -dy; secondary = Math.abs(dx); }

        const score = primary + secondary * 2.4;
        if (score < bestScore) { bestScore = score; best = el; }
    }
    return best;
}

/** Regola seekbar (#progressControl) o slider range con le frecce del telecomando */
function adjustControl(el, dir) {
    if (el.id === 'progressControl') {
        const audio = document.getElementById('audioPlayer');
        if (!audio || !audio.duration) return;
        const delta = (dir === 'ArrowRight' || dir === 'ArrowUp') ? 10 : -10;
        audio.currentTime = Math.max(0, Math.min(audio.duration, audio.currentTime + delta));
        showTvToast(delta > 0 ? 'Avanti +10s' : 'Indietro -10s', 900);
        return;
    }
    if (el.tagName === 'INPUT' && el.type === 'range') {
        const [step, min, max] = [parseFloat(el.step) || 1, parseFloat(el.min) || 0, parseFloat(el.max) || 100];
        const inc = (dir === 'ArrowRight' || dir === 'ArrowUp') ? step : -step;
        el.value = String(Math.max(min, Math.min(max, parseFloat(el.value) + inc)));
        el.dispatchEvent(new Event('input', { bubbles: true }));
        el.dispatchEvent(new Event('change', { bubbles: true }));
    }
}

/** Attiva l'elemento focalizzato con OK/Enter (inclusi side-panel per <select> e slider) */
function activateElement(el) {
    if (!el) return;
    if (el.id === 'progressControl' || (el.tagName === 'INPUT' && el.type === 'range')) {
        const active = el.classList.toggle('tv-adjusting');
        showTvToast(active ? 'Usa Frecce per regolare, poi OK' : 'Regolazione salvata', 1400);
        return;
    }
    if (el.tagName === 'SELECT') return openSelectSidePanel(el, SELECT_TITLES[el.id] || 'Seleziona opzione');
    if (el.tagName === 'INPUT' && (el.type === 'text' || el.type === 'password')) return el.focus();
    if (el.tagName === 'INPUT' && el.type === 'checkbox') {
        el.checked = !el.checked;
        return el.dispatchEvent(new Event('change', { bubbles: true }));
    }
    if (el.tagName === 'LI' && el.parentElement?.id === 'playlist') {
        return (el.querySelector(':scope > div:first-child') || el).click();
    }
    el.click();
}

/** Gestisce un tasto del telecomando (frecce, OK, Menu, Back) */
export function handleTvKey(key) {
    if (!document.body.classList.contains('tv-mode')) return false;
    if (key === 'Escape' || key === 'Backspace') return handleTvBack();

    ensureValidFocus();
    const cur = getTvFocused();
    if (!cur) return false;
    if (key === 'Enter') { activateElement(cur); return true; }
    if (key === 'ContextMenu') {
        const innerBtn = cur.querySelector('button');
        if (innerBtn && innerBtn !== cur) innerBtn.click();
        else toggleTvQueueView();
        return true;
    }
    if (!['ArrowUp', 'ArrowDown', 'ArrowLeft', 'ArrowRight'].includes(key)) return false;
    if (cur.classList.contains('tv-adjusting')) { adjustControl(cur, key); return true; }

    // Navigazione rapida tra riga di lista e pulsanti interni (Play / Aggiungi)
    if (key === 'ArrowRight' && (cur.parentElement?.id === 'dirList' || cur.parentElement?.id === 'playlist')) {
        const innerBtn = cur.querySelector('button');
        if (innerBtn) { setTvFocus(innerBtn); return true; }
    }
    if (key === 'ArrowLeft' && cur.tagName === 'BUTTON') {
        const parentRow = cur.closest('#dirList > div, #playlist > li');
        if (parentRow && cur === parentRow.querySelector('button')) { setTvFocus(parentRow); return true; }
    }

    const next = findBestCandidate(cur, getFocusableElements(getActiveScope()), key);
    if (next) setTvFocus(next);
    return true;
}

/** Registra eventi telecomando Android (`tv-remote-key`) e tastiera Desktop per test su Mac */
export function setupTvSpatialNav() {
    window.addEventListener('tv-remote-key', (e) => { if (e.detail?.key) handleTvKey(e.detail.key); });
    window.addEventListener('keydown', (e) => {
        if (!document.body.classList.contains('tv-mode')) return;
        const tag = e.target?.tagName;
        if ((tag === 'INPUT' && !['range', 'checkbox'].includes(e.target.type)) || tag === 'TEXTAREA') {
            if (e.key === 'Escape') { e.target.blur(); e.preventDefault(); }
            return;
        }
        if (['ArrowUp', 'ArrowDown', 'ArrowLeft', 'ArrowRight', 'Enter', 'Escape'].includes(e.key)) {
            e.preventDefault();
            handleTvKey(e.key);
        }
    });
}
