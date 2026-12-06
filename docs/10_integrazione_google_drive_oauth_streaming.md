# ☁️ 10. Integrazione Google Drive API v3, OAuth 2.0 PKCE e Streaming Zero-RAM

Questo documento approfondisce i fondamenti teorici a basso livello dell'integrazione **Google Drive** in **BlasMusicPlayer**, progettata per riprodurre librerie di **3.000+ brani** su Desktop e Android senza scaricare i file in locale e senza esporre mai credenziali nel repository open-source su GitHub.

---

## 1. Sicurezza Open-Source: Modello BYOK (*Bring Your Own Key*)

In un'applicazione open-source distribuita su GitHub, esistono due livelli di identità completamente distinti in **OAuth 2.0**:
1. **Identità dell'Applicazione (`client_id` / `client_secret`)**: identifica l'app presso i server Google.
2. **Identità dell'Utente (`access_token` / `refresh_token`)**: viene emessa solo dopo consenso esplicito nel browser ed è legata esclusivamente all'account Google di chi esegue il login.

BlasMusicPlayer adotta il modello **BYOK**:
* Nel codice sorgente su GitHub **non è presente alcuna chiave o token**.
* Ogni utente inserisce nella modale in-app le proprie credenziali OAuth, che vengono salvate localmente in `app_config_dir()/gdrive_config.json` (gestito da `src-tauri/src/gdrive_store.rs`), completamente fuori dalla cartella Git.
* Nessun utente può mai accedere ai file di un altro utente, né esistono server intermedi di terze parti.

---

## 2. Autenticazione OAuth 2.0 con PKCE (RFC 7636)

Per proteggere lo scambio del codice di autorizzazione su app desktop/mobile contro intercettazioni locali (*authorization code interception*), il modulo `src-tauri/src/gdrive_auth.rs` implementa **PKCE (*Proof Key for Code Exchange*)**:

1. **Generazione entropia crittografica**: tramite `getrandom` (CSPRNG del sistema operativo) vengono generati:
   * `state` (24 byte casuali in Base64 URL-safe): protezione **anti-CSRF** sul callback.
   * `code_verifier` (48 byte casuali in Base64 URL-safe): segreto temporaneo custodito solo in RAM.
2. **Derivazione del challenge**: viene calcolato l'hash crittografico `code_challenge = BASE64URL(SHA256(code_verifier))` usando la crate `sha2`.
3. **Callback Loopback su `127.0.0.1`**: il browser di sistema apre `https://accounts.google.com/o/oauth2/v2/auth` con scope strettamente in sola lettura (`https://www.googleapis.com/auth/drive.readonly`) e `redirect_uri = http://127.0.0.1:<porta>/oauth/callback`, riutilizzando il server `tiny_http` già attivo in `server.rs`.
4. **Scambio e Rinnovo Trasparente**: ricevuto il `code`, Rust verifica `state`, invia `code_verifier` all'endpoint token di Google e ottiene `access_token` (~1 ora) e `refresh_token`. Prima di ogni chiamata API o stream audio, `get_valid_access_token()` rinnova automaticamente il token scaduto protetto da un `Mutex` per evitare richieste duplicate concorrenti.

---

## 3. Indicizzazione Massiva Paginata per 3.000+ Brani (`gdrive_sync.rs`)

Una navigazione cartella-per-cartella in tempo reale richiederebbe centinaia di chiamate HTTP (una per sottocartella) introducendo latenza continua. BlasMusicPlayer risolve il problema con un **indice locale compatto** (`gdrive_index.json`):

1. **Albero delle cartelle**: una sola query paginata (`pageSize=1000`) recupera tutte le cartelle non cestinate su Drive. Una visita **BFS in RAM** calcola in meno di 1 ms l'insieme di tutti gli ID discendenti dalla cartella `Music` (individuata per nome o tramite link/ID Google Drive).
2. **Bulk Audio Fetch**: una query filtrata per `mimeType contains 'audio/'` ed estensioni audio (`mp3`, `flac`, `m4a`, `ogg`, `wav`, `aac`) scarica l'elenco di **3.000 brani in sole 3–4 richieste HTTP (~2 secondi totali)**.
3. **Filtro selettivo Copertine**: le immagini vengono interrogate solo per nomi tipici (`cover`, `folder`, `album`, `front`, `art`), evitando di paginare migliaia di foto personali presenti sul resto di Google Drive.
4. **Navigazione Istantanea (< 1 ms)**: da quel momento, sfogliare cartelle, cercare tra 3.000 brani, raggruppare per **Artisti** e **Album** e comporre playlist avviene **interamente in RAM locale** senza alcuna chiamata di rete!

