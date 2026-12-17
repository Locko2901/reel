use crate::runtime::Runtime;
use crate::status::Status;
use reel_desktop_core::cues::Cue;
use reel_desktop_core::history::Source;
use reel_desktop_core::session::By;
use reel_desktop_core::settings::Settings;
use serde_json::{json, Value};
use tauri::{AppHandle, State};
use tauri_plugin_dialog::DialogExt;
use tauri_plugin_opener::OpenerExt;

type R<T> = Result<T, String>;

#[tauri::command]
pub fn status_get(rt: State<'_, Runtime>) -> Status {
    rt.status()
}

#[tauri::command]
pub fn settings_get(rt: State<'_, Runtime>) -> Settings {
    rt.settings()
}

/// What the standalone library's cap would move to the trash at `gb`, before it is set.
#[tauri::command]
pub async fn standalone_cap(rt: State<'_, Runtime>, gb: u64) -> R<Value> {
    Ok(json!({ "line": rt.cap_line(gb).await }))
}

/// The library folder: where it is, its size, its drive's room.
#[tauri::command]
pub async fn library_get(rt: State<'_, Runtime>) -> R<Value> {
    Ok(rt.library_info().await)
}

/// What a picked folder would be for the library: a move into it, or the use of the library in
/// it; or why not.
#[tauri::command]
pub async fn library_plan(rt: State<'_, Runtime>, picked: String) -> R<crate::library::Target> {
    rt.library_plan(picked.into()).await
}

/// Moves the library into the picked folder, or uses the library in it; the status follows it.
#[tauri::command]
pub fn library_move(rt: State<'_, Runtime>, picked: String) -> R<()> {
    rt.library_move(picked.into())
}

#[tauri::command]
pub async fn library_copy_plan(
    rt: State<'_, Runtime>,
    into: String,
) -> R<crate::library::CopyPlan> {
    rt.library_copy_plan(into.into()).await
}

/// Makes a copy of the library in a new folder in the picked one; the status follows it.
#[tauri::command]
pub fn library_copy(rt: State<'_, Runtime>, into: String) -> R<()> {
    rt.library_copy(into.into())
}

/// Stops a copy, or a move before it switched; both roll back.
#[tauri::command]
pub fn library_stop(rt: State<'_, Runtime>) {
    rt.library_stop()
}

/// Saves the settings; a changed server URL is refused when nothing answers there, unless
/// `force` (the page's "Save anyway"). `from` is "setup" for the setup's pages.
#[tauri::command]
pub async fn settings_save(
    rt: State<'_, Runtime>,
    settings: Settings,
    base: Option<Settings>,
    force: Option<bool>,
    from: Option<String>,
) -> R<Settings> {
    let old = rt.settings().server_url;
    let changed = settings.server_url.trim() != old && !settings.server_url.trim().is_empty();
    if changed && !force.unwrap_or(false) {
        if let Err(why) = crate::runtime::probe_server(settings.server_url.trim()).await {
            return Err(format!(
                "{} {} ({}) Save anyway?",
                why.title, why.words, why.code
            ));
        }
    }
    rt.save_settings(settings, base, Source::of_page(from.as_deref()))
}

#[tauri::command]
pub async fn hotkey_try(rt: State<'_, Runtime>, key: String, combo: String) -> R<String> {
    rt.hotkey_try(&key, &combo)
}

#[tauri::command]
pub async fn hotkeys_listen(rt: State<'_, Runtime>, on: bool) -> R<()> {
    rt.hotkeys_listen(on);
    Ok(())
}

#[tauri::command]
pub async fn pair(
    rt: State<'_, Runtime>,
    server_url: String,
    code: String,
    name: String,
) -> R<Status> {
    rt.pair(&server_url, &code, &name).await?;
    Ok(rt.status())
}

#[tauri::command]
pub fn unpair(rt: State<'_, Runtime>) -> Status {
    rt.unpair();
    rt.status()
}

#[tauri::command]
pub async fn obs_test(host: String, port: u16, password: String) -> R<Value> {
    match Runtime::obs_test(&host, port, &password).await {
        Ok((line, found)) => Ok(json!({ "ok": true, "line": line, "found": found })),
        Err((line, detail)) => Ok(json!({ "ok": false, "line": line, "detail": detail })),
    }
}

#[tauri::command]
pub fn cue_preview(rt: State<'_, Runtime>, cue: String) -> R<Value> {
    let cue = Cue::parse(&cue).ok_or_else(|| format!("{cue} is not a cue"))?;
    let g = rt.lock();
    g.player
        .preview(cue, g.settings.sounds.of(cue))
        .map_err(|e| e.to_string())?;
    Ok(json!({ "line": format!("played through {}", g.player.backend().name()) }))
}

#[tauri::command]
pub async fn pick_folder(app: AppHandle, current: Option<String>) -> R<Option<String>> {
    let mut d = app.dialog().file();
    if let Some(c) = current.filter(|c| std::path::Path::new(c).is_dir()) {
        d = d.set_directory(c);
    }
    let picked = tauri::async_runtime::spawn_blocking(move || d.blocking_pick_folder())
        .await
        .map_err(|e| e.to_string())?;
    Ok(picked.map(|p| p.to_string()))
}

