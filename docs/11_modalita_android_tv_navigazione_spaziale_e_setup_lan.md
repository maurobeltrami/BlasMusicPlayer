# 📺 11. Modalità Android TV, Navigazione Spaziale D-pad e Setup Google Drive via LAN

Questo documento descrive la teoria a basso livello e l'architettura della **Modalità Android TV** di **BlasMusicPlayer**, progettata per offrire una vera esperienza *10-foot UI* (leggibile da 3 metri di distanza) interamente controllabile con telecomando fisico o app telecomando Wi-Fi.

---

## 1. Rilevamento Nativo Android TV e Architettura Unificata

Invece di mantenere due applicazioni o due APK separati, BlasMusicPlayer adotta un **APK universale con rilevamento automatico della modalità TV** nel livello nativo Kotlin (`TvInputHelper.kt`):

```kotlin
val tvUi = ui?.currentModeType == Configuration.UI_MODE_TYPE_TELEVISION
val leanback = pm.hasSystemFeature(PackageManager.FEATURE_LEANBACK)
val noTouch = !pm.hasSystemFeature(PackageManager.FEATURE_TOUCHSCREEN)
val isTv = tvUi || leanback || noTouch
```

### Perché combinare tre segnali?
1. `UiModeManager.UI_MODE_TYPE_TELEVISION` è il segnale ufficiale del framework Android sulle Android TV e Google TV certificate.
2. `PackageManager.FEATURE_LEANBACK` copre launcher e box TV che dichiarano il profilo Leanback.
3. `!PackageManager.FEATURE_TOUCHSCREEN` intercetta box Android TV non certificati e proiettori smart basati su AOSP.

Quando `isTv` è vero:
- `MainActivity` impone orientamento **landscape** (`SCREEN_ORIENTATION_SENSOR_LANDSCAPE`), `FLAG_KEEP_SCREEN_ON` e modalità fullscreen immersiva (`WindowInsetsController` su API 30+, `SYSTEM_UI_FLAG_IMMERSIVE_STICKY` su API inferiori).
- Il ponte `@JavascriptInterface` (`AndroidMediaBridge.isTvMode()`, protetto in `proguard-rules.pro`) notifica il frontend, che applica `body.tv-mode`.
- Su **macOS/Desktop**, la stessa modalità TV è attivabile istantaneamente con la scorciatoia **`Shift+T`** (o parametro `?tv=1`) per test rapidi senza ricompilare l'APK.

### Conformità Manifest Android TV
In `AndroidManifest.xml` sono stati dichiarati:
- `<uses-feature android:name="android.hardware.touchscreen" android:required="false" />` (obbligatorio affinché i launcher TV e gli store riconoscano la compatibilità senza touchscreen);
- `android:banner="@drawable/tv_banner"` (banner vettoriale 320×180dp per la schermata Home di Android TV).

---

## 2. Pipeline Input Telecomando Wi-Fi, D-pad e Back Gerarchico

Le app telecomando Wi-Fi (es. Google TV Remote, Android TV Remote, Zank) e i telecomandi IR/Bluetooth inviano `KeyEvent` standard al processo Android. Il motore WebView di Chromium, lasciato da solo, soffre di tre limiti noti:
1. Salta gli elementi `<div>`/`<li>` privi di `tabindex="0"`.
2. Perde il focus quando una lista viene ricostruita dinamicamente (`innerHTML = ''`).
3. Gestisce male `Back` (chiudendo l'Activity intera invece di risalire la gerarchia dell'app).

