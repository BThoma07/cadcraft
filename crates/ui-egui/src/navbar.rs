//! The navigation bar on the drawing area, under the ViewCube (NAVBAR in the reference
//! program): navigation wheel, Pan, Zoom (a split button whose arrow lists the zoom tools and
//! remembers the one chosen), Orbit and ShowMotion, and a small arrow at the foot with the
//! bar's own menu. The drawing is original; only the position and the set of tools follow the
//! reference program.
//!
//! Like the ViewCube, every part senses clicks *and* drags, so a click on the bar never also
//! picks or starts a selection window in the drawing. The tools start ordinary commands
//! (`pan`, `zoom.*`, `3dorbit`); tools CADCraft doesn't have yet say so on the command line.

use egui::{Color32, CursorIcon, Pos2, Rect, Sense, Stroke, pos2, vec2};
use serde_json::json;

use crate::CadApp;
use crate::icons::{self, Icon};
use crate::theme::Tokens;

/// The zoom tools of the Zoom button's list: command id and label.
pub const ZOOMS: &[(&str, &str)] = &[
    ("zoom.extents", "Zoom Extents"),
    ("zoom.window", "Zoom Window"),
    ("zoom.previous", "Zoom Previous"),
    ("zoom.realtime", "Zoom Realtime"),
    ("zoom.all", "Zoom All"),
    ("zoom.dynamic", "Zoom Dynamic"),
    ("zoom.object", "Zoom Object"),
    ("zoom.in", "Zoom In"),
    ("zoom.out", "Zoom Out"),
];

/// Shown by the tools CADCraft doesn't have yet.
pub const NO_WHEEL: &str = "Navigation wheels aren't available yet.";
pub const NO_SHOWMOTION: &str = "ShowMotion isn't available yet.";

const W: f32 = 30.0;
const ROW: f32 = 30.0;
/// The arrow strip under a split button.
const ARROW: f32 = 9.0;
const FOOT: f32 = 12.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tool {
    Wheel,
    Pan,
    Zoom,
    Orbit,
    ShowMotion,
}

pub const TOOLS: [Tool; 5] = [Tool::Wheel, Tool::Pan, Tool::Zoom, Tool::Orbit, Tool::ShowMotion];

impl Tool {
    fn split(self) -> bool {
        matches!(self, Tool::Zoom | Tool::Orbit)
    }
}

/// Where the bar and its buttons are on the canvas.
#[derive(Clone, Copy, Debug)]
pub struct Layout {
    pub bar: Rect,
    /// One rectangle per entry of [`TOOLS`] (with its arrow strip, for a split button).
    pub tools: [Rect; 5],
    /// The arrow at the foot of the bar (the bar's menu).
    pub foot: Rect,
}

impl Layout {
    pub fn new(canvas: Rect) -> Self {
        let cube = crate::viewcube::Layout::new(canvas);
        // Under the ViewCube's WCS menu, near the right edge of the drawing area.
        let left = canvas.right() - 12.0 - W;
        let top = cube.pill.bottom() + 16.0;
        let mut tools = [Rect::NOTHING; 5];
        let mut y = top + 3.0;
        for (slot, tool) in tools.iter_mut().zip(TOOLS) {
            let h = if tool.split() { ROW + ARROW } else { ROW };
            *slot = Rect::from_min_size(pos2(left, y), vec2(W, h));
            y += h;
        }
        let foot = Rect::from_min_size(pos2(left, y), vec2(W, FOOT));
        Layout { bar: Rect::from_min_max(pos2(left, top), pos2(left + W, foot.bottom() + 2.0)), tools, foot }
    }

    /// The button at `p`, and whether `p` is on its arrow strip.
    pub fn tool_at(&self, p: Pos2) -> Option<(Tool, bool)> {
        let i = self.tools.iter().position(|r| r.contains(p))?;
        let tool = *TOOLS.get(i)?;
        let r = self.tools.get(i)?;
        Some((tool, tool.split() && p.y > r.bottom() - ARROW))
    }
}

