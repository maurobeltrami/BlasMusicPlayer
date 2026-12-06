# 12. Architettura Video Streaming, Cinema BlasTV e Schermo Intero (BlasMediaPlayer)

Questo documento illustra i fondamenti teorici a basso livello e l'architettura modulare con cui **BlasMusicPlayer** evolve in **BlasMediaPlayer**, aggiungendo la sezione **VIDEO / BlasTV** stile Netflix / Amazon Prime Video collegata alla cartella Google Drive `blastv`.

---

## 1. Container, Codec e Decodifica Hardware nelle WebView

Un file video è un **container** (es. MP4, WebM, MKV) che trasporta flussi compressi indipendenti (video, audio, sottotitoli), ciascuno codificato con uno specifico **codec**:
- **MP4 (ISO BMFF) con H.264/AVC + AAC**: è lo standard universale con accelerazione hardware su macOS (`VideoToolbox`), Android/Android TV (`MediaCodec`) e Windows (`Media Foundation`).
- **WebM (VP9/AV1 + Opus)**: formato aperto ad alta efficienza, ottimo su Android e browser moderni.
- **MKV con AC3/EAC3/DTS**: molte WebView non includono decoder proprietari Dolby/DTS per motivi di licenza, producendo video senza audio. Per una riproduzione affidabile e senza transcodifica lato server, si raccomanda di archiviare i file in `.mp4` (H.264/H.265 + AAC).

---

## 2. Streaming Zero-RAM via HTTP 206 Partial Content e Atomo `moov`

I file video (1–10 GB) non possono essere caricati in RAM. Il reverse proxy locale in `server.rs` + `gdrive_proxy.rs` espone `/video?path=gdrive://file/<id>/<name>` e inoltra in streaming diretto (`reqwest::blocking::Response` come `std::io::Read`) le richieste **`Range: bytes=start-end`** verso Google Drive API v3:
1. Il tag HTML5 `<video>` legge l'intestazione del file MP4 per individuare l'atomo **`moov`** (indice temporale dei fotogrammi).
2. Quando l'utente effettua un salto temporale (*seek*), il decoder calcola l'offset in byte e richiede solo quel frammento con una nuova HTTP `206 Partial Content`.
3. Per compatibilità con dispositivi Android 32-bit su file superiori a 4 GB, il proxy converte `content_length` con `usize::try_from(l).ok()` evitando qualsiasi troncamento/overflow.

---

## 3. Sottotitoli `.srt` → WebVTT (`.vtt`) al Volo

L'elemento HTML5 `<track kind="subtitles">` accetta esclusivamente il formato **WebVTT**. Il modulo `src-tauri/src/video_subtitles.rs` espone l'endpoint locale `/subtitle?path=...`:
- Scarica il file `.srt` (o `.vtt`) da Google Drive con lo stesso Bearer Token OAuth.
- Antepone l'intestazione `WEBVTT\n\n` e converte la virgola decimale dei timestamp SubRip (`00:01:23,450 --> 00:01:25,000`) nel punto richiesto da WebVTT (`00:01:23.450 --> 00:01:25.000`).

---

## 4. Dual-Root Google Drive (`blastv`), Generi a 3 Livelli e TMDB BYOK

L'integrazione Video riutilizza le credenziali OAuth 2.0 già configurate (`drive.readonly`), ma mantiene configurazione (`video_config.json`), indice (`video_index.json`), avanzamento (`video_progress.json`) e cache metadati (`video_tmdb_cache.json`) separati dalla musica:
1. **Struttura Cartelle (Local-First, sempre attivo)**: `video_parser.rs` classifica automaticamente `Film/`, `Serie TV/` (con parsing `S01E02`, `1x02`, `Stagione XX`) e `Altri Video/`, ricavando il genere dalle sottocartelle (es. `blastv/Film/Fantascienza/`).
2. **Locandine da Drive**: associa automaticamente `poster.*`, `backdrop.*`, `cover.*` o `folder.*` presenti nella cartella del titolo o della serie.
3. **Arricchimento TMDB BYOK (opzionale)**: se l'utente inserisce una propria chiave API gratuita di TheMovieDB (`video_tmdb.rs`), il backend scarica una sola volta poster HD, backdrop 16:9, trama, voto e generi multipli in italiano, salvandoli in cache locale permanente.

---

## 5. Esperienza Cinema Fullscreen, WakeLock e "Continua a Guardare"

- **Interfaccia OTT (`videoPage.js`, `videoRenderer.js`, `video-netflix.css`)**: Hero Banner 16:9, righe orizzontali (*swimlane*) separate per **Continua a guardare**, **Film per genere**, **Serie TV per genere** e **Altri Video**, più ricerca istantanea in RAM (`< 5 ms`).
- **Player Fullscreen (`videoEngine.js`, `videoControls.js`, `video-player.css`)**:
  - Mutua esclusione automatica con `audioPlayer`.
  - **Screen Wake Lock API** per impedire lo standby durante la visione su Desktop e Android TV.
  - **OSD Auto-Hide** dopo 3,2 secondi di inattività, scorciatoie tastiera/telecomando (`Spazio`, `←`/`→` `-10s/+10s`, `F` fullscreen, `Esc` chiusura) e pulsante automatico **Prossimo Episodio**.
  - Salvataggio posizione con debounce ogni 8 secondi (e su pausa/chiusura); oltre il 92% della durata il video è marcato come completato.
