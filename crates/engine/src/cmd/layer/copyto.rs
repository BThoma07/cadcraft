//! COPYTOLAYER: copy objects onto another layer, optionally moving the copies.
//!
//! The JSON form (`copytolayer {handles?, layer, delta? | from, to}`) never prompts. Typed, it
//! asks for the objects to copy, then for an object on the destination layer (or its Name), makes
//! the copies on that layer and offers to move them: a base point and a second point, a
//! Displacement, or eXit to leave them in place. The whole command is one undo step.

use cadcraft_doc::Handle;
use cadcraft_geom::{Mat3, Vec2};
use serde_json::{Value, json};

use super::super::helpers::line;
use super::super::machines::{SelOutcome, SelectPhase};
use super::super::modify::transform_entities;
use super::super::{bad, point_param, str_param, targets};
use crate::{Accept, Drag, Input, Interactive, Prompt, Result, Session, Step};

/// Most objects one COPYTOLAYER copies.
const MAX_OBJECTS: usize = 100_000;

fn plural_objects(n: usize) -> String {
    if n == 1 { "1 object".to_string() } else { format!("{n} objects") }
}

/// The drawing's spelling of `name`, creating the layer when the drawing has none of that name.
/// Returns the name and whether it was created.
fn destination(s: &mut Session, name: &str) -> Result<(String, bool)> {
    let name = name.trim();
    if name.is_empty() {
        return Err(bad("copytolayer", "`layer` is required"));
    }
    if name.contains('|') {
        return Err(bad("copytolayer", format!("cannot copy to xref-dependent layer \"{name}\"")));
    }
    let d = s.doc_mut()?;
    if let Some(l) = d.layer(name) {
        return Ok((l.name.clone(), false));
    }
    d.ensure_layer(name);
    Ok((name.to_string(), true))
}

/// Copy `hs` onto `layer` (moved by `delta`) and return the copies.
fn copy_to(s: &mut Session, hs: &[Handle], layer: &str, delta: Vec2) -> Result<Vec<Handle>> {
    let copies = transform_entities(s, hs, &Mat3::translate(delta), true)?;
    let d = s.doc_mut()?;
    for h in &copies {
        d.modify_entity(*h, |e| e.common.layer = layer.to_string())?;
    }
    Ok(copies)
}

/// `copytolayer {handles?, layer, delta? | from, to}`: copies of the objects (the selection when
/// `handles` is absent) on `layer`, moved by `delta` (or `to - from`; none: in place).
pub(super) fn run_copytolayer(s: &mut Session, p: &Value) -> Result<Value> {
    let mut hs = targets(s, p)?;
    hs.truncate(MAX_OBJECTS);
    if hs.is_empty() {
        return Err(bad("copytolayer", "select the objects to copy"));
    }
    let layer = str_param(p, "layer").ok_or_else(|| bad("copytolayer", "`layer` is required"))?;
    let delta = match (point_param(p, "delta"), point_param(p, "from"), point_param(p, "to")) {
        (Some(d), _, _) => d,
        (None, Some(a), Some(b)) => b - a,
        _ => Vec2::new(0.0, 0.0),
    };
    if !(delta.x.is_finite() && delta.y.is_finite()) {
        return Err(bad("copytolayer", "the displacement must be finite"));
    }
    let (layer, created) = destination(s, layer)?;
    let copies = copy_to(s, &hs, &layer, delta)?;
    let mut msg = String::new();
    if created {
        msg.push_str(&format!("Layer \"{layer}\" created.\n"));
    }
    msg.push_str(&format!("{} copied and placed on layer \"{layer}\".", plural_objects(copies.len())));
    Ok(json!({
        "handles": copies.iter().map(|h| h.hex()).collect::<Vec<_>>(),
        "layer": layer,
        "created": created,
        "message": msg,
    }))
}

// ---------------- typed ----------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Stage {
    Select,
    Target,
    TargetName,
    Base,
    Second,
    Displacement,
}

/// A layer name (may contain spaces); numbers are names too.
const NAME: Accept = Accept { number: true, ..Accept::TEXT };

/// The COPYTOLAYER prompt sequence.
pub(super) struct CopyToLayer {
    stage: Stage,
    sel: SelectPhase,
    objs: Vec<Handle>,
    copies: Vec<Handle>,
    base: Vec2,
}

impl Default for CopyToLayer {
    fn default() -> Self {
        CopyToLayer { stage: Stage::Select, sel: SelectPhase::default(), objs: Vec::new(), copies: Vec::new(), base: Vec2::new(0.0, 0.0) }
    }
}

