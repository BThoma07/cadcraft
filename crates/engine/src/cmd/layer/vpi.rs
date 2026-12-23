//! LAYVPI: freezes the layers of the selected objects in every layout viewport except the current
//! one, so they show only in the viewport being worked in. It works inside a viewport (MSPACE);
//! `viewports` says whether the other viewports of this layout or of every layout are frozen.

use cadcraft_doc::{EntityKind, Space};
use serde_json::{Value, json};

use super::super::*;
use crate::{Result, Session};

/// Most viewports changed in one call (a hostile drawing cannot make it loop for ever).
const MAX_VIEWPORTS: usize = 10_000;

pub(super) fn run_layvpi(s: &mut Session, p: &Value) -> Result<Value> {
    let cmd = "layvpi";
    let all = match str_param(p, "viewports").map(str::to_ascii_lowercase).as_deref() {
        None | Some("layout") | Some("current") => false,
        Some("all") => true,
        Some(_) => return Err(bad(cmd, "`viewports` is \"layout\" or \"all\"")),
    };
    let Some((current, _)) = s.state()?.active_viewport() else {
        return Err(bad(cmd, "LAYVPI works inside a layout viewport: double-click in a viewport first"));
    };
    let layers = super::obj_layers(s, p)?;
    if layers.is_empty() {
        return Err(bad(cmd, "select objects on the layers to isolate in the current viewport"));
    }
    let here = s.layout_space().layout().map(str::to_string);
    let d = s.doc()?;
    let mut others = Vec::new();
    for layout in &d.layouts {
        if !all && here.as_deref() != Some(layout.name.as_str()) {
            continue;
        }
        let Some(store) = d.space(&Space::Paper(layout.name.clone())) else { continue };
        for e in store.iter() {
            // Id 1 is the layout's own paper-space viewport, not one drawn on the sheet.
            if e.handle != current && matches!(&e.kind, EntityKind::Viewport(v) if v.id != 1) {
                others.push(e.handle);
            }
            if others.len() >= MAX_VIEWPORTS {
                break;
            }
        }
    }
    let d = s.doc_mut()?;
    for h in &others {
        d.modify_entity(*h, |e| {
            if let EntityKind::Viewport(v) = &mut e.kind {
                for l in &layers {
                    if !v.frozen_layers.iter().any(|x| x.eq_ignore_ascii_case(l)) {
                        v.frozen_layers.push(l.clone());
                    }
                }
            }
        })
        .map_err(|e| bad(cmd, e.to_string()))?;
    }
    s.set_selection(Vec::new());
    Ok(json!({
        "layers": layers,
        "viewports": others.len(),
        "message": format!("Layer(s) {} isolated in the current viewport.", layers.join(", ")),
    }))
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use crate::Session;

    /// A layout with three viewports, the first one entered (MSPACE), and a line on Walls.
    fn layout_with_viewports() -> (Session, Vec<String>, String) {
        let mut s = Session::new();
        s.execute("layer.new", &json!({ "name": "Walls", "current": true })).unwrap();
        s.execute("line", &json!({ "points": [[0, 0], [10, 0]] })).unwrap();
        let line = s.doc().unwrap().model.iter().last().map(|e| e.handle.hex()).unwrap();
        s.execute("layer.current", &json!({ "name": "0" })).unwrap();
        s.execute("layout.set", &json!({ "name": "Layout1" })).unwrap();
        let mut vps = Vec::new();
        for (a, b) in [([10, 10], [100, 80]), ([110, 10], [200, 80]), ([10, 90], [100, 160])] {
            let v = s.execute("mview", &json!({ "p1": a, "p2": b })).unwrap();
            vps.push(v["viewports"][0].as_str().unwrap().to_string());
        }
        s.execute("mspace", &json!({ "handle": vps[0] })).unwrap();
        (s, vps, line)
    }

    fn frozen(s: &Session, h: &str) -> Vec<String> {
        let h = cadcraft_doc::Handle::parse_hex(h).unwrap();
        match &s.doc().unwrap().entity(h).unwrap().kind {
            cadcraft_doc::EntityKind::Viewport(v) => v.frozen_layers.clone(),
            _ => Vec::new(),
        }
    }

    #[test]
    fn freezes_the_layer_in_the_other_viewports_only() {
        let (mut s, vps, line) = layout_with_viewports();
        let r = s.execute("layvpi", &json!({ "handles": [line] })).unwrap();
        assert_eq!(r["viewports"], 2);
        assert!(frozen(&s, &vps[0]).is_empty(), "the current viewport keeps the layer");
        assert_eq!(frozen(&s, &vps[1]), vec!["Walls".to_string()]);
        assert_eq!(frozen(&s, &vps[2]), vec!["Walls".to_string()]);
        // Twice freezes nothing new.
        s.execute("layvpi", &json!({ "handles": [line] })).unwrap();
        assert_eq!(frozen(&s, &vps[1]).len(), 1);
    }

    #[test]
    fn outside_a_viewport_or_with_bad_params_it_refuses_and_changes_nothing() {
        let (mut s, vps, line) = layout_with_viewports();
        assert!(s.execute("layvpi", &json!({ "handles": [line], "viewports": "everywhere" })).is_err());
        assert!(s.execute("layvpi", &json!({ "handles": [] })).is_err());
        assert!(s.execute("layvpi", &json!({ "handles": ["zz"], "viewports": 7 })).is_err());
        s.execute("pspace", &json!({})).unwrap();
        assert!(s.execute("layvpi", &json!({ "handles": [line] })).is_err());
        for v in &vps {
            assert!(frozen(&s, v).is_empty());
        }
    }
}
