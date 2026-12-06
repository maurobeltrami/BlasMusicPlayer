# 📖 Manuale Utente: BlasMusicPlayer

Benvenuto nel manuale d'uso ufficiale di **BlasMusicPlayer**, il riproduttore musicale desktop nativo di **BlasOpen**.

---

## 🚀 1. Come Avviare l'Applicazione (Regola Zero-Terminal)

In conformità con l'Articolo 2 della **Costituzione di BlasOpen**, l'utente finale non deve mai essere costretto a interagire con il terminale:

1. **Avvio Diretto (Zero-Terminal):**
   * Fai doppio clic su **`BlasMusicPlayer.app`** (installato da `.dmg`) o sullo script `./blasmusicplayer`.
   * **Se macOS mostra l'avviso di sicurezza (Gatekeeper):** Trattandosi di software open source gratuito, al primo avvio su Mac:
     * Clicca su **Done/Annulla**.
     * Apri **Impostazioni di Sistema** ➔ **Privacy e sicurezza** ➔ scorri su **Sicurezza** e clicca su **"Apri comunque"**.
     * *(In alternativa da Terminale: `xattr -cr /Applications/BlasMusicPlayer.app`).*
   * **Se Windows mostra "PC protetto da Windows" (SmartScreen):** Clicca su **"Ulteriori informazioni"** e seleziona **"Esegui comunque"**.
2. **Modalità Sviluppo (per programmatori):**
   ```bash
   npm run tauri dev
   ```

---

## 🎵 2. Riproduzione e Navigazione Filesystem

BlasMusicPlayer rende l'ascolto immediato e privo di configurazioni complesse:

### 📂 Esplorazione delle Cartelle
* **Navigazione Rapida:** Clicca sulle cartelle per entrarvi; usa il pulsante **`⬆` (Su)** per risalire alla cartella superiore.
* **Tasto Play sulle Sottocartelle (▶):** Accanto a ogni cartella o sottocartella è presente un pulsante verde Play. Cliccandolo, tutti i brani contenuti in quella sottocartella vengono accodati e riprodotti all'istante!
* **Cambia Cartella Principale:** Clicca sull'icona della cartella per selezionare una nuova cartella sorgente sul tuo computer.
* **Memoria dell'Ultima Posizione:** L'applicazione ricorda sempre l'ultima cartella esplorata, riaprendola automaticamente al successivo avvio.

---

## 📑 3. Creazione e Gestione delle Playlist

BlasMusicPlayer include un sistema completo per la gestione delle proprie playlist personali in locale:

### ☁️ Playlist Cloud Sincronizzate su Google Drive (Mac, Smartphone e Android TV)
* Tutte le playlist JSON presenti nella cartella `music/_playlists/` sul tuo Google Drive (come **`🎄 Natale`**, **`🏠 Home Mista`**, **`🎸 Rock`**, **`⚡ Punk`**, **`🎺 Ska`**, **`🎤 Cantautori`**) vengono sincronizzate automaticamente premendo **Sincronizza** nella schermata Drive.
* Non duplicano alcun file audio su Drive (`0 MB` sprecati) e compaiono con l'icona nuvola ☁️ direttamente nella scheda **PLAYLIST** su tutti i tuoi dispositivi (su Android TV sono portate automaticamente in cima alla schermata per avviarle con un solo OK!).

### 🎧 Selezione Playlist
* Nella barra laterale sinistra, sotto la cartella corrente, trovi il menu a tendina **"Seleziona Playlist"**.
* Selezionando una playlist salvata, i brani vengono caricati immediatamente nella coda di ascolto.

### ➕ Creare una Nuova Playlist (Pagina Playlist)
1. Clicca sulla scheda **"Playlist"** nella barra di navigazione in alto.
2. Inserisci il nome della nuova playlist nel campo di testo dedicato nel riquadro a destra (*Bozza Nuova Playlist*).
3. Esplora le tue cartelle musicali nel navigatore a sinistra.
4. Ogni brano mostra un pulsante **`+`**: fai clic su di esso per aggiungere la canzone alla bozza!
5. Clicca su **"Salva"**: la playlist verrà memorizzata in modo permanente sul tuo dispositivo (salvataggio locale).