### Soluzione a due livelli (`TvInputHelper.kt` + `src/js/tv/`)
1. **Livello Nativo Kotlin (`TvInputHelper.kt`):**
   - **Tasti Media hardware/Wi-Fi** (`MEDIA_PLAY_PAUSE`, `MEDIA_PLAY`, `MEDIA_PAUSE`, `MEDIA_STOP`, `MEDIA_NEXT`, `MEDIA_PREVIOUS`, `MEDIA_FAST_FORWARD`, `MEDIA_REWIND`, `CHANNEL_UP`, `CHANNEL_DOWN`): intercettati sempre in `dispatchKeyEvent` e inoltrati come `native-media-command` a `playback.js`.
   - **D-pad & Azioni** (`DPAD_UP/DOWN/LEFT/RIGHT`, `DPAD_CENTER`, `ENTER`, `BUTTON_A`, `MENU`/`INFO`): applica un **debounce intelligente a 85 ms** (istantaneo sui tap singoli dell'app telecomando Wi-Fi, ma immune alle raffiche involontarie) e invia eventi deterministici `tv-remote-key` alla WebView. Se un campo testo ha il focus (`setTextInputFocused(true)`), il bridge lascia passare gli eventi direttamente alla tastiera virtuale/Wi-Fi.
   - **Back Nativo (`OnBackPressedCallback`)**: intercetta `Back` e invia `tv-back-pressed` a `tvBackHandler.js`.

2. **Motore di Navigazione Spaziale 2D (`tvSpatialNav.js` + `tvFocusObserver.js`):**
   - Un `MutationObserver` (`tvFocusObserver.js`) applica automaticamente `tabindex="0"` alle righe dinamiche di libreria (`#dirList`), coda (`#playlist`), playlist salvate e alla seekbar (`#progressControl`), ripristinando il focus se un re-render rimuove il nodo corrente.
   - Lo spostamento direzionale valuta la geometria `getBoundingClientRect()` di tutti gli elementi visibili nello scope attivo (Side Panel > Overlay Drive > Modali > Vista corrente) minimizzando il costo assiale:
     $$\text{score} = d_{\text{principale}} + 2.4 \cdot |d_{\text{laterale}}|$$
     Il peso `2.4` sull'asse ortogonale mantiene corsie stabili e prevedibili durante lo scorrimento verticale di liste lunghe.
   - **Regolazione Slider e Seekbar**: premere `OK` su `#progressControl` o su uno slider EQ attiva lo stato `.tv-adjusting` (bordo verde acido); le Frecce spostano di ±10s o ±step, e un secondo `OK` o `Back` conferma ed esce.
   - **Side-Panel stile `tv_detox` (`tvPanels.js`)**: premere `OK` su un `<select>` (Tema, Visualizzatore, Playlist salvate) apre un pannello laterale destro ad alto contrasto navigabile con Su/Giù/OK/Back al posto del menu popup nativo della WebView.

3. **Risalita Gerarchica del Tasto Back (`tvBackHandler.js`):**
   1. Esce dalla regolazione slider (`.tv-adjusting`);
   2. Chiude il Side-Panel o l'overlay Google Drive TV (arrestando il server LAN);
   3. Chiude modali aperte;
   4. Esce dalla **Modalità Divano (Fullscreen)** o dalla vista **Coda**;
   5. Torna a `Home` se ci si trova in `Playlist` o `Equalizer`;
   6. Risale alla cartella/gruppo padre (`#backBtn` o `#dirUpBtn`);
   7. Solo alla radice della Home richiede un **doppio Back entro 2.2s** con toast di conferma prima di chiamare `AndroidMediaBridge.exitApp()`.

---

## 3. Layout 10-Foot (Dashboard 2A) e Ottimizzazione GPU TV

Le Android TV economiche montano spesso 1–2 GB di RAM e GPU modeste:
- **Overscan Safe Area**: margini esterni `3.5vw` e `2.2vh` in `tv-layout.css` proteggono tutti i controlli dal taglio dei bordi fisici dello schermo.
- **Dashboard 2A (Zero Scroll di Pagina)**: viewport bloccato a `100vw × 100vh`; colonna sinistra (47%) sempre dedicata alla Libreria con righe da `52px` e testi da `17–19px`, colonna destra (53%) dedicata al Player grande (con switch istantaneo **Player ↔ Coda**).
- **Modalità Divano (`tv-couch-mode`)**: un pulsante nella barra superiore nasconde libreria e barra di navigazione espandendo copertina, titolo e controlli playback a tutto schermo.
- **Focus Lift GPU-composited (`tv-focus.css`)**: animazione `transform: scale(...)` e `box-shadow` in `160ms`, rimuovendo `backdrop-filter: blur(...)` che sulle TV causa pesanti rallentamenti di compositing.
- **Bypass Web Audio `AAudio` su Android TV (`audioEngine.js`)**: sulle Android TV 11 con HAL audio MediaTek, `AudioContext.createMediaElementSource()` apre una traccia `AAudio` `PCM_FLOAT` a buffer ridotto (`1920` frame) che dopo uno standby dell'output (`AudioOut_D`) può andare in stallo/underrun congelando `currentTime` a `0:00`. In modalità Android TV `initAudio()` lascia quindi l'elemento `<audio>` sulla pipeline nativa hardware **`AudioTrack` (`PCM_16_BIT`)**, garantendo stabilità totale anche dopo lunghe pause, mentre Desktop e Smartphone mantengono intatto il grafo Web Audio DSP (EQ/Compressore/FFT).
- **Resilienza Proxy Google Drive (`gdrive_proxy.rs`)**: `pool_idle_timeout(20s)`, `tcp_keepalive(15s)` e retry automatico con refresh del token su eventuale `HTTP 401` per evitare socket stantii su Wi-Fi TV.

---

## 4. Setup Google Drive su Android TV senza Tastiera (Server LAN Effimero + QR + PIN)

### Perché non usare il Google OAuth Device Flow (RFC 8628)?
Il protocollo *OAuth 2.0 for TV and Limited-Input Devices* di Google **blocca esplicitamente lo scope `https://www.googleapis.com/auth/drive.readonly`** (consente solo `drive.file`, che non può leggere file musicali preesistenti su Google Drive). Inoltre, per i client di tipo *"App desktop"*, Google accetta redirect loopback esclusivamente su `http://127.0.0.1:<porta>` e molte Android TV non hanno un browser web installato.

### Soluzione Architetturale Implementata
1. **Codici subito visibili sulla TV (`tvDriveSetup.js`)**: aprendo Google Drive in modalità TV, la colonna sinistra mostra immediatamente `Client ID`, stato `Client Secret`, `Cartella Musica`, stato sincronizzazione e pulsanti grandi da telecomando (**Apri Musica**, **Sincronizza**, **Risparmio Dati**).
2. **Server LAN Effimero con PIN a 4 cifre (`tv_lan_setup.rs`, `tv_lan_html.rs`)**:
   - Il server audio locale (`server.rs`) resta **sempre confinato su `127.0.0.1`** per sicurezza.
   - Solo mentre la schermata Google Drive TV è aperta, `tv_lan_setup.rs` avvia un server temporaneo su `0.0.0.0:8765` (fallback porta effimera) protetto da un **PIN crittograficamente casuale a 4 cifre** (`getrandom`) e lo chiude appena la schermata viene chiusa.
   - L'IP LAN della TV viene rilevato senza inviare alcun pacchetto di rete tramite `UdpSocket::bind("0.0.0.0:0")` + `connect("8.8.8.8:80")` + `local_addr()` (il kernel seleziona l'interfaccia di instradamento locale in tempo $O(1)$).