#[tauri::command]
pub async fn pick_wav(app: AppHandle) -> R<Option<String>> {
    let d = app.dialog().file().add_filter("WAV sound", &["wav"]);
    let picked = tauri::async_runtime::spawn_blocking(move || d.blocking_pick_file())
        .await
        .map_err(|e| e.to_string())?;
    Ok(picked.map(|p| p.to_string()))
}

#[tauri::command]
pub fn log_tail(rt: State<'_, Runtime>, lines: Option<usize>) -> Vec<String> {
    let g = rt.lock();
    g.log
        .as_ref()
        .map(|l| l.ring.lines(lines.unwrap_or(200)))
        .unwrap_or_default()
}

#[tauri::command]
pub fn open_log_folder(app: AppHandle, rt: State<'_, Runtime>) -> R<()> {
    let dir = rt.lock().paths.logs_dir();
    app.opener()
        .open_path(dir.display().to_string(), None::<&str>)
        .map_err(|e| e.to_string())
}

fn not_in_standalone(rt: &Runtime, what: &str) -> R<()> {
    if rt.is_standalone() {
        Err(format!("{what} is not part of standalone: reel keeps the clips in the library on this PC and makes no links"))
    } else {
        Ok(())
    }
}

#[tauri::command]
pub fn share_last(rt: State<'_, Runtime>) -> R<Value> {
    not_in_standalone(&rt, "Share the last clip")?;
    rt.share_last(None);
    Ok(json!({ "line": "asking the server for the link" }))
}

#[tauri::command]
pub fn save_clip(rt: State<'_, Runtime>) -> R<Value> {
    if let Some(words) = rt.held_words() {
        return Err(words);
    }
    rt.save_clip();
    Ok(json!({ "line": if rt.is_standalone() {
        "OBS saves the replay; it goes into the library on this PC"
    } else {
        "OBS saves the replay; it goes up as any clip does"
    } }))
}

#[tauri::command]
pub fn save_and_share(rt: State<'_, Runtime>) -> R<Value> {
    not_in_standalone(&rt, "Save and share")?;
    rt.save_and_share();
    Ok(json!({ "line": "OBS saves the replay; the link follows once it is up" }))
}

#[tauri::command]
pub fn copy_link(rt: State<'_, Runtime>, clip_id: String) -> R<Value> {
    not_in_standalone(&rt, "Copy link")?;
    rt.share_last(Some(clip_id));
    Ok(json!({ "line": "asking the server for the link; it lands on the clipboard" }))
}

#[tauri::command]
pub async fn open_clip(rt: State<'_, Runtime>, clip_id: String) -> R<()> {
    rt.open_library(&format!("/clips/{clip_id}"))
}

#[tauri::command]
pub async fn open_library(rt: State<'_, Runtime>) -> R<()> {
    rt.open_library("/")
}

#[tauri::command]
pub async fn obs_state_get(rt: State<'_, Runtime>, refresh: bool) -> R<Value> {
    let st = rt.obs_state(refresh).await?;
    Ok(json!({ "connected": st.is_some(), "state": st }))
}

#[tauri::command]
pub async fn obs_apply(
    rt: State<'_, Runtime>,
    change: reel_desktop_core::obs::ObsChange,
) -> R<Value> {
    let lines = rt.obs_apply(change).await?;
    Ok(json!({ "lines": lines }))
}

#[tauri::command]
pub async fn open_page(webview: tauri::Webview, rt: State<'_, Runtime>, path: String) -> R<()> {
    let path = if path.starts_with('/') {
        path
    } else {
        format!("/{path}")
    };
    // a page of the server's Settings asked for from the settings sheet opens in it
    if webview.label() == crate::sheet::SHEET {
        if let Ok(url) = rt.library_page(&path).parse::<tauri::Url>() {
            if crate::sheet::is_settings(&url) {
                let _ = webview.navigate(url);
                return Ok(());
            }
        }
    }
    rt.open_library(&path)
}

/// The settings sheet's ×, Esc in it or on the dimmed page under it, and a click beside it.
#[tauri::command]
pub fn app_close_settings(app: AppHandle, webview: tauri::Webview) -> R<()> {
    crate::sheet::close(&app, webview.label());
    Ok(())
}

/// `admin`: whether the page's user is an admin, from its header (the app's script on every
/// server page says it); older pages leave it out.
#[tauri::command]
pub fn app_status(
    webview: tauri::Webview,
    rt: State<'_, Runtime>,
    admin: Option<bool>,
) -> R<Value> {
    if let Some(admin) = admin {
        rt.window_user(admin);
    }
    Ok(rt.app_status(
        library_page(&webview, &rt),
        webview.label() == crate::shell::LIBRARY,
    ))
}

fn library_page(webview: &tauri::Webview, rt: &Runtime) -> bool {
    let url = webview.url().ok();
    crate::shell::library_page_of(
        webview.label(),
        url.as_ref().map(|u| u.as_str()),
        &rt.library_base(),
    )
}

/// Whether a server page is on the library the app shows now: a server the app was paired with
/// before keeps its grant, never this PC's settings.
fn on_the_library(webview: &tauri::Webview, rt: &Runtime) -> bool {
    let url = webview.url().ok();
    same_origin(url.as_ref().map(|u| u.as_str()), &rt.library_base())
}

