// video/videoControls.js - Controlli OSD auto-hide, seekbar, Fullscreen API, sottotitoli e shortcut tastiera/TV
import {
    closeVideoPlayer,
    getNextEpisode,
    persistCurrentProgress,
    playNextEpisode,
    syncWakeLockState
} from './videoEngine.js';

let osdTimer = null;
let toastTimer = null;

/** Formatta secondi in HH:MM:SS oppure MM:SS */
function fmtTime(sec) {
    if (!isFinite(sec) || sec < 0) return '0:00';
    const s = Math.floor(sec), h = Math.floor(s / 3600), m = Math.floor((s % 3600) / 60), r = s % 60;
    const pad = (n) => String(n).padStart(2, '0');
    return h > 0 ? `${h}:${pad(m)}:${pad(r)}` : `${m}:${pad(r)}`;
}

/** Mostra un feedback centrale temporaneo (-10s, +10s, Pausa, Play) */
function showToast(text) {
    const toast = document.getElementById('videoCenterToast');
    if (!toast) return;
    toast.textContent = text;
    toast.classList.remove('hidden');
    clearTimeout(toastTimer);
    toastTimer = setTimeout(() => toast.classList.add('hidden'), 800);
}

/** Inizializza tutti i listener del player video fullscreen e le scorciatoie tastiera/D-Pad */
export function setupVideoControls() {
    const $ = (id) => document.getElementById(id);
    const overlay = $('videoPlayerOverlay');
    const videoEl = $('videoPlayerEl');
    if (!overlay || !videoEl) return;

    const [playBtn, playIcon, back10Btn, fwd10Btn] = [$('videoPlayPauseBtn'), $('videoPlayPauseIcon'), $('videoBack10Btn'), $('videoFwd10Btn')];
    const [seekBar, seekFill, timeEl, closeBtn] = [$('videoSeekBar'), $('videoSeekFill'), $('videoTimeDisplay'), $('videoCloseBtn')];
    const [fsBtn, fsIcon, subSelect, volSlider, muteBtn, nextEpBtn] = [
        $('videoFullscreenBtn'), $('videoFullscreenIcon'), $('videoSubtitleSelect'),
        $('videoVolumeSlider'), $('videoMuteBtn'), $('videoNextEpBtn')
    ];

    const scheduleOsdHide = () => {
        overlay.classList.remove('osd-hidden');
        clearTimeout(osdTimer);
        if (!videoEl.paused) osdTimer = setTimeout(() => overlay.classList.add('osd-hidden'), 3200);
    };

    const togglePlay = () => {
        if (videoEl.paused) { videoEl.play().catch(() => {}); showToast('▶ Play'); }
        else { videoEl.pause(); showToast('⏸ Pausa'); }
        scheduleOsdHide();
    };

    const seekBy = (delta) => {
        if (!isFinite(videoEl.duration)) return;
        videoEl.currentTime = Math.max(0, Math.min(videoEl.duration, videoEl.currentTime + delta));
        showToast(delta > 0 ? `+${delta}s ⏩` : `⏪ ${delta}s`);
        scheduleOsdHide();
    };

    const toggleFullscreen = () => {
        if (!document.fullscreenElement) overlay.requestFullscreen?.().catch(() => {});
        else document.exitFullscreen?.().catch(() => {});
        scheduleOsdHide();
    };

    videoEl.addEventListener('play', () => {
        if (playIcon) playIcon.className = 'fas fa-pause';
        syncWakeLockState(true);
        scheduleOsdHide();
    });
    videoEl.addEventListener('pause', () => {
        if (playIcon) playIcon.className = 'fas fa-play';
        syncWakeLockState(false);
        persistCurrentProgress(videoEl, true);
        overlay.classList.remove('osd-hidden');
        clearTimeout(osdTimer);
    });
    videoEl.addEventListener('timeupdate', () => {
        if (!isFinite(videoEl.duration) || videoEl.duration <= 0) return;
        if (seekFill) seekFill.style.width = `${(videoEl.currentTime / videoEl.duration) * 100}%`;
        if (timeEl) timeEl.textContent = `${fmtTime(videoEl.currentTime)} / ${fmtTime(videoEl.duration)}`;
        persistCurrentProgress(videoEl, false);
        const showNext = Boolean(getNextEpisode() && (videoEl.duration - videoEl.currentTime) < 30);
        if (nextEpBtn) nextEpBtn.classList.toggle('hidden', !showNext);
    });
    videoEl.addEventListener('ended', () => {
        persistCurrentProgress(videoEl, true);
        if (getNextEpisode()) playNextEpisode();
        else overlay.classList.remove('osd-hidden');
    });
    videoEl.addEventListener('click', togglePlay);
    videoEl.addEventListener('dblclick', toggleFullscreen);

    playBtn?.addEventListener('click', togglePlay);
    back10Btn?.addEventListener('click', () => seekBy(-10));
    fwd10Btn?.addEventListener('click', () => seekBy(10));
    closeBtn?.addEventListener('click', () => closeVideoPlayer());
    fsBtn?.addEventListener('click', toggleFullscreen);
    nextEpBtn?.addEventListener('click', () => playNextEpisode());

    seekBar?.addEventListener('click', (e) => {
        if (!isFinite(videoEl.duration) || videoEl.duration <= 0) return;
        const rect = seekBar.getBoundingClientRect();
        videoEl.currentTime = Math.max(0, Math.min(1, (e.clientX - rect.left) / rect.width)) * videoEl.duration;
        scheduleOsdHide();
    });
    volSlider?.addEventListener('input', () => { videoEl.volume = parseFloat(volSlider.value); videoEl.muted = videoEl.volume === 0; });
    muteBtn?.addEventListener('click', () => {
        videoEl.muted = !videoEl.muted;
        if (volSlider) volSlider.value = videoEl.muted ? '0' : String(videoEl.volume || 0.8);
    });
    subSelect?.addEventListener('change', () => {
        const idx = parseInt(subSelect.value, 10);
        Array.from(videoEl.textTracks).forEach((t, i) => { t.mode = i === idx ? 'showing' : 'hidden'; });
    });

    document.addEventListener('fullscreenchange', () => {
        if (fsIcon) fsIcon.className = document.fullscreenElement ? 'fas fa-compress' : 'fas fa-expand';
    });
    overlay.addEventListener('mousemove', scheduleOsdHide);
    overlay.addEventListener('touchstart', scheduleOsdHide, { passive: true });
    window.addEventListener('video-player-opened', scheduleOsdHide);

    document.addEventListener('keydown', (e) => {
        if (overlay.classList.contains('hidden')) return;
        if (e.code === 'Space' || e.key === 'MediaPlayPause') { e.preventDefault(); togglePlay(); }
        else if (e.key === 'ArrowRight') { e.preventDefault(); seekBy(10); }
        else if (e.key === 'ArrowLeft') { e.preventDefault(); seekBy(-10); }
        else if (e.key === 'f' || e.key === 'F') { e.preventDefault(); toggleFullscreen(); }
        else if (e.key === 'Escape') {
            e.preventDefault();
            if (document.fullscreenElement) document.exitFullscreen().catch(() => {});
            else closeVideoPlayer();
        }
    });
}
