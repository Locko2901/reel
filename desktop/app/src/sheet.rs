//! Settings as a sheet over the page the library shows, in a webview of its own placed in the
//! middle of the window: up to 1120 by 900 with a margin round it, a step bigger on a wide
//! window, the whole window when it is small. The library's page dims round it, draws its edge
//! and shadow, and takes a click outside it (sheet.js). The sheet is opaque with square
//! corners: a transparent webview draws black over its sibling on WebKitGTK and keeps its last
//! picture under the next. Made when it first opens, kept while the window lives.
use crate::shell::{self, View};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;
use tauri::webview::{PageLoadEvent, WebviewBuilder};
use tauri::{AppHandle, Emitter, EventTarget, LogicalPosition, LogicalSize, Manager, Url, Webview};

/// The sheet's webview; the server's pages are granted their commands in it by this label.
pub const SHEET: &str = "settings";

static OPEN: AtomicBool = AtomicBool::new(false);
static LIBRARY_ON_SERVER: AtomicBool = AtomicBool::new(false);
static MAKING: AtomicBool = AtomicBool::new(false);
/// Where the sheet is on the window now.
static AT: Mutex<Sheet> = Mutex::new(Sheet {
    x: 0.0,
    y: 0.0,
    w: 1184.0,
    h: 748.0,
    zoom: 1.0,
    full: false,
});
/// What the sheet was asked to show while it was being made.
static WANTED: Mutex<Option<To>> = Mutex::new(None);
/// The page the library showed last other than Settings: Settings shown as the full page goes
/// into the sheet over it.
static UNDER: Mutex<Option<Url>> = Mutex::new(None);

/// What the sheet shows: a page of the app's Settings, or one of the server's.
#[derive(Debug, Clone, PartialEq)]
pub enum To {
    App(Option<String>),
    Page(Url),
}

/// The sheet on a window: its place and size in logical pixels, the zoom its pages take, and
/// whether it is the whole window.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Sheet {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
    pub zoom: f64,
    pub full: bool,
}

/// Under this the sheet is the whole window.
const SMALL_W: f64 = 1000.0;
const SMALL_H: f64 = 560.0;

/// The sheet on a window this size: Settings' frame (994 px) and its padding, up to 1120 by 900,
/// with a margin of 48 by 36 round it, all
/// a step bigger (1.05) from 1800 px wide and two (1.2) from 2400 px, so its rows read on a big
/// screen; the whole window under 1000 by 560.
pub fn sheet_for(w: f64, h: f64) -> Sheet {
    if w < SMALL_W || h < SMALL_H {
        return Sheet {
            x: 0.0,
            y: 0.0,
            w,
            h,
            zoom: 1.0,
            full: true,
        };
    }
    let zoom = if w >= 2400.0 {
        1.2
    } else if w >= 1800.0 {
        1.05
    } else {
        1.0
    };
    let sw = (w - 96.0 * zoom).min(1120.0 * zoom).round();
    let sh = (h - 72.0 * zoom).min(900.0 * zoom).round();
    Sheet {
        x: ((w - sw) / 2.0).round(),
        y: ((h - sh) / 2.0).round(),
        w: sw,
        h: sh,
        zoom,
        full: false,
    }
}

fn settings_path(p: &str) -> bool {
    p == "/settings" || p.starts_with("/settings/")
}

/// Whether a page of the server is one of Settings', or reel on this PC's way in to one.
pub fn is_settings(url: &Url) -> bool {
    if !matches!(url.scheme(), "http" | "https") {
        return false;
    }
    settings_path(url.path())
        || (url.path() == "/app/open"
            && url
                .query_pairs()
                .any(|(k, v)| k == "to" && settings_path(v.split(['?', '#']).next().unwrap_or(""))))
}

