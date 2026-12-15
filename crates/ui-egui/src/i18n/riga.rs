//! The command line in Italian: the prompts, their options and the history lines, translated when
//! they are shown (the engine's log stays English: scripts, the control channel and Recent
//! Commands read it). `it_cmdline.tsv` holds the texts; `{}` in a row stands for any text.

use std::cell::RefCell;
use std::collections::HashMap;
use std::sync::OnceLock;

use cadcraft_engine::cmd::{italiano, parole};

const SOURCE: &str = include_str!("it_cmdline.tsv");
/// Longer lines (a pasted text, a LISP dump) are shown as they are.
const MAX_LINE: usize = 600;
/// Translations kept for the lines on show.
const CACHE: usize = 2000;

struct Template {
    /// The English text between the `{}`.
    parts: Vec<&'static str>,
    italian: &'static str,
}

struct Texts {
    exact: HashMap<&'static str, &'static str>,
    templates: Vec<Template>,
}

fn texts() -> &'static Texts {
    static TEXTS: OnceLock<Texts> = OnceLock::new();
    TEXTS.get_or_init(|| {
        let mut exact = HashMap::new();
        let mut templates = Vec::new();
        for (en, it) in SOURCE.lines().filter(|l| !l.starts_with('#')).filter_map(|l| l.split_once('\t')) {
            if en.contains("{}") {
                templates.push(Template { parts: en.split("{}").collect(), italian: it });
            } else {
                exact.insert(en, it);
            }
        }
        // The most specific row first ("{} found, {} total" before "{} found").
        templates.sort_by_key(|t| std::cmp::Reverse(t.parts.iter().map(|p| p.len()).sum::<usize>()));
        Texts { exact, templates }
    })
}

/// The texts `parts` leaves out of `line`, when it has that form.
fn captures<'a>(parts: &[&str], line: &'a str) -> Option<Vec<&'a str>> {
    let (first, rest) = parts.split_first()?;
    let (last, middle) = rest.split_last()?;
    let mut tail = line.strip_prefix(first)?;
    let mut out = Vec::with_capacity(rest.len());
    for part in middle {
        // Two `{}` in a row (a plural ending): the first takes everything.
        let at = if part.is_empty() { tail.len() } else { tail.find(part)? };
        out.push(tail.get(..at)?);
        tail = tail.get(at + part.len()..)?;
    }
    out.push(tail.strip_suffix(last)?);
    Some(out)
}

/// `italian` with its `{}` (in order) and `{0}`, `{1}`… filled in.
fn fill(italian: &str, values: &[&str]) -> String {
    let mut out = String::with_capacity(italian.len() + 16);
    let (mut rest, mut next) = (italian, 0usize);
    while let Some((before, tail)) = rest.split_once('{') {
        out.push_str(before);
        let Some((key, after)) = tail.split_once('}') else {
            out.push('{');
            rest = tail;
            break;
        };
        let i = key.parse().unwrap_or_else(|_| {
            next += 1;
            next - 1
        });
        out.push_str(values.get(i).copied().unwrap_or_default());
        rest = after;
    }
    out.push_str(rest);
    out
}

/// One whole text: a row of the command line's catalog or of the interface's.
fn text(s: &str) -> Option<String> {
    if let Some(it) = texts().exact.get(s) {
        return Some((*it).to_string());
    }
    let it = super::tr("it", s);
    if it != s {
        return Some(it.to_string());
    }
    texts().templates.iter().find_map(|t| captures(&t.parts, s).map(|v| fill(t.italian, &v)))
}

/// What a prompt proposes between `< >`: one of its options, or a phrase.
fn default(d: &str, keywords: &[String], italian: &[String]) -> String {
    if let Some(i) = keywords.iter().position(|k| k.eq_ignore_ascii_case(d))
        && let Some(w) = italian.get(i)
    {
        return w.clone();
    }
    match d {
        "exit" | "eXit" | "Exit" => "esci".into(),
        "real time" => "tempo reale".into(),
        "select all" => "seleziona tutto".into(),
        "Offset" => "Offset".into(),
        "use first point as displacement" => "usa il primo punto come spostamento".into(),
        "edit the hot grips" => "modifica i grip selezionati".into(),
        "Yes" => "Sì".into(),
        _ => super::tr("it", d).to_string(),
    }
}

/// A prompt's message, with a `<…>` written into it ("Specify a point on the spline <exit>").
fn message(m: &str) -> Option<String> {
    text(m).or_else(|| {
        let (head, d) = m.strip_suffix('>')?.rsplit_once(" <")?;
        let (head, or) = head.strip_suffix(" or").map_or((head, ""), |h| (h, " o"));
        Some(format!("{}{or} <{}>", text(head)?, default(d, &[], &[])))
    })
}

/// A prompt as the history keeps it: `message [or] [A/B] <default>: answer`.
fn prompt(line: &str) -> Option<String> {
    // The end of the prompt is the first `:` after its options and default.
    let from = line.find(']').unwrap_or(0);
    let colon = from + line.get(from..)?.find(':')?;
    let (head, answer) = (line.get(..colon)?, line.get(colon + 1..)?);
    let (head, def) = match head.strip_suffix('>').and_then(|h| h.rsplit_once(" <")) {
        Some((h, d)) if text(head).is_none() => (h, Some(d)),
        _ => (head, None),
    };
    let (head, options) = match head.strip_suffix(']').and_then(|h| h.rsplit_once('[')) {
        Some((h, o)) => (h.trim_end(), Some(o)),
        None => (head, None),
    };
    let (head, or) = match head.strip_suffix(" or") {
        Some(h) if options.is_some() => (h, " o"),
        _ => (head, ""),
    };
    let mut out = message(head)?;
    let keywords: Vec<String> = options.map(|o| o.split('/').map(str::to_string).collect()).unwrap_or_default();
    let italian = parole::localized(&keywords);
    if options.is_some() {
        out.push_str(&format!("{or} [{}]", italian.join("/")));
    }
    if let Some(d) = def {
        out.push_str(&format!(" <{}>", default(d, &keywords, &italian)));
    }
    // An option answered as a click sends it: its Italian name.
    let a = answer.trim();
    let answer = keywords.iter().position(|k| k == a).and_then(|i| italian.get(i)).map_or(answer.to_string(), |w| format!(" {w}"));
    Some(format!("{out}:{answer}"))
}

