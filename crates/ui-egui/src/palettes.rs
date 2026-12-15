//! Tool Sets (left) and the Layers / Properties palettes (right).

use cadcraft_color::{Color, Rgb};
use cadcraft_doc::EntityKind;
use egui::{Color32, Rect, Sense, Stroke, pos2, vec2};
use serde_json::{Value, json};

use crate::CadApp;
use crate::icons::{self, Icon};
use crate::theme::Tokens;

#[cfg(test)]
mod layer_menu_tests;
/// The hatch pattern picker.
pub mod patterns;
/// The QuickCalc palette.
pub mod quickcalc;

type Tool = (Icon, &'static str, &'static str);

/// Tool Sets groups: (name, large tools, small tools).
pub const DRAFTING: &[(&str, &[Tool], &[Tool])] = &[
    (
        "Draw",
        &[
            (Icon::Line, "line", "Line"),
            (Icon::Polyline, "pline", "Polyline"),
            (Icon::Circle, "circle", "Circle"),
            (Icon::Rectangle, "rectang", "Rectangle"),
        ],
        &[
            (Icon::Arc, "arc", "Arc"),
            (Icon::Spline, "spline", "Spline"),
            (Icon::XLine, "xline", "Construction Line"),
            (Icon::Ray, "ray", "Ray"),
            (Icon::Ellipse, "ellipse", "Ellipse"),
            (Icon::Polygon, "polygon", "Polygon"),
            (Icon::Point, "point.multiple", "Multiple Point"),
            (Icon::Donut, "donut", "Donut"),
            (Icon::RevCloud, "revcloud", "Revision Cloud"),
            (Icon::Region, "region", "Region"),
            (Icon::Wipeout, "wipeout", "Wipeout"),
        ],
    ),
    ("Hatch", &[(Icon::Hatch, "hatch", "Hatch"), (Icon::Gradient, "gradient", "Gradient"), (Icon::Boundary, "boundary", "Boundary")], &[]),
    (
        "Block",
        &[
            (Icon::BlockCreate, "block", "Create Block"),
            (Icon::Insert, "insert", "Insert Block"),
            (Icon::BlockEdit, "bedit", "Block Editor"),
            (Icon::AttDef, "attdef", "Define Attributes"),
        ],
        &[],
    ),
    (
        "Modify",
        &[(Icon::Move, "move", "Move")],
        &[
            (Icon::Copy, "copy", "Copy"),
            (Icon::Rotate, "rotate", "Rotate"),
            (Icon::Trim, "trim", "Trim"),
            (Icon::Fillet, "fillet", "Fillet"),
            (Icon::ArrayRect, "arrayrect", "Rectangular Array"),
            (Icon::Mirror, "mirror", "Mirror"),
            (Icon::Scale, "scale", "Scale"),
            (Icon::Extend, "extend", "Extend"),
            (Icon::Offset, "offset", "Offset"),
            (Icon::ArrayPolar, "arraypolar", "Polar Array"),
            (Icon::Stretch, "stretch", "Stretch"),
            (Icon::Chamfer, "chamfer", "Chamfer"),
            (Icon::Explode, "explode", "Explode"),
            (Icon::Break, "break", "Break"),
            (Icon::Join, "join", "Join"),
            (Icon::Erase, "erase", "Erase"),
            (Icon::Lengthen, "lengthen", "Lengthen"),
            (Icon::MatchProp, "matchprop", "Match Properties"),
        ],
    ),
    (
        "Text",
        &[(Icon::Text, "text", "Single Line Text"), (Icon::MText, "mtext", "Multiline Text")],
        &[(Icon::Table, "table", "Table"), (Icon::Search, "find", "Find and Replace")],
    ),
    (
        "Dimension",
        &[(Icon::DimLinear, "dimlinear", "Linear"), (Icon::DimAligned, "dimaligned", "Aligned")],
        &[
            (Icon::DimRadius, "dimradius", "Radius"),
            (Icon::DimDiameter, "dimdiameter", "Diameter"),
            (Icon::DimAngular, "dimangular", "Angular"),
            (Icon::DimArc, "dimarc", "Arc Length"),
            (Icon::DimOrdinate, "dimordinate", "Ordinate"),
            (Icon::DimBaseline, "dimbaseline", "Baseline"),
            (Icon::DimContinue, "dimcontinue", "Continue"),
            (Icon::QDim, "qdim", "Quick Dimension"),
        ],
    ),
    (
        "Leader",
        &[(Icon::MLeader, "mleader", "Multileader")],
        &[
            (Icon::AddLeader, "mleaderedit", "Add Leader"),
            (Icon::RemoveLeader, "mleaderedit.remove", "Remove Leader"),
            (Icon::AlignLeaders, "mleaderalign", "Align"),
        ],
    ),
    ("Table", &[(Icon::Table, "table", "Table")], &[]),
    (
        "Parametric",
        &[
            (Icon::Constraint, "autoconstrain", "Auto Constrain"),
            (Icon::DelConstraint, "delconstraint", "Delete Constraints"),
            (Icon::Parameters, "parameters", "Parameters Manager"),
        ],
        &[
            (Icon::Coincident, "gccoincident", "Coincident"),
            (Icon::Parallel, "gcparallel", "Parallel"),
            (Icon::Perpendicular, "gcperpendicular", "Perpendicular"),
            (Icon::Horizontal, "gchorizontal", "Horizontal"),
            (Icon::Vertical, "gcvertical", "Vertical"),
            (Icon::Tangent, "gctangent", "Tangent"),
            (Icon::Concentric, "gcconcentric", "Concentric"),
            (Icon::Equal, "gcequal", "Equal"),
            (Icon::Collinear, "gccollinear", "Collinear"),
            (Icon::Smooth, "gcsmooth", "Smooth"),
            (Icon::Symmetric, "gcsymmetric", "Symmetric"),
            (Icon::Fix, "gcfix", "Fix"),
            (Icon::DimLinear, "dclinear", "Linear"),
            (Icon::DimAligned, "dcaligned", "Aligned"),
            (Icon::DimAngular, "dcangular", "Angular"),
            (Icon::DimRadius, "dcradius", "Radius"),
            (Icon::DimDiameter, "dcdiameter", "Diameter"),
        ],
    ),
];

fn command_known(id: &str) -> bool {
    cadcraft_engine::find_command(id).is_some() || crate::menus::is_ui_command(id)
}

pub fn toolsets(app: &mut CadApp, ui: &mut egui::Ui) {
    let t = Tokens::get();
    egui::Frame::NONE.fill(t.panel).show(ui, |ui| {
        let r = ui.max_rect();
        let p = ui.painter().clone();
        // Tabs.
        let tab_h = 28.0;
        let mut x = r.left();
        for name in ["Drafting", "Modeling"] {
            let w = 92.0;
            let tr = Rect::from_min_size(pos2(x, r.top()), vec2(w, tab_h));
            let active = app.ui.toolset_tab == name;
            let resp = ui.interact(tr, ui.id().with(("ts", name)), Sense::click());
            p.rect_filled(tr, 0.0, if active { t.tab_active } else { t.chrome });
            p.text(
                tr.center(),
                egui::Align2::CENTER_CENTER,
                crate::i18n::t(name),
                egui::FontId::proportional(13.5),
                if active { t.text } else { t.text_dim },
            );
            icons::describe_control(ui, &resp, crate::i18n::t(name), Some(active), true);
            if resp.clicked() {
                app.ui.toolset_tab = name.into();
            }
            x += w;
        }
        p.rect_filled(Rect::from_min_max(pos2(x, r.top()), pos2(r.right(), r.top() + tab_h)), 0.0, t.chrome);
        let cr = Rect::from_center_size(pos2(r.right() - 14.0, r.top() + tab_h / 2.0), vec2(14.0, 14.0));
        let cresp = ui.interact(cr, ui.id().with("ts_collapse"), Sense::click());
        icons::paint(&p, cr, Icon::ChevronLeft, false);
        icons::describe_control(ui, &cresp, "Collapse Tool Sets", None, false);
        if cresp.on_hover_text(crate::tl!("Collapse Tool Sets")).clicked() {
            app.ui.show_toolsets = false;
        }
        let body = Rect::from_min_max(pos2(r.left(), r.top() + tab_h), r.max);
        let mut clicked: Option<&'static str> = None;
        let mut toggle_group = None;
        let mut tool_visible: Option<(String, bool)> = None;
        let mut restore: Vec<String> = Vec::new();
        ui.scope_builder(egui::UiBuilder::new().max_rect(body), |ui| {
            egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
                ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
                let groups: &[(&str, &[Tool], &[Tool])] = if app.ui.toolset_tab == "Drafting" { DRAFTING } else { MODELING };
                for (name, large, small) in groups {
                    let collapsed = app.ui.collapsed_groups.iter().any(|g| g == name);
                    // Header.
                    let (hr, hresp) = ui.allocate_exact_size(vec2(ui.available_width(), 22.0), Sense::click());
                    let pp = ui.painter();
                    icons::paint(
                        pp,
                        Rect::from_center_size(pos2(hr.left() + 11.0, hr.center().y), vec2(11.0, 11.0)),
                        if collapsed { Icon::ChevronRight } else { Icon::ChevronDown },
                        false,
                    );
                    pp.text(
                        pos2(hr.left() + 22.0, hr.center().y),
                        egui::Align2::LEFT_CENTER,
                        crate::i18n::t(name),
                        egui::FontId::proportional(12.5),
                        t.text,
                    );
                    let gear = Rect::from_center_size(pos2(hr.right() - 12.0, hr.center().y), vec2(13.0, 13.0));
                    let gresp = ui.interact(gear, ui.id().with(("ts_gear", name)), Sense::click());
                    icons::paint(pp, Rect::from_center_size(gear.center(), vec2(11.0, 11.0)), Icon::Gear, false);
                    icons::describe_control(ui, &hresp, name, Some(!collapsed), false);
                    icons::describe_control(ui, &gresp, &format!("{name} options"), None, false);
                    let gresp = gresp.on_hover_text(crate::tl!("Show and hide the tools of this category"));
                    if hresp.clicked() {
                        toggle_group = Some(name.to_string());
                    }
                    let hidden = |cmd: &str| app.ui.hidden_tools.iter().any(|h| h == cmd);
                    egui::Popup::from_toggle_button_response(&gresp).close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside).show(|ui| {
                        ui.label(crate::tl!("Show in Tool Sets"));
                        for (_, cmd, tip) in large.iter().chain(small.iter()) {
                            let mut shown = !hidden(cmd);
                            if ui.checkbox(&mut shown, *tip).changed() {
                                tool_visible = Some((cmd.to_string(), shown));
                            }
                        }
                        if ui.selectable_label(false, crate::tl!("Show All")).clicked() {
                            restore = large.iter().chain(small.iter()).map(|(_, cmd, _)| cmd.to_string()).collect();
                        }
                    });
                    if !collapsed {
                        ui.add_space(4.0);
                        // Large icons.
                        if !large.is_empty() {
                            ui.horizontal(|ui| {
                                ui.add_space(8.0);
                                ui.spacing_mut().item_spacing = vec2(8.0, 0.0);
                                for (icon, cmd, tip) in large.iter() {
                                    if hidden(cmd) {
                                        continue;
                                    }
                                    ui.add_enabled_ui(command_known(cmd), |ui| {
                                        if icons::button(ui, *icon, 40.0, tip, false).clicked() {
                                            clicked = Some(cmd);
                                        }
                                    });
                                }
                            });
                        }
                        // Small icons, 8 per row.
                        let visible: Vec<Tool> = small.iter().copied().filter(|(_, cmd, _)| !hidden(cmd)).collect();
                        for row in visible.chunks(8) {
                            ui.add_space(2.0);
                            ui.horizontal(|ui| {
                                ui.add_space(8.0);
                                ui.spacing_mut().item_spacing = vec2(2.0, 0.0);
                                for (icon, cmd, tip) in row.iter() {
                                    ui.add_enabled_ui(command_known(cmd), |ui| {
                                        if icons::button(ui, *icon, 23.0, tip, false).clicked() {
                                            clicked = Some(cmd);
                                        }
                                    });
                                }
                            });
                        }
                        ui.add_space(6.0);
                    }
                    let (sr, _) = ui.allocate_exact_size(vec2(ui.available_width(), 1.0), Sense::hover());
                    ui.painter().hline(sr.x_range().shrink(6.0), sr.center().y, Stroke::new(1.0, t.border));
                }
            });
        });
        if let Some((cmd, shown)) = tool_visible {
            if shown {
                app.ui.hidden_tools.retain(|h| h != &cmd);
            } else if !app.ui.hidden_tools.contains(&cmd) {
                app.ui.hidden_tools.push(cmd);
            }
        }
        if !restore.is_empty() {
            app.ui.hidden_tools.retain(|h| !restore.contains(h));
        }
        if let Some(g) = toggle_group {
            if let Some(i) = app.ui.collapsed_groups.iter().position(|x| *x == g) {
                app.ui.collapsed_groups.remove(i);
            } else {
                app.ui.collapsed_groups.push(g);
            }
        }
        if let Some(c) = clicked {
            app.cmd.buffer.clear();
            app.start(c);
        }
    });
}