/// Whether the sheet keeps a navigation: the app's own page, Settings' pages and the sign-in on
/// the way; any other page of the server opens in the library under it, and the sheet closes.
pub fn keeps(url: &Url) -> bool {
    shell::is_local(url)
        || !matches!(url.scheme(), "http" | "https")
        || is_settings(url)
        || url.path() == "/signin"
}

/// Whether Settings opens as the sheet: whenever there is a library (a server, or reel on this
/// PC), the offline page under it included. With none the window is Settings itself.
pub fn opens_as_sheet(app: &AppHandle) -> bool {
    app.get_window(shell::MAIN).is_some() && shell::has_server(app)
}

pub fn is_open() -> bool {
    OPEN.load(Ordering::SeqCst)
}

/// The library goes to `url`: a page of Settings goes to the sheet instead. From the library's
/// navigation hook, which can ask the webviews nothing.
pub fn library_goes(app: &AppHandle, url: &Url) -> bool {
    let server = !shell::is_local(url) && matches!(url.scheme(), "http" | "https");
    if server && is_settings(url) && LIBRARY_ON_SERVER.load(Ordering::SeqCst) {
        let (app, url) = (app.clone(), url.clone());
        tauri::async_runtime::spawn(async move { open(&app, To::Page(url)) });
        return false;
    }
    LIBRARY_ON_SERVER.store(server, Ordering::SeqCst);
    true
}

/// A page of the library loaded: it dims under the open sheet, if one is. Settings loaded as
/// the library's full page while there is a library (the window after an update, a page of
/// Settings reached some other way) goes into the sheet over the page it was opened from.
pub fn library_loaded(webview: &Webview, url: &Url) {
    keep_under(url);
    let _ = webview.eval(format!(
        "window.__reelSheet && window.__reelSheet({})",
        under_words()
    ));
    if !is_open() && moves(url).is_some() {
        let app = webview.app_handle().clone();
        tauri::async_runtime::spawn(async move {
            if let Some(l) = app.get_webview(shell::LIBRARY) {
                into_sheet(&app, &l);
            }
        });
    }
}

/// The library is about to show Settings as the full page: the page it leaves is the one the
/// sheet goes over.
pub fn library_leaves(library: &Webview) {
    if let Ok(url) = library.url() {
        keep_under(&url);
    }
}

fn keep_under(url: &Url) {
    if is_under(url) {
        *lock(&UNDER) = Some(url.clone());
    }
}

/// Whether the sheet can go over a page of the library: not one of Settings' own, and not a
/// way in, whose ticket is used once.
fn is_under(url: &Url) -> bool {
    if shell::is_local(url) {
        return shell::page_of(url) != Some(View::Settings);
    }
    matches!(url.scheme(), "http" | "https") && !is_settings(url) && url.path() != "/app/open"
}

/// What the sheet takes over from the library when the library shows Settings as the full page.
fn moves(page: &Url) -> Option<To> {
    if shell::page_of(page) == Some(View::Settings) {
        let section = page.fragment().filter(|s| shell::section_ok(s));
        return Some(To::App(Some(section.unwrap_or("first").to_string())));
    }
    (is_settings(page) && page.path() != "/app/open").then(|| To::Page(page.clone()))
}

/// Where the library goes when Settings, the full page, moves into the sheet.
#[derive(Debug, PartialEq)]
enum Under {
    Page(Url),
    Home,
    /// Under one of the app's own pages (offline, setup) or with no server, Settings stays the
    /// full page.
    Stays,
}

fn under(last: Option<&Url>, base: &str) -> Under {
    let origin = Url::parse(base).ok().map(|b| b.origin());
    match last {
        _ if origin.is_none() => Under::Stays,
        Some(u) if shell::is_local(u) => Under::Stays,
        Some(u) if Some(u.origin()) == origin => Under::Page(u.clone()),
        _ => Under::Home,
    }
}