fn same_origin(page: Option<&str>, base: &str) -> bool {
    let here = crate::shell::origin_of(base);
    here.is_some() && page.and_then(crate::shell::origin_of) == here
}

/// This PC's settings history for Advanced's table on the library's own server, in the window.
#[tauri::command]
pub fn app_settings_history(webview: tauri::Webview, rt: State<'_, Runtime>) -> R<Value> {
    if !on_the_library(&webview, &rt) {
        tracing::warn!("this PC's settings history asked from another server's page: refused");
        return Err("only the library's own server shows this PC's settings history".into());
    }
    let page = rt.settings_history();
    tracing::debug!(
        rows = page["rows"].as_array().map_or(0, Vec::len),
        "settings history: this PC's changes for the library's page"
    );
    Ok(page)
}

/// Revert on a row of this PC's settings history: the id alone, the old value from the
/// history's file, through the same save as a page's.
#[tauri::command]
pub async fn app_settings_revert(
    webview: tauri::Webview,
    rt: State<'_, Runtime>,
    id: String,
) -> R<Value> {
    if !on_the_library(&webview, &rt) {
        tracing::warn!("a revert of this PC's settings asked from another server's page: refused");
        return Err("only the library's own server reverts this PC's settings".into());
    }
    rt.settings_revert(&id).inspect_err(|e| {
        tracing::info!(id = %id.chars().take(24).collect::<String>(), why = %e, "settings history: a revert refused");
    })
}

/// An uncaught error, an unhandled rejection or a script that did not load on a server page.
#[tauri::command]
pub fn app_page_error(
    rt: State<'_, Runtime>,
    message: String,
    stack: Option<String>,
    path: String,
) -> R<()> {
    rt.page_error(&message, stack.as_deref().unwrap_or(""), &path);
    Ok(())
}

#[tauri::command]
pub fn app_share_last(rt: State<'_, Runtime>) -> R<()> {
    rt.share_last(None);
    Ok(())
}

#[tauri::command]
pub fn app_save_clip(rt: State<'_, Runtime>) -> R<()> {
    if let Some(words) = rt.held_words() {
        return Err(words);
    }
    rt.save_clip();
    Ok(())
}

#[tauri::command]
pub fn app_save_and_share(rt: State<'_, Runtime>) -> R<()> {
    rt.save_and_share();
    Ok(())
}

#[tauri::command]
pub fn app_pause_set(webview: tauri::Webview, rt: State<'_, Runtime>, paused: bool) -> R<Value> {
    rt.set_paused(paused);
    Ok(rt.app_status(
        library_page(&webview, &rt),
        webview.label() == crate::shell::LIBRARY,
    ))
}

#[tauri::command]
pub fn app_recording_pause_set(
    webview: tauri::Webview,
    rt: State<'_, Runtime>,
    paused: bool,
) -> R<Value> {
    rt.set_recording_paused(paused);
    Ok(rt.app_status(
        library_page(&webview, &rt),
        webview.label() == crate::shell::LIBRARY,
    ))
}

/// Record from a reel page's header: starts a session recording or stops it, once OBS answered.
#[tauri::command]
pub async fn app_session_set(
    webview: tauri::Webview,
    rt: State<'_, Runtime>,
    on: bool,
) -> R<Value> {
    rt.record_now(session_ask(on), By::Window).await?;
    Ok(rt.app_status(
        library_page(&webview, &rt),
        webview.label() == crate::shell::LIBRARY,
    ))
}

/// Start OBS in the bar of a reel page: the OBS that came with the app, after the app stopped
/// starting it.
#[tauri::command]
pub fn app_obs_again(webview: tauri::Webview, rt: State<'_, Runtime>) -> R<Value> {
    rt.start_obs_again();
    Ok(rt.app_status(
        library_page(&webview, &rt),
        webview.label() == crate::shell::LIBRARY,
    ))
}

/// Run the setup again in the bar's menu of a reel page: the setup, shown as the tray and the
/// app's own buttons show it, while the OBS that came with reel is in use.
#[tauri::command]
pub fn app_setup_again(app: AppHandle, rt: State<'_, Runtime>) -> R<()> {
    setup_from_page(&rt.status().panel)?;
    crate::shell::show(&app, crate::shell::View::Setup, None);
    Ok(())
}

/// A reel page opens the setup only while the bar's menu offers it.
fn setup_from_page(panel: &crate::status::Panel) -> R<()> {
    if panel.setup_again {
        Ok(())
    } else {
        Err("the OBS that came with reel is not in use".into())
    }
}

/// Show in folder and Open on a download's toast: only a file this run downloaded, and Open
/// only for a video or a picture, so no page can start a program it downloaded.
#[tauri::command]
pub fn app_download_open(app: AppHandle, id: u64, reveal: bool) -> R<()> {
    let path = crate::downloads::saved(&app, id).ok_or("that download is not known here")?;
    if !reveal && !crate::downloads::openable(&path) {
        return Err("only a video or a picture opens from here; Show in folder has it".into());
    }
    if reveal {
        app.opener().reveal_item_in_dir(&path)
    } else {
        app.opener()
            .open_path(path.display().to_string(), None::<&str>)
    }
    .map_err(|e| e.to_string())?;
    tracing::info!(id, reveal, "a download shown from its toast");
    Ok(())
}

