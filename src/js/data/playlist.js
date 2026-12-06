// data/playlist.js - Gestione della coda di riproduzione, shuffle e salvataggio locale
import * as stateManager from '../core/stateManager.js';
import { fetchCloudPlaylists } from '../events/gdrivePlaylists.js';

export let currentPlaylist = [];
export let originalPlaylistOrder = [];
export let currentTrackIndex = 0;
export let isPlaying = false;
export let isShuffling = false;
export let currentCoverUrl = null;

export function setPlaylists(tracks) {
    currentPlaylist = [...tracks];
    originalPlaylistOrder = [...tracks];
}

// Accoda tracce mantenendo allineato l'ordine originale per lo shuffle
export function appendTracks(tracks) {
    tracks.forEach(t => {
        currentPlaylist.push(t);
        originalPlaylistOrder.push(t);
    });
}

// Svuota completamente la coda di riproduzione attiva
export function clearPlaylist() {
    currentPlaylist = [];
    originalPlaylistOrder = [];
    currentTrackIndex = 0;
}

export function updatePlaylistFromFilter(tracks) {
    currentPlaylist = [...tracks];
}

function getSecureRandomDouble() {
    const array = new Uint32Array(1);
    window.crypto.getRandomValues(array);
    return array[0] / (0xFFFFFFFF + 1);
}

export function toggleShuffle() {
    isShuffling = !isShuffling;
    if (isShuffling) {
        for (let i = currentPlaylist.length - 1; i > 0; i--) {
            const j = Math.floor(getSecureRandomDouble() * (i + 1));
            [currentPlaylist[i], currentPlaylist[j]] = [currentPlaylist[j], currentPlaylist[i]];
        }
    } else {
        currentPlaylist = [...originalPlaylistOrder];
    }
    return isShuffling;
}

export function getNextTrackIndex() {
    if (currentPlaylist.length === 0) return 0;
    return (currentTrackIndex + 1) % currentPlaylist.length;
}

export function getPrevTrackIndex() {
    if (currentPlaylist.length === 0) return 0;
    return (currentTrackIndex - 1 + currentPlaylist.length) % currentPlaylist.length;
}

export function removeTrack(index) {
    currentPlaylist.splice(index, 1);
}

export function setCurrentTrackIndex(index) {
    if (currentPlaylist.length === 0) return;
    currentTrackIndex = (index + currentPlaylist.length) % currentPlaylist.length;
}

export function getCurrentTrack() {
    if (currentPlaylist.length === 0) return null;
    return currentPlaylist[currentTrackIndex];
}

export function setPlaying(playing) { isPlaying = playing; }
export function setCoverUrl(url) { currentCoverUrl = url; }

// Unisce le playlist locali salvate con le playlist Cloud sincronizzate da Google Drive
export async function getSavedPlaylists() {
    const local = stateManager.getSavedPlaylists();
    const cloud = await fetchCloudPlaylists();
    const localNames = new Set(local.map(p => (p.name || '').toLowerCase()));
    const merged = [...local];
    cloud.forEach(cp => {
        if (!localNames.has((cp.name || '').toLowerCase())) merged.push(cp);
    });
    return merged;
}

export async function savePlaylistToServer(name, tracks) {
    return await stateManager.savePlaylist(name, tracks);
}

export async function deleteSavedPlaylist(name) {
    return await stateManager.deletePlaylist(name);
}