pub const MODELING: &[(&str, &[Tool], &[Tool])] = &[
    (
        "Primitives",
        &[(Icon::Blocks, "box", "Box"), (Icon::Circle, "cylinder", "Cylinder"), (Icon::Polygon, "pyramid", "Pyramid")],
        &[(Icon::Ellipse, "sphere", "Sphere"), (Icon::Donut, "torus", "Torus"), (Icon::Arc, "cone", "Cone")],
    ),
    (
        "Solid",
        &[(Icon::Extend, "extrude", "Extrude"), (Icon::Rotate, "revolve", "Revolve")],
        &[(Icon::Spline, "sweep", "Sweep"), (Icon::Offset, "loft", "Loft")],
    ),
    ("Boolean", &[(Icon::Join, "union", "Union"), (Icon::Trim, "subtract", "Subtract"), (Icon::Region, "intersect", "Intersect")], &[]),
    ("View", &[(Icon::Orbit, "3dorbit", "Orbit"), (Icon::ZoomExtents, "zoom.extents", "Zoom Extents")], &[]),
];

fn section_header(ui: &mut egui::Ui, title: &str) -> Rect {
    let t = Tokens::get();
    let (hr, _) = ui.allocate_exact_size(vec2(ui.available_width(), 26.0), Sense::hover());
    ui.painter().text(
        pos2(hr.left() + 10.0, hr.center().y),
        egui::Align2::LEFT_CENTER,
        crate::i18n::t(title),
        egui::FontId::proportional(14.0),
        t.text,
    );
    hr
}

fn swatch(p: &egui::Painter, r: Rect, c: Color) {
    let rgb = c.resolve(Color::Index(7), Color::Index(7));
    p.rect_filled(r, 1.0, Color32::from_rgb(rgb.0, rgb.1, rgb.2));
    p.rect_stroke(r, 1.0, Stroke::new(1.0, Color32::from_gray(30)), egui::StrokeKind::Inside);
}

/// The strip collapsed Tool Sets leave on the left edge, like a collapsed palette title bar:
/// without it the only way back was Window > Tool Sets (#1095). The whole strip expands them.
pub fn toolsets_strip(app: &mut CadApp, ui: &mut egui::Ui) {
    let t = Tokens::get();
    egui::Panel::left("cc_toolsets_strip").exact_size(22.0).resizable(false).frame(egui::Frame::NONE.fill(t.chrome)).show(ui, |ui| {
        let r = ui.max_rect();
        let resp = ui.interact(r, ui.id().with("ts_expand"), Sense::click());
        icons::paint(ui.painter(), Rect::from_center_size(pos2(r.center().x, r.top() + 14.0), vec2(14.0, 14.0)), Icon::ChevronRight, false);
        icons::describe_control(ui, &resp, "Expand Tool Sets", None, false);
        if resp.on_hover_text(crate::tl!("Tool Sets")).clicked() {
            let _ = app.run("ui.toggle.toolsets", json!({"on": true}));
        }
    });
}

pub fn right_palettes(app: &mut CadApp, ui: &mut egui::Ui) {
    if !app.ui.show_palettes {
        return;
    }
    let t = Tokens::get();
    egui::Panel::right("cc_palettes").exact_size(300.0).resizable(false).frame(egui::Frame::NONE.fill(t.panel)).show(ui, |ui| {
        let r = ui.max_rect();
        // Palette icon tabs.
        let p = ui.painter().clone();
        let tab_h = 30.0;
        p.rect_filled(Rect::from_min_size(r.min, vec2(r.width(), tab_h)), 0.0, t.chrome);
        for (i, icon) in [Icon::Layers, Icon::Blocks, Icon::Properties].iter().enumerate() {
            let br = Rect::from_center_size(pos2(r.left() + 30.0 + i as f32 * 52.0, r.top() + tab_h / 2.0), vec2(20.0, 20.0));
            icons::paint(&p, br, *icon, false);
        }
        let cr = Rect::from_center_size(pos2(r.right() - 14.0, r.top() + tab_h / 2.0), vec2(14.0, 14.0));
        let cresp = ui.interact(cr, ui.id().with("palettes_collapse"), Sense::click());
        icons::paint(&p, cr, Icon::ChevronRight, false);
        icons::describe_control(ui, &cresp, "Collapse Palettes", None, false);
        if cresp.on_hover_text(crate::tl!("Collapse Palettes")).clicked() {
            app.ui.show_palettes = false;
        }
        let body = Rect::from_min_max(pos2(r.left(), r.top() + tab_h), r.max);
        ui.scope_builder(egui::UiBuilder::new().max_rect(body), |ui| {
            egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
                layers_section(app, ui);
                ui.add_space(8.0);
                properties_section(app, ui);
            });
        });
    });
}

pub(crate) fn layers_section(app: &mut CadApp, ui: &mut egui::Ui) {
    let t = Tokens::get();
    section_header(ui, "Layers");
    // Layer tools row.
    let mut cmd = None;
    ui.horizontal(|ui| {
        ui.add_space(8.0);
        ui.spacing_mut().item_spacing = vec2(3.0, 0.0);
        for (icon, c, tip) in [
            (Icon::LayerProps, "ui.dialog.layers", "Layer Properties"),
            (Icon::MakeCurrent, "laymcur", "Make Object's Layer Current"),
            (Icon::LayerMatch, "laymch", "Match Layer"),
            (Icon::LayerPrev, "layerp", "Previous Layer"),
            (Icon::LayerIso, "layiso", "Isolate"),
            (Icon::LayerOff, "layoff", "Turn Off Layer"),
            (Icon::LayerFreeze, "layfrz", "Freeze Layer"),
            (Icon::LayerLock, "laylck", "Lock Layer"),
            (Icon::Unlock, "layulk", "Unlock Layer"),
        ] {
            if icons::button(ui, icon, 26.0, tip, false).clicked() {
                cmd = Some(c);
            }
        }
    });
    if let Some(c) = cmd {
        if c.starts_with("ui.") {
            app.start(c);
        } else {
            let _ = app.run(c, json!({}));
        }
    }
    ui.add_space(4.0);
    // Current layer combo.
    let Ok(d) = app.session.doc() else { return };
    let cur = d.header.str("CLAYER", "0");
    let layers: Vec<(String, bool, bool, bool, Color)> = d.layers.iter().map(|l| (l.name.clone(), l.on, l.frozen, l.locked, l.color)).collect();
    let cur_info = layers.iter().find(|l| l.0.eq_ignore_ascii_case(&cur)).cloned();
    let mut set_current = None;
    let mut toggle: Option<(String, &str, bool)> = None;
    ui.horizontal(|ui| {
        ui.add_space(8.0);
        let w = ui.available_width() - 10.0;
        let (rect, resp) = ui.allocate_exact_size(vec2(w, 24.0), Sense::click());
        let p = ui.painter();
        p.rect_filled(rect, 3.0, t.control);
        if let Some((name, on, frozen, locked, color)) = &cur_info {
            let mut x = rect.left() + 6.0;
            for icon in [
                if *on { Icon::Bulb } else { Icon::BulbOff },
                if *locked { Icon::Lock } else { Icon::Unlock },
                if *frozen { Icon::Snowflake } else { Icon::Sun },
            ] {
                icons::paint(p, Rect::from_min_size(pos2(x, rect.top() + 4.0), vec2(16.0, 16.0)), icon, false);
                x += 18.0;
            }
            swatch(p, Rect::from_min_size(pos2(x + 2.0, rect.top() + 7.0), vec2(10.0, 10.0)), *color);
            p.text(pos2(x + 20.0, rect.center().y), egui::Align2::LEFT_CENTER, name, crate::theme::body(), t.text);
        }
        icons::paint(p, Rect::from_center_size(pos2(rect.right() - 12.0, rect.center().y), vec2(12.0, 12.0)), Icon::ChevronDown, false);
        egui::Popup::from_toggle_button_response(&resp).width(w).close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside).show(|ui| {
            for (name, on, frozen, locked, color) in &layers {
                ui.horizontal(|ui| {
                    if icons::button(ui, if *on { Icon::Bulb } else { Icon::BulbOff }, 18.0, "On/Off", false).clicked() {
                        toggle = Some((name.clone(), "on", !*on));
                    }
                    if icons::button(ui, if *frozen { Icon::Snowflake } else { Icon::Sun }, 18.0, "Freeze/Thaw", false).clicked() {
                        toggle = Some((name.clone(), "frozen", !*frozen));
                    }
                    if icons::button(ui, if *locked { Icon::Lock } else { Icon::Unlock }, 18.0, "Lock/Unlock", false).clicked() {
                        toggle = Some((name.clone(), "locked", !*locked));
                    }
                    let (sr, _) = ui.allocate_exact_size(vec2(12.0, 12.0), Sense::hover());
                    swatch(ui.painter(), sr, *color);
                    if ui.selectable_label(name.eq_ignore_ascii_case(&cur), name).clicked() {
                        set_current = Some(name.clone());
                    }
                });
            }
        });
    });
    ui.add_space(4.0);
    ui.horizontal(|ui| {
        ui.add_space(8.0);
        let w = ui.available_width() - 10.0;
        let (rect, _) = ui.allocate_exact_size(vec2(w, 24.0), Sense::hover());
        ui.painter().rect_filled(rect, 3.0, t.control);
        ui.painter().text(
            pos2(rect.left() + 8.0, rect.center().y),
            egui::Align2::LEFT_CENTER,
            crate::tl!("Unsaved Layer State"),
            crate::theme::body(),
            t.text,
        );
        icons::paint(ui.painter(), Rect::from_center_size(pos2(rect.right() - 12.0, rect.center().y), vec2(12.0, 12.0)), Icon::ChevronDown, false);
    });
    ui.add_space(4.0);
    let label = if app.ui.show_layer_list { "Hide Layer List" } else { "Show Layer List" };
    ui.horizontal(|ui| {
        ui.add_space(8.0);
        let (rect, resp) = ui.allocate_exact_size(vec2(160.0, 20.0), Sense::click());
        icons::paint(
            ui.painter(),
            Rect::from_center_size(pos2(rect.left() + 7.0, rect.center().y), vec2(11.0, 11.0)),
            if app.ui.show_layer_list { Icon::ChevronDown } else { Icon::ChevronRight },
            false,
        );
        ui.painter().text(pos2(rect.left() + 20.0, rect.center().y), egui::Align2::LEFT_CENTER, crate::i18n::t(label), crate::theme::body(), t.text);
        if resp.clicked() {
            app.ui.show_layer_list = !app.ui.show_layer_list;
        }
    });
    if app.ui.show_layer_list {
        ui.add_space(2.0);
        for (name, on, frozen, locked, color) in &layers {
            ui.horizontal(|ui| {
                ui.add_space(14.0);
                if icons::button(ui, if *on { Icon::Bulb } else { Icon::BulbOff }, 18.0, "On/Off", false).clicked() {
                    toggle = Some((name.clone(), "on", !*on));
                }
                if icons::button(ui, if *frozen { Icon::Snowflake } else { Icon::Sun }, 18.0, "Freeze/Thaw", false).clicked() {
                    toggle = Some((name.clone(), "frozen", !*frozen));
                }
                if icons::button(ui, if *locked { Icon::Lock } else { Icon::Unlock }, 18.0, "Lock/Unlock", false).clicked() {
                    toggle = Some((name.clone(), "locked", !*locked));
                }
                let (sr, _) = ui.allocate_exact_size(vec2(12.0, 12.0), Sense::hover());
                swatch(ui.painter(), sr, *color);
                let r = ui.selectable_label(name.eq_ignore_ascii_case(&cur), name);
                if r.clicked() {
                    set_current = Some(name.clone());
                }
                crate::shortcut_menus::attach(app, &r, |app| crate::shortcut_menus::layer_entries(app, name));
            });
        }
    }
    if let Some(n) = set_current {
        let _ = app.run("layer.current", json!({ "name": n }));
    }
    if let Some((n, k, v)) = toggle {
        let _ = app.run("layer.set", json!({ "name": n, k: v }));
    }
}

