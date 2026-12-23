# Edizione italiana stile AutoCAD — avanzamento

Appunti di lavoro del ramo `autocad-it`. Il comportamento di riferimento si osserva solo
dall'esterno (clean-room): nessun file, testo della guida, icona o immagine del programma di
riferimento entra nel repository.

## Richieste 2D (prima del 3D)

| # | Richiesta | Stato |
|---|-----------|-------|
| 1 | Velocità mentre si disegna | In verifica. Prova automatica `velocita_disegno`: con 2000 linee e LINEA attiva il lavoro del processore per fotogramma è circa 1 ms (mediana) su 2560x1440, quindi il ritardo non nasce dal calcolo dell'anteprima. **15 dicembre:** l'area di lavoro non è più confrontata due volte a ogni fotogramma né scritta su disco a ogni passo mentre si trascina il bordo di una palette. Presentazione senza vsync a bassa latenza, limite fotogrammi 1 ms su Windows (it-21), GRAPHICSCONFIG mostra scheda grafica e tempi. **Manca:** prova dell'utente sul suo PC con l'ultima versione installata, confronto affiancato. |
| 2 | Aspetto "come AutoCAD" | In corso: barra del titolo con accesso rapido e ricerca, riga di comando grigia mobile, icone grandi colorate del Ribbon (disegni nostri). **15 dicembre:** colore, spessore e tipo di linea del Ribbon come elenchi con campione; pannello Layer non più tagliato; palette Proprietà con elenco del tipo di oggetto in alto e valori allineati. **20 dicembre:** **barra di navigazione** sotto il ViewCube (ruota di navigazione, Pan, Zoom con elenco degli zoom che ricorda la scelta, Orbita, ShowMotion, freccia in basso con Chiudi; Visualizza → Barra di navigazione per riaccenderla; disegni nostri, `crates/ui-egui/src/navbar.rs`); tolti gli avvisi rossi "widget ID" che comparivano sul Ribbon (Selezione rapida in Gruppi e in Utilità aveva lo stesso id). **22 dicembre:** barra di stato con i pulsanti della parte destra che mancavano: **Isola oggetti** (lampadina con il menu Isola / Nascondi / Termina isolamento, accesa quando ci sono oggetti isolati), **Prestazioni grafiche** (GRAPHICSCONFIG) e **Schermo pulito** (CLEANSCREENON/OFF, Ctrl+0, anche in Visualizza → Schermo pulito: nasconde Ribbon e palette, lascia riga di comando, barra di stato e schede dei file; rimette le palette dov'erano); icone disegnate da noi. **23 dicembre:** pulsante **Personalizzazione** (≡) in fondo alla barra di stato con l'elenco delle voci (Coordinate, Spazio modello e tutti i pulsanti) da spuntare o togliere, ricordato tra un avvio e l'altro; in una finestra stretta i primi pulsanti lasciano posto alla scheda Modello; **le finestre di dialogo si aprono al centro** la prima volta (prima comparivano in alto a sinistra, sopra le schede dei file) e poi restano dove le lascia l'utente. **Manca:** confronto sullo stesso schermo di sfumature dei pannelli, schede dei file, barra di stato, ViewCube e barra di navigazione; quali voci della Personalizzazione sono spente all'inizio nel programma di riferimento (da osservare: probabilmente le Coordinate). |
| 3 | Dimensioni identiche | In corso: misure prese il 21 ottobre a 2560x1440 (Ribbon, schede, palette). **Manca:** verifica con zoom su tutte le zone. |
| 4 | Palette Proprietà | Fatto il 12 novembre (compilato e provato il 14 dicembre, prove `proprieta_*` verdi): punto, raggio e xlinea (punto base modificabile), spline (metodo, grado, vertici, lunghezza, area), direttrice, multidirettrice (dimensione freccia modificabile), tabella, finestra (Attiva, Visualizzazione bloccata e Scala personalizzata modificabili), regione (area, perimetro); quote con **Unità alternative** e **Tolleranze** modificabili; ellisse (centro e raggi), inclinazione del testo ed elevazione della polilinea ora modificabili. **Manca:** confronto riga per riga con il programma di riferimento (nomi e ordine). |
| 5 | CORRISPROP e layer | In corso. Comandi layer già presenti: LAYMCH, LAYCUR, LAYISO/LAYUNISO, LAYFRZ/LAYTHW, LAYOFF/LAYON, LAYLCK/LAYULK, LAYERP (layer precedente), LAYMRG, LAYDEL. **14 dicembre:** COPYTOLAYER (copia oggetti su un layer, per oggetto o per Nome, poi punto base / Spostamento / eSci; crea il layer se manca; anteprima trascinata). Poi: COPYTOLAYER nel pannello Layer espanso del Ribbon con alias `copiasulay`; **LAYERP** torna indietro fino a 20 passi, ricorda anche il layer corrente e le modifiche fatte dal Gestore proprietà layer, non elimina i layer nuovi né annulla le rinomine; nuovo **LAYERPMODE** (ON/OFF). **22 dicembre:** **LAYWALK** (Esplora layer): finestra con l'elenco dei layer, clic per vedere solo quello, Ctrl/Maiusc per sceglierne altri, Seleziona tutto, "Ripristina all'uscita"; forma JSON `laywalk {layers}` / `{end, restore}`; non aggiunge passi di annullamento; anche nel pannello Layer espanso del Ribbon e in Formato → Strumenti layer. **23 dicembre:** **LAYVPI** (isola i layer degli oggetti scelti nella finestra corrente congelandoli nelle altre finestre del layout o di tutti i layout; nel pannello Layer espanso e in Formato → Strumenti layer). **Manca:** LAYTRANS, alias italiano di LAYVPI (da osservare), confronto del Gestore proprietà layer col programma di riferimento, nome italiano di COPYTOLAYER (da osservare), parole chiave dei prompt in italiano. |
| 6 | Prova dei comandi uno per uno | In corso. **15 dicembre:** riga di comando in italiano: richieste, opzioni (`[Chiudi/ANnulla]`, digitabili in italiano; `_Close` per l'inglese), modi di selezione (F, I, INT, TUtto, U, P…), cronologia con richieste e risposte. **Manca:** confronto delle abbreviazioni con il programma di riferimento, comando per comando. |

## Piano 3D

Dopo le richieste 2D: fondamenta 3D (Z, UCS, ORBITA 3D, viste, ViewCube), ESTRUDI e stili di
visualizzazione, solidi base e modifiche 3D, booleane (motore B-rep in Rust), RIVOLUZIONE /
LOFT / SWEEP, sezioni e viste, materiali e render.

## Registro

- 12/11/2026: Proprietà dei tipi mancanti e categorie Unità alternative / Tolleranze delle
  quote (`crates/ui-egui/src/palettes.rs`, `properties.set` in
  `crates/engine/src/cmd/props.rs`), prove `proprieta_*` e schermate
  `autocad-it-proprieta-*.png`. Il PC dell'utente era bloccato: nessun confronto dal vivo.
  **GitHub Actions è disattivato sul repository** ("Actions has been disabled for this
  repository"): queste modifiche non sono ancora state compilate né provate. Appena l'utente
  lo riattiva (Settings → Actions → General → Allow all actions), il primo push o un avvio
  manuale del workflow le verifica; se il workflow è rosso, correggerle prima di altro.
- 17/11/2026: PC dell'utente acceso, ma **GitHub Actions è ancora disattivato** (l'avvio
  manuale del workflow risponde "Actions has been disabled for this repository"): nessuna
  compilazione possibile, nemmeno nel cloud (crates.io bloccato). Fatta una revisione a mano
  delle modifiche del 12 novembre (`props.rs`, `palettes.rs`, `it.tsv`, prove): tipi, campi e
  firme controllati uno per uno contro `cadcraft-doc`, `cadcraft-geom` ed egui 0.36, catalogo
  senza righe malformate o doppie; nessun errore trovato. Nessun nuovo codice aggiunto finché
  il workflow non può verificarlo. Prossimo passo appena Actions è attivo: avviare il workflow
  su `autocad-it`, correggere se rosso, poi COPYTOLAYER / LAYPREV / LAYWALK (richiesta 5).
- 26/11/2026: PC dell'utente acceso, **GitHub Actions ancora disattivato** (stessa risposta
  all'avvio manuale). Ultima esecuzione verde resta la n. 21 del 22/10 (commit `9894f2e`); le
  modifiche dal 12/11 restano non compilate. Nessun nuovo codice: senza compilazione ogni riga
  in più aumenta il rischio di un workflow rosso difficile da correggere. Chiesto di nuovo
  all'utente di riattivare Actions (Settings → Actions → General → "Allow all actions and
  reusable workflows" → Save; se il pulsante manca, controllare Billing/limiti dell'account).
- 30/11/2026: PC raggiungibile ma **schermo bloccato** (LockApp attivo) e **CADCraft non
  installata** in "C:\Program Files\CADCraft" (né l'originale né l'edizione italiana): nessun
  confronto dal vivo possibile. **GitHub Actions ancora disattivato** (avvio manuale: "Actions
  has been disabled for this repository"); ultima Release resta it-21 del 22/10. Nessun nuovo
  codice, per lo stesso motivo del 17 e 26/11. Ricontrollata la catena di presentazione per la
  richiesta 1 (mirino disegnato dall'app con cursore di sistema nascosto, `canvas.rs`; vsync
  spento e latenza 1 fotogramma, `apps/cadcraft/src/main.rs`): nulla da aggiungere finché
  l'utente non prova it-21 sul suo PC. Da fare appena Actions torna attivo: workflow verde sulle
  modifiche del 12/11, poi COPYTOLAYER / LAYPREV / LAYWALK (richiesta 5).
- 03/12/2026: PC raggiungibile ma **schermo di nuovo bloccato** (LockApp attivo), CADCraft
  ancora **non installata** sul PC (nell'elenco app c'è solo AutoCAD 2025). **GitHub Actions
  ancora disattivato** (avvio manuale: "Actions has been disabled for this repository");
  ultima esecuzione verde resta quella del 22/10 (`9894f2e`). Nessun nuovo codice, stesso
  motivo delle volte precedenti: senza compilazione (crates.io bloccato nel cloud) ogni
  modifica rischia un workflow rosso. Controllato quali comandi layer esistono già
  (`crates/engine/src/cmd/layer.rs`: LAYMCH, LAYCUR, LAYISO/LAYUNISO, LAYFRZ, LAYOFF,
  LAYLCK/LAYULK, LAYON, LAYTHW, LAYMRG, LAYDEL con alias italiani in `italiano.rs`); per la
  richiesta 5 mancano ancora COPYTOLAYER, LAYPREV, LAYWALK. Richiesto di nuovo all'utente di
  riattivare Actions.
- 04/12/2026: PC raggiungibile; CADCraft ancora **non installata** (nell'elenco app c'è solo
  AutoCAD 2025). **GitHub Actions ancora disattivato** (avvio manuale del workflow: "Actions
  has been disabled for this repository"); ultima esecuzione verde resta quella del 22/10
  (`9894f2e`). Nessun nuovo codice, stesso motivo delle volte precedenti (nel cloud non si
  compila: crates.io bloccato). Chiesto di nuovo all'utente di riattivare Actions; appena
  attivo: workflow verde sulle modifiche del 12/11, poi COPYTOLAYER / LAYPREV / LAYWALK.
- 14/12/2026: PC raggiungibile ma **schermo bloccato** (LockApp attivo) e CADCraft non
  installata: nessun confronto dal vivo. **GitHub Actions ancora disattivato** (avvio manuale:
  "Actions has been disabled for this repository"). Novità: **crates.io ora è raggiungibile
  dal cloud**, quindi compilazione e prove si fanno qui. Le modifiche del 12/11 compilano e le
  prove passano (engine 329/329, `aliases`, `autocad_edition`, `alias_dialog`, ui-egui lib).
  Trovato e corretto un errore vero: **Ctrl+Z, il pulsante Annulla e il menu avviavano UNISCI**
  (l'alias `U` del file alias dell'utente vale UNISCI); ora menu, barre e scorciatoie avviano il
  comando per id (`CadApp::start` usa `_U`), mentre `U` digitato resta UNISCI. Aggiornate di
  conseguenza tre prove storiche (`tests.rs`: `_u` e `circle` al posto di `c`, che è COPIA).
  Aggiunto **COPYTOLAYER** (`crates/engine/src/cmd/layer/copyto.rs`, menu Formato → Strumenti
  layer, prove JSON, valori ostili e sequenza digitata). `cargo fmt` applicato al ramo, clippy
  pulito; **tutte le prove di `cadcraft-engine` e `cadcraft-ui-egui` sono verdi** (prima ne
  fallivano 6 che digitavano `U` o `C` come in inglese, e una sull'icona Linea ridisegnata). Resta
  da fare appena Actions torna attivo: l'installatore .msi (si crea solo col workflow).
- 14/12/2026 (seconda esecuzione, in parallelo): stesso stato del PC (schermo bloccato,
  CADCraft non installata, Actions disattivato). Tenuto il COPYTOLAYER dell'altra esecuzione;
  aggiunti LAYERP a più livelli (`prev_stack`, fino a 20 passi, compatibile col vecchio formato
  a un solo passo, valori ostili ignorati), LAYERPMODE con richiesta digitata ON/OFF, LAYERP
  anche dopo `layer.set` (Gestore proprietà layer), COPYTOLAYER nel pannello Layer espanso,
  traduzioni dei due nuovi comandi in tutte le lingue; prova `layer_previous.rs`.
- 15/12/2026: PC raggiungibile ma **schermo bloccato** e CADCraft non installata: nessun confronto
  dal vivo. **GitHub Actions ancora disattivato.** Novità importante: **l'installatore Windows si
  crea anche senza Actions**, dal cloud: `packaging/windows/build-su-linux.sh` (MinGW, libreria
  standard di Rust compilata da `rust-1.97-src` di Ubuntu, `.msi` con `wixl`). L'installatore
  è stato provato con Wine (installa, crea i collegamenti, la finestra si apre e disegna; Wine va
  avviato con `env -i`, altrimenti si chiude subito), non ancora su un Windows vero. Aggiunti `crates/engine/src/cmd/parole.rs` (opzioni italiane),
  `crates/ui-egui/src/i18n/riga.rs` e `it_cmdline.tsv` (cronologia e messaggi); tutte le prove di
  `cadcraft-engine` e `cadcraft-ui-egui` verdi, clippy pulito. Le abbreviazioni italiane sono state
  scritte a memoria e con parole nostre: vanno confrontate con il programma di riferimento appena
  lo schermo del PC è sbloccato.
- 20/12/2026: PC raggiungibile ma **schermo bloccato** (LockApp attivo) e CADCraft **non
  installata** (nell'elenco app c'è solo AutoCAD 2025): nessun confronto dal vivo. **GitHub
  Actions ancora disattivato** (avvio manuale: "Actions has been disabled for this repository").
  Compilato e provato nel cloud. Aggiunta la **barra di navigazione** (NAVBAR) sotto il ViewCube,
  con prove (`navbar::tests`: posizione, i clic non toccano il disegno, scelta dello zoom
  ricordata, Chiudi). Trovato guardando la schermata 2560x1440: due pulsanti del Ribbon avevano
  lo stesso id (egui scriveva in rosso "First use of widget ID…"); ora l'id comprende il nome del
  pannello, con prova `nessun_pulsante_con_lo_stesso_id`. Tutte le prove di `cadcraft-ui-egui`
  verdi, clippy pulito. Installatore it-22 creato dal cloud (`build-su-linux.sh`, provato con
  Wine: `cadcraft-cli.exe` disegna ed esporta); la Release su GitHub **non si può creare da
  questa sessione** (permesso negato), quindi il file `.msi` è stato mandato all'utente nella chat.
- 22/12/2026: PC raggiungibile ma **schermo bloccato** (LockApp attivo) e CADCraft **non
  installata** (nell'elenco app c'è solo AutoCAD 2025): nessun confronto dal vivo. **GitHub
  Actions ancora disattivato** (avvio manuale: "Actions has been disabled for this repository").
  Compilato e provato nel cloud. Richiesta 2: barra di stato con Isola oggetti, Prestazioni
  grafiche e Schermo pulito (CLEANSCREENON / CLEANSCREENOFF, Ctrl+0), prova `schermo_pulito`.
  Richiesta 5: LAYWALK (Esplora layer) con finestra e forma JSON, prove `layer::walk::tests` (anche
  valori ostili) ed `esplora_layer`. La prova delle schermate ora parte come l'app vera (nessun
  "Drawing1" inglese nelle schede). Prove `cadcraft-ui-egui` (lib e `autocad_edition`) verdi,
  clippy pulito su engine e ui-egui.
  Installatore it-23 creato dal cloud (`build-su-linux.sh`); la Release su GitHub non si può creare
  da questa sessione (permesso negato), quindi il file `.msi` è stato mandato all'utente nella chat.
  Da verificare: nelle schermate di prova, con una finestra di dialogo aperta, la riga delle schede
  dei file resta vuota (succede anche con la finestra Unità, quindi non dipende dalle modifiche di
  oggi); controllare sul PC se capita anche nell'app vera.
- 23/12/2026: PC raggiungibile ma **schermo bloccato** (LockApp attivo) e CADCraft **non
  installata** (nell'elenco app c'è solo AutoCAD 2025): nessun confronto dal vivo. **GitHub
  Actions ancora disattivato** (avvio manuale: "Actions has been disabled for this repository").
  Compilato e provato nel cloud (prove di `cadcraft-engine` e `cadcraft-ui-egui` verdi, clippy
  pulito). Richiesta 2: pulsante Personalizzazione della barra di stato (prova
  `personalizzazione_barra_di_stato`); finestre di dialogo centrate (`dialogs::Centered`), che
  spiega anche le "schede dei file vuote" viste il 22/12: la finestra Esplora layer le copriva.
  Corretta la prova `chrome_geometry`, rossa dal 22/12 (troppi pulsanti in una finestra di 900
  px). Richiesta 5: LAYVPI con prove. Installatore it-24 creato dal cloud e mandato nella chat.
