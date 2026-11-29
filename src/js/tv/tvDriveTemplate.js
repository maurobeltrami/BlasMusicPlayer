// tv/tvDriveTemplate.js - Template HTML overlay Google Drive TV e pulsante export profilo Desktop/Mobile

/** Restituisce il markup della schermata Google Drive TV (codici visibili + QR Code e PIN LAN) */
export function buildTvDriveMarkup() {
    return `
      <div class="tv-drive-card">
        <div class="tv-drive-col">
          <h2 style="font-size:20px;font-weight:900;margin:0;color:#2ed573"><i class="fab fa-google-drive"></i> Google Drive • Android TV</h2>
          <div id="tvDrvStatus" class="tv-code-box" style="border-color:#2ed573;font-family:inherit;font-weight:700">Caricamento stato...</div>
          <div><div style="font-size:11px;opacity:.7;font-weight:700">CLIENT ID SU QUESTA TV</div><div id="tvDrvCid" class="tv-code-box">...</div></div>
          <div style="display:grid;grid-template-columns:1fr 1fr;gap:8px">
            <div><div style="font-size:11px;opacity:.7;font-weight:700">CLIENT SECRET</div><div id="tvDrvSec" class="tv-code-box">...</div></div>
            <div><div style="font-size:11px;opacity:.7;font-weight:700">CARTELLA MUSICA</div><div id="tvDrvFolder" class="tv-code-box">Music</div></div>
          </div>
          <div id="tvDrvLanMsg" style="font-size:13px;color:#7bed9f;font-weight:700;min-height:18px"></div>
          <div class="tv-drive-actions">
            <button id="tvDrvOpenBtn" class="tv-action-btn success" style="display:none"><i class="fas fa-folder-open"></i> Apri Musica</button>
            <button id="tvDrvSyncBtn" class="tv-action-btn primary" style="display:none"><i class="fas fa-sync-alt"></i> Sincronizza</button>
            <button id="tvDrvBrowserBtn" class="tv-action-btn primary" style="display:none"><i class="fas fa-sign-in-alt"></i> Login Browser TV</button>
            <button id="tvDrvSaverBtn" class="tv-action-btn">Risparmio Dati: OFF</button>
            <button id="tvDrvCloseBtn" class="tv-action-btn">Chiudi</button>
          </div>
        </div>
        <div class="tv-drive-col" style="background:#0e1017;border-radius:14px;padding:12px;border:1px solid #2b2f42;text-align:center">
          <div style="font-size:15px;font-weight:900;color:#2ed573">COLLEGA DAL TELEFONO</div>
          <div style="font-size:12px;opacity:.82">Inquadra il QR o apri dal telefono sullo stesso Wi-Fi:</div>
          <div id="tvDrvQr" class="tv-qr-wrap">...</div>
          <div id="tvDrvUrl" class="tv-code-box" style="font-size:13px;font-weight:800;color:#70a1ff;text-align:center">Avvio server LAN...</div>
          <div style="font-size:11px;opacity:.75;font-weight:700">PIN DI SICUREZZA A 4 CIFRE</div>
          <div id="tvDrvPin" class="tv-pin-badge">----</div>
        </div>
      </div>`;
}

/** Inietta nella modale Google Drive Desktop/Smartphone il tasto "Esporta profilo per TV (JSON)" */
export function injectDesktopExportTvButton() {
    const actionsGrid = document.querySelector('#gdriveModal .grid.grid-cols-2');
    if (!actionsGrid || document.getElementById('gdriveExportTvBtn')) return;
    const btn = document.createElement('button');
    btn.id = 'gdriveExportTvBtn';
    btn.type = 'button';
    btn.className = 'col-span-2 bg-box-bg border border-box-border hover:bg-theme-accent hover:text-white text-theme-text font-bold text-xs uppercase py-2 px-3 rounded transition-all flex items-center justify-center gap-2';
    btn.innerHTML = '<i class="fas fa-tv"></i> Esporta profilo Drive per Android TV (JSON)';
    btn.onclick = async () => {
        try {
            const json = await window.__TAURI__.core.invoke('tv_export_drive_profile');
            const blob = new Blob([json], { type: 'application/json' });
            const a = document.createElement('a');
            a.href = URL.createObjectURL(blob);
            a.download = 'BlasMusicPlayer_TV_Profile.json';
            a.click();
            setTimeout(() => URL.revokeObjectURL(a.href), 1500);
        } catch (err) { alert(String(err)); }
    };
    actionsGrid.appendChild(btn);
}