/// Height of a Properties row (the reference program's property grid).
const PROP_ROW_H: f32 = 19.0;

thread_local! {
    /// The Properties category being drawn is collapsed: its rows are skipped.
    static PROP_COLLAPSED: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// One row of the property grid: the name on the left (indented, clipped with an ellipsis like
/// the reference program), the value on the right, a thin rule between rows. Rows of a collapsed
/// category are not drawn.
fn prop_row(ui: &mut egui::Ui, label: &str, add: impl FnOnce(&mut egui::Ui)) {
    if PROP_COLLAPSED.with(std::cell::Cell::get) {
        return;
    }
    let t = Tokens::get();
    let full = ui.available_width();
    let name_w = (full * 0.46).clamp(96.0, 150.0);
    let top = ui.cursor().top();
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
        let (lr, resp) = ui.allocate_exact_size(vec2(name_w, PROP_ROW_H), Sense::hover());
        let mut job = egui::text::LayoutJob::simple_singleline(crate::i18n::t(label).to_string(), crate::theme::small(), t.text_dim);
        job.wrap =
            egui::text::TextWrapping { max_width: (name_w - 18.0).max(0.0), max_rows: 1, break_anywhere: true, overflow_character: Some('…') };
        let galley = ui.painter().layout_job(job);
        let elided = galley.elided;
        ui.painter().galley(pos2(lr.left() + 16.0, lr.center().y - galley.size().y / 2.0), galley, t.text_dim);
        if elided {
            resp.on_hover_text(crate::i18n::t(label));
        }
        ui.add_space(2.0);
        ui.set_min_height(PROP_ROW_H);
        // Values read as plain text, as in the reference program: no button boxes, a tint only
        // while pointed at.
        let v = ui.visuals_mut();
        for w in [&mut v.widgets.inactive, &mut v.widgets.noninteractive] {
            w.bg_fill = Color32::TRANSPARENT;
            w.weak_bg_fill = Color32::TRANSPARENT;
            w.bg_stroke = Stroke::NONE;
        }
        v.widgets.hovered.bg_stroke = Stroke::NONE;
        v.widgets.active.bg_stroke = Stroke::NONE;
        ui.spacing_mut().button_padding = vec2(4.0, 1.0);
        // Lists read in the same size as the other values.
        ui.style_mut().override_font_id = Some(crate::theme::small());
        add(ui);
    });
    let bottom = ui.cursor().top().max(top + PROP_ROW_H);
    let r = ui.max_rect();
    let rule = Stroke::new(1.0, t.chrome_dark);
    ui.painter().hline(r.left() + 8.0..=r.right() - 6.0, bottom - 0.5, rule);
    ui.painter().vline(r.left() + name_w, top..=bottom, rule);
}

/// A category bar of the property grid (Generale, Geometria…): bold name, a triangle to fold it.
/// Folded categories are remembered for the session.
fn prop_group(ui: &mut egui::Ui, title: &str) {
    PROP_COLLAPSED.with(|c| c.set(false));
    let t = Tokens::get();
    let id = egui::Id::new(("prop_group_collapsed", title));
    let mut collapsed = ui.data(|d| d.get_temp::<bool>(id)).unwrap_or(false);
    let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 19.0), Sense::click());
    let bar = Rect::from_min_max(pos2(r.left() + 6.0, r.top() + 1.0), pos2(r.right() - 4.0, r.bottom()));
    ui.painter().rect_filled(bar, 0.0, t.chrome_dark);
    ui.painter().text(
        pos2(bar.left() + 6.0, bar.center().y),
        egui::Align2::LEFT_CENTER,
        crate::i18n::t(title),
        egui::FontId::new(11.5, egui::FontFamily::Proportional),
        t.text,
    );
    // The title in bold: drawn twice, one pixel apart (the proportional family has no bold face).
    ui.painter().text(
        pos2(bar.left() + 6.6, bar.center().y),
        egui::Align2::LEFT_CENTER,
        crate::i18n::t(title),
        egui::FontId::new(11.5, egui::FontFamily::Proportional),
        t.text,
    );
    icons::paint(
        ui.painter(),
        Rect::from_center_size(pos2(bar.right() - 9.0, bar.center().y), vec2(9.0, 9.0)),
        if collapsed { Icon::ChevronLeft } else { Icon::ChevronDown },
        false,
    );
    if resp.clicked() {
        collapsed = !collapsed;
        ui.data_mut(|d| d.insert_temp(id, collapsed));
    }
    PROP_COLLAPSED.with(|c| c.set(collapsed));
}

fn value_box(ui: &mut egui::Ui, text: &str, combo: bool, enabled: bool) -> egui::Response {
    let t = Tokens::get();
    let w = ui.available_width() - 6.0;
    let (rect, resp) = ui.allocate_exact_size(vec2(w, PROP_ROW_H - 1.0), Sense::click());
    // Flat, as in the reference program's property grid: only a hover tint, no box.
    if enabled && resp.hovered() {
        ui.painter().rect_filled(rect, 0.0, t.control_hover.gamma_multiply(0.35));
    }
    ui.painter().text(
        pos2(rect.left() + 4.0, rect.center().y),
        egui::Align2::LEFT_CENTER,
        text,
        crate::theme::small(),
        if enabled { t.text } else { t.text_faint },
    );
    if combo && resp.hovered() {
        icons::paint(ui.painter(), Rect::from_center_size(pos2(rect.right() - 10.0, rect.center().y), vec2(11.0, 11.0)), Icon::ChevronDown, false);
    }
    resp
}

/// An editable numeric/text field that commits on Enter or focus loss.
fn edit_field(ui: &mut egui::Ui, id: egui::Id, value: String) -> Option<String> {
    let mut buf = ui.data_mut(|d| d.get_temp::<String>(id)).unwrap_or_else(|| value.clone());
    let w = ui.available_width() - 6.0;
    let te = id.with("te");
    let resp = ui.add_sized(
        [w, PROP_ROW_H - 1.0],
        egui::TextEdit::singleline(&mut buf)
            .id(te)
            .font(crate::theme::small())
            .frame(egui::Frame::NONE.inner_margin(egui::Margin::symmetric(4, 0)))
            .vertical_align(egui::Align::Center),
    );
    let mut out = None;
    // Keyboard focus from memory: `Response::has_focus` is false while the window itself is
    // unfocused, which dropped the typed text every frame.
    if ui.memory(|m| m.has_focus(te)) {
        ui.data_mut(|d| d.insert_temp(id, buf.clone()));
    } else {
        ui.data_mut(|d| d.remove::<String>(id));
    }
    if resp.lost_focus() && buf != value {
        out = Some(buf);
    }
    out
}

/// A committed numeric field read as the command line reads numbers (`36`, `3'`, `3'-6 1/2"`,
/// `6 1/2`). Text it can't read goes to `bad`, to be reported rather than dropped.
fn number(typed: Option<String>, bad: &mut Option<String>) -> Option<f64> {
    let typed = typed?;
    let v = cadcraft_engine::units::parse_distance(&typed);
    if v.is_none() {
        *bad = Some(typed);
    }
    v
}

/// Reports a numeric field the user typed that isn't a number; the field shows its value again.
fn report_bad(app: &mut CadApp, bad: Option<String>) {
    if let Some(text) = bad {
        app.session.echo(crate::tf!("Not a number or distance: {text}", text = text.trim()));
    }
}

/// A drop-down of `items` showing `current`; returns the item clicked.
fn pick_menu(ui: &mut egui::Ui, current: &str, items: impl IntoIterator<Item = String>) -> Option<String> {
    // Names are the drawing's own; only the ByLayer/ByBlock keywords are translated.
    let shown = |s: &str| if ["ByLayer", "ByBlock"].contains(&s) { crate::i18n::t(s).to_string() } else { s.to_string() };
    let mut out = None;
    ui.menu_button(shown(current), |ui| {
        for it in items {
            if ui.button(shown(&it)).clicked() {
                out = Some(it);
                ui.close();
            }
        }
    });
    out
}

/// A greyed value with no command behind it yet: visibly inert, never a silent dead button.
fn unavailable(ui: &mut egui::Ui, text: &str) {
    value_box(ui, crate::i18n::t(text), false, false).on_hover_text(crate::tl!("Not available yet"));
}

