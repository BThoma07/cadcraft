//! Italian options at the command prompts (`[Chiudi/ANnulla]`), as an Italian edition of a CAD
//! program offers them: shown in place of the English ones, and typed whole or by their capital
//! letters. The commands keep their English options: only what is shown and typed changes.
//!
//! The translations are our own. `_` before an option always means the English one (`_Close`),
//! and an English option still works where no Italian one at the prompt answers to what was typed.

/// English option → Italian option, the letters to type in capitals.
#[rustfmt::skip]
const PAROLE: &[(&str, &str)] = &[
    ("No", "No"),
    ("Yes", "Sì"),
    ("Undo", "ANnulla"),
    ("Angle", "Angolo"),
    ("eXit", "Esci"),
    ("Exit", "Esci"),
    ("Total", "Totale"),
    ("Text", "Testo"),
    ("Mtext", "testoMultilinea"),
    ("Multiple", "Multiplo"),
    ("Close", "Chiudi"),
    ("cLose", "Chiudi"),
    ("CLose", "Chiudi"),
    ("Object", "Oggetto"),
    ("Arc", "Arco"),
    ("Vertical", "Verticale"),
    ("Right", "Destra"),
    ("Name", "Nome"),
    ("Left", "Sinistra"),
    ("Horizontal", "Orizzontale"),
    ("Hor", "ORizzontale"),
    ("Ver", "VErticale"),
    ("Delete", "Elimina"),
    ("All", "Tutto"),
    ("Add", "Aggiungi"),
    ("Width", "LArghezza"),
    ("Radius", "Raggio"),
    ("None", "Nessuno"),
    ("Length", "LUnghezza"),
    ("Fit", "Adatta"),
    ("Displacement", "Spostamento"),
    ("Center", "Centro"),
    ("CEnter", "CEntro"),
    ("Base point", "Punto base"),
    ("Basepoint", "Punto base"),
    ("Base", "Base"),
    ("toLerance", "Tolleranza"),
    ("tOlerance", "Tolleranza"),
    ("Select", "Selezione"),
    ("Scale", "Scala"),
    ("Remove", "Rimuovi"),
    ("Polyline", "Polilinea"),
    ("Plines", "Polilinee"),
    ("Options", "Opzioni"),
    ("Move", "Sposta"),
    ("Levels", "Livelli"),
    ("Key point", "punto Chiave"),
    ("Distance", "Distanza"),
    ("Block", "Blocco"),
    ("Truecolor", "Colore vero"),
    ("Trim", "Taglia"),
    ("No trim", "Non tagliare"),
    ("No extend", "Non estendere"),
    ("Top", "Alto"),
    ("Style", "Stile"),
    ("STyle", "STile"),
    ("Source", "Origine"),
    ("Source objects", "oggetti di Origine"),
    ("Rows", "Righe"),
    ("ROWs", "RIGhe"),
    ("Columns", "Colonne"),
    ("COLumns", "COLonne"),
    ("COUnt", "Numero"),
    ("Rotation", "Rotazione"),
    ("Rotate", "Ruota"),
    ("Rotated", "Ruotato"),
    ("ROTate items", "RUOta elementi"),
    ("Restore", "RIpristina"),
    ("Reference", "RIferimento"),
    ("Previous", "Precedente"),
    ("Normal", "Normale"),
    ("Next", "Successivo"),
    ("Method", "Metodo"),
    ("mEthod", "mEtodo"),
    ("Mode", "Modalità"),
    ("Layer", "Layer"),
    ("LAyer", "LAyer"),
    ("Diameter", "Diametro"),
    ("Copy", "Copia"),
    ("leader arrowHead first", "prima la Freccia"),
    ("leader Landing first", "prima la Linea di attacco"),
    ("leader lAnding", "Linea di attacco"),
    ("Content first", "prima il Contenuto"),
    ("Content type", "tipo di Contenuto"),
    ("Leader type", "Tipo di direttrice"),
    ("Leaders", "Direttrici"),
    ("Add leaders", "Aggiungi direttrici"),
    ("Remove leaders", "Rimuovi direttrici"),
    ("Maxpoints", "Massimo punti"),
    ("First angle", "Primo angolo"),
    ("Second angle", "Secondo angolo"),
    ("eXit options", "Esci dalle opzioni"),
    ("start Tangency", "Tangenza iniziale"),
    ("end Tangency", "Tangenza finale"),
    ("Tangent", "Tangente"),
    ("Tangents", "Tangenti"),
    ("Window", "Finestra"),
    ("Through", "Punto"),
    ("System default", "predefinito del Sistema"),
    ("Subtract area", "Sottrai area"),
    ("Add area", "Aggiungi area"),
    ("Settings", "Impostazioni"),
    ("SEttings", "Impostazioni"),
    ("sEttings", "Impostazioni"),
    ("seTtings", "Impostazioni"),
    ("Save", "Salva"),
    ("RESet", "REImposta"),
    ("Reset", "Reimposta"),
    ("REPlace", "Sostituisci"),
    ("Replace", "Sostituisci"),
    ("REName", "RInomina"),
    ("Points", "Punti"),
    ("Pick points", "Punti di selezione"),
    ("Multiple points", "Punti multipli"),
    ("datumPoint", "Punto di riferimento"),
    ("Orthographic", "Ortogonale"),
    ("Line", "LInea"),
    ("Justify", "Giustificato"),
    ("Justification", "Giustificazione"),
    ("Items", "Elementi"),
    ("Ignore", "Ignora"),
    ("Home", "Iniziale"),
    ("Fill angle", "angolo da Riempire"),
    ("Dynamic", "Dinamico"),
    ("DYnamic", "Dinamico"),
    ("Dimensions", "Quote"),
    ("Current", "Corrente"),
    ("Control", "Controllo"),
    ("COlorbook", "campionario CO"),
    ("Color", "Colore"),
    ("Below", "Sotto"),
    ("Above", "Sopra"),
    ("Above objects", "Sopra gli oggetti"),
    ("Under objects", "sotto GLi oggetti"),
    ("Front", "Primo piano"),
    ("Back", "Indietro"),
    ("Auto", "Auto"),
    ("Angle between", "angolo tra Elementi"),
    ("ASsociative", "ASsociativa"),
    ("Associativity", "Associatività"),
    ("turn Height", "Altezza giro"),
    ("tWist", "torsIone"),
    ("Turns", "Giri"),
    ("sPline", "SPline"),
    ("parTial overlap", "sovrapposizione Parziale"),
    ("Overlay", "Sovrapponi"),
    ("Endtoend", "Estremità"),
    ("Zero", "Zero"),
    ("Ydatum", "coordinataY"),
    ("Xdatum", "coordinataX"),
    ("Wrap", "a Capo"),
    ("Weight", "Peso"),
    ("View", "Vista"),
    ("Value", "Valore"),
    ("Unload", "Scarica"),
    ("Load", "Carica"),
    ("Reload", "Ricarica"),
    ("Unit cell", "cella Unitaria"),
    ("Uniform", "Uniforme"),
    ("Ttr", "Ttr"),
    ("Ttr (tan tan radius)", "Ttr (tangente tangente raggio)"),
    ("Thickness", "Spessore"),
    ("Thawed", "Scongelato"),
    ("Frozen", "Congelato"),
    ("Table", "Tabella"),
    ("TR", "AD"),
    ("TL", "AS"),
    ("TC", "AC"),
    ("MR", "MD"),
    ("ML", "MS"),
    ("MC", "MC"),
    ("BR", "BD"),
    ("BL", "BS"),
    ("BC", "BC"),
    ("Straighten", "Raddrizza"),
    ("Straight", "Linea"),
    ("Static", "Statico"),
    ("Standard", "Standard"),
    ("Staggered", "SFalsata"),
    ("Square root", "Radice quadrata"),
    ("Chord", "Corda"),
    ("Spacing", "Spaziatura"),
    ("Line spacing", "Interlinea"),
    ("Spaces", "Spazi"),
    ("Smooth", "Levigato"),
    ("Size", "Dimensione"),
    ("Single", "Singolo"),
    ("SIngle", "SIngola"),
    ("Set", "Imposta"),
    ("Selectable", "Selezionabile"),
    ("Second pt", "Secondo punto"),
    ("First point", "Primo punto"),
    ("Round", "Arrotonda"),
    ("Remove objects", "Rimuovi oggetti"),
    ("Add objects", "Aggiungi oggetti"),
    ("Regen", "RIgenera"),
    ("Rectangular", "Rettangolare"),
    ("POlar", "POlare"),
    ("Path", "Percorso"),
    ("PAth", "PErcorso"),
    ("Quick", "Rapido"),
    ("Quadrant", "Quadrante"),
    ("Purge", "Elimina"),
    ("Polygonal", "Poligonale"),
    ("Plot", "Stampa"),
    ("Display but not plot", "Visualizza ma non stampa"),
    ("Percent", "Percentuale"),
    ("Partial", "Parziale"),
    ("Outer", "Esterno"),
    ("Ordinate", "Coordinata"),
    ("Order", "Ordine"),
    ("One", "Uno"),
    ("Offset", "Offset"),
    ("Off", "Off"),
    ("Oblique", "Obliquo"),
    ("New", "Nuovo"),
    ("Middle", "Medio"),
    ("Mark", "Contrassegno"),
    ("Lock", "Blocca"),
    ("List", "Elenco"),
    ("Layer snapshot", "istantanea dei Layer"),
    ("Last", "Ultimo"),
    ("Knots", "Nodi"),
    ("Kink", "Piega"),
    ("Join", "Unisci"),
    ("Isocircle", "Isocerchio"),
    ("Intersection", "Intersezione"),
    ("Insertion point", "punto di Inserimento"),
    ("Insert", "Inserisci"),
    ("Inscribed in circle", "Inscritto nel cerchio"),
    ("Circumscribed about circle", "Circoscritto al cerchio"),
    ("Height", "Altezza"),
    ("Halfwidth", "Mezza-larghezza"),
    ("Go", "Vai"),
    ("Frames", "Cornici"),
    ("Fillet", "Raccordo"),
    ("Chamfer", "CIma"),
    ("File", "File"),
    ("Extents", "Estensioni"),
    ("Extension", "Estensione"),
    ("Center extents", "Centra estensioni"),
    ("Extend", "Estendi"),
    ("Explode", "Esplodi"),
    ("Except current", "Tranne il corrente"),
    ("Exactly", "Esattamente"),
    ("At least", "Almeno"),
    ("Erase", "Cancella"),
    ("Endpoint", "Punto finale"),
    ("End", "Fine"),
    ("BEgin", "Inizio"),
    ("Elevation", "Elevazione"),
    ("Elevate order", "Eleva ordine"),
    ("Edit", "Modifica"),
    ("Edge", "SPigolo"),
    ("Done", "Fatto"),
    ("Direction", "DIrezione"),
    ("Dimstyle", "STile quota"),
    ("Detach", "Distacca"),
    ("Attach", "Attacca"),
    ("Bind", "Unisci"),
    ("Description", "Descrizione"),
    ("Degree", "Grado"),
    ("DElta", "DElta"),
    ("Create", "Crea"),
    ("Corner", "Angolo"),
    ("Continuous", "Continuo"),
    ("CONtinuity", "CONtinuità"),
    ("Combine", "COmbina"),
    ("Clear overrides", "annulla Modifiche locali"),
    ("Change", "Cambia"),
    ("Calligraphy", "Calligrafia"),
    ("CW", "orario"),
    ("CCW", "aNtiorario"),
    ("CV", "VC"),
    ("Break", "Spezza"),
    ("Bottom", "Basso"),
    ("Both", "Entrambi"),
    ("Bisect", "Bisettrice"),
    ("Before", "Prima"),
    ("After", "Dopo"),
    ("Baseline", "Linea di base"),
    ("Axis of rotation", "Asse di rotazione"),
    ("Axis endpoint", "punto finale dell'Asse"),
    ("Array", "Serie"),
    ("Area", "Area"),
    ("ARea", "ARea"),
    ("Annotative", "Annotativo"),
    ("Angular", "Angolare"),
    ("Ang", "ANgolare"),
    ("Align", "Allinea"),
    ("LType", "Tipo di linea"),
    ("Crossing", "Interseca"),
    ("Fence", "INTercetta"),
    ("Project", "Proiezione"),
    ("eRase", "Elimina"),
    ("cuTting edges", "Limiti di taglio"),
    ("Boundary edges", "Limiti"),
    ("Discard", "Scarta"),
    ("ON", "ON"),
    ("OFF", "OFF"),
    ("picK internal point", "punto Interno"),
    ("picK points", "punto Interno"),
    ("Select objects", "Selezione oggetti"),
    ("ALigned", "ALlineata"),
    ("ANgular", "ANgolare"),
    ("Alignment", "aLlineamento"),
    ("Arc length", "lunghezza Arco"),
    ("Borders", "Bordi"),
    ("Bottom left", "basso Sinistra"),
    ("bottom Right", "basso Destra"),
    ("Top left", "Alto sinistra"),
    ("top riGht", "alto destRa"),
    ("Constant", "Costante"),
    ("Default", "Predefinito"),
    ("Fill", "Riempimento"),
    ("Freehand", "Mano libera"),
    ("Freeze", "Congela"),
    ("Hatch", "Tratteggio"),
    ("Invisible", "Invisibile"),
    ("LInear", "LIneare"),
    ("Layer name", "Nome layer"),
    ("Linetype", "Tipo di linea"),
    ("Ltype", "Tipo di linea"),
    ("Lineweight", "SPessore di linea"),
    ("LWeight", "SPessore di linea"),
    ("Margins", "Margini"),
    ("Newfrz", "Nuovo congelato"),
    ("Vpvisdflt", "Visibilità predefinita"),
    ("Objects", "Oggetti"),
    ("Paper", "Foglio"),
    ("Precision", "precisiOne"),
    ("Prompt", "RIchiesta"),
    ("Rename", "Rinomina"),
    ("SAveas", "SAlva con nome"),
    ("Select point", "Seleziona punto"),
    ("State", "STato"),
    ("stAte", "STato"),
    ("Sync", "Sincronizza"),
    ("Tag", "Etichetta"),
    ("Template", "Modello"),
    ("Textstyle", "Stile di testo"),
    ("Thaw", "Scongela"),
    ("Use current", "Usa corrente"),
    ("moveDown", "sposta Giù"),
    ("moveUp", "sposta Su"),
    ("fOrmat", "Formato"),
    ("oRigin", "oRigine"),
    ("Origin", "oRigine"),
    ("Perpendicular", "Perpendicolare"),
    ("PArallel", "PArallelo"),
    ("SMooth", "LEvigato"),
    ("Coincident", "Coincidente"),
    ("CONcentric", "CONcentrico"),
    ("COLlinear", "COLlineare"),
    ("Symmetric", "Simmetrico"),
    ("Equal", "Uguale"),
    ("Fix", "Fisso"),
    ("POsition", "POsizione"),
    ("COncentricity", "COncentricità"),
    ("SYmmetry", "SImmetria"),
    ("PArallelism", "PArallelismo"),
    ("PErpendicularity", "PErpendicolarità"),
    ("ANgularity", "ANgolarità"),
    ("CYlindricity", "CIlindricità"),
    ("Flatness", "PLanarità"),
    ("CIrcularity", "CIRcolarità"),
    ("STraightness", "REttilineità"),
    ("SUrface", "SUperficie"),
    ("LIne", "LInea"),
    ("Runout", "Oscillazione"),
    ("TOtal", "TOtale"),
    ("Make", "Crea"),
    ("TRansparency", "TRasparenza"),
    ("MATerial", "MATeriale"),
    ("LOck", "Blocca"),
    ("Unlock", "SBlocca"),
    ("rEconcile", "RIConcilia"),
    ("Disassociate", "Dissocia"),
    ("Properties", "Proprietà"),
    ("recreate Boundary", "ricrea Contorno"),
    ("ASsociate", "ASsocia"),
    ("separate Hatches", "separa Tratteggi"),
    ("add Point", "aggiungi pUnto"),
    ("add Object", "aggiungi Oggetto"),
    ("remove Boundary", "rimuovi contorNo"),
];