impl CopyToLayer {
    fn copy(&mut self, s: &mut Session, name: &str) -> Result<Step> {
        let name = name.trim();
        if name.contains('|') {
            s.echo(format!("Cannot copy to xref-dependent layer \"{name}\"."));
            return Ok(Step::Continue);
        }
        let (layer, created) = destination(s, name)?;
        if created {
            s.echo(format!("Layer \"{layer}\" created."));
        }
        self.copies = copy_to(s, &self.objs, &layer, Vec2::new(0.0, 0.0))?;
        s.echo(format!("{} copied and placed on layer \"{layer}\".", plural_objects(self.copies.len())));
        s.set_selection(Vec::new());
        self.stage = Stage::Base;
        Ok(Step::Continue)
    }

    fn shift(&self, s: &mut Session, d: Vec2) -> Result<Step> {
        if d.x.is_finite() && d.y.is_finite() && (d.x != 0.0 || d.y != 0.0) {
            transform_entities(s, &self.copies, &Mat3::translate(d), false)?;
        }
        Ok(Step::Done)
    }
}

impl Interactive for CopyToLayer {
    fn name(&self) -> &'static str {
        "COPYTOLAYER"
    }

    fn begin(&mut self, s: &mut Session) -> Result<Step> {
        self.sel = SelectPhase::begin(s);
        if self.sel.done {
            self.objs = self.sel.picked.clone();
            self.objs.truncate(MAX_OBJECTS);
            self.stage = Stage::Target;
        }
        Ok(Step::Continue)
    }

    fn prompt(&self, _s: &Session) -> Prompt {
        match self.stage {
            Stage::Select if self.sel.removing => self.sel.prompt(),
            Stage::Select => Prompt::new("Select objects to copy", Accept::SELECT),
            Stage::Target => Prompt::new("Select object on destination layer or", Accept::SELECT).kw(&["Name"]).default("Name"),
            Stage::TargetName => Prompt::new("Enter layer name", NAME),
            Stage::Base => Prompt::new("Specify base point or", Accept::POINT).kw(&["Displacement", "eXit"]).default("eXit"),
            Stage::Second => Prompt::new("Specify second point or <use first point as displacement>", Accept::POINT).base(self.base),
            Stage::Displacement => Prompt::new("Specify displacement", Accept::POINT).default("0,0"),
        }
    }

    fn input(&mut self, s: &mut Session, i: Input) -> Result<Step> {
        if matches!(i, Input::Cancel) {
            return Ok(Step::Cancel);
        }
        // Typed keywords reach "Select object" and point prompts as text.
        let i = match i {
            Input::Text(t) if matches!(self.stage, Stage::Target | Stage::Base) => match self.prompt(s).match_keyword(&t) {
                Some(k) => Input::Keyword(k),
                None => Input::Text(t),
            },
            other => other,
        };
        match self.stage {
            Stage::Select => match self.sel.feed(s, &i)? {
                SelOutcome::More => {}
                SelOutcome::Empty => return Ok(Step::Done),
                SelOutcome::Done(hs) => {
                    self.objs = hs;
                    self.objs.truncate(MAX_OBJECTS);
                    self.stage = Stage::Target;
                }
            },
            Stage::Target => match i {
                Input::Pick(hs) => {
                    let layer = s.doc()?.entity(hs.first().copied().unwrap_or(Handle(0))).map(|e| e.common.layer.clone());
                    match layer {
                        Some(l) => return self.copy(s, &l),
                        None => s.echo("0 found"),
                    }
                }
                Input::Keyword(k) if k == "Name" => self.stage = Stage::TargetName,
                Input::Enter => self.stage = Stage::TargetName,
                Input::Text(_) | Input::Keyword(_) => s.echo("*Invalid selection*"),
                _ => {}
            },
            Stage::TargetName => match i {
                Input::Text(t) | Input::Keyword(t) if !t.trim().is_empty() => return self.copy(s, &t),
                Input::Enter | Input::Text(_) | Input::Keyword(_) => self.stage = Stage::Target,
                _ => {}
            },
            Stage::Base => match i {
                Input::Point(p) => {
                    self.base = p;
                    self.stage = Stage::Second;
                }
                Input::Keyword(k) if k == "Displacement" => self.stage = Stage::Displacement,
                Input::Keyword(_) | Input::Enter => return Ok(Step::Done),
                Input::Text(_) => s.echo("Point or option keyword required."),
                _ => {}
            },
            Stage::Second => match i {
                Input::Point(p) => return self.shift(s, p - self.base),
                // Enter: the base point itself is the displacement.
                Input::Enter => return self.shift(s, self.base),
                Input::Text(_) | Input::Keyword(_) => s.echo("Requires a point."),
                _ => {}
            },
            Stage::Displacement => match i {
                Input::Point(p) => return self.shift(s, p),
                Input::Enter => return Ok(Step::Done),
                Input::Text(_) | Input::Keyword(_) => s.echo("Requires a point."),
                _ => {}
            },
        }
        Ok(Step::Continue)
    }

    fn drag(&self, _s: &Session, c: Vec2) -> Option<Drag> {
        if self.stage != Stage::Second || self.copies.is_empty() {
            return None;
        }
        Some(Drag { handles: self.copies.clone(), matrix: Mat3::translate(c - self.base), extra: vec![line(self.base, c)], clipboard: false })
    }
}