---

## 4. Schema URI Virtuale `gdrive://` e Reverse Proxy Zero-RAM

Per integrare Google Drive in modo trasparente in tutta l'applicazione (Home, Playlist, Validatore, Ricerca, Visualizer), `gdrive_nav.rs` adotta uno schema URI virtuale:

* Cartella radice: `gdrive://root`
* Sottocartella: `gdrive://folder/<folder_id>`
* Brano audio: `gdrive://file/<file_id>/<nome_file>`
* Copertina: `gdrive://cover/<file_id>/<nome_immagine>`

### Perché serve il Reverse Proxy Locale (`gdrive_proxy.rs`)?
L'elemento HTML5 `<audio crossorigin="anonymous">` collegato alla **Web Audio API** (`MediaElementAudioSourceNode`) **non può iniettare header `Authorization: Bearer <token>`** nelle richieste dirette verso Google Drive.

Il server locale `127.0.0.1` in `server.rs` intercetta gli URI `gdrive://` e li instrada a `gdrive_proxy.rs`:
1. Inoltra la richiesta a `https://www.googleapis.com/drive/v3/files/<id>?alt=media` aggiungendo `Authorization: Bearer <token>` e preservando fedelmente l'header **`Range: bytes=...`** inviato dal motore audio per lo *seeking*.
2. Restituisce al player la risposta **`HTTP 206 Partial Content`** completa di `Content-Range`, `Accept-Ranges: bytes` e `Access-Control-Allow-Origin: *`.
3. **Zero-RAM Streaming**: `reqwest::blocking::Response` implementa il trait `std::io::Read`, quindi viene passato direttamente al costruttore di `tiny_http::Response`. I byte fluiscono in *pipeline* dal socket TLS (`rustls`) di Google direttamente verso WebKit senza mai caricare l'intero file MP3/FLAC in memoria RAM.

Grazie a questa architettura, **Equalizzatore 3 Bande**, **Compressore Dinamico**, **Visualizer FFT 60 FPS** e **Seek Bar** funzionano su brani cloud in modo identico ai file locali.

---

## 5. Risparmio Dati Mobili e Ottimizzazione DOM per 3.000+ Brani (Android)

Per garantire fluidità a 60 FPS e controllo del traffico 4G/5G anche su smartphone Android:
* **Interruttore Risparmio Dati Mobili (`data_saver`)**: salvato indipendentemente per dispositivo in `gdrive_config.json`. Durante la sincronizzazione `gdrive_sync.rs` acquisisce il campo `size` (in byte) di ogni traccia; quando `data_saver` è attivo, `gdrive_nav.rs` filtra in RAM i file pesanti (`size_bytes > 20 MB` o formati lossless `FLAC`/`WAV`), lasciando visibili e riproducibili i soli file compressi leggeri.
* **Ricerca con Debounce & Paginazione DOM (`libraryOrganizer.js`, `libraryRenderer.js`)**: un debounce da 150 ms evita ricalcoli ad ogni tocco di tastiera e i risultati vengono montati con `DocumentFragment` a blocchi di 80 tracce.
* **Coda a Finestra Scorrevole (`playlistRenderer.js`)**: per code con oltre 100 brani (es. Shuffle su tutti i 2.298+ brani), il DOM renderizza solo una finestra scorrevole di 80 righe centrata sul brano corrente, azzerando i freeze di WebView al cambio traccia.

---

## 7. Playlist Cloud Sincronizzate (`music/_playlists/*.json` — 0 MB Duplicati)
* **Architettura a riferimenti (`gdrive_playlists.rs`, `gdrivePlaylists.js`):** durante `gdrive_sync_library`, il backend legge i file `.json` presenti nella sottocartella `_playlists` (o `playlists`) di Google Drive usando l'attuale scope `drive.readonly`, salvandoli nella cache locale `gdrive_playlists.json`.
* **Doppia compatibilità schema:** supporta sia il formato ricco di BlasMusicPlayer (`{ name, source, tracks: [{ title, artist, album, path: "gdrive://file/...", cover }] }`) sia il formato legacy a percorsi relativi (`"artista/album/file.mp3"`), risolto istantaneamente in RAM sull'indice `GDriveIndex`.
* **Integrazione Multipiattaforma & Risparmio Dati:** `getSavedPlaylists()` fonde le playlist locali con le playlist Cloud ☁️ (rispettando il filtro `data_saver` > 20 MB / FLAC-WAV), rendendole subito riproducibili su macOS, Smartphone e Android TV.
