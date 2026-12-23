//! The Italian AutoCAD-style edition: the window laid out as AutoCAD 2025 for Windows (menu bar,
//! ribbon, Properties on the right, black model space), the Italian command names and aliases.
//! With CRAFT_UI_VISUAL_DIR set, the window is also saved as PNGs to look at.

use cadcraft_engine::Session;
use cadcraft_engine::cmd::resolve_alias;
use cadcraft_ui_egui::{CadApp, Services};
use egui::vec2;
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;

fn harness(tab: &str) -> Harness<'static, CadApp> {
    harness_sized(tab, vec2(1600.0, 900.0))
}

/// The window at `size` points (1 pixel per point).
fn harness_sized(tab: &str, size: egui::Vec2) -> Harness<'static, CadApp> {
    // As the app starts: no drawing until NEW makes Disegno1.
    let mut app = CadApp::new(Session::empty(), Services::default());
    app.apply_autocad_edition();
    app.run("new", serde_json::json!({})).unwrap();
    app.ui.start_tab = false;
    app.session.italian = true;
    app.ui.in_window_menu = true;
    app.windows_titlebar = true;
    app.ui.ribbon_tab = tab.into();
    for c in ["rectang 0,0 400,250", "circle 200,125 80", "line 0,0 400,250 ", "pline 50,50 350,50 350,200 "] {
        let _ = app.session.cmdline(c);
    }
    let _ = app.run("zoom.extents", serde_json::json!({}));
    let mut h = Harness::builder().with_size(size).with_pixels_per_point(1.0).build_ui_state(
        |ui, app: &mut CadApp| {
            app.logic(&ui.ctx().clone());
            app.ui(ui);
        },
        app,
    );
    h.run_steps(6);
    h
}

#[test]
fn la_finestra_e_come_autocad() {
    for tab in ["home", "insert", "annotate", "parametric", "view", "manage", "output"] {
        let mut h = harness(tab);
        if let Ok(dir) = std::env::var("CRAFT_UI_VISUAL_DIR") {
            std::fs::create_dir_all(&dir).unwrap();
            h.render().unwrap().save(format!("{dir}/autocad-it-{tab}.png")).unwrap();
        }
        // A label can be on a tab and a button both (Inserisci): any match will do.
        for label in ["Inizio", "Inserisci", "Annota", "Output"] {
            assert!(h.query_all_by_label(label).next().is_some(), "{tab}: no ribbon tab {label}");
        }
    }
    // The Properties palette with a line, then a circle, selected.
    for (kind, name) in [("LINE", "linea"), ("CIRCLE", "cerchio")] {
        let mut h = harness("home");
        let handle = {
            let app = h.state();
            let d = app.session.doc().unwrap();
            d.model.iter().find(|e| e.kind.type_name().eq_ignore_ascii_case(kind)).map(|e| e.handle.hex())
        };
        if let Some(handle) = handle {
            h.state_mut().run("select", serde_json::json!({ "handles": [handle] })).unwrap();
            h.run_steps(4);
            if let Ok(dir) = std::env::var("CRAFT_UI_VISUAL_DIR") {
                h.render().unwrap().save(format!("{dir}/autocad-it-proprieta-{name}.png")).unwrap();
            }
        }
    }
    // The whole window at the size of the reference screen (2560 x 1440), to set beside it.
    if let Ok(dir) = std::env::var("CRAFT_UI_VISUAL_DIR") {
        let mut h = harness_sized("home", vec2(2560.0, 1440.0));
        h.render().unwrap().save(format!("{dir}/autocad-it-schermo-2560.png")).unwrap();
    }
    let h = harness("home");
    for label in ["Linea", "Polilinea", "Cerchio", "Sposta", "Taglia", "Testo", "Quota", "Inserisci"] {
        assert!(h.query_all_by_label(label).next().is_some(), "no ribbon button {label}");
    }
}

#[test]
fn comandi_italiani_e_alias() {
    for (typed, id) in [
        ("linea", "line"),
        ("SPOSTA", "move"),
        ("taglia", "trim"),
        ("cerchio", "circle"),
        ("tt", "trim"),
        ("2", "line"),
        ("rr", "hatch"),
        ("u", "join"),
        ("c", "copy"),
        ("e", "extend"),
    ] {
        assert_eq!(resolve_alias(typed), id, "{typed}");
    }
    let mut s = Session::new();
    s.cmdline("cerchio 0,0 5").unwrap();
    s.cmdline("_circle 10,0 5").unwrap();
    assert_eq!(s.doc().unwrap().model.iter().count(), 2);
}