type Custom = Option<(String, Vec<cadcraft_engine::doc::dynblock::CustomProperty>)>;

/// The dynamic block name and custom properties of block reference `h`, worked out once per
/// drawing revision.
fn custom_properties(ui: &egui::Ui, app: &CadApp, h: cadcraft_engine::doc::Handle) -> Custom {
    let st = app.session.state().ok()?;
    let id = egui::Id::new(("dynamic-block-custom", st.uid, st.revision, h));
    if let Some(c) = ui.data(|d| d.get_temp::<Custom>(id)) {
        return c;
    }
    let c = cadcraft_engine::doc::dynblock::custom_properties(&st.doc, h);
    ui.data_mut(|d| d.insert_temp(id, c.clone()));
    c
}

/// A drop-down of translated `items` showing the one at `current`; returns the index picked.
fn choice(ui: &mut egui::Ui, current: usize, items: &[&str]) -> Option<usize> {
    let mut out = None;
    let shown = items.get(current).copied().unwrap_or("");
    ui.menu_button(crate::i18n::t(shown), |ui| {
        for (i, it) in items.iter().enumerate() {
            if ui.button(crate::i18n::t(it)).clicked() {
                out = Some(i);
                ui.close();
            }
        }
    });
    out
}

/// A Yes / No drop-down; returns the new value when one is picked.
fn yes_no(ui: &mut egui::Ui, on: bool) -> Option<bool> {
    choice(ui, if on { 0 } else { 1 }, &["Yes", "No"]).map(|i| i == 0)
}

/// `properties.set` overriding dimension style fields of the selected dimensions.
fn dim_override(ids: &[String], fields: &[(&str, Value)]) -> Value {
    let mut m = serde_json::Map::new();
    for (k, v) in fields {
        m.insert((*k).to_string(), v.clone());
    }
    json!({ "handles": ids, "dimOverride": Value::Object(m) })
}

/// The Alternate Units and Tolerances categories of a dimension, as the reference program's
/// Properties palette shows them: each row overrides the style for the selected dimensions.
fn dimension_alt_and_tolerances(
    ui: &mut egui::Ui,
    st: &cadcraft_doc::DimStyle,
    ids: &[String],
    len: &dyn Fn(f64) -> String,
    set: &mut Option<Value>,
    bad: &mut Option<String>,
) {
    let real = |v: f64| format!("{v:.4}");
    prop_group(ui, "Alternate Units");
    prop_row(ui, "Alt enabled", |ui| {
        if let Some(on) = yes_no(ui, st.alt) {
            *set = Some(dim_override(ids, &[("alt", json!(on))]));
        }
    });
    const ALT_FORMATS: [&str; 8] =
        ["Scientific", "Decimal", "Engineering", "Architectural stacked", "Fractional stacked", "Architectural", "Fractional", "Windows Desktop"];
    prop_row(ui, "Alt format", |ui| {
        if let Some(i) = choice(ui, usize::from(st.alt_unit.saturating_sub(1)), &ALT_FORMATS) {
            *set = Some(dim_override(ids, &[("altUnit", json!(i + 1))]));
        }
    });
    prop_row(ui, "Alt precision", |ui| {
        let cur = st.alt_decimals.to_string();
        if let Some(n) = pick_menu(ui, &cur, (0..=8).map(|n: u8| n.to_string())).and_then(|n| n.parse::<u8>().ok()) {
            *set = Some(dim_override(ids, &[("altDecimals", json!(n))]));
        }
    });
    prop_row(ui, "Alt round", |ui| {
        if let Some(f) = number(edit_field(ui, ui.id().with(("altrnd", ids)), len(st.alt_round)), &mut *bad).filter(|f| *f >= 0.0) {
            *set = Some(dim_override(ids, &[("altRound", json!(f))]));
        }
    });
    prop_row(ui, "Alt scale factor", |ui| {
        if let Some(f) = number(edit_field(ui, ui.id().with(("altf", ids)), real(st.alt_factor)), &mut *bad).filter(|f| *f > 0.0) {
            *set = Some(dim_override(ids, &[("altFactor", json!(f))]));
        }
    });
    prop_row(ui, "Alt suffix", |ui| {
        if let Some(s) = edit_field(ui, ui.id().with(("altpost", ids)), st.alt_post.clone()) {
            *set = Some(dim_override(ids, &[("altPost", json!(s))]));
        }
    });
    prop_group(ui, "Tolerances");
    // None, Symmetrical (equal plus and minus), Deviation, Limits.
    let display = match (st.tolerance, st.limits) {
        (true, _) if st.tol_plus == st.tol_minus => 1,
        (true, _) => 2,
        (false, true) => 3,
        (false, false) => 0,
    };
    prop_row(ui, "Tolerance display", |ui| {
        if let Some(i) = choice(ui, display, &["None", "Symmetrical", "Deviation", "Limits"]) {
            let fields: Vec<(&str, Value)> = match i {
                1 => vec![("tolerance", json!(true)), ("limits", json!(false)), ("tolMinus", json!(st.tol_plus))],
                2 => vec![("tolerance", json!(true)), ("limits", json!(false))],
                3 => vec![("tolerance", json!(false)), ("limits", json!(true))],
                _ => vec![("tolerance", json!(false)), ("limits", json!(false))],
            };
            *set = Some(dim_override(ids, &fields));
        }
    });
    prop_row(ui, "Tolerance limit upper", |ui| {
        if let Some(f) = number(edit_field(ui, ui.id().with(("tolp", ids)), len(st.tol_plus)), &mut *bad) {
            *set = Some(dim_override(ids, &[("tolPlus", json!(f))]));
        }
    });
    prop_row(ui, "Tolerance limit lower", |ui| {
        if let Some(f) = number(edit_field(ui, ui.id().with(("tolm", ids)), len(st.tol_minus)), &mut *bad) {
            *set = Some(dim_override(ids, &[("tolMinus", json!(f))]));
        }
    });
    prop_row(ui, "Tolerance precision", |ui| {
        let cur = st.tol_decimals.to_string();
        if let Some(n) = pick_menu(ui, &cur, (0..=8).map(|n: u8| n.to_string())).and_then(|n| n.parse::<u8>().ok()) {
            *set = Some(dim_override(ids, &[("tolDecimals", json!(n))]));
        }
    });
    prop_row(ui, "Tolerance text height", |ui| {
        if let Some(f) = number(edit_field(ui, ui.id().with(("tolfac", ids)), real(st.tol_scale)), &mut *bad).filter(|f| *f > 0.0) {
            *set = Some(dim_override(ids, &[("tolScale", json!(f))]));
        }
    });
    prop_row(ui, "Tolerance pos vert", |ui| {
        if let Some(i) = choice(ui, usize::from(st.tol_just.min(2)), &["Bottom", "Middle", "Top"]) {
            *set = Some(dim_override(ids, &[("tolJust", json!(i))]));
        }
    });
}

/// A greyed value computed from the geometry.
fn read_only(ui: &mut egui::Ui, text: &str) {
    value_box(ui, crate::i18n::t(text), false, false).on_hover_text(crate::tl!("Read-only"));
}

/// The Properties title with the All/My control.
fn properties_title(app: &CadApp, ui: &mut egui::Ui) {
    let t = Tokens::get();
    let hr = section_header(ui, "Properties");
    // All | My segmented control ("My" property sets don't exist yet).
    let seg = Rect::from_min_size(pos2(hr.right() - 120.0, hr.top() + 4.0), vec2(70.0, 18.0));
    ui.painter().rect_filled(seg, 3.0, t.chrome_dark);
    let half = Rect::from_min_size(seg.min, vec2(35.0, 18.0));
    let my = half.translate(vec2(35.0, 0.0));
    ui.painter().rect_filled(if app.ui.properties_all { half } else { my }, 3.0, t.control);
    ui.painter().text(half.center(), egui::Align2::CENTER_CENTER, crate::tl!("All"), crate::theme::small(), t.text);
    ui.painter().text(my.center(), egui::Align2::CENTER_CENTER, crate::tl!("My"), crate::theme::small(), t.text_faint);
    ui.interact(my, ui.id().with("prop_my"), Sense::hover()).on_hover_text(crate::tl!("My properties: not available yet"));
}

