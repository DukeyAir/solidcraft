//! Partshelf as a panel: projects and versions of designs kept in Git LFS on a
//! Forgejo server (<https://github.com/DukeyAir/partshelf>).
//!
//! Everything but this glue lives in the `partshelf-egui` crate, so this fork
//! stays a small patch that rebases onto upstream easily. The panel is opened
//! and closed from the Parts library's header, and remembers that in
//! Partshelf's own settings. It runs Git on this computer, so the web build
//! has no such panel.

use crate::SolveApp;

/// The Parts library header action that shows or hides this panel.
pub(crate) const TOGGLE: &str = "partshelf";

/// What the panel keeps between frames.
pub struct PartshelfState {
    /// Created when the panel is first drawn.
    #[cfg(not(target_arch = "wasm32"))]
    browser: Option<partshelf_egui::Browser>,
    open: bool,
    /// The open design's path and file stamp when last seen: a new stamp on
    /// the same path is a save.
    seen: (Option<String>, Option<String>),
}

impl Default for PartshelfState {
    fn default() -> Self {
        Self {
            #[cfg(not(target_arch = "wasm32"))]
            browser: None,
            #[cfg(not(target_arch = "wasm32"))]
            open: partshelf_egui::host_panel_open(),
            #[cfg(target_arch = "wasm32")]
            open: false,
            seen: (None, None),
        }
    }
}

pub(crate) fn visible(app: &SolveApp) -> bool {
    app.partshelf.open
}

pub(crate) fn set_visible(app: &mut SolveApp, open: bool) {
    if cfg!(target_arch = "wasm32") || app.partshelf.open == open {
        return;
    }
    app.partshelf.open = open;
    #[cfg(not(target_arch = "wasm32"))]
    match app.partshelf.browser.as_mut() {
        Some(browser) => browser.set_host_panel_open(open),
        None => {
            if let Err(error) = partshelf_egui::remember_host_panel_open(open) {
                app.set_status(format!("Partshelf: {error:#}"), true);
            }
        }
    }
}

pub(crate) fn toggle(app: &mut SolveApp) {
    let open = !visible(app);
    set_visible(app, open);
}

#[cfg(not(target_arch = "wasm32"))]
fn new_browser(ctx: &egui::Context) -> partshelf_egui::Browser {
    let mut browser = partshelf_egui::Browser::new(ctx);
    browser.set_open_in_host(true);
    browser
}

/// The panel's body: the browser, filling the place it is given. Designs and
/// meshes opened in it open here, as Open does.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn shared_content(app: &mut SolveApp, ui: &mut egui::Ui) {
    let ctx = ui.ctx().clone();
    let browser = app.partshelf.browser.get_or_insert_with(|| new_browser(&ctx));

    let top = ui.cursor().top();
    let available = ui.available_height();
    let height = if available.is_finite() && available > 240.0 { available } else { 560.0 };
    let rect = egui::Rect::from_min_size(ui.cursor().min, egui::vec2(ui.available_width(), height));
    ui.scope_builder(egui::UiBuilder::new().max_rect(rect), |ui| browser.show(ui));
    ui.allocate_rect(rect, egui::Sense::hover());
    crate::panel_runtime::report_content_extent(ui, top, height, false);

    let opened = browser.take_opened();
    for file in opened {
        app.open_chosen_file(&file.to_string_lossy());
    }
}

#[cfg(target_arch = "wasm32")]
pub(crate) fn shared_content(_app: &mut SolveApp, _ui: &mut egui::Ui) {}

/// Every frame, panel shown or not: a save of the open design in a Partshelf
/// project becomes a new version there, if the file changed (Partshelf's
/// setting "In SolidCraft"). Opening or switching designs only refreshes.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn tick(app: &mut SolveApp, ctx: &egui::Context) {
    let now = (app.session.path.clone(), app.session.disk.as_ref().map(|stamp| format!("{stamp:?}")));
    if now == app.partshelf.seen {
        return;
    }
    let before = std::mem::replace(&mut app.partshelf.seen, now.clone());
    let saved = now.0.is_some() && before.0 == now.0 && before.1.is_some() && now.1.is_some();
    match (saved, now.0) {
        (true, Some(path)) => {
            let browser = app.partshelf.browser.get_or_insert_with(|| new_browser(ctx));
            browser.host_saved(ctx, std::path::Path::new(&path), "SolidCraft");
        }
        _ => {
            if let Some(browser) = app.partshelf.browser.as_mut() {
                browser.files_changed(ctx);
            }
        }
    }
}

#[cfg(target_arch = "wasm32")]
pub(crate) fn tick(_app: &mut SolveApp, _ctx: &egui::Context) {}

/// The browser, lent to the start page's Projects section for one frame, while
/// the page holds on to `app`.
pub(crate) struct Lent {
    #[cfg(not(target_arch = "wasm32"))]
    browser: Option<partshelf_egui::Browser>,
}

/// Takes the browser out of `app` when the Projects section is `wanted`.
#[cfg_attr(target_arch = "wasm32", allow(unused_variables))]
pub(crate) fn lend(app: &mut SolveApp, ctx: &egui::Context, wanted: bool) -> Lent {
    Lent {
        #[cfg(not(target_arch = "wasm32"))]
        browser: wanted.then(|| app.partshelf.browser.take().unwrap_or_else(|| new_browser(ctx))),
    }
}

/// Draws the lent browser, filling `ui`.
#[cfg_attr(target_arch = "wasm32", allow(unused_variables))]
pub(crate) fn show_lent(lent: &mut Lent, ui: &mut egui::Ui) {
    #[cfg(not(target_arch = "wasm32"))]
    if let Some(browser) = lent.browser.as_mut() {
        browser.show(ui);
    }
}

/// Puts the browser back and opens the files chosen in it.
#[cfg_attr(target_arch = "wasm32", allow(unused_variables))]
pub(crate) fn give_back(app: &mut SolveApp, lent: Lent) {
    #[cfg(not(target_arch = "wasm32"))]
    if let Some(mut browser) = lent.browser {
        let opened = browser.take_opened();
        app.partshelf.browser = Some(browser);
        for file in opened {
            app.open_chosen_file(&file.to_string_lossy());
        }
    }
}