/// Selection modes typed at "Select objects" → the English mode.
const SELEZIONE: &[(&[&str], &str)] = &[
    (&["f", "finestra"], "w"),
    (&["i", "interseca"], "c"),
    (&["int", "intercetta"], "f"),
    (&["fp", "fpoligono"], "wp"),
    (&["ip", "ipoligono"], "cp"),
    (&["q", "riquadro"], "box"),
    (&["g", "gruppo"], "g"),
    (&["tu", "tutto"], "all"),
    (&["u", "ultimo"], "l"),
    (&["p", "precedente"], "p"),
    (&["si", "singolo"], "si"),
    (&["m", "multiplo"], "m"),
    (&["au", "auto"], "au"),
];

/// The English selection mode an Italian one stands for.
pub fn selection_mode(typed: &str) -> Option<&'static str> {
    let t = plain(typed.trim());
    SELEZIONE.iter().find(|(names, _)| names.contains(&t.as_str())).map(|(_, en)| *en)
}

/// Lower case without accents, so `si` answers `Sì`.
fn plain(s: &str) -> String {
    s.chars()
        .flat_map(char::to_lowercase)
        .map(|c| match c {
            'à' | 'á' => 'a',
            'è' | 'é' => 'e',
            'ì' | 'í' => 'i',
            'ò' | 'ó' => 'o',
            'ù' | 'ú' => 'u',
            c => c,
        })
        .collect()
}

