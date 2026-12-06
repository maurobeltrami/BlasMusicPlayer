// app.js - Entrypoint principale dell'applicazione Tauri
import * as audioEngine from './core/audioEngine.js';
import * as vis from './ui/visualizer.js';
import * as pl from './data/playlist.js';
import * as mediaLoader from './core/mediaLoader.js';
import * as uiRenderer from './ui/playlistRenderer.js';
import * as stateManager from './core/stateManager.js';
import { resolveTracksForQueue } from './core/trackValidator.js';
import { setupRouter } from './ui/router.js';
import { initTheme } from './ui/themeManager.js';
import { setupAudioEvents } from './events/audio.js';
import { setupPlaybackControls } from './events/playback.js';
import { setupNavigation } from './events/navigation.js';
import { setupEqualizer } from './events/equalizer.js';
import { setupPlaylistsManager } from './events/playlistsManager.js';
import { setupPlaylistModal, openAddToPlaylistModal } from './events/playlistModal.js';
import { setupGDriveModal } from './events/gdriveModal.js';
import { initTvMode } from './tv/tvBootstrap.js';
import { setupVideoPage } from './video/videoPage.js';

window.addEventListener('DOMContentLoaded', async () => {
    initTheme();
    const initialState = await stateManager.initAppState();

    const audioPlayer = document.getElementById('audioPlayer');
    const canvas = document.getElementById('visualizer');
    const ctx = canvas ? canvas.getContext('2d') : null;

    let plManager;
    const renderUICallback = () => {
        uiRenderer.updatePlaylistView(pl.currentPlaylist, pl.currentTrackIndex, pl.isPlaying, {
            playlistEl: document.getElementById('playlist'),
            nextBtn: document.getElementById('nextBtn'),
            prevBtn: document.getElementById('prevBtn'),
            shuffleBtn: document.getElementById('shuffleBtn')
        }, {
            onLoadTrack: (idx) => loadTrackCallback(idx, true),
            onRemoveTrack: (idx) => { pl.removeTrack(idx); renderUICallback(); },
            onAddToPlaylist: (tr) => openAddToPlaylistModal(tr, () => {
                if (plManager?.refreshPlaylistsUI) plManager.refreshPlaylistsUI();
            }),
            isShuffling: pl.isShuffling
        });
        const countEl = document.getElementById('playlistCount');
        if (countEl) countEl.textContent = pl.currentPlaylist.length;
        const qCount = document.getElementById('queueTracksCount');
        if (qCount) qCount.textContent = pl.currentPlaylist.length;
        stateManager.saveQueueState(pl.currentPlaylist, pl.currentTrackIndex);
    };

    const loadTrackCallback = (index, autoPlay) => {
        mediaLoader.loadTrack(audioPlayer, index, autoPlay, renderUICallback);
    };

    let isTransitioning = false;
    const loadNextTrackCallback = () => {
        if (isTransitioning) return;
        isTransitioning = true;
        loadTrackCallback(pl.getNextTrackIndex(), true);
        setTimeout(() => { isTransitioning = false; }, 300);
    };

    setupAudioEvents(audioPlayer, loadNextTrackCallback);
    setupPlaybackControls(audioPlayer, loadTrackCallback, renderUICallback);
    setupRouter();
    setupEqualizer();
    setupPlaylistModal();
    plManager = await setupPlaylistsManager(loadTrackCallback, renderUICallback, () => mediaLoader.clearLoadedTrack(audioPlayer));

    // Ripristino coda e traccia precedente all'avvio con validazione non-distruttiva
    if (initialState?.current_queue?.length > 0) {
        const oldIdx = typeof initialState.current_track_index === 'number' ? initialState.current_track_index : 0;
        const oldTargetPath = initialState.current_queue[oldIdx]?.path;
        const { tracks: validQueue, mapOldToNew } = await resolveTracksForQueue(initialState.current_queue);
        if (validQueue.length > 0) {
            const targetPath = mapOldToNew.get(oldTargetPath) || oldTargetPath;
            const restoredIdx = targetPath ? validQueue.findIndex(t => t.path === targetPath) : -1;
            pl.setPlaylists(validQueue);
            pl.setCurrentTrackIndex(restoredIdx >= 0 ? restoredIdx : 0);
            renderUICallback();
            loadTrackCallback(pl.currentTrackIndex, false);
        } else {
            pl.clearPlaylist();
            renderUICallback();
        }
    }

    const nav = await setupNavigation(loadTrackCallback, renderUICallback);
    setupGDriveModal((drivePath) => nav?.navigate?.(drivePath));
    initTvMode((drivePath) => nav?.navigate?.(drivePath));
    setupVideoPage();

    // Accordion / Menu a Tendina per Comprimere la Libreria Cartelle & Playlist
    const libToggleBtn = document.getElementById('libraryToggleBtn');
    const libContent = document.getElementById('libraryContent');
    const libToggleText = document.getElementById('libraryToggleText');
    const libToggleIcon = document.getElementById('libraryToggleIcon');
    if (libToggleBtn && libContent) {
        libToggleBtn.addEventListener('click', () => {
            const isHidden = libContent.classList.toggle('hidden');
            if (libToggleText) libToggleText.textContent = isHidden ? 'Mostra' : 'Nascondi';
            if (libToggleIcon) {
                libToggleIcon.className = isHidden 
                    ? 'fas fa-chevron-down transition-transform duration-200' 
                    : 'fas fa-chevron-up transition-transform duration-200';
            }
        });
    }

    // Registrazione listener per il risveglio da standby e recupero AudioContext
    audioEngine.setupWakeupListeners();

    // Visualizer Loop a 60 FPS
    let frame = 0;
    const animate = () => {
        if (ctx && canvas) {
            const selector = document.getElementById('visualizerSelector');
            const type = selector ? selector.value : 'cover';
            vis.renderVisualizer(ctx, canvas, type, pl.isPlaying, frame++, audioEngine.analyser, pl.currentCoverUrl);
        }
        requestAnimationFrame(animate);
    };
    animate();

    // Drag & Drop nativo
    document.addEventListener('dragover', (e) => e.preventDefault());
    document.addEventListener('drop', async (e) => {
        e.preventDefault();
        if (e.dataTransfer?.files?.length > 0) {
            for (let i = 0; i < e.dataTransfer.files.length; i++) {
                const f = e.dataTransfer.files[i];
                const rawName = f.name.replace(/\.[^/.]+$/, "");
                const parts = rawName.split(" - ");
                let title = rawName;
                let artist = "";
                if (parts.length >= 2) {
                    artist = parts[0].trim();
                    title = parts.slice(1).join(" - ").trim();
                }
                pl.currentPlaylist.push({
                    title,
                    path: f.path || f.name,
                    artist
                });
            }
            renderUICallback();
            if (!pl.isPlaying) loadTrackCallback(0, true);
        }
    });
});