/// The Properties palette of the remaining object types (point, ray, xline, spline, dimension
/// with Alternate Units and Tolerances, multileader, table, region): each one shows without
/// panicking, and with CRAFT_UI_VISUAL_DIR set is saved to look at.
#[test]
fn proprieta_di_tutti_i_tipi() {
    use serde_json::json;
    let make: [(&str, &str, serde_json::Value); 8] = [
        ("punto", "point", json!({ "at": [10, 10] })),
        ("raggio", "ray", json!({ "base": [0, 0], "through": [10, 5] })),
        ("xlinea", "xline", json!({ "base": [0, 0], "angle": 30 })),
        ("spline", "spline", json!({ "fit": [[0, 0], [50, 40], [100, 0], [150, 30]] })),
        ("quota", "dimlinear", json!({ "p1": [0, 0], "p2": [100, 0], "at": [50, -20] })),
        ("multidirettrice", "mleader", json!({ "points": [[0, 0], [40, 30]], "text": "Nota" })),
        ("tabella", "table", json!({ "at": [0, 0], "rows": 3, "cols": 3 })),
        ("regione", "rectang", json!({ "p1": [0, 0], "p2": [40, 20] })),
    ];
    for (name, cmd, params) in make {
        let mut h = harness("home");
        let Ok(r) = h.state_mut().run(cmd, params) else { continue };
        let mut handle = r["handle"].as_str().or_else(|| r["handles"][0].as_str()).map(str::to_string);
        // REGION replaces the rectangle: pick the new region below.
        if name == "regione"
            && let Some(hd) = handle.clone()
            && h.state_mut().run("region", json!({ "handles": [hd] })).is_ok()
        {
            handle = None;
        }
        if handle.is_none() {
            handle = h.state().session.doc().ok().and_then(|d| d.model.last().map(|e| e.handle.hex()));
        }
        let Some(handle) = handle else { continue };
        h.state_mut().run("select", json!({ "handles": [handle] })).unwrap_or_else(|e| panic!("{name}: {e}"));
        h.run_steps(4);
        if let Ok(dir) = std::env::var("CRAFT_UI_VISUAL_DIR") {
            std::fs::create_dir_all(&dir).unwrap();
            h.render().unwrap().save(format!("{dir}/autocad-it-proprieta-{name}.png")).unwrap();
        }
    }
}

/// Ctrl+Z, the Undo button and the menu start the command id `u`: it undoes, even though the
/// Italian edition's alias U (typed) is UNISCI.
#[test]
fn annulla_da_menu_non_avvia_unisci() {
    let mut app = CadApp::new(Session::default(), Services::default());
    app.run("new", serde_json::json!({})).unwrap();
    app.apply_autocad_edition();
    let _ = app.session.cmdline("line 0,0 10,0 ");
    assert_eq!(app.session.doc().unwrap().model.len(), 1);
    app.start("u");
    assert!(app.session.running.is_none(), "U from a menu must not start JOIN");
    assert_eq!(app.session.doc().unwrap().model.len(), 0, "the line is undone");
    // Typed, U stays the alias of UNISCI.
    assert_eq!(resolve_alias("u"), "join");
}

/// While a command runs, the command line and its history read in Italian, the Italian options
/// work from the keyboard, and Recent Commands still finds the command.
#[test]
fn riga_di_comando_in_italiano() {
    let mut h = harness("home");
    h.state_mut().session.cmdline("linea 10,10 60,10 60,60").unwrap();
    h.run_steps(3);
    assert!(h.state().session.italian, "the Italian interface turns the Italian options on");
    if let Ok(dir) = std::env::var("CRAFT_UI_VISUAL_DIR") {
        h.render().unwrap().save(format!("{dir}/autocad-it-comando-linea.png")).unwrap();
    }
    let before = h.state().session.doc().unwrap().model.iter().count();
    h.state_mut().session.cmdline("c").unwrap();
    let s = &h.state().session;
    assert!(s.running.is_none(), "C is Chiudi");
    assert_eq!(s.doc().unwrap().model.iter().count(), before + 1);
    assert_eq!(s.recent_commands(1), ["line"]);
}