fn lock<T>(m: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

/// Opens the sheet on a page, making it first when the window has none yet.
pub fn open(app: &AppHandle, to: To) {
    if let Some(s) = app.get_webview(SHEET) {
        go(&s, to);
        show(app, &s);
        return;
    }
    *lock(&WANTED) = Some(to);
    if MAKING.swap(true, Ordering::SeqCst) {
        return;
    }
    // a webview made inside a synchronous command deadlocks on Windows
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        let made = make(&app);
        MAKING.store(false, Ordering::SeqCst);
        let to = lock(&WANTED).take();
        match (made, to) {
            (Ok(s), Some(to)) => {
                go(&s, to);
                show(&app, &s);
            }
            (Ok(_), None) => {}
            (Err(e), _) => tracing::warn!(error = %e, "the settings sheet could not be made"),
        }
    });
}

/// The sheet's ×, Esc, a click beside it, and the header's gear while it is open; `from` names
/// the webview that asked, for the log.
pub fn close(app: &AppHandle, from: &str) {
    if !OPEN.swap(false, Ordering::SeqCst) {
        return;
    }
    if let Some(s) = app.get_webview(SHEET) {
        put(&s, false);
    }
    if let Some(w) = app.get_window(shell::MAIN) {
        shell::layout(&w);
    }
    if let Some(l) = app.get_webview(shell::LIBRARY) {
        let _ = l.set_focus();
    }
    tracing::info!(from, "settings sheet closes");
}

/// The window was closed: a new one starts without a sheet.
pub fn gone() {
    OPEN.store(false, Ordering::SeqCst);
    *lock(&UNDER) = None;
}

fn go(s: &Webview, to: To) {
    match to {
        To::Page(url) => {
            let _ = s.navigate(url);
        }
        To::App(section) => {
            let on = s.url().ok();
            if on.as_ref().and_then(shell::page_of) == Some(View::Settings) {
                if let Some(id) = section {
                    let _ = s.emit_to(EventTarget::labeled(SHEET), "open-section", id);
                }
                return;
            }
            // a page of the server's Settings stays when no page is asked for
            let on_server = on.is_some_and(|u| matches!(u.scheme(), "http" | "https"));
            if section.is_some() || !on_server {
                let page = match section {
                    Some(id) => format!("{}#{id}", shell::SETTINGS_PAGE),
                    None => shell::SETTINGS_PAGE.to_string(),
                };
                let _ = s.navigate(shell::local_url(&page));
            }
        }
    }
}

fn show(app: &AppHandle, s: &Webview) {
    let was = OPEN.swap(true, Ordering::SeqCst);
    if let Some(w) = app.get_window(shell::MAIN) {
        shell::layout(&w);
    }
    put(s, true);
    focus(s);
    if !was {
        // its page comes up into place as the library dims
        let _ = s.eval("window.__reelSheetOpens && window.__reelSheetOpens()");
        tracing::info!("settings sheet opens");
    }
}

/// The keys go to the sheet's page once it is open, so Esc closes it without a click first.
fn focus(s: &Webview) {
    let _ = s.set_focus();
    // the overlay places it on its next allocation: the focus is taken again after that
    #[cfg(target_os = "linux")]
    let _ = s.with_webview(|pv| {
        use gtk::prelude::*;
        let view = pv.inner();
        webkit2gtk::glib::timeout_add_local_once(std::time::Duration::from_millis(60), move || {
            view.grab_focus();
        });
    });
    let _ = s.eval("window.focus()");
}

/// Shows or hides the sheet. On Linux a hidden overlay child can leave its last picture on the
/// screen when it is hidden during a resize: the overlay moves it out of the window instead.
fn put(s: &Webview, open: bool) {
    #[cfg(target_os = "linux")]
    {
        use gtk::prelude::*;
        let _ = open;
        let _ = s.with_webview(|pv| pv.inner().queue_resize());
    }
    #[cfg(not(target_os = "linux"))]
    {
        let _ = if open { s.show() } else { s.hide() };
    }
}

