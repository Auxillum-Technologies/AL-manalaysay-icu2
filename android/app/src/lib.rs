//! ICU Drip Android app: the Slint user interface over icudrip-core.

slint::include_modules!();

mod convert;
mod datetime;
mod export;
mod platform;

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use icudrip_core::catalog::Catalog;
use icudrip_core::mathcalc::MathCalc;
use icudrip_core::quickref::QuickRef;
use icudrip_core::session::Session;
use icudrip_core::view::Block;
use slint::{ComponentHandle, ModelRc, VecModel};

/// The version that the About screen shows. It must agree with android/gradle (versionName).
pub const VERSION_NAME: &str = "0.1";

struct App {
    session: Session,
    /// The drug that the disclaimer opens after the user accepts it.
    pending: Option<String>,
    /// The screen that opened the disclaimer and the calculator. Back returns to it.
    opener: String,
    /// The text that the user typed per field id (see `convert::field_text`).
    typed: HashMap<String, String>,
    catalog: Catalog,
    quick: QuickRef,
    quick_typed: HashMap<String, String>,
    math: MathCalc,
    editor: Option<datetime::Editor>,
    calc: Rc<VecModel<UiBlock>>,
    table: Rc<VecModel<UiBlock>>,
    quickref: Rc<VecModel<UiBlock>>,
}

type Shared = Rc<RefCell<App>>;

pub fn run() -> Result<(), slint::PlatformError> {
    let ui = MainWindow::new()?;
    let app: Shared = Rc::new(RefCell::new(App {
        session: Session::new(),
        pending: None,
        opener: "home".into(),
        typed: HashMap::new(),
        catalog: Catalog::new(),
        quick: QuickRef::new(),
        quick_typed: HashMap::new(),
        math: MathCalc::new(),
        editor: None,
        calc: Rc::new(VecModel::default()),
        table: Rc::new(VecModel::default()),
        quickref: Rc::new(VecModel::default()),
    }));
    {
        let a = app.borrow();
        ui.set_calc_blocks(ModelRc::from(a.calc.clone()));
        ui.set_table_blocks(ModelRc::from(a.table.clone()));
        ui.set_quickref_blocks(ModelRc::from(a.quickref.clone()));
    }
    ui.set_version_text(format!("Version {VERSION_NAME}").into());
    home::refresh(&ui, &app.borrow());

    let w = ui.as_weak();
    let a = app.clone();
    ui.on_search_edited(move |text| {
        let ui = w.unwrap();
        a.borrow_mut().catalog.set_search(&text);
        home::refresh(&ui, &a.borrow());
    });

    let w = ui.as_weak();
    let a = app.clone();
    ui.on_open_entry(move |key| {
        let ui = w.unwrap();
        open_entry(&ui, &mut a.borrow_mut(), &key);
    });

    let w = ui.as_weak();
    let a = app.clone();
    ui.on_accept_disclaimer(move || {
        let ui = w.unwrap();
        let mut app = a.borrow_mut();
        let Some(key) = app.pending.take() else {
            return;
        };
        if !app.session.open(&key) {
            return;
        }
        // Finding F10: every input starts empty when a drug opens.
        app.typed.clear();
        app.calc.set_vec(Vec::new());
        refresh_calc(&ui, &app);
        ui.set_screen("calc".into());
    });

    let w = ui.as_weak();
    let a = app.clone();
    ui.on_open_tool(move |tool| {
        let ui = w.unwrap();
        let app = a.borrow();
        match tool.as_str() {
            "quickref" => refresh_quickref(&app),
            "math" => {
                ui.set_math_display(app.math.display().into());
                ui.set_math_history(app.math.history().into());
            }
            _ => {}
        }
        ui.set_screen(tool);
    });

    let w = ui.as_weak();
    let a = app.clone();
    ui.on_field_edited(move |id, text| {
        let ui = w.unwrap();
        let mut app = a.borrow_mut();
        app.typed.insert(id.to_string(), text.to_string());
        app.session.set_field(&id, &text);
        refresh_calc(&ui, &app);
    });

    let w = ui.as_weak();
    let a = app.clone();
    ui.on_act(move |name, arg| {
        let ui = w.unwrap();
        act(&ui, &a, &name, &arg);
    });

    let w = ui.as_weak();
    let a = app.clone();
    ui.on_go_back(move || {
        let ui = w.unwrap();
        go_back(&ui, &a)
    });

    let w = ui.as_weak();
    let a = app.clone();
    ui.on_datetime_step(move |part, delta| {
        let ui = w.unwrap();
        let mut app = a.borrow_mut();
        if let Some(e) = app.editor.as_mut() {
            e.step(&part, delta);
            ui.set_datetime(e.ui());
        }
    });

    let w = ui.as_weak();
    let a = app.clone();
    ui.on_datetime_now(move || {
        let ui = w.unwrap();
        let mut app = a.borrow_mut();
        if let Some(e) = app.editor.as_mut() {
            e.set_now(platform::local_now());
            ui.set_datetime(e.ui());
        }
    });

    let w = ui.as_weak();
    let a = app.clone();
    ui.on_datetime_done(move |accept| {
        let ui = w.unwrap();
        let mut app = a.borrow_mut();
        if let Some(e) = app.editor.take() {
            if accept {
                app.session.set_field(&e.field, &e.value());
                refresh_calc(&ui, &app);
            }
        }
        ui.set_datetime_open(false);
    });

    let w = ui.as_weak();
    let a = app.clone();
    ui.on_datetime_clear(move || {
        let ui = w.unwrap();
        let mut app = a.borrow_mut();
        if let Some(e) = app.editor.take() {
            app.session.set_field(&e.field, "");
            refresh_calc(&ui, &app);
        }
        ui.set_datetime_open(false);
    });

    let w = ui.as_weak();
    let a = app.clone();
    ui.on_export_table(move || {
        let ui = w.unwrap();
        let app = a.borrow();
        ui.set_table_status(export_table(&app).into());
    });

    let w = ui.as_weak();
    let a = app.clone();
    ui.on_math_key(move |key| {
        let ui = w.unwrap();
        let mut app = a.borrow_mut();
        app.math.input(&key);
        ui.set_math_display(app.math.display().into());
        ui.set_math_history(app.math.history().into());
    });

    ui.run()
}