3. **Generatore QR Code SVG Locale (`qrSvg.js`)**: implementa la codifica ISO/IEC 18004 (Versioni 1–4, ECC-L, modalità Byte) con aritmetica polinomiale di **Reed-Solomon su campo di Galois $\text{GF}(256)$** (polinomio primitivo `0x11D`), zero dipendenze esterne e quiet zone standard da 4 moduli per scansione rapida dal divano.
4. **Tre modalità Zero-Tastiera**:
   - **Esportazione/Importazione Profilo TV (`BlasMusicPlayer_TV_Profile.json`)**: da BlasMusicPlayer su Mac o Smartphone si clicca *"Esporta profilo Drive per Android TV (JSON)"* e lo si carica dal telefono sulla pagina `http://<IP-TV>:8765/setup` → la TV riceve credenziali + `refresh_token`, rinnova l'`access_token` e sincronizza subito l'intera libreria!
   - **Upload `client_secret_*.json` + OAuth PKCE assistito dal telefono**: il telefono apre il link OAuth generato dalla TV nel proprio browser reale, copia l'URL finale `http://127.0.0.1:...` e lo incolla sulla pagina LAN → la TV valida `state` (CSRF) e `code_verifier` (PKCE) completando lo scambio token senza bisogno di browser sulla TV.
   - **Pre-compilazione Locale Gitignored (`build.rs` + `tv_profile_io.rs`)**: se sul Mac di compilazione è presente il file gitignored `src-tauri/gdrive_local_defaults.json`, `build.rs` lo inietta in Base64 **solo nella build locale dell'utente** (mai su GitHub); al primo avvio su TV i codici sono già compilati e visibili sullo schermo!