/// Clean screen (Ctrl+0, CLEANSCREENON/OFF, the status bar's last button) hides the ribbon and
/// the palettes and gives them back as they were; the status bar has the isolation, graphics and
/// clean screen buttons at its right end.
#[test]
fn schermo_pulito() {
    use serde_json::json;
    let mut h = harness("home");
    for label in ["Isola oggetti", "Prestazioni grafiche", "Schermo pulito"] {
        assert!(h.query_all_by_label(label).next().is_some(), "no status bar button {label}");
    }
    assert!(h.state().ui.show_ribbon && h.state().ui.show_palettes);
    let layout = serde_json::to_string(&h.state().ui.docking).unwrap();
    h.state_mut().run("cleanscreenon", json!({})).unwrap();
    h.run_steps(3);
    assert!(!h.state().ui.show_ribbon && !h.state().ui.show_palettes, "clean screen hides the ribbon and the palettes");
    assert!(h.state().ui.show_command_line && h.state().ui.show_status_bar);
    if let Ok(dir) = std::env::var("CRAFT_UI_VISUAL_DIR") {
        std::fs::create_dir_all(&dir).unwrap();
        h.render().unwrap().save(format!("{dir}/autocad-it-schermo-pulito.png")).unwrap();
    }
    // On twice keeps what the first time hid.
    h.state_mut().run("cleanscreenon", json!({})).unwrap();
    h.state_mut().cmdline("cleanscreenoff");
    h.run_steps(3);
    assert!(h.state().ui.show_ribbon && h.state().ui.show_palettes, "clean screen off shows them again");
    assert_eq!(serde_json::to_string(&h.state().ui.docking).unwrap(), layout, "the palettes come back where they were");
    // The button toggles.
    assert_eq!(h.state_mut().run("ui.cleanscreen", json!({})).unwrap()["cleanScreen"], true);
    assert_eq!(h.state_mut().run("ui.cleanscreen", json!({})).unwrap()["cleanScreen"], false);
    assert!(h.state().ui.clean_screen.is_none() && h.state().ui.show_ribbon);
}

/// LAYWALK typed opens the Layer Walk dialog: clicking a layer shows only that one, Close puts
/// the layers back as they were.
#[test]
fn esplora_layer() {
    use serde_json::json;
    let mut h = harness("home");
    h.state_mut().run("layer.new", json!({ "name": "Muri" })).unwrap();
    h.state_mut().cmdline("laywalk");
    h.run_steps(3);
    assert_eq!(h.state().ui.dialog.as_deref(), Some("laywalk"));
    let shown = |h: &Harness<'static, CadApp>, name: &str| h.state().session.doc().unwrap().layer(name).is_some_and(|l| l.on && !l.frozen);
    h.query_all_by_label("Muri").last().expect("the layer Muri in the list").click();
    h.run_steps(3);
    assert!(shown(&h, "Muri") && !shown(&h, "0"), "only Muri is shown");
    if let Ok(dir) = std::env::var("CRAFT_UI_VISUAL_DIR") {
        std::fs::create_dir_all(&dir).unwrap();
        h.render().unwrap().save(format!("{dir}/autocad-it-esplora-layer.png")).unwrap();
    }
    h.query_all_by_label("Chiudi").last().expect("the Close button").click();
    h.run_steps(3);
    assert!(h.state().ui.dialog.is_none(), "Close closes the dialog");
    assert!(shown(&h, "Muri") && shown(&h, "0"), "the layers are back as they were");
}

/// The ≡ button at the right end of the status bar (Personalizzazione) lists the items with a
/// tick each; taking the tick off Coordinate hides the coordinates, ticking it again shows them.
#[test]
fn personalizzazione_barra_di_stato() {
    let mut h = harness("home");
    h.query_all_by_label("Personalizzazione").last().expect("the Customization button").click();
    h.run_steps(3);
    if let Ok(dir) = std::env::var("CRAFT_UI_VISUAL_DIR") {
        std::fs::create_dir_all(&dir).unwrap();
        h.render().unwrap().save(format!("{dir}/autocad-it-personalizzazione.png")).unwrap();
    }
    h.query_all_by_label("Coordinate").last().expect("Coordinate in the menu").click();
    h.run_steps(3);
    assert_eq!(h.state().ui.hidden_status, vec!["Coordinates".to_string()]);
    h.query_all_by_label("Coordinate").last().expect("Coordinate still in the open menu").click();
    h.run_steps(3);
    assert!(h.state().ui.hidden_status.is_empty(), "ticked again, the coordinates come back");
}