fn act(ui: &MainWindow, a: &Shared, name: &str, arg: &str) {
    let mut app = a.borrow_mut();
    if let Some(id) = name.strip_prefix("quickref:") {
        app.quick_typed.insert(id.to_string(), arg.to_string());
        app.quick.set_field(id, arg);
        refresh_quickref(&app);
        return;
    }
    match name {
        "selectCategory" => {
            app.catalog.select_category(arg);
            home::refresh(ui, &app);
        }
        // The Quick Reference "Open" buttons open a calculator, through the disclaimer.
        "openCalculator" => open_entry(ui, &mut app, arg),
        "openDosingTable" => {
            open_table(ui, &app);
        }
        "openDateTime" => {
            let value = app.session.field(arg).unwrap_or("").to_string();
            let e = datetime::Editor::open(arg, &value, platform::local_now());
            ui.set_datetime(e.ui());
            app.editor = Some(e);
            ui.set_datetime_open(true);
        }
        _ => {
            if app.session.act(name, arg) {
                // A preset or a mode change sets field values: the typed text no longer applies.
                if name != "toggleFormulaBreakdown" {
                    app.typed.clear();
                }
                refresh_calc(ui, &app);
            }
        }
    }
}

fn go_back(ui: &MainWindow, a: &Shared) -> bool {
    let mut app = a.borrow_mut();
    if app.editor.take().is_some() {
        ui.set_datetime_open(false);
        return true;
    }
    match ui.get_screen().as_str() {
        "home" => false,
        "table" => {
            ui.set_screen("calc".into());
            true
        }
        "calc" => {
            app.session.close();
            ui.set_screen(app.opener.as_str().into());
            true
        }
        "disclaimer" => {
            app.pending = None;
            ui.set_screen(app.opener.as_str().into());
            true
        }
        _ => {
            app.pending = None;
            ui.set_screen("home".into());
            true
        }
    }
}

fn refresh_calc(ui: &MainWindow, app: &App) {
    let page = app.session.page();
    if let Some([name, generic, formulation]) = app.session.header() {
        ui.set_calc_title(convert::display(name).into());
        ui.set_calc_subtitle(convert::display(generic).into());
        ui.set_calc_detail(convert::display(formulation).into());
    }
    let result = page.iter().find_map(|b| match b {
        Block::Result(r) => Some(r.clone()),
        _ => None,
    });
    match result {
        Some(r) => {
            ui.set_result_label(convert::display(&r.label).into());
            ui.set_result_value(convert::display(&r.value).into());
            ui.set_result_unit(convert::display(&r.unit).into());
        }
        None => {
            ui.set_result_label("".into());
            ui.set_result_value("".into());
            ui.set_result_unit("".into());
        }
    }
    convert::reconcile(
        &app.calc,
        convert::blocks(&page, &app.typed, convert::sanitize),
    );
}

fn open_table(ui: &MainWindow, app: &App) {
    use icudrip_core::table::{self, HEADING};
    let Some(t) = table::dosing_table(&app.session) else {
        return;
    };
    let mut page = Vec::new();
    match &t.message {
        Some(m) => page.push(Block::notice(icudrip_core::view::Tone::Warning, m.clone())),
        None => {
            page.push(Block::Rows {
                title: None,
                rows: t
                    .info()
                    .into_iter()
                    .map(|(l, v)| (l.to_string(), v))
                    .collect(),
                tone: icudrip_core::view::Tone::Info,
            });
            page.push(Block::Table {
                title: Some(HEADING.to_string()),
                headers: t.headers(),
                rows: t.cells().into_iter().map(|r| r.to_vec()).collect(),
            });
        }
    }
    ui.set_table_title(convert::display(table::TITLE).into());
    ui.set_table_subtitle(convert::display(&t.subtitle()).into());
    ui.set_table_status("".into());
    app.table
        .set_vec(convert::blocks(&page, &HashMap::new(), convert::sanitize));
    ui.set_screen("table".into());
}

