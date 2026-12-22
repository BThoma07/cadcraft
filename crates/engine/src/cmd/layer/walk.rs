//! LAYWALK: show only some layers for a while, to see what is on them.
//!
//! The JSON form never opens a dialog: `laywalk {layers: [names]}` shows those layers and turns
//! every other one off (the first call remembers how the layers were); `laywalk {end: true,
//! restore?: bool}` ends the walk, putting the layers back as they were unless `restore` is false;
//! `laywalk {}` tells whether a walk is going on and lists the layers. Walking is not an editing
//! step: it adds nothing to undo, and LAYERP doesn't record it.

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use super::super::bad;
use crate::{Result, Session};

/// Where the layers' state before the walk is kept (a drawing header string, JSON).
const KEY: &str = "CADCRAFT_LAYWALK";

/// Most layer names one call takes.
const MAX_NAMES: usize = 10_000;

#[derive(Serialize, Deserialize)]
struct Before {
    name: String,
    on: bool,
    frozen: bool,
}

fn saved(d: &cadcraft_doc::Drawing) -> Option<Vec<Before>> {
    let raw = d.header.str(KEY, "");
    if raw.is_empty() {
        return None;
    }
    serde_json::from_str(&raw).ok()
}

pub(super) fn run_laywalk(s: &mut Session, p: &Value) -> Result<Value> {
    if p.get("end").and_then(Value::as_bool) == Some(true) {
        let restore = p.get("restore").and_then(Value::as_bool).unwrap_or(true);
        let d = s.doc_mut()?;
        let walking = saved(d);
        if restore && let Some(before) = &walking {
            for b in before {
                if let Some(l) = d.layer_mut(&b.name) {
                    l.on = b.on;
                    l.frozen = b.frozen;
                }
            }
        }
        if walking.is_some() || !d.header.str(KEY, "").is_empty() {
            d.header.set_str(KEY, "");
        }
        s.touch();
        return Ok(json!({ "walking": false, "restored": restore && walking.is_some() }));
    }
    let Some(list) = p.get("layers") else {
        let d = s.doc()?;
        let names: Vec<&str> = d.layers.iter().map(|l| l.name.as_str()).collect();
        let shown: Vec<&str> = d.layers.iter().filter(|l| l.on && !l.frozen).map(|l| l.name.as_str()).collect();
        return Ok(json!({ "walking": saved(d).is_some(), "layers": names, "shown": shown }));
    };
    let wanted: Vec<&str> = match list {
        Value::Array(a) => a.iter().take(MAX_NAMES).filter_map(Value::as_str).map(str::trim).filter(|n| !n.is_empty()).collect(),
        Value::String(n) => vec![n.trim()],
        _ => return Err(bad("laywalk", "`layers` is a list of layer names")),
    };
    let d = s.doc_mut()?;
    let known: Vec<String> = d.layers.iter().filter(|l| wanted.iter().any(|w| w.eq_ignore_ascii_case(&l.name))).map(|l| l.name.clone()).collect();
    if known.is_empty() && !wanted.is_empty() {
        return Err(bad("laywalk", "none of the given layers exists"));
    }
    if saved(d).is_none() {
        let before: Vec<Before> = d.layers.iter().map(|l| Before { name: l.name.clone(), on: l.on, frozen: l.frozen }).collect();
        d.header.set_str(KEY, &serde_json::to_string(&before).unwrap_or_default());
    }
    let current = d.header.str("CLAYER", "0");
    for l in &mut d.layers {
        let show = known.iter().any(|k| k == &l.name);
        l.on = show;
        // The current layer can be off but never frozen; the others shown are thawed to be seen.
        if show || l.name.eq_ignore_ascii_case(&current) {
            l.frozen = false;
        }
    }
    s.touch();
    Ok(json!({ "walking": true, "shown": known }))
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use crate::Session;

    fn on(s: &Session, name: &str) -> bool {
        s.doc().ok().and_then(|d| d.layer(name)).is_some_and(|l| l.on && !l.frozen)
    }

    #[test]
    fn walk_shows_only_the_chosen_layers_and_restores_them() {
        let mut s = Session::new();
        for (name, frozen) in [("Muri", false), ("Porte", true), ("Testi", false)] {
            s.execute("layer.new", &json!({ "name": name })).unwrap();
            if frozen {
                s.execute("layer.set", &json!({ "name": name, "frozen": true })).unwrap();
            }
        }
        let undo = s.state().unwrap().undo.len();
        let r = s.execute("laywalk", &json!({ "layers": ["muri", "Porte"] })).unwrap();
        assert_eq!(r["shown"], json!(["Muri", "Porte"]));
        assert!(on(&s, "Muri") && on(&s, "Porte"));
        assert!(!on(&s, "Testi") && !on(&s, "0"));
        // A second choice still restores the state from before the walk.
        s.execute("laywalk", &json!({ "layers": ["Testi"] })).unwrap();
        assert!(on(&s, "Testi") && !on(&s, "Muri"));
        assert_eq!(s.execute("laywalk", &json!({})).unwrap()["walking"], true);
        assert_eq!(s.state().unwrap().undo.len(), undo, "walking adds no undo step");
        s.execute("laywalk", &json!({ "end": true })).unwrap();
        assert!(on(&s, "Muri") && on(&s, "Testi") && on(&s, "0"));
        assert!(s.doc().unwrap().layer("Porte").is_some_and(|l| l.frozen), "Porte is frozen again");
        assert_eq!(s.execute("laywalk", &json!({})).unwrap()["walking"], false);
    }

    #[test]
    fn walk_ended_without_restoring_keeps_what_is_shown() {
        let mut s = Session::new();
        s.execute("layer.new", &json!({ "name": "A" })).unwrap();
        s.execute("laywalk", &json!({ "layers": ["A"] })).unwrap();
        s.execute("laywalk", &json!({ "end": true, "restore": false })).unwrap();
        assert!(on(&s, "A") && !on(&s, "0"));
        // Ending again, or with nothing going on, is harmless.
        assert!(s.execute("laywalk", &json!({ "end": true })).is_ok());
        assert!(!on(&s, "0"));
    }

    #[test]
    fn hostile_laywalk_params_never_panic() {
        let mut s = Session::new();
        for p in [json!({ "layers": 5 }), json!({ "layers": ["nope"] }), json!({ "layers": [null, 3, ""] }), json!({ "end": "yes" }), json!(null)] {
            let _ = s.execute("laywalk", &p);
        }
        let many: Vec<String> = (0..20_000).map(|i| format!("L{i}")).collect();
        let _ = s.execute("laywalk", &json!({ "layers": many }));
        s.doc_mut().unwrap().header.set_str("CADCRAFT_LAYWALK", "{not json");
        assert!(s.execute("laywalk", &json!({ "end": true })).is_ok());
        assert!(s.execute("laywalk", &json!({ "layers": ["0"] })).is_ok());
    }
}