/// The name a command shows under: its Italian one in capitals, else as it is.
pub fn command_name(id: &str) -> String {
    italiano::name_of(&id.to_ascii_lowercase()).map_or_else(|| id.to_string(), str::to_uppercase)
}

/// [`command_name`] in the Italian interface, the id in capitals elsewhere.
pub fn command_name_shown(id: &str) -> String {
    if italian() { command_name(&id.to_ascii_uppercase()) } else { id.to_ascii_uppercase() }
}

fn translate(line: &str) -> Option<String> {
    if let Some(id) = line.strip_prefix("Command: ") {
        return Some(format!("Comando: {}", command_name(id)));
    }
    if let Some(rest) = line.strip_prefix(">>") {
        return Some(format!(">>{}", prompt(rest).or_else(|| text(rest)).unwrap_or_else(|| command_name(rest))));
    }
    let body = line.trim_start();
    let indent = line.get(..line.len() - body.len())?;
    let it = texts().exact.get(body).map(|s| (*s).to_string()).or_else(|| prompt(body)).or_else(|| text(body))?;
    Some(format!("{indent}{it}"))
}

fn italian() -> bool {
    super::CURRENT.get() == "it"
}

/// A line of the command history as shown.
pub fn history(line: &str) -> String {
    if !italian() || line.is_empty() || line.len() > MAX_LINE {
        return line.to_string();
    }
    thread_local! {
        static SHOWN: RefCell<HashMap<String, String>> = RefCell::new(HashMap::new());
    }
    SHOWN.with_borrow_mut(|c| {
        if let Some(s) = c.get(line) {
            return s.clone();
        }
        if c.len() >= CACHE {
            c.clear();
        }
        let s = translate(line).unwrap_or_else(|| line.to_string());
        c.insert(line.to_string(), s.clone());
        s
    })
}

/// A prompt's message as shown at the command line and beside the cursor.
pub fn prompt_message(m: &str) -> String {
    if !italian() {
        return super::t(m).to_string();
    }
    message(m).unwrap_or_else(|| m.to_string())
}

/// A prompt's options as shown, in the same order.
pub fn options(keywords: &[String]) -> Vec<String> {
    if italian() { parole::localized(keywords) } else { keywords.to_vec() }
}

/// The value a prompt proposes, as shown.
pub fn prompt_default(d: &str, keywords: &[String]) -> String {
    if italian() { default(d, keywords, &parole::localized(keywords)) } else { d.to_string() }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn it(line: &str) -> String {
        super::super::with_language("it", || history(line))
    }

    #[test]
    fn la_cronologia_si_legge_in_italiano() {
        for (en, want) in [
            ("Command: LINE", "Comando: LINEA"),
            ("Command: MYLISP", "Comando: MYLISP"),
            ("Specify first point: 0,0", "Specificare il primo punto: 0,0"),
            ("Specify next point or [Close/Undo]: 10,10", "Specificare il punto successivo o [Chiudi/ANnulla]: 10,10"),
            ("Specify next point or [Close/Undo]: Close", "Specificare il punto successivo o [Chiudi/ANnulla]: Chiudi"),
            ("Erase source objects? [Yes/No] <No>:", "Cancellare gli oggetti di origine? [Sì/No] <No>:"),
            ("Specify first point or [Undo] <real time>: e", "Specificare il primo punto o [ANnulla] <tempo reale>: e"),
            ("3 found, 7 total", "3 trovati, 7 in totale"),
            ("Current line-width is 0.0000", "La larghezza di linea corrente è 0.0000"),
            ("2 attributes changed.", "2 attributi modificati."),
            ("una riga qualsiasi: 1", "una riga qualsiasi: 1"),
        ] {
            assert_eq!(it(en), want);
        }
        assert_eq!(history("Command: LINE"), "Command: LINE", "English stays English");
    }

    #[test]
    fn righe_del_catalogo_ben_formate() {
        let mut seen = std::collections::HashSet::new();
        for l in SOURCE.lines().filter(|l| !l.starts_with('#')) {
            let cols: Vec<&str> = l.split('\t').collect();
            assert_eq!(cols.len(), 2, "{l}");
            assert!(seen.insert(cols[0]), "twice: {l}");
            assert!(cols.iter().all(|c| !c.trim().is_empty()), "{l}");
            assert!(cols[1].contains("{0}") || cols[0].matches("{}").count() == cols[1].matches("{}").count(), "{l}");
        }
    }

    #[test]
    fn righe_ostili() {
        for l in ["", ":", "[", "]", "]:", "<>:", "a <b", "{}{}", "Command: ", ">>", "🙂[è/]: ì", " [/]: ", "Block \"", &"x".repeat(5000)] {
            let _ = it(l);
            super::super::with_language("it", || prompt_message(l));
        }
    }
}
