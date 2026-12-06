// video/videoPage.js - Controller della pagina Cinema/Video (filtri Netflix, ricerca istantanea, sync 'blastv')
import { getVideoCatalog, syncVideoDrive } from './videoApi.js';
import { setupVideoControls } from './videoControls.js';
import { openVideoPlayer, setOnProgressUpdated } from './videoEngine.js';
import { createSwimlane, openSeriesModal, renderHeroBanner, renderSearchGrid } from './videoRenderer.js';
import { setupVideoSettingsModal } from './videoSettingsModal.js';
import { openGDriveModal } from '../events/gdriveModal.js';

let catalog = null;
let activeType = 'all'; // 'all' | 'movies' | 'series' | 'others'
let activeGenre = '';
let searchQuery = '';

/** Filtra e renderizza l'intera pagina Video (Hero + Swimlanes per genere oppure Griglia di ricerca) */
function renderVideoCatalog() {
    const heroEl = document.getElementById('videoHeroBanner');
    const container = document.getElementById('videoCatalogContainer');
    const statusEl = document.getElementById('videoStatusLine');
    const genreSel = document.getElementById('videoGenreFilter');
    if (!container || !catalog) return;

    const totalCount = catalog.movies.length + catalog.series.length + catalog.others.length;
    if (statusEl) {
        statusEl.textContent = catalog.connected
            ? (catalog.root_name ? `Cartella Drive: ${catalog.root_name} • ${catalog.movies.length} film • ${catalog.series.length} serie • ${catalog.others.length} altri` : `Pronto a sincronizzare "${catalog.video_folder_query}"`)
            : 'Collega Google Drive (pulsante Drive in alto) per accedere alla cartella blastv.';
    }

    if (genreSel) {
        const prev = genreSel.value;
        genreSel.innerHTML = '<option value="">Tutti i Generi</option>' +
            (catalog.genres || []).map(g => `<option value="${g}">${g}</option>`).join('');
        genreSel.value = catalog.genres?.includes(prev) ? prev : '';
        activeGenre = genreSel.value;
    }

    const callbacks = {
        onPlay: (item) => openVideoPlayer(item, []),
        onOpenSeries: (series) => openSeriesModal(series, (ep, eps) => openVideoPlayer(ep, eps)),
    };

    if (totalCount === 0) {
        renderHeroBanner(heroEl, null, callbacks);
        const msg = catalog.connected
            ? `Carica video (.mp4 consigliato) in "${catalog.video_folder_query}" (Film/, Serie TV/, Altri Video/) e premi Sincronizza.`
            : 'Collega prima il tuo account Google Drive: lo stesso accesso vale sia per Musica che per Video.';
        const cta = catalog.connected
            ? '<button id="emptySyncVideoBtn" type="button" class="bg-theme-accent text-white font-bold text-xs uppercase px-4 py-2 rounded"><i class="fas fa-sync-alt mr-1"></i> Sincronizza ora</button>'
            : '<button id="emptyConnectDriveBtn" type="button" class="bg-theme-accent text-white font-bold text-xs uppercase px-4 py-2 rounded"><i class="fab fa-google-drive mr-1"></i> Collega Google Drive</button>';
        container.innerHTML = `<div class="p-8 text-center border-2 border-dashed border-box-border rounded-lg bg-box-bg"><i class="fas fa-film text-4xl text-theme-accent mb-3 block"></i><h3 class="text-base font-black uppercase text-theme-text">Catalogo "${catalog.video_folder_query}" vuoto o non sincronizzato</h3><p class="text-xs text-theme-muted mt-1 max-w-md mx-auto">${msg}</p><div class="mt-4 flex justify-center gap-2">${cta}</div></div>`;
        container.querySelector('#emptySyncVideoBtn')?.addEventListener('click', () => document.getElementById('videoSyncBtn')?.click());
        container.querySelector('#emptyConnectDriveBtn')?.addEventListener('click', () => openGDriveModal());
        return;
    }

    // Modalità Ricerca Istantanea o Filtro Genere singolo -> Griglia compatta
    const q = searchQuery.trim().toLowerCase();
    if (q || activeGenre) {
        renderHeroBanner(heroEl, null, callbacks);
        const match = (title, genres, extra = '') => {
            const okG = !activeGenre || (genres || []).includes(activeGenre);
            const okQ = !q || `${title} ${(genres || []).join(' ')} ${extra}`.toLowerCase().includes(q);
            return okG && okQ;
        };
        const results = [];
        if (activeType === 'all' || activeType === 'movies') {
            catalog.movies.filter(m => match(m.title, m.genres, `${m.year || ''} ${m.folder_path}`)).forEach(m => results.push({ isSeries: false, data: m }));
        }
        if (activeType === 'all' || activeType === 'series') {
            catalog.series.filter(s => match(s.title, s.genres, s.episodes.map(e => e.title).join(' '))).forEach(s => results.push({ isSeries: true, data: s }));
        }
        if (activeType === 'all' || activeType === 'others') {
            catalog.others.filter(o => match(o.title, o.genres, o.folder_path)).forEach(o => results.push({ isSeries: false, data: o }));
        }
        renderSearchGrid(container, results, callbacks);
        return;
    }

    // Modalità Esplorazione stile Netflix: Hero Banner + Swimlanes separate
    const featured = catalog.continue_watching[0] || (activeType === 'series' ? catalog.series[0] : (catalog.movies[0] || catalog.series[0] || catalog.others[0]));
    const featIsSeries = !catalog.continue_watching[0] && featured && Array.isArray(featured.episodes);
    renderHeroBanner(heroEl, featured, { ...callbacks, isSeries: featIsSeries });

    container.innerHTML = '';
    if (activeType === 'all' && catalog.continue_watching.length > 0) {
        container.appendChild(createSwimlane('Continua a guardare', 'fas fa-history', catalog.continue_watching, { ...callbacks, isSeries: false, wide: true }));
    }

    const appendByGenre = (prefix, icon, list, isSeries) => {
        const byG = new Map();
        list.forEach(item => (item.genres?.length ? item.genres : ['Generale']).forEach(g => {
            if (!byG.has(g)) byG.set(g, []);
            byG.get(g).push(item);
        }));
        Array.from(byG.keys()).sort().forEach(g => {
            container.appendChild(createSwimlane(`${prefix} — ${g}`, icon, byG.get(g), { ...callbacks, isSeries, wide: false }));
        });
    };

    if (activeType === 'all' || activeType === 'movies') appendByGenre('Film', 'fas fa-film', catalog.movies, false);
    if (activeType === 'all' || activeType === 'series') appendByGenre('Serie TV', 'fas fa-tv', catalog.series, true);
    if ((activeType === 'all' || activeType === 'others') && catalog.others.length > 0) {
        container.appendChild(createSwimlane('Altri Video', 'fas fa-video', catalog.others, { ...callbacks, isSeries: false, wide: true }));
    }
}