/// The Properties header: the title (without the ribbon), the selection-type filter and the
/// PICKADD / Select Objects / Quick Select buttons.
fn properties_header(app: &mut CadApp, ui: &mut egui::Ui) {
    let t = Tokens::get();
    // With the ribbon (the reference program's Windows layout) the palette's own tab names it,
    // and the object type comes first.
    if app.ui.show_ribbon {
        ui.add_space(5.0);
    } else {
        properties_title(app, ui);
    }
    let sel = app.session.selection();
    let pickadd = app.session.settings.pickadd;
    let Ok(d) = app.session.doc() else { return };
    // Selected handles by type, in first-seen order.
    let mut types: Vec<(&'static str, Vec<String>)> = Vec::new();
    for h in &sel {
        if let Some(e) = d.entity(*h) {
            let n = e.kind.type_name();
            match types.iter_mut().find(|(t, _)| *t == n) {
                Some((_, hs)) => hs.push(h.hex()),
                None => types.push((n, vec![h.hex()])),
            }
        }
    }
    let count: usize = types.iter().map(|(_, hs)| hs.len()).sum();
    let header = match (count, types.as_slice()) {
        (0, _) => crate::tl!("No selection").to_string(),
        (1, [(n, _)]) => crate::i18n::t(n).to_string(),
        (n, [(ty, _)]) => format!("{} ({n})", crate::i18n::t(ty)),
        (n, _) => format!("{} ({n})", crate::tl!("All")),
    };
    let mut run: Option<(&str, Value)> = None;
    let mut start: Option<&str> = None;
    ui.horizontal(|ui| {
        ui.add_space(8.0);
        ui.spacing_mut().item_spacing = vec2(3.0, 0.0);
        let w = (ui.available_width() - 80.0).max(60.0);
        let (br, resp) = ui.allocate_exact_size(vec2(w - 6.0, 22.0), Sense::click());
        // A list box, as in the reference program: field, frame and arrow.
        ui.painter().rect_filled(br, 2.0, if count > 0 && resp.hovered() { t.control } else { t.field });
        ui.painter().rect_stroke(br, 2.0, Stroke::new(1.0, t.border), egui::StrokeKind::Inside);
        ui.painter().text(pos2(br.left() + 6.0, br.center().y), egui::Align2::LEFT_CENTER, &header, crate::theme::small(), t.text);
        icons::paint(ui.painter(), Rect::from_center_size(pos2(br.right() - 10.0, br.center().y), vec2(10.0, 10.0)), Icon::ChevronDown, false);
        if count > 0 {
            // Narrow the selection to one object type.
            egui::Popup::from_toggle_button_response(&resp).width(w - 10.0).close_behavior(egui::PopupCloseBehavior::CloseOnClick).show(|ui| {
                for (ty, hs) in &types {
                    if ui.button(format!("{} ({})", crate::i18n::t(ty), hs.len())).clicked() {
                        run = Some(("select", json!({ "handles": hs })));
                    }
                }
            });
        }
        let tip = if pickadd {
            crate::tl!("Toggle PICKADD (on: picks add to the selection)")
        } else {
            crate::tl!("Toggle PICKADD (off: each pick replaces the selection)")
        };
        if icons::button(ui, Icon::PickAdd, 22.0, tip, pickadd).clicked() {
            run = Some(("setvar", json!({ "name": "PICKADD", "value": i32::from(!pickadd) })));
        }
        if icons::button(ui, Icon::SelectObjects, 22.0, crate::tl!("Select Objects"), false).clicked() {
            start = Some("select");
        }
        if icons::button(ui, Icon::QuickSelect, 22.0, crate::tl!("Quick Select"), false).clicked() {
            start = Some("ui.dialog.qselect");
        }
    });
    if let Some((c, p)) = run {
        let _ = app.run(c, p);
    }
    if let Some(c) = start {
        app.start(c);
    }
}

pub(crate) fn properties_section(app: &mut CadApp, ui: &mut egui::Ui) {
    PROP_COLLAPSED.with(|c| c.set(false));
    properties_header(app, ui);
    let sel = app.session.selection();
    let Ok(d) = app.session.doc() else { return };
    ui.add_space(4.0);
    // Rows touch, as in the reference program's property grid (19 px apart).
    ui.spacing_mut().item_spacing.y = 0.0;
    let h = &d.header;
    // Lengths are shown as the drawing's units say (UNITS), and read back in any format.
    let (lu, lp) = (h.i64("LUNITS", 2), h.i64("LUPREC", 4));
    let len = |v: f64| cadcraft_engine::units::format_distance(v, lu, lp);
    let mut bad: Option<String> = None;
    if sel.is_empty() {
        // Current properties for new objects; each row runs the command that sets it.
        let layers: Vec<String> = d.layers.iter().map(|l| l.name.clone()).collect();
        let linetypes: Vec<String> = d.linetypes.iter().map(|l| l.name.clone()).collect();
        let mut action: Option<(&str, Value)> = None;
        let mut act = |c: &'static str, p: Value| action = Some((c, p));
        prop_group(ui, "General");
        prop_row(ui, "Color", |ui| {
            ui.menu_button(format!("■ {}", crate::i18n::t(&Color::from_aci(h.i64("CECOLOR", 256) as i16).name())), |ui| {
                for (n, c) in [
                    ("ByLayer", 256),
                    ("ByBlock", 0),
                    ("Red", 1),
                    ("Yellow", 2),
                    ("Green", 3),
                    ("Cyan", 4),
                    ("Blue", 5),
                    ("Magenta", 6),
                    ("White", 7),
                ] {
                    if ui.button(crate::i18n::t(n)).clicked() {
                        act("color", json!({ "color": c }));
                        ui.close();
                    }
                }
            });
        });
        prop_row(ui, "Layer", |ui| {
            if let Some(l) = pick_menu(ui, &h.str("CLAYER", "0"), layers) {
                act("layer.current", json!({ "name": l }));
            }
        });
        prop_row(ui, "Linetype", |ui| {
            let items = ["ByLayer", "ByBlock"]
                .map(String::from)
                .into_iter()
                .chain(linetypes.into_iter().filter(|l| !["ByLayer", "ByBlock"].contains(&l.as_str())));
            if let Some(l) = pick_menu(ui, &h.str("CELTYPE", "ByLayer"), items) {
                act("linetype", json!({ "current": l }));
            }
        });
        prop_row(ui, "Linetype scale", |ui| {
            if let Some(f) = number(edit_field(ui, ui.id().with("cur_celtscale"), format!("{:.4}", h.f64("CELTSCALE", 1.0))), &mut bad) {
                act("setvar", json!({ "name": "CELTSCALE", "value": f }));
            }
        });
        prop_row(ui, "Lineweight", |ui| {
            ui.menu_button(crate::i18n::t(&cadcraft_doc::Lineweight::from_dxf(h.i64("CELWEIGHT", -1) as i16).name()), |ui| {
                for n in ["ByLayer", "ByBlock", "Default"] {
                    if ui.button(crate::i18n::t(n)).clicked() {
                        act("lweight", json!({ "lineweight": n }));
                        ui.close();
                    }
                }
                for v in cadcraft_doc::Lineweight::STANDARD {
                    if ui.button(format!("{:.2} mm", f64::from(v) / 100.0)).clicked() {
                        act("lweight", json!({ "lineweight": f64::from(v) / 100.0 }));
                        ui.close();
                    }
                }
            });
        });
        prop_row(ui, "Transparency", |ui| unavailable(ui, "ByLayer"));
        prop_row(ui, "Thickness", |ui| {
            if let Some(f) = number(edit_field(ui, ui.id().with("cur_thickness"), len(h.f64("THICKNESS", 0.0))), &mut bad) {
                act("setvar", json!({ "name": "THICKNESS", "value": f }));
            }
        });
        prop_group(ui, "3D Visualization");
        prop_row(ui, "Material", |ui| read_only(ui, "ByLayer"));
        prop_group(ui, "Plot style category");
        // The current layout's plot style table; named tables give the current plot style.
        let space = app.session.layout_space();
        let layout = space.layout().and_then(|n| d.layout(n).map(|l| (n.to_string(), l.page.plot_style_table.clone())));
        let table = layout.as_ref().and_then(|(_, t)| cadcraft_doc::plot_style_table(d, t));
        match table.as_ref().filter(|t| !t.is_color_dependent()) {
            Some(t) => prop_row(ui, "Plot style", |ui| {
                let items = ["ByLayer", "ByBlock"].map(String::from).into_iter().chain(t.styles.iter().map(|s| s.name.clone()));
                if let Some(n) = pick_menu(ui, &h.str("CPLOTSTYLE", "ByLayer"), items) {
                    act("plotstyle", json!({ "name": n }));
                }
            }),
            None => prop_row(ui, "Plot style", |ui| read_only(ui, "ByColor")),
        }
        match &layout {
            Some((name, current)) => prop_row(ui, "Plot style table", |ui| {
                let shown = if current.trim().is_empty() { "None".to_string() } else { current.clone() };
                let items = std::iter::once("None".to_string()).chain(cadcraft_doc::plot_style_table_names(d));
                if let Some(n) = pick_menu(ui, &shown, items) {
                    act("pagesetup", json!({ "layout": name, "plotStyleTable": n }));
                }
            }),
            None => prop_row(ui, "Plot style table", |ui| unavailable(ui, "None")),
        }
        let attached = layout.as_ref().map(|(n, _)| n.clone()).unwrap_or_else(|| "Model".into());
        prop_row(ui, "Plot style attached to", |ui| read_only(ui, &attached));
        let kind = match &table {
            Some(t) if t.is_color_dependent() => "Color-dependent",
            Some(_) => "Named",
            None => "Not available",
        };
        prop_row(ui, "Plot table type", |ui| read_only(ui, kind));
        // The view: its centre and size in drawing units, as the reference program lists them.
        prop_group(ui, "View");
        let view = app.session.state().map(|s| s.view()).unwrap_or_default();
        let aspect = app.canvas.rect.map_or(1.6, |r| f64::from(r.width() / r.height().max(1.0)));
        prop_row(ui, "Center X", |ui| read_only(ui, &len(view.center.x)));
        prop_row(ui, "Center Y", |ui| read_only(ui, &len(view.center.y)));
        prop_row(ui, "Center Z", |ui| read_only(ui, &len(0.0)));
        prop_row(ui, "Height", |ui| read_only(ui, &len(view.height)));
        prop_row(ui, "Width", |ui| read_only(ui, &len(view.height * aspect)));
        prop_group(ui, "Misc");
        prop_row(ui, "Annotation scale", |ui| read_only(ui, &h.str("CANNOSCALE", "1:1")));
        let mut ucs_icon = app.ui.show_ucs_icon;
        prop_row(ui, "UCS icon On", |ui| {
            if let Some(v) = pick_menu(ui, if ucs_icon { "Sì" } else { "No" }, ["Sì".to_string(), "No".to_string()]) {
                ucs_icon = v == "Sì";
            }
        });
        prop_row(ui, "UCS icon at origin", |ui| read_only(ui, "Yes"));
        prop_row(ui, "UCS per viewport", |ui| read_only(ui, "Yes"));
        prop_row(ui, "UCS Name", |ui| read_only(ui, ""));
        prop_row(ui, "Visual Style", |ui| read_only(ui, "Wireframe 2D"));
        PROP_COLLAPSED.with(|c| c.set(false));
        if ucs_icon != app.ui.show_ucs_icon {
            app.ui.show_ucs_icon = ucs_icon;
        }
        if let Some((c, p)) = action {
            let _ = app.run(c, p);
        }
        report_bad(app, bad);
        return;
    }
    // Selected objects: common + geometry for a single object.
    let first = sel.first().and_then(|h| d.entity(*h)).map(|e| (**e).clone());
    let Some(e) = first else { return };
    let same = |f: &dyn Fn(&cadcraft_doc::Entity) -> String| -> String {
        let vals: Vec<String> = sel.iter().filter_map(|h| d.entity(*h)).map(|e| f(e)).collect();
        match vals.first() {
            Some(v0) if vals.iter().all(|v| v == v0) => v0.clone(),
            _ => "*VARIES*".into(),
        }
    };
    let selected_color = Some(e.common.color).filter(|c| sel.iter().filter_map(|h| d.entity(*h)).all(|e| e.common.color == *c));
    let color = selected_color.map_or_else(|| "*VARIES*".into(), Color::name);
    let effective_color = |e: &cadcraft_doc::Entity| {
        let layer = d.layer(&e.common.layer).map_or(Color::WHITE, |l| l.color);
        e.common.color.resolve(layer, Color::WHITE)
    };
    let resolved_color = sel
        .first()
        .and_then(|h| d.entity(*h))
        .map(|e| effective_color(e))
        .filter(|c| sel.iter().filter_map(|h| d.entity(*h)).all(|e| effective_color(e) == *c))
        .unwrap_or(Rgb(255, 255, 255));
    let layer = same(&|e| e.common.layer.clone());
    let linetype = same(&|e| e.common.linetype.clone());
    let lts = same(&|e| format!("{:.4}", e.common.ltscale));
    let lw = same(&|e| e.common.lineweight.name());
    let tr = same(&|e| e.common.transparency.name());
    let layers: Vec<String> = d.layers.iter().map(|l| l.name.clone()).collect();
    let linetypes: Vec<String> = d.linetypes.iter().map(|l| l.name.clone()).collect();
    let ids: Vec<String> = sel.iter().map(|h| h.hex()).collect();
    let mut set: Option<Value> = None;
    let mut custom_set: Option<Value> = None;
    prop_group(ui, "General");
    prop_row(ui, "Color", |ui| {
        let width = (ui.available_width() - 10.0).max(0.0);
        if let Some(c) = crate::layers::color_button_resolved(
            ui,
            egui::Id::new(("properties_color", &ids)),
            selected_color.unwrap_or(Color::ByLayer),
            resolved_color,
            &color,
            true,
            width,
        ) {
            set = Some(json!({ "handles": ids, "color": c.name() }));
        }
    });
    prop_row(ui, "Layer", |ui| {
        ui.menu_button(layer.clone(), |ui| {
            egui::ScrollArea::vertical().id_salt("properties_layer_menu").max_height(300.0).show(ui, |ui| {
                for l in &layers {
                    if ui.button(l).clicked() {
                        set = Some(json!({ "handles": ids, "layer": l }));
                        ui.close();
                    }
                }
            });
        });
    });
    prop_row(ui, "Linetype", |ui| {
        ui.menu_button(if ["ByLayer", "ByBlock", "*VARIES*"].contains(&linetype.as_str()) { crate::i18n::t(&linetype) } else { &linetype }, |ui| {
            for l in std::iter::once("ByLayer".to_string())
                .chain(std::iter::once("ByBlock".to_string()))
                .chain(linetypes.iter().filter(|l| !["ByLayer", "ByBlock"].contains(&l.as_str())).cloned())
            {
                if ui.button(if ["ByLayer", "ByBlock"].contains(&l.as_str()) { crate::i18n::t(&l) } else { &l }).clicked() {
                    set = Some(json!({ "handles": ids, "linetype": l }));
                    ui.close();
                }
            }
        });
    });
    prop_row(ui, "Linetype scale", |ui| {
        if let Some(f) = number(edit_field(ui, ui.id().with(("lts", &ids)), lts.clone()), &mut bad) {
            set = Some(json!({ "handles": ids, "ltscale": f }));
        }
    });
    prop_row(ui, "Plot style", |ui| read_only(ui, &if e.common.plot_style.is_empty() { "ByColor".to_string() } else { e.common.plot_style.clone() }));
    prop_row(ui, "Lineweight", |ui| {
        ui.menu_button(crate::i18n::t(&lw), |ui| {
            for n in ["ByLayer", "ByBlock", "Default"] {
                if ui.button(crate::i18n::t(n)).clicked() {
                    set = Some(json!({ "handles": ids, "lineweight": n }));
                    ui.close();
                }
            }
            for v in cadcraft_doc::Lineweight::STANDARD {
                if ui.button(format!("{:.2} mm", f64::from(v) / 100.0)).clicked() {
                    set = Some(json!({ "handles": ids, "lineweight": f64::from(v) / 100.0 }));
                    ui.close();
                }
            }
        });
    });
    prop_row(ui, "Transparency", |ui| {
        ui.menu_button(crate::i18n::t(&tr), |ui| {
            for v in ["ByLayer", "ByBlock"] {
                if ui.button(crate::i18n::t(v)).clicked() {
                    set = Some(json!({ "handles": ids, "transparency": v }));
                    ui.close();
                }
            }
            ui.separator();
            // A fixed percentage, committed when the drag or edit ends.
            let tid = egui::Id::new(("prop_tr", &ids));
            let cur = tr.parse::<u8>().ok();
            let mut pct = ui.data_mut(|d| d.get_temp::<u8>(tid)).or(cur).unwrap_or(0);
            ui.horizontal(|ui| {
                ui.label(crate::tl!("Percent"));
                let r = ui.add(egui::DragValue::new(&mut pct).range(0..=90).speed(0.5));
                if r.dragged() || r.has_focus() {
                    ui.data_mut(|d| d.insert_temp(tid, pct));
                }
                if r.drag_stopped() || r.lost_focus() {
                    if cur != Some(pct) {
                        set = Some(json!({ "handles": ids, "transparency": pct }));
                    }
                    ui.data_mut(|d| d.remove::<u8>(tid));
                }
            });
        });
    });
    prop_row(ui, "Hyperlink", |ui| read_only(ui, ""));
    let thick = same(&|e| len(e.common.thickness));
    prop_row(ui, "Thickness", |ui| {
        if let Some(f) = number(edit_field(ui, ui.id().with(("thick", &ids)), thick.clone()), &mut bad) {
            set = Some(json!({ "handles": ids, "thickness": f }));
        }
    });
    prop_group(ui, "3D Visualization");
    prop_row(ui, "Material", |ui| read_only(ui, "ByLayer"));
    if sel.len() == 1 {
        // The first category after General: Text for texts, Misc for dimensions, else Geometry.
        prop_group(
            ui,
            match &e.kind {
                EntityKind::Text(_) | EntityKind::MText(_) => "Text",
                EntityKind::Dimension(_) | EntityKind::MLeader(_) | EntityKind::Leader(_) => "Misc",
                EntityKind::Hatch(_) => "Hatch pattern",
                EntityKind::Table(_) => "Table",
                _ => "Geometry",
            },
        );
        let real = |v: f64| format!("{v:.4}");
        // Rotations show as the drawing measures directions (ANGBASE, ANGDIR).
        let angles = app.session.angle_settings();
        let num = |ui: &mut egui::Ui, label: &str, key: &str, shown: String, set: &mut Option<Value>, bad: &mut Option<String>, ids: &Vec<String>| {
            prop_row(ui, label, |ui| {
                if let Some(f) = number(edit_field(ui, ui.id().with((key, ids)), shown), bad) {
                    *set = Some(json!({ "handles": ids, key: f }));
                }
            });
        };
        match &e.kind {
            EntityKind::Line(l) => {
                prop_row(ui, "Start X", |ui| {
                    if let Some(f) = number(edit_field(ui, ui.id().with(("sx", &ids)), len(l.a.x)), &mut bad) {
                        set = Some(json!({ "handles": ids, "start": [f, l.a.y] }));
                    }
                });
                prop_row(ui, "Start Y", |ui| {
                    if let Some(f) = number(edit_field(ui, ui.id().with(("sy", &ids)), len(l.a.y)), &mut bad) {
                        set = Some(json!({ "handles": ids, "start": [l.a.x, f] }));
                    }
                });
                prop_row(ui, "Start Z", |ui| read_only(ui, &len(l.a.z)));
                prop_row(ui, "End X", |ui| {
                    if let Some(f) = number(edit_field(ui, ui.id().with(("ex", &ids)), len(l.b.x)), &mut bad) {
                        set = Some(json!({ "handles": ids, "end": [f, l.b.y] }));
                    }
                });
                prop_row(ui, "End Y", |ui| {
                    if let Some(f) = number(edit_field(ui, ui.id().with(("ey", &ids)), len(l.b.y)), &mut bad) {
                        set = Some(json!({ "handles": ids, "end": [l.b.x, f] }));
                    }
                });
                prop_row(ui, "End Z", |ui| read_only(ui, &len(l.b.z)));
                let dlt = l.b.xy() - l.a.xy();
                prop_row(ui, "Delta X", |ui| read_only(ui, &len(dlt.x)));
                prop_row(ui, "Delta Y", |ui| read_only(ui, &len(dlt.y)));
                prop_row(ui, "Delta Z", |ui| read_only(ui, &len(l.b.z - l.a.z)));
                // Length and angle keep the start point and move the end point.
                num(ui, "Length", "length", len(dlt.len()), &mut set, &mut bad, &ids);
                num(ui, "Angle", "angle", real(dlt.angle().to_degrees()), &mut set, &mut bad, &ids);
            }
            EntityKind::Circle(c) => {
                num(ui, "Center X", "cx", len(c.center.x), &mut set, &mut bad, &ids);
                num(ui, "Center Y", "cy", len(c.center.y), &mut set, &mut bad, &ids);
                prop_row(ui, "Center Z", |ui| read_only(ui, &len(c.center.z)));
                num(ui, "Radius", "radius", len(c.radius), &mut set, &mut bad, &ids);
                num(ui, "Diameter", "diameter", len(c.radius * 2.0), &mut set, &mut bad, &ids);
                num(ui, "Circumference", "circumference", len(c.radius * std::f64::consts::TAU), &mut set, &mut bad, &ids);
                num(ui, "Area", "area", real(c.radius * c.radius * std::f64::consts::PI), &mut set, &mut bad, &ids);
                let n = e.common.extrusion;
                prop_row(ui, "Normal X", |ui| read_only(ui, &real(n.x)));
                prop_row(ui, "Normal Y", |ui| read_only(ui, &real(n.y)));
                prop_row(ui, "Normal Z", |ui| read_only(ui, &real(n.z)));
                if let Some(v) = &mut set
                    && let Some(o) = v.as_object_mut()
                {
                    if let Some(x) = o.remove("cx") {
                        o.insert("center".into(), json!([x, c.center.y]));
                    }
                    if let Some(y) = o.remove("cy") {
                        o.insert("center".into(), json!([c.center.x, y]));
                    }
                }
            }
            EntityKind::Arc(a) => {
                let (sx, sy) = (a.center.x + a.radius * a.start.cos(), a.center.y + a.radius * a.start.sin());
                let (ex, ey) = (a.center.x + a.radius * a.end.cos(), a.center.y + a.radius * a.end.sin());
                let mut sweep = a.end - a.start;
                while sweep <= 0.0 {
                    sweep += std::f64::consts::TAU;
                }
                prop_row(ui, "Start X", |ui| read_only(ui, &len(sx)));
                prop_row(ui, "Start Y", |ui| read_only(ui, &len(sy)));
                prop_row(ui, "Start Z", |ui| read_only(ui, &len(a.center.z)));
                prop_row(ui, "Center X", |ui| read_only(ui, &len(a.center.x)));
                prop_row(ui, "Center Y", |ui| read_only(ui, &len(a.center.y)));
                prop_row(ui, "Center Z", |ui| read_only(ui, &len(a.center.z)));
                prop_row(ui, "End X", |ui| read_only(ui, &len(ex)));
                prop_row(ui, "End Y", |ui| read_only(ui, &len(ey)));
                prop_row(ui, "End Z", |ui| read_only(ui, &len(a.center.z)));
                num(ui, "Radius", "radius", len(a.radius), &mut set, &mut bad, &ids);
                num(ui, "Start angle", "startAngle", real(a.start.to_degrees()), &mut set, &mut bad, &ids);
                num(ui, "End angle", "endAngle", real(a.end.to_degrees()), &mut set, &mut bad, &ids);
                prop_row(ui, "Total angle", |ui| read_only(ui, &real(sweep.to_degrees())));
                prop_row(ui, "Arc length", |ui| read_only(ui, &len(a.radius * sweep)));
                // The area between the arc and its chord, as the reference program shows it.
                prop_row(ui, "Area", |ui| read_only(ui, &real(a.radius * a.radius * (sweep - sweep.sin()) / 2.0)));
                let n = e.common.extrusion;
                prop_row(ui, "Normal X", |ui| read_only(ui, &real(n.x)));
                prop_row(ui, "Normal Y", |ui| read_only(ui, &real(n.y)));
                prop_row(ui, "Normal Z", |ui| read_only(ui, &real(n.z)));
            }
            EntityKind::Text(tx) => {
                prop_row(ui, "Contents", |ui| {
                    if let Some(s) = edit_field(ui, ui.id().with(("txt", &ids)), tx.value.clone()) {
                        set = Some(json!({ "handles": ids, "text": s }));
                    }
                });
                prop_row(ui, "Style", |ui| read_only(ui, &tx.style));
                prop_row(ui, "Annotative", |ui| read_only(ui, if e.common.anno_scales.is_empty() { "No" } else { "Yes" }));
                let justify = match tx.halign {
                    cadcraft_doc::HAlign::Left => "Left",
                    cadcraft_doc::HAlign::Center => "Center",
                    cadcraft_doc::HAlign::Right => "Right",
                    _ => "Left",
                };
                prop_row(ui, "Justify", |ui| read_only(ui, justify));
                num(ui, "Height", "height", len(tx.height), &mut set, &mut bad, &ids);
                num(ui, "Rotation", "rotation", real(angles.shown(tx.rotation).to_degrees()), &mut set, &mut bad, &ids);
                num(ui, "Width factor", "widthFactor", real(tx.width_factor), &mut set, &mut bad, &ids);
                num(ui, "Oblique angle", "obliqueAngle", real(tx.oblique.to_degrees()), &mut set, &mut bad, &ids);
                prop_group(ui, "Geometry");
                prop_row(ui, "Position X", |ui| read_only(ui, &len(tx.insert.x)));
                prop_row(ui, "Position Y", |ui| read_only(ui, &len(tx.insert.y)));
                prop_row(ui, "Position Z", |ui| read_only(ui, &len(tx.insert.z)));
                prop_group(ui, "Misc");
                prop_row(ui, "Upside down", |ui| read_only(ui, "No"));
                prop_row(ui, "Backward", |ui| read_only(ui, "No"));
            }
            EntityKind::MText(tx) => {
                prop_row(ui, "Contents", |ui| {
                    if let Some(s) = edit_field(ui, ui.id().with(("mtxt", &ids)), tx.contents.clone()) {
                        set = Some(json!({ "handles": ids, "text": s }));
                    }
                });
                prop_row(ui, "Style", |ui| read_only(ui, &tx.style));
                prop_row(ui, "Annotative", |ui| read_only(ui, if e.common.anno_scales.is_empty() { "No" } else { "Yes" }));
                let attach = match tx.attach {
                    1 => "Top left",
                    2 => "Top center",
                    3 => "Top right",
                    4 => "Middle left",
                    5 => "Middle center",
                    6 => "Middle right",
                    7 => "Bottom left",
                    8 => "Bottom center",
                    9 => "Bottom right",
                    _ => "Top left",
                };
                prop_row(ui, "Justify", |ui| read_only(ui, attach));
                num(ui, "Text height", "height", len(tx.height), &mut set, &mut bad, &ids);
                prop_row(ui, "Rotation", |ui| read_only(ui, &real(angles.shown(tx.rotation).to_degrees())));
                prop_row(ui, "Line space factor", |ui| read_only(ui, &real(tx.line_spacing)));
                prop_row(ui, "Line space style", |ui| read_only(ui, if tx.line_spacing_exact { "Exactly" } else { "At least" }));
                num(ui, "Defined width", "width", len(tx.width), &mut set, &mut bad, &ids);
                prop_group(ui, "Geometry");
                prop_row(ui, "Position X", |ui| read_only(ui, &len(tx.insert.x)));
                prop_row(ui, "Position Y", |ui| read_only(ui, &len(tx.insert.y)));
                prop_row(ui, "Position Z", |ui| read_only(ui, &len(tx.insert.z)));
            }
            EntityKind::Ellipse(el) => {
                let major = (el.major.x * el.major.x + el.major.y * el.major.y + el.major.z * el.major.z).sqrt();
                let minor = major * el.ratio;
                let mut sweep = el.end - el.start;
                while sweep <= 0.0 {
                    sweep += std::f64::consts::TAU;
                }
                prop_row(ui, "Center X", |ui| {
                    if let Some(f) = number(edit_field(ui, ui.id().with(("elcx", &ids)), len(el.center.x)), &mut bad) {
                        set = Some(json!({ "handles": ids, "center": [f, el.center.y] }));
                    }
                });
                prop_row(ui, "Center Y", |ui| {
                    if let Some(f) = number(edit_field(ui, ui.id().with(("elcy", &ids)), len(el.center.y)), &mut bad) {
                        set = Some(json!({ "handles": ids, "center": [el.center.x, f] }));
                    }
                });
                prop_row(ui, "Center Z", |ui| read_only(ui, &len(el.center.z)));
                num(ui, "Major radius", "majorRadius", len(major), &mut set, &mut bad, &ids);
                num(ui, "Minor radius", "minorRadius", len(minor), &mut set, &mut bad, &ids);
                prop_row(ui, "Radius ratio", |ui| read_only(ui, &real(el.ratio)));
                prop_row(ui, "Start angle", |ui| read_only(ui, &real(el.start.to_degrees())));
                prop_row(ui, "End angle", |ui| read_only(ui, &real(el.end.to_degrees())));
                // The full ellipse's area; a part of one is the sector of the parameter sweep.
                prop_row(ui, "Area", |ui| read_only(ui, &real(major * minor * sweep / 2.0)));
            }
            EntityKind::LwPolyline(pl) => {
                if let Some(v) = pl.vertices.first() {
                    prop_row(ui, "Current vertex", |ui| read_only(ui, "1"));
                    prop_row(ui, "Vertex X", |ui| read_only(ui, &len(v.p.x)));
                    prop_row(ui, "Vertex Y", |ui| read_only(ui, &len(v.p.y)));
                    prop_row(ui, "Start segment width", |ui| read_only(ui, &len(v.start_width)));
                    prop_row(ui, "End segment width", |ui| read_only(ui, &len(v.end_width)));
                }
                num(ui, "Global width", "width", len(pl.const_width), &mut set, &mut bad, &ids);
                num(ui, "Elevation", "elevation", len(pl.elevation), &mut set, &mut bad, &ids);
                let g = cadcraft_geom::Polyline { vertices: pl.vertices.clone(), closed: pl.closed };
                prop_row(ui, "Area", |ui| read_only(ui, &format!("{:.4}", g.area().abs())));
                prop_row(ui, "Length", |ui| read_only(ui, &len(g.len())));
                prop_group(ui, "Misc");
                prop_row(ui, "Closed", |ui| {
                    let mut c = pl.closed;
                    let label = if c { "Yes" } else { "No" };
                    if ui.checkbox(&mut c, crate::i18n::t(label)).changed() {
                        set = Some(json!({ "handles": ids, "closed": c }));
                    }
                });
                prop_row(ui, "Linetype generation", |ui| read_only(ui, if pl.plinegen { "Enabled" } else { "Disabled" }));
            }
            EntityKind::Hatch(hh) => {
                prop_row(ui, "Pattern", |ui| {
                    ui.menu_button(hh.pattern.clone(), |ui| {
                        if let Some(name) = patterns::menu(ui, &hh.pattern) {
                            set = Some(json!({ "handles": ids, "pattern": name }));
                            ui.close();
                        }
                    });
                });
                num(ui, "Scale", "scale", real(hh.scale), &mut set, &mut bad, &ids);
                num(ui, "Angle", "angle", real(hh.angle.to_degrees()), &mut set, &mut bad, &ids);
                prop_row(ui, "Type", |ui| {
                    read_only(
                        ui,
                        if hh.solid {
                            "Solid"
                        } else if hh.gradient.is_some() {
                            "Gradient"
                        } else {
                            "Predefined"
                        },
                    )
                });
                prop_row(ui, "Origin X", |ui| read_only(ui, &len(hh.origin.x)));
                prop_row(ui, "Origin Y", |ui| read_only(ui, &len(hh.origin.y)));
                prop_group(ui, "Geometry");
                prop_row(ui, "Elevation", |ui| read_only(ui, &len(hh.elevation)));
                prop_group(ui, "Misc");
                prop_row(ui, "Associative", |ui| read_only(ui, if hh.associative { "Yes" } else { "No" }));
                prop_row(ui, "Annotative", |ui| read_only(ui, if e.common.anno_scales.is_empty() { "No" } else { "Yes" }));
                prop_row(ui, "Island detection style", |ui| {
                    read_only(
                        ui,
                        match hh.style {
                            1 => "Outer",
                            2 => "Ignore",
                            _ => "Normal",
                        },
                    )
                });
            }
            EntityKind::Dimension(dm) => {
                prop_row(ui, "Dim style", |ui| {
                    if let Some(n) = pick_menu(ui, &dm.style, d.dim_styles.iter().map(|st| st.name.clone())) {
                        set = Some(json!({ "handles": ids, "dimStyle": n }));
                    }
                });
                prop_row(ui, "Annotative", |ui| read_only(ui, if e.common.anno_scales.is_empty() { "No" } else { "Yes" }));
                // The style's values with this dimension's own overrides; editing one overrides
                // it for the selected dimensions, as AutoCAD's Properties palette does.
                let st = d.dim_style(&dm.style).cloned().unwrap_or_default().with_overrides(&dm.overrides);
                prop_group(ui, "Lines & Arrows");
                num(ui, "Arrow size", "arrowSize", len(st.arrow_size), &mut set, &mut bad, &ids);
                prop_group(ui, "Text");
                num(ui, "Text height", "textHeight", len(st.text_height), &mut set, &mut bad, &ids);
                prop_row(ui, "Text rotation", |ui| read_only(ui, &real(dm.text_rotation.to_degrees())));
                prop_row(ui, "Measurement", |ui| read_only(ui, &len(dm.measurement)));
                prop_row(ui, "Text override (local)", |ui| {
                    if let Some(s) = edit_field(ui, ui.id().with(("dimtxt", &ids)), dm.text.clone()) {
                        set = Some(json!({ "handles": ids, "textOverride": s }));
                    }
                });
                prop_group(ui, "Fit");
                num(ui, "Dim scale overall", "dimScale", real(st.scale), &mut set, &mut bad, &ids);
                prop_group(ui, "Primary Units");
                prop_row(ui, "Precision", |ui| {
                    let cur = st.decimals.to_string();
                    if let Some(n) = pick_menu(ui, &cur, (0..=8).map(|n: u8| n.to_string())).and_then(|n| n.parse::<u8>().ok()) {
                        set = Some(json!({ "handles": ids, "precision": n }));
                    }
                });
                dimension_alt_and_tolerances(ui, &st, &ids, &len, &mut set, &mut bad);
            }
            EntityKind::Insert(i) => {
                // A dynamic block reference shows its dynamic block's name, not its anonymous
                // block's (`*U12`), and its custom properties below.
                let custom = custom_properties(ui, app, e.handle);
                let name = custom.as_ref().map_or_else(|| i.block.clone(), |(n, _)| n.clone());
                prop_row(ui, "Name", |ui| read_only(ui, &name));
                prop_row(ui, "Position X", |ui| read_only(ui, &len(i.insert.x)));
                prop_row(ui, "Position Y", |ui| read_only(ui, &len(i.insert.y)));
                prop_row(ui, "Position Z", |ui| read_only(ui, &len(i.insert.z)));
                num(ui, "Scale", "scale", real(i.scale.x), &mut set, &mut bad, &ids);
                prop_row(ui, "Scale X", |ui| read_only(ui, &real(i.scale.x)));
                prop_row(ui, "Scale Y", |ui| read_only(ui, &real(i.scale.y)));
                prop_row(ui, "Scale Z", |ui| read_only(ui, &real(i.scale.z)));
                prop_group(ui, "Misc");
                num(ui, "Rotation", "rotation", real(angles.shown(i.rotation).to_degrees()), &mut set, &mut bad, &ids);
                if !i.attribs.is_empty() {
                    prop_group(ui, "Attributes");
                    for a in &i.attribs {
                        prop_row(ui, &a.tag, |ui| read_only(ui, &a.text.value));
                    }
                }
                if let Some((_, props)) = custom.filter(|(_, p)| !p.is_empty()) {
                    prop_group(ui, "Custom");
                    for p in &props {
                        prop_row(ui, &p.name, |ui| {
                            let picked = match (p.editable, p.choices.is_empty()) {
                                (true, false) => pick_menu(ui, &p.value, p.choices.iter().cloned()),
                                (true, true) => edit_field(ui, ui.id().with(("dynprop", e.handle, &p.name)), p.value.clone()),
                                (false, _) => {
                                    read_only(ui, &p.value);
                                    None
                                }
                            };
                            if let Some(v) = picked.filter(|v| *v != p.value) {
                                custom_set = Some(json!({ "handle": e.handle.hex(), "name": p.name, "value": v }));
                            }
                        });
                    }
                }
            }
            EntityKind::Point(pt) => {
                prop_row(ui, "Position X", |ui| {
                    if let Some(f) = number(edit_field(ui, ui.id().with(("ptx", &ids)), len(pt.p.x)), &mut bad) {
                        set = Some(json!({ "handles": ids, "position": [f, pt.p.y] }));
                    }
                });
                prop_row(ui, "Position Y", |ui| {
                    if let Some(f) = number(edit_field(ui, ui.id().with(("pty", &ids)), len(pt.p.y)), &mut bad) {
                        set = Some(json!({ "handles": ids, "position": [pt.p.x, f] }));
                    }
                });
                prop_row(ui, "Position Z", |ui| read_only(ui, &len(pt.p.z)));
            }
            EntityKind::Ray(r) | EntityKind::XLine(r) => {
                prop_row(ui, "Basepoint X", |ui| {
                    if let Some(f) = number(edit_field(ui, ui.id().with(("rbx", &ids)), len(r.base.x)), &mut bad) {
                        set = Some(json!({ "handles": ids, "basePoint": [f, r.base.y] }));
                    }
                });
                prop_row(ui, "Basepoint Y", |ui| {
                    if let Some(f) = number(edit_field(ui, ui.id().with(("rby", &ids)), len(r.base.y)), &mut bad) {
                        set = Some(json!({ "handles": ids, "basePoint": [r.base.x, f] }));
                    }
                });
                prop_row(ui, "Basepoint Z", |ui| read_only(ui, &len(r.base.z)));
                prop_row(ui, "Second point X", |ui| read_only(ui, &len(r.base.x + r.dir.x)));
                prop_row(ui, "Second point Y", |ui| read_only(ui, &len(r.base.y + r.dir.y)));
                prop_row(ui, "Second point Z", |ui| read_only(ui, &len(r.base.z + r.dir.z)));
                prop_row(ui, "Direction vector X", |ui| read_only(ui, &real(r.dir.x)));
                prop_row(ui, "Direction vector Y", |ui| read_only(ui, &real(r.dir.y)));
                prop_row(ui, "Direction vector Z", |ui| read_only(ui, &real(r.dir.z)));
            }
            EntityKind::Spline(sp) => {
                prop_row(ui, "Method", |ui| read_only(ui, if sp.fit.is_empty() { "CV" } else { "Fit" }));
                prop_row(ui, "Degree", |ui| read_only(ui, &sp.degree.to_string()));
                prop_row(ui, "Number of control vertices", |ui| read_only(ui, &sp.control.len().to_string()));
                if !sp.fit.is_empty() {
                    prop_row(ui, "Number of fit points", |ui| read_only(ui, &sp.fit.len().to_string()));
                }
                let b = sp.bounds();
                let tol = ((b.max - b.min).len() * 1e-4).max(1e-9);
                let pts = sp.tessellate(if tol.is_finite() { tol } else { 1.0 });
                let length: f64 = pts.windows(2).filter_map(|w| Some(w.first()?.dist(*w.get(1)?))).sum();
                prop_row(ui, "Length", |ui| read_only(ui, &len(length)));
                if sp.closed {
                    // The area the closed curve encloses (shoelace over its tessellation).
                    let twice: f64 = pts.iter().zip(pts.iter().cycle().skip(1)).map(|(a, b)| a.x * b.y - b.x * a.y).sum();
                    prop_row(ui, "Area", |ui| read_only(ui, &real(twice.abs() / 2.0)));
                }
                prop_group(ui, "Misc");
                prop_row(ui, "Closed", |ui| read_only(ui, if sp.closed { "Yes" } else { "No" }));
                prop_row(ui, "Periodic", |ui| read_only(ui, if sp.is_periodic() { "Yes" } else { "No" }));
                prop_row(ui, "Planar", |ui| read_only(ui, "Yes"));
            }
            EntityKind::Leader(l) => {
                prop_row(ui, "Dim style", |ui| read_only(ui, &l.style));
                prop_row(ui, "Leader type", |ui| read_only(ui, if l.spline { "Spline" } else { "Straight" }));
                prop_row(ui, "Arrowhead", |ui| read_only(ui, if l.arrow { "Yes" } else { "No" }));
                prop_row(ui, "Vertices", |ui| read_only(ui, &l.vertices.len().to_string()));
                if let Some(v) = l.vertices.first() {
                    prop_group(ui, "Geometry");
                    prop_row(ui, "Vertex X", |ui| read_only(ui, &len(v.x)));
                    prop_row(ui, "Vertex Y", |ui| read_only(ui, &len(v.y)));
                }
            }
            EntityKind::MLeader(m) => {
                prop_row(ui, "Multileader style", |ui| read_only(ui, &m.style));
                prop_row(ui, "Annotative", |ui| read_only(ui, if e.common.anno_scales.is_empty() { "No" } else { "Yes" }));
                prop_group(ui, "Leaders");
                let kind = if m.leaders.is_empty() {
                    "None"
                } else if m.spline {
                    "Spline"
                } else {
                    "Straight"
                };
                prop_row(ui, "Leader type", |ui| read_only(ui, kind));
                num(ui, "Arrowhead size", "arrowSize", len(m.arrow_size), &mut set, &mut bad, &ids);
                prop_row(ui, "Landing distance", |ui| read_only(ui, &len(m.dogleg)));
                if let Some(tx) = &m.text {
                    prop_group(ui, "Text");
                    prop_row(ui, "Contents", |ui| read_only(ui, &tx.contents));
                    prop_row(ui, "Text height", |ui| read_only(ui, &len(tx.height)));
                }
            }
            EntityKind::Table(tb) => {
                prop_row(ui, "Table style", |ui| read_only(ui, &tb.style));
                prop_row(ui, "Rows", |ui| read_only(ui, &tb.row_heights.len().to_string()));
                prop_row(ui, "Columns", |ui| read_only(ui, &tb.col_widths.len().to_string()));
                prop_row(ui, "Table width", |ui| read_only(ui, &len(tb.col_widths.iter().sum::<f64>())));
                prop_row(ui, "Table height", |ui| read_only(ui, &len(tb.row_heights.iter().sum::<f64>())));
                prop_group(ui, "Geometry");
                prop_row(ui, "Position X", |ui| read_only(ui, &len(tb.insert.x)));
                prop_row(ui, "Position Y", |ui| read_only(ui, &len(tb.insert.y)));
                prop_row(ui, "Position Z", |ui| read_only(ui, &len(tb.insert.z)));
            }
            EntityKind::Viewport(vp) => {
                prop_row(ui, "Center X", |ui| read_only(ui, &len(vp.center.x)));
                prop_row(ui, "Center Y", |ui| read_only(ui, &len(vp.center.y)));
                prop_row(ui, "Center Z", |ui| read_only(ui, &len(vp.center.z)));
                prop_row(ui, "Height", |ui| read_only(ui, &len(vp.height)));
                prop_row(ui, "Width", |ui| read_only(ui, &len(vp.width)));
                prop_group(ui, "Misc");
                prop_row(ui, "On", |ui| {
                    if let Some(on) = yes_no(ui, vp.on) {
                        set = Some(json!({ "handles": ids, "on": on }));
                    }
                });
                prop_row(ui, "Clipped", |ui| read_only(ui, if vp.clip.is_some() { "Yes" } else { "No" }));
                prop_row(ui, "Display locked", |ui| {
                    if let Some(l) = yes_no(ui, vp.locked) {
                        set = Some(json!({ "handles": ids, "locked": l }));
                    }
                });
                let scale = if vp.view_height > 0.0 { vp.height / vp.view_height } else { 1.0 };
                num(ui, "Custom scale", "customScale", real(scale), &mut set, &mut bad, &ids);
                prop_row(ui, "Visual Style", |ui| read_only(ui, "Wireframe 2D"));
            }
            EntityKind::Region(rg) => {
                prop_row(ui, "Area", |ui| read_only(ui, &real(rg.area())));
                prop_row(ui, "Perimeter", |ui| read_only(ui, &len(rg.perimeter())));
            }
            _ => {}
        }
    }
    PROP_COLLAPSED.with(|c| c.set(false));
    if let Some(mut p) = set {
        // A rotation is typed as shown (from ANGBASE, in the ANGDIR sense); properties.set takes it
        // from +X counterclockwise.
        if let Some(r) = p.get_mut("rotation")
            && let Some(v) = r.as_f64()
        {
            *r = json!(app.session.angle_settings().unshown(v.to_radians()).to_degrees());
        }
        let _ = app.run("properties.set", p);
    }
    report_bad(app, bad);
    if let Some(p) = custom_set {
        let _ = app.run("blocks.reference.set", p);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Services;
    use cadcraft_engine::Session;
    use egui::{Color32, Shape};

    fn contains_swatch(shape: &Shape, color: Color32) -> bool {
        match shape {
            Shape::Rect(r) => r.fill == color && (r.rect.width() - 12.0).abs() < 0.01 && (r.rect.height() - 12.0).abs() < 0.01,
            Shape::Vec(shapes) => shapes.iter().any(|shape| contains_swatch(shape, color)),
            _ => false,
        }
    }

    #[test]
    fn selected_bylayer_entity_paints_its_layer_color_swatch() {
        let mut app = CadApp::new(Session::default(), Services::default());
        app.run("layer.new", json!({ "name": "Blue", "color": 5, "current": true })).unwrap();
        let line = app.run("line", json!({ "points": [[0, 0], [10, 0]] })).unwrap();
        app.run("select", json!({ "handles": [line["handles"][0].clone()] })).unwrap();

        let ctx = egui::Context::default();
        let input = egui::RawInput { screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, vec2(400.0, 1200.0))), ..Default::default() };
        let mut painted_blue = false;
        for _ in 0..2 {
            app.logic(&ctx);
            let mut output = ctx.run_ui(input.clone(), |ui| properties_section(&mut app, ui));
            painted_blue = output.shapes.iter().any(|shape| contains_swatch(&shape.shape, Color32::from_rgb(0, 0, 255)));
            output.textures_delta.clear();
        }
        assert!(painted_blue, "a ByLayer entity on a blue layer needs a blue Properties swatch");
    }
}