#[cfg(test)]
mod tests {
    use cadcraft_doc::{EntityKind, Handle};
    use serde_json::json;

    use crate::{Input, Session};

    fn session_with_line() -> (Session, Handle) {
        let mut s = Session::new();
        s.execute("line", &json!({ "points": [[0, 0], [10, 0]] })).unwrap();
        let h = s.doc().unwrap().model.iter().next().unwrap().handle;
        (s, h)
    }

    fn line_ends(s: &Session, h: Handle) -> Option<(f64, f64, f64, f64)> {
        let d = s.doc().ok()?;
        match &d.entity(h)?.kind {
            EntityKind::Line(l) => Some((l.a.x, l.a.y, l.b.x, l.b.y)),
            _ => None,
        }
    }

    #[test]
    fn json_copies_onto_layer_and_moves() {
        let (mut s, h) = session_with_line();
        let r = s.execute("copytolayer", &json!({ "handles": [h.hex()], "layer": "Copie", "delta": [5, 5] })).expect("copytolayer");
        assert_eq!(r["created"], json!(true));
        let copy = r["handles"][0].as_str().and_then(Handle::parse_hex).expect("copy handle");
        let d = s.doc().expect("doc");
        assert_eq!(d.entity(copy).expect("copy").common.layer, "Copie");
        assert_ne!(d.entity(h).expect("original").common.layer, "Copie");
        assert_eq!(line_ends(&s, copy), Some((5.0, 5.0, 15.0, 5.0)));
        assert_eq!(line_ends(&s, h), Some((0.0, 0.0, 10.0, 0.0)));
    }

    #[test]
    fn json_rejects_hostile_params() {
        let (mut s, h) = session_with_line();
        for p in [
            json!({}),
            json!({ "handles": [h.hex()] }),
            json!({ "handles": [h.hex()], "layer": "" }),
            json!({ "handles": [h.hex()], "layer": "x|y" }),
            json!({ "handles": [h.hex()], "layer": 7 }),
            json!({ "handles": ["zz"], "layer": "A" }),
            json!({ "handles": [h.hex()], "layer": "A", "delta": [1e308, 1e308] }),
        ] {
            let _ = s.execute("copytolayer", &p);
        }
    }

    #[test]
    fn typed_copies_by_name_then_moves() {
        let (mut s, h) = session_with_line();
        s.set_selection(Vec::new());
        s.start("copytolayer").expect("start");
        let send = |s: &mut Session, i: Input| {
            let _ = s.input(i);
        };
        send(&mut s, Input::Pick(vec![h]));
        send(&mut s, Input::Enter);
        send(&mut s, Input::Text("N".into()));
        send(&mut s, Input::Text("Destinazione".into()));
        send(&mut s, Input::Point(cadcraft_geom::Vec2::new(0.0, 0.0)));
        send(&mut s, Input::Point(cadcraft_geom::Vec2::new(0.0, 20.0)));
        assert!(s.running.is_none(), "the command has ended");
        let d = s.doc().expect("doc");
        let copies: Vec<_> = d.model.iter().filter(|e| e.common.layer == "Destinazione").map(|e| e.handle).collect();
        assert_eq!(copies.len(), 1);
        assert_eq!(line_ends(&s, copies[0]), Some((0.0, 20.0, 10.0, 20.0)));
        assert_eq!(line_ends(&s, h), Some((0.0, 0.0, 10.0, 0.0)));
    }
}
