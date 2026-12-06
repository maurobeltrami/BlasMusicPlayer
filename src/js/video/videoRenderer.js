// video/videoRenderer.js - Rendering stile Netflix/Prime Video: Hero Banner, Swimlane per genere e Modale Serie TV

const esc = (s) => String(s ?? '').replace(/[&<>"']/g, c => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' }[c]));

/** Calcola la percentuale vista (0..100) per la barra rossa sulla card */
function progressPct(prog) {
    if (!prog || !prog.duration_secs) return 0;
    return Math.min(100, Math.max(0, Math.round((prog.position_secs / prog.duration_secs) * 100)));
}

/** Costruisce una singola card poster (Film, Serie TV o Episodio) */
function createCard(entry, { isSeries = false, wide = false, onPlay, onOpenSeries }) {
    const card = document.createElement('button');
    card.type = 'button';
    card.className = `video-card text-left ${wide ? 'wide' : ''}`;
    const imgSrc = wide ? (entry.backdrop_url || entry.poster_url) : (entry.poster_url || entry.backdrop_url);
    const pct = !isSeries ? progressPct(entry.progress) : 0;
    const badge = isSeries ? `SERIE • ${entry.seasons?.length || 1} ST.` : (entry.kind === 'other' ? 'VIDEO' : 'FILM');
    const sub = isSeries
        ? `${entry.episodes?.length || 0} ep.${entry.year ? ` • ${entry.year}` : ''}`
        : (entry.series_name ? `${entry.series_name} S${String(entry.season || 1).padStart(2, '0')}E${String(entry.episode || 1).padStart(2, '0')}` : (entry.year || entry.genres?.[0] || ''));

    card.innerHTML = `
        <div class="video-card-poster">
            ${imgSrc ? `<img src="${esc(imgSrc)}" alt="${esc(entry.title)}" loading="lazy">`
                     : `<div class="p-3 text-center"><i class="fas ${isSeries ? 'fa-tv' : 'fa-film'} text-3xl text-theme-accent mb-2 block opacity-80"></i><span class="text-[11px] font-bold text-white/80 line-clamp-3">${esc(entry.title)}</span></div>`}
            <span class="absolute top-1.5 left-1.5 bg-black/75 text-white text-[9px] font-black px-1.5 py-0.5 rounded uppercase tracking-wider">${esc(badge)}</span>
            ${entry.rating ? `<span class="absolute top-1.5 right-1.5 bg-black/75 text-yellow-400 text-[10px] font-bold px-1.5 py-0.5 rounded"><i class="fas fa-star text-[9px] mr-0.5"></i>${entry.rating.toFixed(1)}</span>` : ''}
            ${pct > 0 ? `<div class="video-card-progress"><span style="width:${pct}%"></span></div>` : ''}
        </div>
        <div class="p-2">
            <p class="text-xs font-bold text-theme-text truncate">${esc(entry.title)}</p>
            <p class="text-[10px] text-theme-muted truncate mt-0.5">${esc(sub)}</p>
        </div>`;

    card.addEventListener('click', () => (isSeries ? onOpenSeries(entry) : onPlay(entry)));
    return card;
}

/** Renderizza l'Hero Banner 16:9 in cima alla pagina Cinema */
export function renderHeroBanner(container, featured, { isSeries = false, onPlay, onOpenSeries }) {
    if (!container) return;
    if (!featured) { container.innerHTML = ''; container.classList.add('hidden'); return; }
    container.classList.remove('hidden');
    const bg = featured.backdrop_url || featured.poster_url || '';
    const genresHtml = (featured.genres || []).slice(0, 3)
        .map(g => `<span class="px-2 py-0.5 rounded bg-white/15 text-white text-[10px] font-bold uppercase">${esc(g)}</span>`).join('');
    const ctaLabel = isSeries ? 'Scegli Episodio' : (featured.progress?.position_secs > 15 ? 'Riprendi Riproduzione' : 'Riproduci Ora');

    container.innerHTML = `
        <div class="video-hero mb-6" style="${bg ? `background-image:url('${esc(bg)}')` : ''}">
            <div class="video-hero-scrim"></div>
            <div class="relative z-10 p-5 sm:p-8 md:p-10 max-w-2xl flex flex-col justify-end min-h-[290px] md:min-h-[360px]">
                <div class="flex flex-wrap items-center gap-2 mb-2">
                    <span class="px-2 py-0.5 rounded bg-theme-accent text-white text-[10px] font-black uppercase">${isSeries ? 'SERIE TV IN EVIDENZA' : 'IN EVIDENZA'}</span>
                    ${featured.year ? `<span class="text-xs font-bold text-white/80">${esc(featured.year)}</span>` : ''}
                    ${featured.rating ? `<span class="text-xs font-bold text-yellow-400"><i class="fas fa-star mr-1"></i>${featured.rating.toFixed(1)}</span>` : ''}
                    ${genresHtml}
                </div>
                <h2 class="text-2xl sm:text-4xl font-black text-white tracking-tight leading-tight">${esc(featured.title)}</h2>
                ${featured.overview ? `<p class="text-xs sm:text-sm text-white/80 mt-2 line-clamp-3">${esc(featured.overview)}</p>` : ''}
                <div class="flex flex-wrap items-center gap-3 mt-4">
                    <button id="heroPlayBtn" type="button" class="bg-theme-accent text-white font-black text-xs sm:text-sm uppercase px-5 py-2.5 rounded shadow-lg hover:scale-105 transition-transform flex items-center gap-2">
                        <i class="fas fa-play"></i> ${ctaLabel}
                    </button>
                </div>
            </div>
        </div>`;

    container.querySelector('#heroPlayBtn')?.addEventListener('click', () => (isSeries ? onOpenSeries(featured) : onPlay(featured)));
}

/** Costruisce una riga orizzontale scorrevole (Swimlane) con frecce sinistra/destra */
export function createSwimlane(title, iconClass, entries, options) {
    const wrap = document.createElement('section');
    wrap.className = 'video-row-wrap';
    wrap.innerHTML = `
        <h3 class="text-sm sm:text-base font-black uppercase tracking-wide text-theme-text mb-2 flex items-center gap-2">
            <i class="${iconClass} text-theme-accent"></i> ${esc(title)}
            <span class="text-[11px] font-semibold text-theme-muted">(${entries.length})</span>
        </h3>
        <div class="relative">
            <button type="button" class="video-row-arrow left hidden sm:flex" aria-label="Scorri a sinistra"><i class="fas fa-chevron-left"></i></button>
            <div class="video-row-track"></div>
            <button type="button" class="video-row-arrow right hidden sm:flex" aria-label="Scorri a destra"><i class="fas fa-chevron-right"></i></button>
        </div>`;

    const track = wrap.querySelector('.video-row-track');
    entries.forEach(entry => track.appendChild(createCard(entry.data || entry, { ...options, isSeries: entry.isSeries ?? options.isSeries })));
    wrap.querySelector('.video-row-arrow.left')?.addEventListener('click', () => track.scrollBy({ left: -460, behavior: 'smooth' }));
    wrap.querySelector('.video-row-arrow.right')?.addEventListener('click', () => track.scrollBy({ left: 460, behavior: 'smooth' }));
    return wrap;
}

/** Renderizza la griglia di risultati filtrati quando l'utente digita nella barra di ricerca */
export function renderSearchGrid(container, results, callbacks) {
    container.innerHTML = '';
    if (!results.length) {
        container.innerHTML = '<div class="p-8 text-center text-sm text-theme-muted border border-dashed border-box-border rounded">Nessun film, serie o video trovato con questi filtri.</div>';
        return;
    }
    const grid = document.createElement('div');
    grid.className = 'video-search-grid';
    results.forEach(r => grid.appendChild(createCard(r.data, { ...callbacks, isSeries: r.isSeries, wide: false })));
    container.appendChild(grid);
}

/** Apre la modale dettagli Serie TV con selettore Stagione e lista Episodi cliccabili */
export function openSeriesModal(series, onPlayEpisode) {
    const modal = document.getElementById('seriesDetailModal');
    const titleEl = document.getElementById('seriesModalTitle');
    const metaEl = document.getElementById('seriesModalMeta');
    const plotEl = document.getElementById('seriesModalOverview');
    const seasonSel = document.getElementById('seriesSeasonSelect');
    const epList = document.getElementById('seriesEpisodesList');
    if (!modal || !seasonSel || !epList) return;

    if (titleEl) titleEl.textContent = series.title;
    if (metaEl) metaEl.textContent = [series.year, ...(series.genres || [])].filter(Boolean).join(' • ');
    if (plotEl) plotEl.textContent = series.overview || 'Seleziona un episodio per avviare la riproduzione a schermo intero.';

    const seasons = series.seasons?.length ? series.seasons : [1];
    seasonSel.innerHTML = seasons.map(s => `<option value="${s}">Stagione ${s}</option>`).join('');

    const renderEpisodes = () => {
        const chosen = parseInt(seasonSel.value, 10);
        const eps = (series.episodes || []).filter(e => (e.season || 1) === chosen);
        epList.innerHTML = '';
        eps.forEach(ep => {
            const pct = progressPct(ep.progress);
            const row = document.createElement('button');
            row.type = 'button';
            row.className = 'w-full text-left p-2.5 rounded border border-box-border bg-box-bg hover:border-theme-accent flex items-center justify-between gap-3 transition-colors';
            row.innerHTML = `
                <div class="min-w-0 flex-1">
                    <div class="text-xs font-bold text-theme-text truncate">
                        <span class="text-theme-accent mr-1.5">E${String(ep.episode || 0).padStart(2, '0')}</span>${esc(ep.title)}
                    </div>
                    ${pct > 0 ? `<div class="w-32 h-1 bg-white/20 rounded mt-1.5 overflow-hidden"><div class="h-full bg-theme-accent" style="width:${pct}%"></div></div>` : ''}
                </div>
                <i class="fas fa-play-circle text-lg text-theme-accent shrink-0"></i>`;
            row.addEventListener('click', () => { modal.classList.add('hidden'); onPlayEpisode(ep, series.episodes); });
            epList.appendChild(row);
        });
    };

    seasonSel.onchange = renderEpisodes;
    renderEpisodes();
    modal.classList.remove('hidden');
}
