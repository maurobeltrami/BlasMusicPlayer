// ui/playlistRenderer.js - Rendering coda ottimizzato a finestra scorrevole per 3000+ brani (60 FPS su Android)
const QUEUE_WINDOW = 80;
let manualStart = null;
let lastTrackRef = -1;

/** Costruisce il singolo elemento <li> della coda di riproduzione */
function buildQueueRow(track, index, isCurrent, actions) {
    const li = document.createElement('li');
    li.className = `playlist-item flex justify-between items-center p-3 rounded-lg shadow-sm mb-2 transition-all duration-200 cursor-pointer ${isCurrent ? 'active scale-[1.02]' : ''}`;

    const infoDiv = document.createElement('div');
    infoDiv.className = 'flex-1 truncate mr-2 cursor-pointer';
    infoDiv.innerHTML = `
        <span class="font-bold opacity-50 mr-2">${index + 1}.</span>
        <span class="font-semibold">${track.title}</span>
        ${track.artist && track.artist !== 'Locale' ? `<span class="text-[10px] uppercase opacity-70 ml-1">- ${track.artist}</span>` : ''}
    `;
    infoDiv.onclick = () => actions.onLoadTrack(index);

    const btnGroup = document.createElement('div');
    btnGroup.className = 'flex items-center space-x-4';

    const addBtn = document.createElement('button');
    addBtn.innerHTML = '<i class="fas fa-plus-circle fa-lg pointer-events-none"></i>';
    addBtn.className = `transition-transform hover:scale-125 p-1 ${isCurrent ? 'opacity-80 hover:opacity-100' : 'opacity-50 hover:opacity-100 text-theme-accent'}`;
    addBtn.title = "Aggiungi a una playlist";
    addBtn.onclick = (e) => { e.preventDefault(); e.stopPropagation(); actions.onAddToPlaylist(track); };

    const removeBtn = document.createElement('button');
    removeBtn.innerHTML = '<i class="fas fa-times pointer-events-none"></i>';
    removeBtn.className = 'transition-colors p-1 opacity-50 hover:opacity-100 hover:text-red-500';
    removeBtn.onclick = (e) => { e.preventDefault(); e.stopPropagation(); actions.onRemoveTrack(index); };

    btnGroup.append(addBtn, removeBtn);
    li.append(infoDiv, btnGroup);
    return li;
}

/** Aggiorna la coda nel DOM usando DocumentFragment e finestra scorrevole per code > 100 brani */
export function updatePlaylistView(playlist, currentIndex, isPlaying, elements, actions) {
    const { playlistEl, nextBtn, prevBtn, shuffleBtn } = elements;
    if (!playlistEl) return;

    if (currentIndex !== lastTrackRef) {
        lastTrackRef = currentIndex;
        manualStart = null;
    }

    const total = playlist.length;
    let start = 0;
    let end = total;
    if (total > QUEUE_WINDOW + 20) {
        const centered = Math.max(0, Math.min(total - QUEUE_WINDOW, currentIndex - Math.floor(QUEUE_WINDOW / 3)));
        start = manualStart !== null ? Math.max(0, Math.min(total - QUEUE_WINDOW, manualStart)) : centered;
        end = Math.min(total, start + QUEUE_WINDOW);
    }

    const frag = document.createDocumentFragment();
    if (start > 0) {
        const prevPage = document.createElement('li');
        prevPage.className = 'p-2 mb-2 text-center text-xs font-bold bg-theme-bg border border-box-border rounded cursor-pointer hover:bg-theme-accent hover:text-white touch-manipulation';
        prevPage.textContent = `▲ Mostra brani precedenti (1 – ${start})`;
        prevPage.onclick = () => {
            manualStart = Math.max(0, start - QUEUE_WINDOW);
            updatePlaylistView(playlist, currentIndex, isPlaying, elements, actions);
        };
        frag.appendChild(prevPage);
    }

    for (let index = start; index < end; index++) {
        frag.appendChild(buildQueueRow(playlist[index], index, index === currentIndex, actions));
    }

    if (end < total) {
        const nextPage = document.createElement('li');
        nextPage.className = 'p-2 mt-1 text-center text-xs font-bold bg-theme-bg border border-box-border rounded cursor-pointer hover:bg-theme-accent hover:text-white touch-manipulation';
        nextPage.textContent = `▼ Mostra brani successivi (${end + 1} – ${total})`;
        nextPage.onclick = () => {
            manualStart = Math.min(total - QUEUE_WINDOW, end);
            updatePlaylistView(playlist, currentIndex, isPlaying, elements, actions);
        };
        frag.appendChild(nextPage);
    }

    playlistEl.innerHTML = '';
    playlistEl.appendChild(frag);

    if (nextBtn) nextBtn.disabled = total === 0;
    if (prevBtn) prevBtn.disabled = total === 0;
    if (shuffleBtn) {
        shuffleBtn.classList.toggle('text-theme-accent', !!actions.isShuffling);
        shuffleBtn.classList.toggle('scale-110', !!actions.isShuffling);
        shuffleBtn.classList.toggle('opacity-70', !actions.isShuffling);
    }
}