/// The letters that choose an option: its capitals and digits, or its first letter.
fn shortcut(word: &str) -> String {
    let caps: String = word.chars().filter(|c| c.is_uppercase() || c.is_ascii_digit()).collect();
    if caps.is_empty() { plain(&word.chars().take(1).collect::<String>()) } else { plain(&caps) }
}

/// `word` with its first `n` letters in capitals and the rest in lower case.
fn capitals(word: &str, n: usize) -> String {
    let mut left = n;
    word.chars()
        .flat_map(char::to_lowercase)
        .map(|c| {
            if left > 0 && c.is_alphabetic() {
                left -= 1;
                c.to_uppercase().next().unwrap_or(c)
            } else {
                c
            }
        })
        .collect()
}

/// The Italian options shown for a prompt's `keywords`, in the same order. Two options of one
/// prompt never answer to the same letters: the later one takes more of its own.
pub fn localized(keywords: &[String]) -> Vec<String> {
    let mut taken: Vec<String> = Vec::with_capacity(keywords.len());
    let mut out = Vec::with_capacity(keywords.len());
    for k in keywords {
        let it = PAROLE.iter().find(|(en, _)| en == k).map_or(k.as_str(), |(_, it)| *it);
        let mut word = it.to_string();
        if taken.contains(&shortcut(&word)) {
            let free = (1..=it.chars().count().min(32)).map(|n| capitals(it, n)).find(|w| !taken.contains(&shortcut(w)));
            word = free.unwrap_or_else(|| k.clone());
        }
        taken.push(shortcut(&word));
        out.push(word);
    }
    out
}