/// One of the app's pages in a server's Settings nav; the page hands over the shape of reel's
/// Settings pages, checked before it is kept.
#[tauri::command]
pub fn app_open_settings(
    app: AppHandle,
    webview: tauri::Webview,
    rt: State<'_, Runtime>,
    section: Option<String>,
    shape: Option<Value>,
) -> R<()> {
    if let Some(s) = shape.and_then(reel_desktop_core::shape::Shape::checked) {
        rt.take_shape(s);
    }
    // the gear in the header of the page under the open sheet closes it
    if section.is_none() && webview.label() == crate::shell::LIBRARY && crate::sheet::is_open() {
        crate::sheet::close(&app, "the header's gear");
        return Ok(());
    }
    crate::shell::show(&app, crate::shell::View::Settings, section.as_deref());
    Ok(())
}

/// What the app's own Settings section draws its header and nav from.
#[tauri::command]
pub async fn page_shape_get(rt: State<'_, Runtime>) -> R<Value> {
    Ok(rt.page_shape().await)
}

/// Logs which section the app's page opened; one chosen there keeps the window there when reel
/// on this PC comes up.
#[tauri::command]
pub fn page_section(rt: State<'_, Runtime>, section: String, chosen: Option<bool>) -> R<()> {
    let chosen = chosen.unwrap_or(false);
    if crate::shell::section_ok(&section) {
        tracing::info!(section = %section, chosen, "app page");
    }
    if chosen {
        rt.library_let_go();
    }
    Ok(())
}

#[tauri::command]
pub async fn upload_local(rt: State<'_, Runtime>, clip_id: String) -> R<()> {
    rt.upload_local(&clip_id).await
}

#[tauri::command]
pub fn view_show(app: AppHandle, view: String, section: Option<String>) -> R<()> {
    let v = crate::shell::View::parse(&view).ok_or_else(|| format!("{view} is not a view"))?;
    crate::shell::show(&app, v, section.as_deref());
    Ok(())
}

/// The fallback page's Retry: probe the server now and go back to its pages if it answers.
#[tauri::command]
pub async fn offline_retry(rt: State<'_, Runtime>) -> R<()> {
    rt.retry_now().await;
    Ok(())
}

#[tauri::command]
pub fn view_get(app: AppHandle) -> R<String> {
    Ok(crate::shell::showing(&app).name().to_string())
}

#[tauri::command]
pub fn open_folder(app: AppHandle, path: String) -> R<()> {
    let p = std::path::PathBuf::from(&path);
    if p.is_dir() {
        app.opener()
            .open_path(p.display().to_string(), None::<&str>)
            .map_err(|e| e.to_string())
    } else if p.is_file() {
        app.opener()
            .reveal_item_in_dir(&p)
            .map_err(|e| e.to_string())
    } else {
        let dir = p.parent().map(|d| d.to_path_buf()).unwrap_or(p);
        app.opener()
            .open_path(dir.display().to_string(), None::<&str>)
            .map_err(|e| e.to_string())
    }
}

#[tauri::command]
pub fn pause_set(rt: State<'_, Runtime>, paused: bool) -> Status {
    rt.set_paused(paused);
    rt.status()
}

#[tauri::command]
pub fn recording_pause_set(rt: State<'_, Runtime>, paused: bool) -> Status {
    rt.set_recording_paused(paused);
    rt.status()
}

#[tauri::command]
pub async fn session_set(rt: State<'_, Runtime>, on: bool) -> R<Status> {
    rt.record_now(session_ask(on), By::Window).await?;
    Ok(rt.status())
}

fn session_ask(on: bool) -> crate::session::Ask {
    if on {
        crate::session::Ask::Start
    } else {
        crate::session::Ask::Stop
    }
}

/// The microphone with filters in the user's own OBS, read from its scene collection, never
/// written.
#[tauri::command]
pub async fn obs_own_mic(
    rt: State<'_, Runtime>,
) -> Result<Option<reel_desktop_core::bundled::OwnMic>, String> {
    let config = match rt.lock().bundled.as_ref() {
        Some(b) => b.own_config(),
        None => reel_desktop_core::bundled::own_obs_config(),
    };
    Ok(tauri::async_runtime::spawn_blocking(move || {
        config.and_then(|c| reel_desktop_core::bundled::own_mic(&c))
    })
    .await
    .ok()
    .flatten())
}

/// Sets the Microphone's filters in the running OBS from the setup's draft, before anything
/// is saved.
#[tauri::command]
pub async fn obs_mic_filters(
    rt: State<'_, Runtime>,
    setup: reel_desktop_core::bundled::ObsSetup,
) -> R<()> {
    rt.apply_mic_filters(&setup).await
}

/// A source's volume in the running OBS, for the setup's slider before anything is saved.
#[tauri::command]
pub async fn obs_volume(rt: State<'_, Runtime>, input: String, db: f64) -> R<()> {
    rt.obs_volume(&input, db).await
}

/// The PC's memory in MB.
#[tauri::command]
pub fn system_memory() -> Option<u64> {
    reel_desktop_core::machine::memory_mb()
}

/// The quality the setup suggests for this PC; None keeps the default.
#[tauri::command]
pub fn obs_suggested_quality() -> Option<reel_desktop_core::bundled::Suggestion> {
    reel_desktop_core::machine::logical_processors()
        .and_then(reel_desktop_core::bundled::suggested_quality)
}