### ✏️ Modifica di una Playlist Esistente (Compositore Unificato)
Accanto a ciascuna playlist salvata nell'elenco trovi il pulsante **`✏️ Modifica`**:
1. **Riapertura Immediata nel Compositore:** La playlist viene caricata direttamente nel riquadro principale a destra, proprio come durante la creazione.
2. **Rinominare la Playlist:** Modifica il testo nel campo del titolo; se modifichi il nome, il sistema aggiorna la playlist senza creare duplicati.
3. **Riordinare i Brani:** Usa i pulsanti **`▲`** (sposta in alto) e **`▼`** (sposta in basso) accanto a ciascuna traccia per cambiare l'ordine di riproduzione.
4. **Rimuovere una Canzone:** Clicca sul pulsante **`✕`** accanto al brano per rimuoverlo dalla playlist.
5. **Aggiungere Nuovi Brani:** Clicca sui tasti **`+`** dei file nel navigatore a sinistra per inserire nuove canzoni direttamente nella playlist in modifica.
6. **Salvare o Annullare:** Clicca su **`Salva Modifiche`** per registrare i cambiamenti, oppure su **`✕ Annulla`** per tornare alla modalità bozza vuota.

### 🌟 Aggiunta Rapida da Coda di Riproduzione (Schermata Home)
Nella schermata principale (Home), accanto a qualsiasi brano presente nella coda di riproduzione:
* Clicca sull'icona **`+`** (Aggiungi a Playlist).
* Si aprirà una comoda finestra modale con l'elenco di tutte le tue playlist salvate.
* Le caselle di spunta (checkbox) indicano se il brano è già presente o meno:
  * **Spunta attiva:** il brano fa parte della playlist.
  * **Attiva o disattiva la spunta:** il brano viene istantaneamente aggiunto o rimosso dalla playlist scelta, con salvataggio immediato in locale!

---

## 🖼️ 4. Copertine, Metadati e Display Centrale

* **Metadati Automatici:** All'avvio di ogni brano, il motore nativo estrae istantaneamente il titolo reale della traccia e il nome dell'artista dai tag audio (ID3/FLAC/Vorbis).
* **Copertine Incorporate (Cover Art):** Se il file audio contiene una copertina incorporata, questa viene mostrata sia nel display centrale che nell'anteprima laterale.
* **Visualizzatore Audio a 60 FPS:** Clicca su **`[ MODO: ... ]`** per alternare tra:
  * Spettro a Barre di frequenza
  * Oscilloscopio a Forma d'Onda
  * Anelli d'Onda Reattivi
  * Vinile Rotante sincronizzato con il ritmo

---

## 🎚️ 5. Volume ed Equalizzatore

* **Regolazione Volume:** Modifica il volume sia dallo slider continuo nella barra di navigazione che dalla barra inferiore; i controlli sono sempre sincronizzati.
* **Equalizzatore a 3 Bande:** Nella scheda dedicata, puoi intervenire in tempo reale sulle frequenze dei Bassi, Medi e Alti.

---

## 🎨 6. Temi Grafici: Modern vs Punk

Puoi cambiare l'estetica dell'applicazione con un solo clic dal selettore in alto a destra:
* **Tema Modern Dark:** Atmosfera scura, pulita ed elegante in stile Spotify con accenti verde `#1DB954`.
* **Tema Punk:** Stile acid-punk anni '80 con lo sfondo iconico **leopardato** (`.leopard-bg`) nella libreria laterale, bordi rosa shocking e accenti giallo neon `#CCFF00`.
* **Tema 🎅 Babbo Natale (`Natale`):** Costume di Babbo Natale con sfondo rosso velluto e leggera neve, bordi bianchi effetto pelliccia, navbar cintura nera e fibbia dorata (`#F5C542`) ad alto contrasto anche su Android TV.

---

## ⌨️ 7. Scorciatoie da Tastiera

| Tasto | Azione |
| :--- | :--- |
| **`SPAZIO`** | Play / Pausa |
| **`FRECCIA DESTRA`** | Brano successivo (`⏭`) |
| **`FRECCIA SINISTRA`** | Brano precedente (`⏮`) |
| **`FRECCIA SU`** | Aumenta il volume ($+5\%$) |
| **`FRECCIA GIÙ`** | Diminuisce il volume ($-5\%$) |
| **`ESC`** | Torna alla schermata principale |
| **`SHIFT + T`** | Attiva/disattiva la **Modalità Android TV** su Desktop per test e anteprima |

---

## 📺 8. Modalità Android TV (Telecomando Fisico e App Telecomando Wi-Fi)

Quando installi l'APK su una **Android TV / Google TV**, BlasMusicPlayer rileva automaticamente la TV e attiva il layout **10-Foot Dashboard 2A** (Libreria a sinistra, Player grande a destra, testi grandi e focus ring luminoso).

