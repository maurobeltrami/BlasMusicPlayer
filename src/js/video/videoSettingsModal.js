// video/videoSettingsModal.js - Gestione modale impostazioni BlasTV (cartella Google Drive + TMDB Key opzionale)
import { clearTmdbKey, saveVideoConfig } from './videoApi.js';

/** Inizializza la modale Impostazioni Video (cartella Drive 'blastv' e chiave TMDB opzionale) */
export function setupVideoSettingsModal(getCatalog, onCatalogUpdated) {
    const $ = (id) => document.getElementById(id);
    const modal = $('videoSettingsModal');
    const folderIn = $('videoFolderQueryInput');
    const tmdbIn = $('videoTmdbKeyInput');

    $('openVideoSettingsBtn')?.addEventListener('click', () => {
        const cat = getCatalog();
        if (folderIn && cat) folderIn.value = cat.video_folder_query || 'blastv';
        if (tmdbIn && cat) {
            tmdbIn.value = '';
            tmdbIn.placeholder = cat.has_tmdb_key
                ? '(chiave TMDB salvata - lascia vuoto per mantenerla)'
                : 'Opzionale: API Key TMDB gratuita';
        }
        modal?.classList.remove('hidden');
    });

    $('closeVideoSettingsBtn')?.addEventListener('click', () => modal?.classList.add('hidden'));
    modal?.addEventListener('click', (e) => { if (e.target === modal) modal.classList.add('hidden'); });

    $('saveVideoSettingsBtn')?.addEventListener('click', async () => {
        const updated = await saveVideoConfig(folderIn?.value || 'blastv', tmdbIn?.value || '');
        modal?.classList.add('hidden');
        onCatalogUpdated(updated);
    });

    $('clearTmdbKeyBtn')?.addEventListener('click', async () => {
        const updated = await clearTmdbKey();
        if (tmdbIn) tmdbIn.placeholder = 'Opzionale: API Key TMDB gratuita';
        onCatalogUpdated(updated);
    });
}