/// The audio outputs and inputs as Windows lists them, by the ids OBS takes; None where there
/// is no such list.
#[tauri::command]
pub async fn audio_devices() -> Option<reel_desktop_core::audio::Devices> {
    tauri::async_runtime::spawn_blocking(reel_desktop_core::audio::devices)
        .await
        .ok()
        .flatten()
}

/// What a clip hears for a setup: the chosen sources with their tracks, and each in words.
#[derive(serde::Serialize)]
pub struct AudioPlan {
    pub sources: Vec<reel_desktop_core::bundled::AudioSource>,
    pub words: Vec<String>,
    /// Application audio capture is there (Windows): the game alone and Discord alone.
    pub apart: bool,
}

#[tauri::command]
pub fn obs_audio(rt: State<'_, Runtime>, setup: reel_desktop_core::bundled::ObsSetup) -> AudioPlan {
    use reel_desktop_core::bundled::Platform;
    let platform = rt
        .lock()
        .bundled
        .as_ref()
        .map(|b| b.platform)
        .unwrap_or(if cfg!(windows) {
            Platform::Windows
        } else {
            Platform::Linux
        });
    let apart = platform == Platform::Windows || rt.lock().obs_app_audio == Some(true);
    AudioPlan {
        sources: setup.audio(platform),
        words: setup.audio_words(platform),
        apart,
    }
}

/// The programs with a window now, to capture the game's audio alone.
#[tauri::command]
pub async fn audio_programs() -> Vec<reel_desktop_core::audio::Program> {
    tauri::async_runtime::spawn_blocking(reel_desktop_core::audio::programs)
        .await
        .unwrap_or_default()
}

#[tauri::command]
pub fn screens_get() -> Vec<reel_desktop_core::bundled::Screen> {
    reel_desktop_core::screens::screens()
}

/// What a setup comes to (output, frame rate, bitrate, the replay buffer's memory).
#[tauri::command]
pub fn obs_video(setup: reel_desktop_core::bundled::ObsSetup) -> reel_desktop_core::bundled::Video {
    setup.video()
}

/// Tests the encoders one by one, in ffmpeg then in OBS; the page has each change of a row as
/// an `encoder-test` event carrying its `run`. `asked`: when the page asked, in ms since 1970.
#[tauri::command]
pub async fn encoders_test(
    app: AppHandle,
    run: u64,
    asked: Option<u64>,
) -> Vec<crate::setup::EncoderTest> {
    use tauri::{Emitter, Manager};
    let rt = app.try_state::<Runtime>().map(|r| r.inner().clone());
    crate::setup::test_encoders(rt, run, asked, |p| {
        let _ = app.emit("encoder-test", p);
    })
    .await
}

/// Logs when the page had the encoder test's answer, by the page's clock: beside the app's own
/// times it shows how long the window's way took.
#[tauri::command]
pub fn encoders_seen(run: u64, page_ms: u64) {
    tracing::info!(
        run,
        page_ms,
        "setup: the page has the encoder test's answer"
    );
}

#[tauri::command]
pub async fn obs_items(
    rt: State<'_, Runtime>,
    input: String,
    property: String,
) -> R<Vec<reel_desktop_core::obs::Item>> {
    rt.obs_items(input, property).await
}

#[tauri::command]
pub async fn obs_input_set(
    rt: State<'_, Runtime>,
    input: String,
    settings: serde_json::Value,
) -> R<()> {
    rt.obs_input_set(input, settings).await
}

#[tauri::command]
pub async fn obs_meters(rt: State<'_, Runtime>, on: bool) -> R<()> {
    rt.obs_meters(on).await
}

/// Shows or hides the OBS that came with the app.
#[tauri::command]
pub fn obs_show(rt: State<'_, Runtime>, shown: bool) -> Status {
    rt.show_bundled_and_read(shown);
    rt.status()
}

/// Starts the OBS that came with the app once more, after the app stopped starting it.
#[tauri::command]
pub fn obs_again(rt: State<'_, Runtime>) -> Status {
    rt.start_obs_again();
    rt.status()
}

/// Makes the copy of OBS in Program Files again, after an update or when it is missing;
/// Windows asks once.
#[tauri::command]
pub async fn obs_copy_again(rt: State<'_, Runtime>) -> R<Status> {
    rt.copy_again()?;
    Ok(rt.status())
}

/// Removes a copy left in Program Files with the switch off; Windows asks once.
#[tauri::command]
pub async fn obs_copy_remove(rt: State<'_, Runtime>) -> R<Status> {
    rt.copy_remove()?;
    Ok(rt.status())
}

/// What the app took from OBS, after Hide OBS (`obs_done`) or a read alone (`obs_read`).
#[derive(serde::Serialize)]
pub struct Done {
    pub taken: Vec<String>,
    pub settings: reel_desktop_core::settings::Settings,
    pub status: Status,
}

#[tauri::command]
pub async fn obs_done(rt: State<'_, Runtime>) -> R<Done> {
    let taken = rt.obs_done().await;
    Ok(Done {
        taken,
        settings: rt.settings(),
        status: rt.status(),
    })
}

#[tauri::command]
pub async fn obs_read(rt: State<'_, Runtime>) -> R<Done> {
    let taken = rt.read_obs().await;
    Ok(Done {
        taken,
        settings: rt.settings(),
        status: rt.status(),
    })
}