/// What the library's page is told: where the sheet is, or 0 while it is closed.
fn under_words() -> String {
    if !is_open() {
        return "0".into();
    }
    let s = *lock(&AT);
    format!(
        "{{x:{},y:{},w:{},h:{},full:{}}}",
        s.x, s.y, s.w, s.h, s.full
    )
}

/// After a resize: the sheet's size and place, the zoom of its pages, and the dim round it.
pub fn layout(window: &tauri::Window, w: f64, h: f64) {
    let sheet = sheet_for(w, h);
    let moved = {
        let mut at = lock(&AT);
        let moved = *at != sheet;
        *at = sheet;
        moved
    };
    let app = window.app_handle();
    if let Some(s) = app.get_webview(SHEET) {
        if is_open() {
            let _ = s.set_position(LogicalPosition::new(sheet.x, sheet.y));
            let _ = s.set_size(LogicalSize::new(sheet.w, sheet.h));
            if moved {
                put(&s, true);
            }
        }
        zoom_pages(&s, sheet.zoom);
    }
    if let Some(l) = app.get_webview(shell::LIBRARY) {
        let _ = l.eval(format!(
            "window.__reelSheet && window.__reelSheet({})",
            under_words()
        ));
    }
}

/// Settings shown as the library's full page while there is a library: it moves into the
/// sheet, and the library goes back to the page Settings was opened from.
fn into_sheet(app: &AppHandle, l: &Webview) {
    if MAKING.load(Ordering::SeqCst) || is_open() {
        return;
    }
    let Some(to) = l.url().ok().as_ref().and_then(moves) else {
        return;
    };
    let Some(rt) = app.try_state::<crate::runtime::Runtime>() else {
        return;
    };
    let to_page = match under(lock(&UNDER).as_ref(), &rt.library_base()) {
        Under::Stays => return,
        Under::Page(url) => {
            let at = shell::where_to(&url);
            let _ = l.navigate(url);
            at
        }
        Under::Home => {
            rt.go_library("/");
            "the library".to_string()
        }
    };
    tracing::info!(under = %to_page, "settings goes into the sheet");
    open(app, to);
}

/// Where the open sheet is, for the window after an update: the app's section, or the server's
/// path.
pub fn place(app: &AppHandle) -> Option<String> {
    if !is_open() {
        return None;
    }
    let url = app.get_webview(SHEET)?.url().ok()?;
    if shell::is_local(&url) {
        let section = url
            .fragment()
            .filter(|s| shell::section_ok(s))
            .unwrap_or("first");
        return Some(format!("app:{section}"));
    }
    is_settings(&url).then(|| match url.query() {
        Some(q) => format!("{}?{q}", url.path()),
        None => url.path().to_string(),
    })
}

/// The sheet again where `place` said it was.
pub fn reopen(app: &AppHandle, at: &str) {
    let to = match at.strip_prefix("app:") {
        Some(s) => To::App(Some(s.to_string()).filter(|s| shell::section_ok(s))),
        None if settings_path(at.split('?').next().unwrap_or("")) => {
            let Some(rt) = app.try_state::<crate::runtime::Runtime>() else {
                return;
            };
            match rt.library_page(at).parse() {
                Ok(u) => To::Page(u),
                Err(_) => return,
            }
        }
        None => return,
    };
    match to {
        to if opens_as_sheet(app) => open(app, to),
        To::App(section) => shell::show(app, View::Settings, section.as_deref()),
        To::Page(url) => {
            if let Some(l) = app.get_webview(shell::LIBRARY) {
                let _ = l.navigate(url);
            }
        }
    }
}