/** Ricarica il catalogo Video dalla cache RAM del backend Rust */
async function refreshCatalog() {
    try { catalog = await getVideoCatalog(); renderVideoCatalog(); } catch (_) { /* Ignora fuori Tauri */ }
}

/** Inizializza la pagina Cinema/Video, il player fullscreen e la modale impostazioni */
export function setupVideoPage() {
    setupVideoControls();
    setOnProgressUpdated(refreshCatalog);
    setupVideoSettingsModal(() => catalog, (updated) => { catalog = updated; renderVideoCatalog(); });
    const $ = (id) => document.getElementById(id);

    document.querySelectorAll('.video-type-tab').forEach(btn => btn.addEventListener('click', () => {
        activeType = btn.dataset.type || 'all';
        document.querySelectorAll('.video-type-tab').forEach(b => {
            const on = b === btn;
            b.classList.toggle('bg-theme-accent', on);
            b.classList.toggle('text-white', on);
            b.classList.toggle('bg-box-bg', !on);
        });
        renderVideoCatalog();
    }));

    $('videoSearchInput')?.addEventListener('input', (e) => { searchQuery = e.target.value; renderVideoCatalog(); });
    $('videoGenreFilter')?.addEventListener('change', (e) => { activeGenre = e.target.value; renderVideoCatalog(); });

    const syncBtn = $('videoSyncBtn');
    syncBtn?.addEventListener('click', async () => {
        syncBtn.disabled = true;
        const orig = syncBtn.innerHTML;
        syncBtn.innerHTML = '<i class="fas fa-spinner fa-spin mr-1"></i> Sync...';
        try { catalog = await syncVideoDrive(); renderVideoCatalog(); }
        catch (err) { alert(`Errore sincronizzazione Video: ${err}`); }
        finally { syncBtn.disabled = false; syncBtn.innerHTML = orig; }
    });

    $('closeSeriesModalBtn')?.addEventListener('click', () => $('seriesDetailModal')?.classList.add('hidden'));
    window.addEventListener('view-changed', (e) => { if (e.detail?.view === 'view-video') refreshCatalog(); });
    window.addEventListener('gdrive-updated', refreshCatalog);
}