#[tauri::command]
pub fn upload_now(rt: State<'_, Runtime>, path: String) -> Status {
    let p = std::path::PathBuf::from(path);
    rt.take_again(&p);
    rt.status()
}

#[tauri::command]
pub fn quit(rt: State<'_, Runtime>) {
    crate::updates::quit(&rt, "Quit in the app");
}

#[tauri::command]
pub fn uninstall(rt: State<'_, Runtime>) -> R<()> {
    crate::updates::uninstall(&rt)
}

#[tauri::command]
pub async fn update_check(rt: State<'_, Runtime>) -> R<Status> {
    crate::updates::check(&rt, true).await?;
    Ok(rt.status())
}

#[tauri::command]
pub async fn update_install(rt: State<'_, Runtime>) -> R<()> {
    crate::updates::install_now(&rt).await
}

/// The setup's Look for new versions on GitHub.
#[tauri::command]
pub async fn update_check_set(rt: State<'_, Runtime>, on: bool) -> R<()> {
    rt.set_update_check(on).await
}

/// The update's question on the app's own pages: Install now or Later.
#[tauri::command]
pub async fn update_answer(rt: State<'_, Runtime>, install: bool) -> R<()> {
    crate::updates::answer(&rt, install, "the window, on the app's page").await
}

/// The update's question on the library the app shows: on this PC, or on the server it is
/// paired with.
#[tauri::command]
pub async fn app_update_answer(
    webview: tauri::Webview,
    rt: State<'_, Runtime>,
    install: bool,
) -> R<()> {
    if !library_page(&webview, &rt) {
        tracing::warn!(
            "the update's question answered from another page than the library's: refused"
        );
        return Err("only the library's own page answers the update's question".into());
    }
    let from = if rt.is_standalone() {
        "the window, on the library"
    } else {
        "the window, on the server's library"
    };
    crate::updates::answer(&rt, install, from).await
}

#[tauri::command]
pub fn open_releases(app: AppHandle) -> R<()> {
    app.opener()
        .open_url(crate::updates::releases_url(), None::<&str>)
        .map_err(|e| e.to_string())
}

/// Settings, Games and apps: the list, Steam, and what the page's words depend on.
#[tauri::command]
pub fn programs_get(rt: State<'_, Runtime>) -> Value {
    rt.programs_page()
}

/// Steam's games as last read, for the setup's step Games; waits for the first read.
#[tauri::command]
pub async fn steam_get(rt: State<'_, Runtime>) -> R<Value> {
    Ok(rt.steam_page().await)
}

#[tauri::command]
pub fn program_set(rt: State<'_, Runtime>, id: String, change: crate::games::Change) -> R<Value> {
    rt.program_set(&id, change, Source::Settings)
}

#[tauri::command]
pub fn program_add(
    rt: State<'_, Runtime>,
    path: String,
    name: String,
    class: reel_desktop_core::programs::Class,
) -> R<Value> {
    rt.program_add(&path, &name, class)
}

#[tauri::command]
pub fn program_remove(rt: State<'_, Runtime>, id: String) -> R<()> {
    rt.program_remove(&id)
}

#[tauri::command]
pub fn program_add_back(rt: State<'_, Runtime>, app: u32) -> R<()> {
    rt.program_add_back(app)
}

#[tauri::command]
pub async fn programs_running(rt: State<'_, Runtime>) -> R<Vec<Value>> {
    let rt = rt.inner().clone();
    tauri::async_runtime::spawn_blocking(move || rt.programs_running())
        .await
        .map_err(|e| e.to_string())
}

/// Add a program's A file: a program, or on Windows a shortcut to one.
#[tauri::command]
pub async fn program_pick(app: AppHandle, rt: State<'_, Runtime>) -> R<Option<Value>> {
    let mut d = app.dialog().file();
    if cfg!(windows) {
        d = d.add_filter("A program or a shortcut to one", &["exe", "lnk"]);
    }
    let picked = tauri::async_runtime::spawn_blocking(move || d.blocking_pick_file())
        .await
        .map_err(|e| e.to_string())?;
    match picked {
        Some(p) => rt
            .program_picked(std::path::Path::new(&p.to_string()))
            .map(Some),
        None => Ok(None),
    }
}

#[tauri::command]
pub fn program_rename_plan(rt: State<'_, Runtime>, id: String, name: String) -> R<Value> {
    rt.rename_plan(&id, &name)
}

#[tauri::command]
pub async fn program_rename(
    rt: State<'_, Runtime>,
    id: String,
    name: String,
    older: bool,
    server: Option<bool>,
) -> R<Value> {
    rt.rename(&id, &name, older, server.unwrap_or(false)).await
}

/// The pages of reel's settings docs a tip may open, one per page of Settings.
const DOCS_PAGES: [&str; 23] = [
    "essentials",
    "clips",
    "session",
    "capture",
    "hotkeys",
    "games",
    "uploads",
    "connection",
    "app",
    "status",
    "library-folder",
    "encoding",
    "storage",
    "ingest",
    "imports",
    "sharing",
    "devices",
    "access",
    "notifications",
    "general",
    "appearance",
    "advanced",
    "about",
];
const DOCS: &str = "https://locko2901.github.io/reel/settings/";

