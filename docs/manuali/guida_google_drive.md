# ☁️ Guida Utente: Collegare Google Drive a BlasMusicPlayer

Questa guida ti permette di collegare la tua cartella **Music** su **Google Drive** a **BlasMusicPlayer** (su macOS, Windows, Linux e Android) per ascoltare migliaia di brani in streaming senza occupare spazio sul dispositivo.

> **Privacy e Open-Source (BYOK):** ogni utente inserisce le proprie credenziali personali direttamente nell'app. I dati restano **solo sul tuo dispositivo** e non vengono mai condivisi con altri né caricati su GitHub.

---

## Parte 1: Crea il tuo Client ID gratuito su Google Cloud (una sola volta, ~5 minuti)

1. Apri **[Google Cloud Console](https://console.cloud.google.com/)** ed effettua l'accesso con il tuo account Google.
2. In alto a sinistra clicca sul selettore progetto ➔ **Nuovo progetto** (es. chiamalo `BlasMusicPlayer`) e clicca **Crea**.
3. Assicurati di aver selezionato il nuovo progetto, poi dal menu laterale vai su **API e servizi ➔ Libreria**.
4. Cerca **`Google Drive API`**, cliccaci sopra e premi **Abilita**.
5. Dal menu laterale vai su **API e servizi ➔ Schermata consenso OAuth** (oppure *Google Auth Platform ➔ Pubblico / Audience*):
   * Scegli **Esterno** (*External*) e clicca **Crea**.
   * Inserisci un nome app (es. `BlasMusicPlayer`) e la tua email nei campi obbligatori, poi salva.
   * Nella sezione **Utenti di test** (*Test users*), clicca **Aggiungi utenti** e inserisci **la tua email Gmail** (fondamentale finché l'app resta in modalità Test privata!).
   * Se richiesto, nella sezione **Ambiti** (*Data Access / Scopes*) aggiungi `https://www.googleapis.com/auth/drive.readonly` (sola lettura).
6. Ora vai su **API e servizi ➔ Credenziali** (*Clients*) ➔ **+ Crea credenziali ➔ ID client OAuth**:
   * Come **Tipo di applicazione** scegli **App desktop** (*Desktop app*).
   * Dai un nome (es. `BlasMusic Desktop & Mobile`) e clicca **Crea**.
7. Google ti mostrerà due codici:
   * **ID client** (termina con `.apps.googleusercontent.com`)
   * **Segreto client** (inizia con `GOCSPX-...`)

Tienili a portata di mano (puoi usarli su tutti i tuoi dispositivi: Mac, PC e smartphone Android!).

---

## Parte 2: Collega Google Drive in BlasMusicPlayer

1. Apri **BlasMusicPlayer** e clicca sul pulsante **Drive** in alto a destra nella barra di navigazione (oppure sul tasto rapido **Google Drive** nella libreria cartelle).
2. Compila i tre campi nella modale:
   * **Google OAuth Client ID**: incolla il tuo ID client.
   * **Client Secret**: incolla il tuo Segreto client.
   * **Cartella Musica**: lascia `Music` (oppure scrivi il nome esatto della tua cartella, o incolla direttamente il link completo `https://drive.google.com/drive/folders/...` della tua cartella su Google Drive!).
3. Clicca su **Salva e Accedi con Google**:
   * Si aprirà automaticamente il browser del dispositivo sulla schermata di accesso Google.
   * Se compare l'avviso *"Google non ha verificato questa app"* (è normale perché è il tuo progetto privato in modalità Test!), clicca su **Avanzate ➔ Vai a BlasMusicPlayer (non sicuro)** e poi **Consenti**.
   * Quando compare la pagina verde **"Collegamento Riuscito!"**, chiudi la scheda e torna su BlasMusicPlayer.
4. L'app avvierà automaticamente la **sincronizzazione dell'indice** (per 3.000 canzoni impiega circa 2–3 secondi!).
5. Clicca su **Apri Musica** (o usa in qualsiasi momento il pulsante rapido **Google Drive** in Home e in Playlist).

---

## Parte 3: Uso Quotidiano e Suggerimenti

* **Zero spazio occupato**: sul dispositivo viene salvato solo un piccolo file indice (`gdrive_index.json` di pochi KB). Le canzoni vengono riprodotte in streaming on-demand con supporto completo per Seek Bar, Equalizzatore e Visualizer.
* **Risparmio Dati Mobili (4G/5G)**: nella modale **Drive** puoi attivare l'interruttore **Risparmio Dati Mobili** per saltare automaticamente i file pesanti (`> 20 MB` o `FLAC`/`WAV`) quando ascolti fuori casa. L'opzione è salvata per singolo dispositivo (puoi tenerla attiva sul telefono e spenta sul Mac).
* **Quando aggiungi nuove canzoni su Drive**: apri il pulsante **Drive** in alto e clicca **Sincronizza** per aggiornare l'indice locale in 2 secondi.
* **Artisti, Album e Copertine**: organizza la tua cartella su Drive come `Music / Artista / Album / Traccia.mp3` (oppure `Artista - Titolo.mp3`) e inserisci un'immagine `cover.jpg` o `folder.jpg` dentro la cartella dell'album per vederla apparire automaticamente sul vinile rotante!
* **Scollegare l'account**: clicca **Drive ➔ Scollega account Google Drive** per rimuovere immediatamente i token e la cache locale dal dispositivo.
