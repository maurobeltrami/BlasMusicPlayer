// tv_lan_html.rs - Pagina web mobile-first servita in LAN dalla TV su `/setup` (zero tastiera TV)

/// Restituisce la pagina HTML compatta e autonoma per inviare le credenziali Drive dal telefono alla TV
pub fn render_setup_page() -> &'static str {
    r##"<!doctype html>
<html lang="it">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>BlasMusicPlayer TV Setup</title>
<style>
  *{box-sizing:border-box}
  body{margin:0;padding:18px;font-family:-apple-system,BlinkMacSystemFont,Segoe UI,Roboto,sans-serif;background:#101116;color:#f3f4f6}
  .card{max-width:520px;margin:0 auto 16px;background:#1a1c24;border:1px solid #2e3240;border-radius:14px;padding:18px}
  h1{margin:0 0 6px;font-size:20px;color:#ff4757}
  h2{margin:0 0 10px;font-size:15px;color:#7bed9f;text-transform:uppercase;letter-spacing:.5px}
  p{margin:0 0 12px;font-size:13px;color:#b8becd;line-height:1.45}
  label{display:block;font-size:12px;font-weight:700;margin:10px 0 4px;color:#d6dae6}
  input,textarea{width:100%;padding:11px;border-radius:10px;border:1px solid #383d50;background:#101116;color:#fff;font-size:14px}
  input[type=file]{padding:8px;font-size:13px}
  button{width:100%;margin-top:12px;padding:13px;border:0;border-radius:10px;background:#ff4757;color:#fff;font-weight:800;font-size:15px;cursor:pointer}
  button.sec{background:#2ed573;color:#0b120e}
  .pin{font-size:24px;letter-spacing:8px;text-align:center;font-weight:900}
  .msg{margin-top:12px;padding:11px;border-radius:10px;font-size:13px;font-weight:600;display:none;word-break:break-word}
  .ok{background:#123424;border:1px solid #2ed573;color:#8ef5b5}
  .err{background:#3b161b;border:1px solid #ff4757;color:#ffb4bc}
  .info{background:#1d2438;border:1px solid #4c74ff;color:#b8c8ff}
  a.btn{display:block;text-align:center;text-decoration:none;margin-top:10px;padding:12px;border-radius:10px;background:#4c74ff;color:#fff;font-weight:800}
</style>
</head>
<body>
  <div class="card">
    <h1>BlasMusicPlayer • Setup TV</h1>
    <p>Invia le credenziali Google Drive alla tua Android TV sulla rete locale Wi-Fi, senza digitare nulla col telecomando.</p>
    <label for="pin">PIN a 4 cifre mostrato sulla TV</label>
    <input id="pin" class="pin" inputmode="numeric" maxlength="4" placeholder="0000" autocomplete="off">
  </div>

  <div class="card">
    <h2>1. Carica file JSON (Più veloce)</h2>
    <p>Seleziona <b>BlasMusicPlayer_TV_Profile.json</b> (esportato dal tuo Mac/Smartphone: collega e sincronizza subito!) oppure <b>client_secret_*.json</b> di Google Cloud.</p>
    <input id="jsonFile" type="file" accept=".json,application/json">
    <button id="sendFileBtn" class="sec">Invia file JSON alla TV</button>
  </div>

  <div class="card">
    <h2>2. Oppure incolla i codici OAuth</h2>
    <label for="cid">Google OAuth Client ID</label>
    <input id="cid" placeholder="123456-xxx.apps.googleusercontent.com">
    <label for="csec">Client Secret (App Desktop)</label>
    <input id="csec" type="password" placeholder="GOCSPX-...">
    <label for="folder">Cartella Musica (nome o link Drive)</label>
    <input id="folder" value="Music" placeholder="Music">
    <button id="sendManualBtn">Salva codici sulla TV</button>
  </div>

  <div id="oauthCard" class="card" style="display:none">
    <h2>3. Completa accesso Google dal telefono</h2>
    <p>Tocca il pulsante qui sotto per autorizzare sul telefono. Alla fine il browser mostrerà un indirizzo <code>http://127.0.0.1:...</code> (errore pagina normale): <b>copia quell'URL dalla barra indirizzi</b> e incollalo qui sotto.</p>
    <a id="authLink" class="btn" href="#" target="_blank" rel="noopener">Apri login Google</a>
    <label for="cbUrl">Incolla qui l'URL di risposta (http://127.0.0.1:...)</label>
    <textarea id="cbUrl" rows="3" placeholder="http://127.0.0.1:xxxxx/oauth/callback?state=...&code=..."></textarea>
    <button id="sendCbBtn" class="sec">Conferma accesso sulla TV</button>
  </div>

  <div class="card" style="padding:12px 18px">
    <div id="statusMsg" class="msg"></div>
  </div>

<script>
const $ = (id) => document.getElementById(id);
const showMsg = (txt, cls) => { const el = $('statusMsg'); el.textContent = txt; el.className = 'msg ' + cls; el.style.display = 'block'; };
const postJson = async (url, payload) => {
  const res = await fetch(url, { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify(payload) });
  const data = await res.json().catch(() => ({ ok: false, message: 'Risposta non valida' }));
  if (!res.ok || !data.ok) throw new Error(data.message || 'Errore server TV');
  return data;
};
const handleImportResp = (data) => {
  showMsg(data.message, data.connected ? 'ok' : 'info');
  if (data.auth_url) {
    $('authLink').href = data.auth_url;
    $('oauthCard').style.display = 'block';
    $('oauthCard').scrollIntoView({ behavior: 'smooth' });
  }
};
$('sendFileBtn').onclick = async () => {
  try {
    const f = $('jsonFile').files[0];
    if (!f) return showMsg('Seleziona prima un file JSON.', 'err');
    const raw = await f.text();
    showMsg('Invio alla TV e sincronizzazione in corso...', 'info');
    handleImportResp(await postJson('/api/import', { pin: $('pin').value.trim(), raw_json: raw, folder_query: $('folder').value.trim() }));
  } catch (e) { showMsg(e.message, 'err'); }
};
$('sendManualBtn').onclick = async () => {
  try {
    showMsg('Invio codici alla TV...', 'info');
    handleImportResp(await postJson('/api/import', {
      pin: $('pin').value.trim(), client_id: $('cid').value.trim(),
      client_secret: $('csec').value.trim(), folder_query: $('folder').value.trim()
    }));
  } catch (e) { showMsg(e.message, 'err'); }
};
$('sendCbBtn').onclick = async () => {
  try {
    showMsg('Verifica token PKCE e sincronizzazione libreria TV...', 'info');
    const data = await postJson('/api/oauth-callback', { pin: $('pin').value.trim(), callback_url: $('cbUrl').value.trim() });
    showMsg(data.message, 'ok');
    $('oauthCard').style.display = 'none';
  } catch (e) { showMsg(e.message, 'err'); }
};
</script>
</body>
</html>"##
}