/// A tip's "More in the docs", `<page>/` or `<page>/#<anchor>`: only a page of the table and an
/// anchor of lowercase letters, digits and hyphens, so a server's page opens nothing else.
pub fn docs_url(path: &str) -> Option<String> {
    let (page, anchor) = match path.split_once("/#") {
        Some((page, anchor)) => (page, Some(anchor)),
        None => (path.strip_suffix('/')?, None),
    };
    if !DOCS_PAGES.contains(&page) {
        return None;
    }
    if let Some(a) = anchor {
        let fine = |b: u8| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-';
        if a.is_empty() || a.len() > 64 || !a.bytes().all(fine) {
            return None;
        }
    }
    Some(format!("{DOCS}{path}"))
}

/// A setting's place in the docs, in the default browser.
#[tauri::command]
pub fn app_open_docs(app: AppHandle, path: String) -> R<()> {
    let url = docs_url(&path).ok_or_else(|| "not a page of reel's settings docs".to_string())?;
    tracing::info!(%url, "docs opened");
    app.opener()
        .open_url(url, None::<&str>)
        .map_err(|e| e.to_string())
}

/// Where Settings, About links to: reel's repository and docs, and the source or the terms of
/// what reel ships with. A server's page opens nothing else in the browser.
const ABOUT_PLACES: [&str; 7] = [
    "https://github.com/Locko2901/reel",
    "https://locko2901.github.io/reel/",
    "https://github.com/obsproject/obs-studio/",
    "https://github.com/FFmpeg/FFmpeg/",
    "https://github.com/jellyfin/jellyfin-ffmpeg",
    "https://snapshot.debian.org/",
    "https://developer.microsoft.com/microsoft-edge/webview2/",
];

/// A link of Settings, About, as the browser should get it: https, no name, password or port,
/// and under one of the places, a whole path segment of it.
pub fn about_url(link: &str) -> Option<String> {
    let url = tauri::Url::parse(link).ok()?;
    if url.scheme() != "https"
        || !url.username().is_empty()
        || url.password().is_some()
        || url.port().is_some()
    {
        return None;
    }
    let url = url.to_string();
    ABOUT_PLACES
        .iter()
        .any(|place| {
            url.strip_prefix(place).is_some_and(|rest| {
                place.ends_with('/') || rest.is_empty() || rest.starts_with(['/', '#', '?'])
            })
        })
        .then_some(url)
}

/// The licence page of the server whose page asks, at the address that page has: http or
/// https, as that server is reached.
pub fn licences_url(page: Option<&str>, link: &str) -> Option<String> {
    let url = tauri::Url::parse(link).ok()?;
    let here = crate::shell::origin_of(page?)?;
    let fine = matches!(url.scheme(), "http" | "https")
        && crate::shell::origin_of(link)? == here
        && url.path() == reel_server::routes::licences::PATH
        && url.query().is_none()
        && url.fragment().is_none()
        && url.username().is_empty()
        && url.password().is_none();
    fine.then(|| url.to_string())
}