/// The current tool of the Zoom button (a known zoom command; Zoom Extents otherwise).
pub fn zoom_tool(app: &CadApp) -> &'static str {
    ZOOMS.iter().find(|z| z.0 == app.ui.navbar_zoom).map_or("zoom.extents", |z| z.0)
}

fn zoom_label(id: &str) -> &'static str {
    ZOOMS.iter().find(|z| z.0 == id).map_or("Zoom Extents", |z| z.1)
}

/// Paint the bar and handle the pointer.
pub fn show(app: &mut CadApp, ui: &mut egui::Ui, canvas: Rect) {
    let t = Tokens::get();
    let l = Layout::new(canvas);
    if !canvas.contains_rect(l.bar) {
        return; // A drawing area too small for the bar: the reference program hides it too.
    }
    let p = ui.painter_at(l.bar.expand(1.0));
    p.rect_filled(l.bar, 3.0, Color32::from_rgba_unmultiplied(0x3a, 0x41, 0x4c, 235));
    p.rect_stroke(l.bar, 3.0, Stroke::new(1.0, Color32::from_rgb(0x58, 0x60, 0x6c)), egui::StrokeKind::Inside);
    let ink = Color32::from_rgb(0xd4, 0xd8, 0xde);
    let mut run: Option<(&'static str, serde_json::Value)> = None;
    let mut start: Option<&'static str> = None;
    let mut echo: Option<&'static str> = None;
    let zoom = zoom_tool(app);

    // Under the buttons (registered first, so they are on top): the gaps between them still
    // belong to the bar, and a right-click anywhere on it offers Close.
    let bresp = ui.interact(l.bar, ui.id().with("navbar_bar"), Sense::click_and_drag());
    bresp.context_menu(|ui| {
        if ui.button(crate::tl!("Close")).clicked() {
            run = Some(("ui.toggle.navbar", json!({ "on": false })));
            ui.close();
        }
    });

    for (tool, r) in TOOLS.into_iter().zip(l.tools) {
        let (main, arrow) = if tool.split() {
            (Rect::from_min_max(r.min, pos2(r.right(), r.bottom() - ARROW)), Some(Rect::from_min_max(pos2(r.left(), r.bottom() - ARROW), r.max)))
        } else {
            (r, None)
        };
        let resp = ui.interact(main.shrink(1.0), ui.id().with(("navbar", tool as u8)), Sense::click_and_drag()).on_hover_cursor(CursorIcon::Default);
        if resp.hovered() {
            p.rect_filled(r.shrink(2.0), 2.0, t.control_hover);
        }
        let icon = Rect::from_center_size(main.center(), vec2(20.0, 20.0));
        let tip = match tool {
            Tool::Wheel => {
                paint_wheel(&p, icon, ink);
                crate::tl!("Full Navigation Wheel")
            }
            Tool::Pan => {
                icons::paint(&p, icon, Icon::Pan, false);
                crate::tl!("Pan")
            }
            Tool::Zoom => {
                icons::paint(&p, icon, if zoom == "zoom.window" { Icon::ZoomWindow } else { Icon::ZoomExtents }, false);
                crate::i18n::t(zoom_label(zoom))
            }
            Tool::Orbit => {
                icons::paint(&p, icon, Icon::Orbit, false);
                crate::tl!("Orbit")
            }
            Tool::ShowMotion => {
                paint_showmotion(&p, icon, ink);
                crate::tl!("ShowMotion")
            }
        };
        icons::describe_control(ui, &resp, tip, None, false);
        if resp.on_hover_text(tip).clicked() {
            match tool {
                Tool::Wheel => echo = Some(NO_WHEEL),
                Tool::Pan => start = Some("pan"),
                Tool::Zoom => start = Some(zoom),
                Tool::Orbit => start = Some("3dorbit"),
                Tool::ShowMotion => echo = Some(NO_SHOWMOTION),
            }
        }
        if let Some(ar) = arrow {
            let aresp = ui.interact(ar, ui.id().with(("navbar_arrow", tool as u8)), Sense::click_and_drag()).on_hover_cursor(CursorIcon::Default);
            if aresp.hovered() {
                p.rect_filled(ar.shrink2(vec2(2.0, 0.0)), 2.0, t.control_hover);
            }
            chevron(&p, ar.center(), ink);
            egui::Popup::menu(&aresp).show(|ui| match tool {
                Tool::Zoom => {
                    for (id, label) in ZOOMS {
                        if ui.radio(zoom == *id, crate::i18n::t(label)).clicked() {
                            run = Some(("ui.navbar.zoom", json!({ "tool": id })));
                            start = Some(*id);
                            ui.close();
                        }
                    }
                }
                _ => {
                    if ui.radio(true, crate::tl!("Orbit")).clicked() {
                        start = Some("3dorbit");
                        ui.close();
                    }
                }
            });
        }
    }

    // The foot: the bar's own menu (Close).
    let fresp = ui.interact(l.foot, ui.id().with("navbar_foot"), Sense::click_and_drag()).on_hover_cursor(CursorIcon::Default);
    if fresp.hovered() {
        p.rect_filled(l.foot.shrink2(vec2(2.0, 0.0)), 2.0, t.control_hover);
    }
    chevron(&p, l.foot.center(), ink);
    egui::Popup::menu(&fresp).show(|ui| {
        if ui.button(crate::tl!("Close")).clicked() {
            run = Some(("ui.toggle.navbar", json!({ "on": false })));
            ui.close();
        }
    });

    if let Some((id, params)) = run {
        let _ = app.run(id, params);
    }
    if let Some(msg) = echo {
        app.session.echo(crate::i18n::t(msg).to_string());
    }
    if let Some(id) = start {
        app.start(id);
    }
}

fn chevron(p: &egui::Painter, c: Pos2, ink: Color32) {
    p.line(vec![c + vec2(-3.0, -1.5), c + vec2(0.0, 1.5), c + vec2(3.0, -1.5)], Stroke::new(1.2, ink));
}

/// A wheel: a ring cut into four sectors around a small hub (original drawing).
fn paint_wheel(p: &egui::Painter, r: Rect, ink: Color32) {
    let c = r.center();
    let st = Stroke::new(1.3, ink);
    p.circle_stroke(c, 8.0, st);
    p.circle_stroke(c, 3.0, st);
    for (dx, dy) in [(1.0f32, 1.0f32), (1.0, -1.0), (-1.0, 1.0), (-1.0, -1.0)] {
        let d = vec2(dx, dy) * std::f32::consts::FRAC_1_SQRT_2;
        p.line_segment([c + d * 3.0, c + d * 8.0], st);
    }
    p.circle_filled(c + vec2(0.0, -5.5), 1.4, Color32::from_rgb(0x4a, 0x9a, 0xe0));
}

/// ShowMotion: a frame with a play mark (original drawing).
fn paint_showmotion(p: &egui::Painter, r: Rect, ink: Color32) {
    let f = Rect::from_center_size(r.center(), vec2(16.0, 12.0));
    p.rect_stroke(f, 1.5, Stroke::new(1.3, ink), egui::StrokeKind::Middle);
    let c = f.center();
    p.add(egui::Shape::convex_polygon(
        vec![c + vec2(-2.5, -3.5), c + vec2(4.0, 0.0), c + vec2(-2.5, 3.5)],
        Color32::from_rgb(0x4a, 0x9a, 0xe0),
        Stroke::NONE,
    ));
}

#[cfg(test)]
mod tests {
    use super::*;
    use cadcraft_engine::Session;

    fn frame(app: &mut CadApp, ctx: &egui::Context, events: Vec<egui::Event>) {
        let raw = egui::RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1400.0, 900.0))), events, ..Default::default() };
        let mut out = ctx.run_ui(raw, |ui| {
            app.logic(ui.ctx());
            app.ui(ui);
        });
        out.textures_delta.clear();
    }

    fn click(app: &mut CadApp, ctx: &egui::Context, at: Pos2) {
        let m = egui::Modifiers::default();
        let b = egui::PointerButton::Primary;
        frame(app, ctx, vec![egui::Event::PointerMoved(at)]);
        frame(app, ctx, vec![egui::Event::PointerButton { pos: at, button: b, pressed: true, modifiers: m }]);
        frame(app, ctx, vec![egui::Event::PointerButton { pos: at, button: b, pressed: false, modifiers: m }]);
        frame(app, ctx, Vec::new());
    }

    fn app_and_ctx() -> (CadApp, egui::Context) {
        let mut app = CadApp::new(Session::empty(), crate::Services::default());
        app.ui.in_window_menu = true;
        app.start("ui.sample");
        let ctx = egui::Context::default();
        frame(&mut app, &ctx, Vec::new());
        frame(&mut app, &ctx, Vec::new());
        (app, ctx)
    }

    fn view(app: &CadApp) -> (f64, f64, f64) {
        let v = app.session.state().map(|s| s.view()).unwrap_or_default();
        (v.center.x, v.center.y, v.height)
    }

    #[test]
    fn layout_sits_under_the_viewcube_and_finds_its_buttons() {
        let canvas = Rect::from_min_size(pos2(200.0, 80.0), vec2(1000.0, 800.0));
        let l = Layout::new(canvas);
        let cube = crate::viewcube::Layout::new(canvas);
        assert!(canvas.contains_rect(l.bar));
        assert!(l.bar.top() > cube.pill.bottom() && !l.bar.intersects(cube.bounds));
        for (i, tool) in TOOLS.into_iter().enumerate() {
            let r = l.tools[i];
            assert_eq!(l.tool_at(pos2(r.center().x, r.top() + 5.0)), Some((tool, false)));
            assert!(l.bar.contains_rect(r));
        }
        let zoom = l.tools[2];
        assert_eq!(l.tool_at(pos2(zoom.center().x, zoom.bottom() - 2.0)), Some((Tool::Zoom, true)));
        assert_eq!(l.tool_at(l.foot.center()), None);
    }

    #[test]
    fn clicks_reach_the_bar_not_the_drawing() {
        let (mut app, ctx) = app_and_ctx();
        let canvas = app.canvas.rect.unwrap_or(Rect::NOTHING);
        let l = Layout::new(canvas);
        let fitted = view(&app);
        let _ = app.run("zoom.in", json!({}));
        assert_ne!(view(&app), fitted);
        // Zoom (Zoom Extents until another tool is chosen) fits the drawing again.
        click(&mut app, &ctx, pos2(l.tools[2].center().x, l.tools[2].top() + 8.0));
        assert_eq!(view(&app), fitted, "Zoom Extents");
        assert!(app.session.pending_window.is_none(), "the click didn't start a selection window");
        assert!(app.session.selection().is_empty());
        // The wheel says it isn't available, without touching the drawing.
        click(&mut app, &ctx, l.tools[0].center());
        assert_eq!(app.session.log.last().map(String::as_str), Some(NO_WHEEL));
        assert!(app.session.pending_window.is_none());
    }

    #[test]
    fn chosen_zoom_tool_is_remembered_and_the_bar_can_be_hidden() {
        let (mut app, _ctx) = app_and_ctx();
        assert_eq!(zoom_tool(&app), "zoom.extents");
        assert!(app.run("ui.navbar.zoom", json!({"tool": "zoom.window"})).is_ok());
        assert_eq!(zoom_tool(&app), "zoom.window");
        // Anything else is ignored.
        assert!(app.run("ui.navbar.zoom", json!({"tool": "erase"})).is_err());
        assert_eq!(zoom_tool(&app), "zoom.window");
        assert!(app.ui.show_navbar);
        let _ = app.run("ui.toggle.navbar", json!({"on": false}));
        assert!(!app.ui.show_navbar);
    }
}