fn make(app: &AppHandle) -> tauri::Result<Webview> {
    let window = app
        .get_window(shell::MAIN)
        .ok_or(tauri::Error::WindowNotFound)?;
    let handle = app.clone();
    let builder = WebviewBuilder::new(
        SHEET,
        tauri::WebviewUrl::External("about:blank".parse().expect("blank url")),
    )
    .background_color(shell::BACKGROUND)
    .initialization_script(shell::first_script())
    .initialization_script(script(true))
    .initialization_script(shell::server_nav())
    .on_navigation(move |url| {
        tracing::info!(to = %shell::where_to(url), "settings sheet goes to");
        if keeps(url) {
            return true;
        }
        // a page of the library asked for from the sheet: it opens under it, and the sheet goes
        let (app, url) = (handle.clone(), url.clone());
        tauri::async_runtime::spawn(async move {
            if let Some(l) = app.get_webview(shell::LIBRARY) {
                let _ = l.navigate(url);
            }
            close(&app, "a page of the library");
        });
        false
    })
    .on_page_load(|_, payload| {
        if let PageLoadEvent::Finished = payload.event() {
            tracing::info!(at = %shell::where_to(payload.url()), "settings sheet loaded");
        }
    })
    .on_download(|_, _| true);
    let s = shell::add_beside(app, &window, builder)?;
    #[cfg(windows)]
    scale::keep(app, &s);
    let zoom = lock(&AT).zoom;
    zoom_pages(&s, zoom);
    #[cfg(windows)]
    crate::downloads::attach(&s);
    #[cfg(target_os = "linux")]
    overlay(&s);
    #[cfg(not(target_os = "linux"))]
    let _ = s.hide();
    tracing::info!("settings sheet made");
    Ok(s)
}

/// The script the app runs on every page of both webviews for the sheet.
pub fn script(sheet: bool) -> String {
    format!(
        "(() => {{ const SHEET = {sheet}; const ARRIVES = \"#{}\";\n{}\n}})();",
        shell::ARRIVES,
        include_str!("sheet.js")
    )
}

/// The sheet's pages a step bigger on a wide window.
fn zoom_pages(s: &Webview, zoom: f64) {
    #[cfg(windows)]
    let _ = s.with_webview(move |_| scale::apply(zoom));
    #[cfg(not(windows))]
    let _ = s.set_zoom(zoom);
}

/// On Windows the sheet's pages are drawn bigger by the webview's scale, not by WebView2's zoom:
/// WebView2 keeps a zoom per page, takes the page the sheet leaves back to 100 % as the next one
/// starts, and gives the next one the zoom only after it has drawn. The scale is WebView2's own
/// for the window, as the library's webview has it (the monitor's and the text size Windows is
/// set to), times the zoom; WebView2 is told not to put the sheet's back to its own.
#[cfg(windows)]
mod scale {
    use super::{lock, AT};
    use std::cell::RefCell;
    use tauri::{AppHandle, Manager, Webview};
    use webview2_com::Microsoft::Web::WebView2::Win32::ICoreWebView2Controller3;
    use webview2_com::RasterizationScaleChangedEventHandler;
    use windows::core::Interface;

    thread_local! {
        // the main thread's, where Tauri runs every with_webview closure
        static SHEET: RefCell<Option<ICoreWebView2Controller3>> = const { RefCell::new(None) };
        static LIBRARY: RefCell<Option<ICoreWebView2Controller3>> = const { RefCell::new(None) };
    }

    /// Keeps both webviews for `apply`, and the sheet's scale in step with the library's when
    /// WebView2 changes it: another monitor, another text size.
    pub fn keep(app: &AppHandle, sheet: &Webview) {
        // Tauri runs these closures at once on the main thread with the webview's lock held: a
        // call on a webview inside one waits on that lock forever and the window hangs, so they
        // only talk to WebView2
        let _ = sheet.with_webview(|pv| {
            let c = pv.controller().cast::<ICoreWebView2Controller3>().ok();
            if let Some(c) = &c {
                let _ = unsafe { c.SetShouldDetectMonitorScaleChanges(false) };
            }
            SHEET.with(|s| *s.borrow_mut() = c);
        });
        let Some(library) = app.get_webview(crate::shell::LIBRARY) else {
            return;
        };
        let _ = library.with_webview(|pv| {
            let Ok(c) = pv.controller().cast::<ICoreWebView2Controller3>() else {
                return;
            };
            let changed = RasterizationScaleChangedEventHandler::create(Box::new(|_, _| {
                let zoom = lock(&AT).zoom;
                apply(zoom);
                Ok(())
            }));
            let _ = unsafe { c.add_RasterizationScaleChanged(&changed, &mut 0) };
            LIBRARY.with(|l| *l.borrow_mut() = Some(c));
        });
    }