/// Writes the .xlsx file and opens the share menu. Returns the text for the status line.
fn export_table(app: &App) -> String {
    let Some(t) = icudrip_core::table::dosing_table(&app.session) else {
        return "There is no table to export.".into();
    };
    match export::write_xlsx(&t, &platform::export_dir()) {
        Ok(Some(path)) => {
            match platform::share_file(&path, export::XLSX_MIME, "Share dosing table") {
                Ok(()) => format!(
                    "Saved {}. Pick an app to open or share it.",
                    export::file_name(&t)
                ),
                Err(e) => format!(
                    "Saved {}, but the share menu did not open: {e}",
                    export::file_name(&t)
                ),
            }
        }
        Ok(None) => "This table has no rows to export.".into(),
        Err(e) => format!("The export failed: {e}"),
    }
}

fn open_entry(ui: &MainWindow, app: &mut App, key: &str) {
    app.pending = Some(key.to_string());
    app.opener = ui.get_screen().to_string();
    // The liability disclaimer shows at each drug open, as on the website.
    ui.set_screen("disclaimer".into());
}

fn refresh_quickref(app: &App) {
    convert::reconcile(
        &app.quickref,
        convert::blocks(
            &app.quick.page(),
            &app.quick_typed,
            icudrip_core::quickref::input_value,
        ),
    );
}

mod home {
    use super::*;
    use icudrip_core::catalog::card_lines;
    use icudrip_core::data::CATEGORIES;

    pub fn refresh(ui: &MainWindow, app: &App) {
        // The search box shows the query that filters the list, also after Back rebuilds the
        // home screen (the website keeps the typed text in its search input).
        ui.set_search_text(app.catalog.search_query().into());
        let selected = app.catalog.selected_category();
        let categories: Vec<UiChoice> = CATEGORIES
            .iter()
            .map(|c| UiChoice {
                lines: ModelRc::new(VecModel::from(vec![convert::display(c.label).into()])),
                active: c.key == selected,
                action: "selectCategory".into(),
                arg: c.key.into(),
            })
            .collect();
        ui.set_categories(ModelRc::new(VecModel::from(categories)));
        let entries: Vec<UiEntry> = app
            .catalog
            .visible()
            .into_iter()
            .map(|d| {
                // card_lines: category, name, generic, dose unit, then optional lines.
                let lines: Vec<String> =
                    card_lines(d).iter().map(|l| convert::display(l)).collect();
                UiEntry {
                    key: d.key.into(),
                    title: lines[1].clone().into(),
                    subtitle: lines[2].clone().into(),
                    detail: lines[3..].join("  |  ").into(),
                    group: lines[0].clone().into(),
                }
            })
            .collect();
        ui.set_empty_text("No drugs found. Try adjusting your search or category filter".into());
        ui.set_entries(ModelRc::new(VecModel::from(entries)));
    }
}

#[cfg(target_os = "android")]
#[no_mangle]
fn android_main(android_app: slint::android::AndroidApp) {
    platform::init(android_app.clone());
    slint::android::init(android_app).expect("Slint Android backend");
    run().expect("ICU Drip event loop");
}

#[cfg(test)]
mod about_tests {
    // Android 0.1 review finding F14: the About text must be true. The app differs from the
    // website on purpose (see the README list of differences), so it must not say that it
    // gives the same results.
    use super::MainWindow;
    use i_slint_backend_testing::{AccessibleRole, ElementHandle, ElementQuery};
    use slint::ComponentHandle;

    #[test]
    fn about_does_not_claim_the_same_results_as_the_website() {
        i_slint_backend_testing::init_no_event_loop();
        let ui = MainWindow::new().unwrap();
        let w = ui.as_weak();
        ui.on_open_tool(move |tool| w.unwrap().set_screen(tool));
        ui.show().unwrap();

        let about = ElementHandle::find_by_accessible_label(&ui, "About")
            .next()
            .unwrap();
        about.invoke_accessible_default_action();
        assert_eq!(ui.get_screen(), "about");

        let shown: Vec<String> = ElementQuery::from_root(&ui)
            .match_descendants()
            .match_accessible_role(AccessibleRole::Text)
            .find_all()
            .iter()
            .filter_map(|e| e.accessible_label())
            .map(|l| l.to_string())
            .collect();
        assert!(
            shown.iter().any(|l| l.starts_with("A bedside calculator")),
            "{shown:?}"
        );
        assert!(
            !shown
                .iter()
                .any(|l| l.contains("same results as the website")),
            "{shown:?}"
        );
        assert!(
            shown
                .iter()
                .any(|l| l.contains("Some results differ from the website on purpose")),
            "{shown:?}"
        );
    }
}