### Comandi dal Telecomando
| Tasto Telecomando | Funzione |
| :--- | :--- |
| **Frecce (Su / Giù / Sinistra / Destra)** | Sposta il cursore luminoso tra Libreria, Player, barra superiore e controlli |
| **OK / Centro** | Riproduce brano, apre cartella, apre il pannello laterale sui selettori (Tema, Visualizer, Playlist) |
| **OK su Barra di Avanzamento / Slider EQ** | Attiva la regolazione (bordo verde): usa le **Frecce** per spostare di ±10s o ±dB, poi **OK** o **Indietro** |
| **Destra su una riga della Libreria** | Passa ai pulsanti rapidi della riga (`▶` Riproduci cartella / `+` Aggiungi alla coda) |
| **Indietro (Back)** | Chiude pannelli/modali → esce da Modalità Divano/Coda → torna a Home → risale cartella → doppio Back per uscire |
| **Play/Pausa, Next/Prev, CH+/CH-, FF/RW** | Controllano direttamente la riproduzione (anche da app telecomando Wi-Fi) |
| **Pulsante `Divano` (barra in alto)** | Espande copertina, titolo e controlli playback a schermo intero |
| **Pulsante `Coda` (barra in alto)** | Alterna la colonna destra tra Player e Coda di riproduzione |

### Collegare Google Drive sulla TV (Zero Tastiera)
1. Apri **Drive** dalla barra superiore della TV: vedrai subito a schermo i **codici già configurati** (se presenti) insieme a **QR Code**, **indirizzo LAN `http://<IP-TV>:8765/setup`** e **PIN a 4 cifre**.
2. **Metodo più veloce (10 secondi):** su BlasMusicPlayer (Mac o Smartphone già collegato a Drive) apri *Drive* → clicca **"Esporta profilo Drive per Android TV (JSON)"** → dal telefono inquadra il QR sulla TV, inserisci il PIN a 4 cifre e carica `BlasMusicPlayer_TV_Profile.json`. La TV si collega e sincronizza subito tutta la libreria!
3. **In alternativa:** carica il file `client_secret_*.json` (o incolla Client ID/Secret) dalla stessa pagina web del telefono e completa l'accesso Google direttamente dal browser del telefono.
4. **Pre-compilazione automatica per chi compila l'APK in locale:** copiando il proprio profilo JSON nel file gitignored `src-tauri/gdrive_local_defaults.json` prima della build Android, i codici sono già visibili e pronti sulla TV fin dal primo avvio (senza mai esporre credenziali su GitHub).

---

## 🎬 9. Sezione VIDEO / BlasTV (Film, Serie TV e Altri Video a Schermo Intero)

Dalla scheda **VIDEO** nella barra di navigazione superiore accedi al catalogo cinematografico stile Netflix / Prime Video collegato alla tua cartella Google Drive **`blastv`** (riutilizzando lo stesso account Drive già collegato per la musica):

1. **Organizzazione consigliata su Google Drive (`blastv/`):**
   * `blastv/Film/<Genere>/Titolo (Anno).mp4` (es. `blastv/Film/Fantascienza/Matrix (1999).mp4`).
   * `blastv/Serie TV/<Genere>/<Nome Serie>/Stagione 01/S01E01 - Titolo.mp4`.
   * `blastv/Altri Video/` per concerti, documentari o clip personali.
   * **Locandine e Sottotitoli:** aggiungi `poster.jpg` / `backdrop.jpg` e file `.srt` o `.vtt` nella stessa cartella del video; i `.srt` vengono convertiti automaticamente in WebVTT.
2. **Poster HD e Generi Automatici (TMDB opzionale):** clicca su **Cartella & TMDB** per cambiare la cartella Drive o inserire una chiave API gratuita di *themoviedb.org* (salvata solo sul tuo dispositivo) per scaricare automaticamente copertine HD, sfondi, trame e generi multipli.
3. **Esplorazione e Ricerca:** filtra per **Tutti / Film / Serie TV / Altri Video**, scegli un **Genere** o digita nella barra di ricerca istantanea. La riga **Continua a guardare** salva automaticamente il punto esatto lasciato.
4. **Comandi Player Fullscreen:** `Spazio` Play/Pausa • `←` / `→` `-10s` / `+10s` • `F` Schermo intero • `Esc` Esci / Chiudi • Doppio clic sul video per Fullscreen.