    /// The sheet drawn at the library's scale times `zoom`, on the main thread.
    pub fn apply(zoom: f64) {
        let mut own = 0.0;
        LIBRARY.with(|l| {
            if let Some(l) = l.borrow().as_ref() {
                let _ = unsafe { l.RasterizationScale(&mut own) };
            }
        });
        SHEET.with(|s| {
            if let Some(s) = s.borrow().as_ref().filter(|_| own > 0.0) {
                let _ = unsafe { s.SetRasterizationScale(own * zoom) };
            }
        });
    }
}

/// WebKitGTK's child webviews share one GtkBox, which stacks them and ignores their bounds: the
/// sheet goes into an overlay over the library instead, placed by the overlay itself.
#[cfg(target_os = "linux")]
fn overlay(sheet: &Webview) {
    use gtk::prelude::*;
    let _ = sheet.with_webview(move |pv| {
        let view: gtk::Widget = pv.inner().upcast();
        let Some(parent) = view.parent().and_then(|p| p.downcast::<gtk::Box>().ok()) else {
            tracing::warn!("settings sheet: no box to take it from");
            return;
        };
        let Some(library) = parent.children().into_iter().find(|c| c != &view) else {
            tracing::warn!("settings sheet: no library under it");
            return;
        };
        let overlay = gtk::Overlay::new();
        parent.remove(&library);
        parent.remove(&view);
        overlay.add(&library);
        overlay.add_overlay(&view);
        let mine = view.clone();
        overlay.connect_get_child_position(move |_, child| {
            if child != &mine {
                return None;
            }
            let s = *lock(&AT);
            let (w, h) = ((s.w as i32).max(1), (s.h as i32).max(1));
            // closed, it waits out of the window
            let x = if is_open() { s.x as i32 } else { -w - 100 };
            Some(gtk::gdk::Rectangle::new(x, s.y as i32, w, h))
        });
        parent.pack_start(&overlay, true, true, 0);
        view.show();
        overlay.show();
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn url(s: &str) -> Url {
        s.parse().unwrap()
    }

    #[test]
    fn the_sheet_sits_in_the_middle_and_takes_a_small_window_whole() {
        let s = sheet_for(1920.0, 1080.0);
        assert_eq!((s.w, s.h, s.zoom, s.full), (1176.0, 945.0, 1.05, false));
        assert_eq!((s.x, s.y), (372.0, 68.0));
        let s = sheet_for(2556.0, 1400.0);
        assert_eq!((s.w, s.h, s.zoom), (1344.0, 1080.0, 1.2));
        assert_eq!((s.x, s.y), (606.0, 160.0));
        let s = sheet_for(1280.0, 820.0);
        assert_eq!((s.w, s.h, s.zoom), (1120.0, 748.0, 1.0));
        assert_eq!((s.x, s.y), (80.0, 36.0));
        let s = sheet_for(1100.0, 700.0);
        assert_eq!((s.w, s.h, s.x, s.y), (1004.0, 628.0, 48.0, 36.0));
        for (w, h) in [(720.0, 480.0), (999.0, 900.0), (1400.0, 559.0)] {
            let s = sheet_for(w, h);
            assert!(
                s.full && s.x == 0.0 && s.y == 0.0 && s.w == w && s.h == h,
                "{w}x{h}"
            );
        }
        assert!(!sheet_for(1000.0, 560.0).full);
    }

    #[test]
    fn settings_pages_and_the_way_in_to_them_go_to_the_sheet() {
        for s in [
            "http://nas:8746/settings",
            "http://nas:8746/settings/storage",
            "https://clips.example.com/settings/advanced?x=1",
            "http://127.0.0.1:34567/app/open?ticket=t&to=%2Fsettings%2Fstorage",
            "http://127.0.0.1:34567/app/open?ticket=t&to=/settings",
        ] {
            assert!(is_settings(&url(s)), "{s}");
        }
        for s in [
            "http://nas:8746/",
            "http://nas:8746/settingsx",
            "http://nas:8746/clips/01H/settings",
            "http://nas:8746/jobs",
            "http://127.0.0.1:34567/app/open?ticket=t&to=/",
            "http://127.0.0.1:34567/app/open?ticket=t&to=/settingsx",
            "tauri://localhost/index.html#clips",
            "about:blank",
        ] {
            assert!(!is_settings(&url(s)), "{s}");
        }
    }

    #[test]
    fn settings_as_the_full_page_moves_into_the_sheet_over_the_page_it_was_opened_from() {
        for (page, to) in [
            (
                "tauri://localhost/index.html#capture",
                To::App(Some("capture".into())),
            ),
            (
                "http://tauri.localhost/index.html#games/steam-570",
                To::App(Some("games/steam-570".into())),
            ),
            (
                "tauri://localhost/index.html",
                To::App(Some("first".into())),
            ),
            (
                "http://nas:8746/settings/storage",
                To::Page(url("http://nas:8746/settings/storage")),
            ),
        ] {
            assert_eq!(moves(&url(page)), Some(to), "{page}");
        }
        for page in [
            "http://nas:8746/",
            "http://nas:8746/clips/01H",
            "tauri://localhost/offline.html",
            "tauri://localhost/setup.html",
            "about:blank",
        ] {
            assert_eq!(moves(&url(page)), None, "{page}");
        }

        let base = "http://nas:8746";
        let clip = url("http://nas:8746/clips/01H?t=3");
        assert_eq!(under(Some(&clip), base), Under::Page(clip.clone()));
        assert_eq!(under(None, base), Under::Home);
        // a page of the server the app was paired with before
        assert_eq!(under(Some(&url("http://old:8746/")), base), Under::Home);
        let offline = url("tauri://localhost/offline.html");
        assert_eq!(under(Some(&offline), base), Under::Stays);
        assert_eq!(under(Some(&clip), ""), Under::Stays);
        assert_eq!(under(None, ""), Under::Stays);
    }

    #[test]
    fn the_page_under_the_sheet_is_neither_settings_nor_a_way_in() {
        for s in [
            "http://nas:8746/",
            "http://nas:8746/clips/01H?t=3",
            "http://127.0.0.1:34567/jobs",
            "tauri://localhost/offline.html",
        ] {
            assert!(is_under(&url(s)), "{s}");
        }
        for s in [
            "http://nas:8746/settings/storage",
            "http://127.0.0.1:34567/app/open?ticket=t&to=/",
            "tauri://localhost/index.html#clips",
            "http://tauri.localhost/index.html",
            "about:blank",
        ] {
            assert!(!is_under(&url(s)), "{s}");
        }
    }

    #[test]
    fn the_sheet_keeps_settings_and_sends_the_rest_to_the_library() {
        for s in [
            "tauri://localhost/index.html#clips",
            "http://tauri.localhost/index.html#first",
            "http://nas:8746/settings/ingest",
            "http://nas:8746/signin",
            "about:blank",
        ] {
            assert!(keeps(&url(s)), "{s}");
        }
        for s in [
            "http://nas:8746/",
            "http://nas:8746/trash",
            "http://nas:8746/status",
            "http://nas:8746/api/logs/download",
            "http://nas:8746/setup",
        ] {
            assert!(!keeps(&url(s)), "{s}");
        }
    }
}
