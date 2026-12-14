//! LAYERP undoes layer setting changes one at a time (several levels), keeps new layers, and
//! LAYERPMODE turns the tracking off and on.

use cadcraft_engine::Session;
use serde_json::json;

fn layer_on(s: &Session, name: &str) -> bool {
    s.doc().unwrap().layer(name).unwrap().on
}

fn color_of(s: &Session, name: &str) -> String {
    format!("{:?}", s.doc().unwrap().layer(name).unwrap().color)
}

#[test]
fn layerp_steps_back_through_several_changes() {
    let mut s = Session::new();
    s.execute("layer.new", &json!({ "name": "A" })).unwrap();
    let red_before = color_of(&s, "A");
    s.execute("layer.set", &json!({ "name": "A", "color": 1 })).unwrap();
    s.execute("layer.set", &json!({ "name": "A", "on": false })).unwrap();
    s.execute("layer.current", &json!({ "name": "A" })).unwrap();
    assert_eq!(s.doc().unwrap().header.str("CLAYER", "0"), "A");

    s.execute("layerp", &json!({})).unwrap();
    assert_eq!(s.doc().unwrap().header.str("CLAYER", "0"), "0", "the current layer comes back first");
    assert!(!layer_on(&s, "A"));
    s.execute("layerp", &json!({})).unwrap();
    assert!(layer_on(&s, "A"), "then the layer is on again");
    assert_ne!(color_of(&s, "A"), red_before);
    s.execute("layerp", &json!({})).unwrap();
    assert_eq!(color_of(&s, "A"), red_before, "then its colour");
    assert!(s.doc().unwrap().layer("A").is_some(), "a new layer is never removed");
    let e = s.execute("layerp", &json!({})).unwrap_err().to_string();
    assert!(e.contains("Nothing to undo"), "{e}");
}

#[test]
fn layerpmode_off_stops_tracking() {
    let mut s = Session::new();
    s.execute("layer.new", &json!({ "name": "A" })).unwrap();
    s.execute("layer.set", &json!({ "name": "A", "on": false })).unwrap();
    s.script("LAYERPMODE\nOFF\n").unwrap();
    assert!(s.running.is_none());
    assert!(s.log.iter().any(|l| l == "LAYERP tracking is off."), "{:?}", s.log);
    s.execute("layer.set", &json!({ "name": "A", "on": true })).unwrap();
    assert!(s.execute("layerp", &json!({})).is_err(), "nothing remembered while off");
    s.execute("layerpmode", &json!({ "on": "ON" })).unwrap();
    s.execute("layer.set", &json!({ "name": "A", "on": false })).unwrap();
    s.execute("layerp", &json!({})).unwrap();
    assert!(layer_on(&s, "A"));
    for bad in [json!({ "on": 3 }), json!({ "on": "maybe" })] {
        assert!(s.execute("layerpmode", &bad).is_err());
    }
}

#[test]
fn old_single_snapshot_still_restores() {
    let mut s = Session::new();
    s.execute("layer.new", &json!({ "name": "A" })).unwrap();
    let mut off = s.doc().unwrap().layers.clone();
    for l in &mut off {
        l.on = false;
    }
    let snap = serde_json::to_string(&off).unwrap();
    s.doc_mut().unwrap().header.set_str("CADCRAFT_LAYERP", &snap);
    s.execute("layerp", &json!({})).unwrap();
    assert!(!layer_on(&s, "A"));
    // A hostile value is ignored, never a panic.
    s.doc_mut().unwrap().header.set_str("CADCRAFT_LAYERP", "{not json");
    assert!(s.execute("layerp", &json!({})).is_err());
}