/// A link of Settings, About, in the default browser, so the window stays on reel.
#[tauri::command]
pub fn app_open_link(app: AppHandle, webview: tauri::Webview, url: String) -> R<()> {
    let page = webview.url().ok();
    let url = about_url(&url)
        .or_else(|| licences_url(page.as_ref().map(|u| u.as_str()), &url))
        .ok_or_else(|| "not one of the places About links to".to_string())?;
    tracing::info!(%url, "a link of About opened");
    app.opener()
        .open_url(url, None::<&str>)
        .map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_reel_page_opens_the_setup_only_while_its_bar_offers_it() {
        for mode in ["connected", "standalone"] {
            let mut st = crate::status::Status {
                mode: mode.into(),
                ..Default::default()
            };
            assert!(
                setup_from_page(&crate::status::panel(&st)).is_err(),
                "{mode}: your own OBS, or none that came with reel"
            );
            st.obs_box = Some(crate::obsbox::BoxLine::in_use(
                "closed",
                crate::obsbox::CLOSED,
            ));
            assert_eq!(
                setup_from_page(&crate::status::panel(&st)),
                Ok(()),
                "{mode}"
            );
        }
    }

    #[test]
    fn this_pcs_settings_history_goes_to_the_librarys_own_server_alone() {
        let base = "https://clips.example.com";
        assert!(same_origin(
            Some("https://clips.example.com/settings/advanced"),
            base
        ));
        assert!(same_origin(
            Some("http://127.0.0.1:41234/settings/advanced"),
            "http://127.0.0.1:41234"
        ));
        for page in [
            "https://old.example.com/settings/advanced",
            "http://clips.example.com/settings/advanced",
            "https://clips.example.com:8443/settings/advanced",
            "http://127.0.0.1:41235/settings/advanced",
            "tauri://localhost/index.html",
        ] {
            assert!(!same_origin(Some(page), base), "{page}");
        }
        assert!(!same_origin(None, base));
        assert!(
            !same_origin(Some("https://clips.example.com/"), ""),
            "no library"
        );
    }

    #[test]
    fn the_docs_open_only_on_a_settings_page() {
        assert_eq!(
            docs_url("storage/#data-dir").as_deref(),
            Some("https://locko2901.github.io/reel/settings/storage/#data-dir")
        );
        assert_eq!(
            docs_url("clips/").as_deref(),
            Some("https://locko2901.github.io/reel/settings/clips/")
        );
        for refused in [
            "",
            "storage",
            "/storage/",
            "storage/#",
            "storage//#data-dir",
            "storage/#Data-Dir",
            "storage/#data dir",
            "storage/#data-dir/../x",
            "storage/?q=1",
            "storage/x/",
            "nowhere/",
            "../configuration/",
            "https://example.com/",
            "//example.com/storage/",
            "storage/#data-dir\n",
            "storage/#data-dir#x",
        ] {
            assert_eq!(docs_url(refused), None, "{refused:?}");
        }
        assert_eq!(docs_url(&format!("storage/#{}", "a".repeat(65))), None);
    }

    #[test]
    fn about_opens_its_own_places_alone() {
        for fine in [
            "https://locko2901.github.io/reel/",
            "https://github.com/Locko2901/reel",
            "https://github.com/Locko2901/reel/issues",
            "https://github.com/Locko2901/reel/releases/tag/v1.20.0",
            "https://github.com/Locko2901/reel/blob/v1.20.0/THIRD_PARTY.md#rust-crates",
            "https://github.com/obsproject/obs-studio/tree/33.0.3",
            "https://github.com/FFmpeg/FFmpeg/tree/n9.0.2",
            "https://github.com/jellyfin/jellyfin-ffmpeg",
            "https://snapshot.debian.org/",
            "https://developer.microsoft.com/microsoft-edge/webview2/",
        ] {
            assert_eq!(about_url(fine).as_deref(), Some(fine), "{fine}");
        }
        for refused in [
            "",
            "http://github.com/Locko2901/reel",
            "https://github.com/Locko2901/reeler",
            "https://github.com/Locko2901/reel.evil.example/",
            "https://github.com/other/reel",
            "https://github.com:8443/Locko2901/reel",
            "https://someone@github.com/Locko2901/reel",
            "https://github.com.evil.example/Locko2901/reel",
            "https://evil.example/https://github.com/Locko2901/reel",
            "file:///etc/passwd",
            "javascript:alert(1)",
            "reel-desktop://install/1",
            "/settings/about",
            "/licences",
        ] {
            assert_eq!(about_url(refused), None, "{refused:?}");
        }
    }

    #[test]
    fn the_licence_page_opens_from_its_own_server_alone() {
        for (page, link) in [
            (
                "http://192.0.2.7:8080/settings/about",
                "http://192.0.2.7:8080/licences",
            ),
            (
                "https://clips.example.com/settings/about",
                "https://clips.example.com/licences",
            ),
            (
                "http://127.0.0.1:41234/settings/about",
                "http://127.0.0.1:41234/licences",
            ),
        ] {
            assert_eq!(licences_url(Some(page), link).as_deref(), Some(link));
        }
        let page = Some("https://clips.example.com/settings/about");
        for refused in [
            "https://other.example.com/licences",
            "http://clips.example.com/licences",
            "https://clips.example.com:8443/licences",
            "https://someone@clips.example.com/licences",
            "https://clips.example.com/licences/x",
            "https://clips.example.com/licencesx",
            "https://clips.example.com/licences?x=1",
            "https://clips.example.com/licences#mit",
            "https://clips.example.com/settings/about",
            "/licences",
            "javascript:alert(1)",
        ] {
            assert_eq!(licences_url(page, refused), None, "{refused:?}");
        }
        assert_eq!(
            licences_url(None, "https://clips.example.com/licences"),
            None
        );
        assert_eq!(
            licences_url(
                Some("tauri://localhost/index.html"),
                "tauri://localhost/licences"
            ),
            None
        );
    }

    #[test]
    fn about_links_only_where_the_app_opens() {
        use reel_server::routes::about::view;
        let page = "http://192.0.2.7:8080/settings/about";
        for standalone in [false, true] {
            for ffmpeg in [None, Some("ffmpeg version 7.1.2-Jellyfin Copyright")] {
                let v = view(standalone, ffmpeg);
                let urls: Vec<String> = v
                    .reel
                    .iter()
                    .chain(&v.links)
                    .chain(&v.credits)
                    .flat_map(|r| r.links.iter().chain(r.value_link.as_ref()))
                    .map(|l| l.url.clone())
                    .chain([v.licences.to_string()])
                    .collect();
                assert!(urls.len() > 8);
                for u in urls {
                    if u == reel_server::routes::licences::PATH {
                        let whole = format!("http://192.0.2.7:8080{u}");
                        assert_eq!(licences_url(Some(page), &whole), Some(whole));
                        continue;
                    }
                    assert_eq!(about_url(&u).as_deref(), Some(u.as_str()), "{u}");
                }
            }
        }
    }

    #[test]
    fn every_page_of_the_table_is_in_the_docs() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/settings");
        let mut pages: Vec<String> = std::fs::read_dir(&dir)
            .expect("docs/settings")
            .flatten()
            .filter_map(|e| {
                let name = e.file_name().to_string_lossy().into_owned();
                name.strip_suffix(".md").map(str::to_string)
            })
            .filter(|p| p != "index")
            .collect();
        pages.sort();
        let mut table: Vec<String> = DOCS_PAGES.iter().map(|p| p.to_string()).collect();
        table.sort();
        assert_eq!(table, pages);
    }
}