/// The (English) option of `keywords` that `typed` chooses by its Italian name: the whole option
/// or its capitals, then the beginning of one.
pub fn match_keyword(keywords: &[String], typed: &str) -> Option<String> {
    let t = plain(typed.trim());
    if t.is_empty() {
        return None;
    }
    let words: Vec<(String, String)> = localized(keywords).iter().map(|w| (plain(w), shortcut(w))).collect();
    let i = words.iter().position(|(w, s)| t == *w || t == *s).or_else(|| words.iter().position(|(w, s)| t.len() >= s.len() && w.starts_with(&t)))?;
    keywords.get(i).cloned()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Session, prompt::Accept, prompt::Prompt};

    fn kw(k: &[&str]) -> Vec<String> {
        k.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn opzioni_di_linea_e_polilinea() {
        assert_eq!(localized(&kw(&["Close", "Undo"])), ["Chiudi", "ANnulla"]);
        let pl = kw(&["Arc", "Close", "Halfwidth", "Length", "Undo", "Width"]);
        assert_eq!(localized(&pl), ["Arco", "Chiudi", "Mezza-larghezza", "LUnghezza", "ANnulla", "LArghezza"]);
        for (typed, en) in [("a", "Arc"), ("an", "Undo"), ("annulla", "Undo"), ("LA", "Width"), ("lu", "Length"), ("c", "Close"), ("m", "Halfwidth")]
        {
            assert_eq!(match_keyword(&pl, typed).as_deref(), Some(en), "{typed}");
        }
        assert_eq!(match_keyword(&kw(&["Yes", "No"]), "si").as_deref(), Some("Yes"));
        assert_eq!(match_keyword(&pl, "zz"), None);
        assert_eq!(match_keyword(&pl, ""), None);
    }

    #[test]
    fn mai_due_opzioni_con_le_stesse_lettere() {
        // Every pair of options, whichever prompt offers them together.
        for (a, _) in PAROLE {
            for (b, _) in PAROLE {
                if a == b {
                    continue;
                }
                let w = localized(&kw(&[a, b]));
                assert_ne!(shortcut(&w[0]), shortcut(&w[1]), "{a}/{b}: {w:?}");
            }
        }
    }

    #[test]
    fn digitate_in_italiano_nei_comandi() {
        let mut s = Session::new();
        s.italian = true;
        s.cmdline("linea 0,0 10,0 10,10 c").unwrap();
        assert!(s.running.is_none(), "C (Chiudi) ends LINE");
        assert_eq!(s.doc().unwrap().model.iter().count(), 3);
        // The English option, with its underscore, and the Italian selection modes.
        s.cmdline("_line 0,0 5,0 5,5 _c").unwrap();
        assert_eq!(s.doc().unwrap().model.iter().count(), 6);
        s.cmdline("cancella tutto ").unwrap();
        assert_eq!(s.doc().unwrap().model.iter().count(), 0);
        // AN takes back the last segment.
        s.cmdline("linea 0,0 10,0 10,10 an ").unwrap();
        assert_eq!(s.doc().unwrap().model.iter().count(), 1);
    }

    #[test]
    fn la_cronologia_riporta_richieste_e_risposte() {
        let mut s = Session::new();
        s.cmdline("line 0,0 10,0 ").unwrap();
        assert!(!s.log.iter().any(|l| l.contains("Specify")), "only in the Italian edition");
        s.italian = true;
        s.cmdline("linea 0,0 10,0 ").unwrap();
        assert!(s.log.iter().any(|l| l == "Specify first point: 0,0"), "{:?}", s.log);
        assert!(s.log.iter().any(|l| l.starts_with("Specify next point") && l.ends_with(": 10,0")), "{:?}", s.log);
        assert_eq!(s.recent_commands(1), ["line"]);
    }

    #[test]
    fn valori_ostili() {
        let p = Prompt::new("x", Accept::TEXT).kw(&["", "Close"]);
        for t in ["", " ", "\u{0}", "è", "🙂", &"a".repeat(5000)] {
            let _ = match_keyword(&p.keywords, t);
            let _ = selection_mode(t);
        }
        assert_eq!(localized(&p.keywords).len(), 2);
    }
}
