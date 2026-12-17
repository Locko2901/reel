//! Copies reel's stylesheet, fonts and shared scripts from web/assets into the app's pages, and
//! the reel mark from web/templates as a script of theirs.
use std::path::Path;

/// A marked block of reel.css on its own, which the app's pages keep under a server's stylesheet:
/// the fonts under any, the tips' and the nav's under one that has none (shell.rs gives those two
/// to such a server's pages as well).
fn block<'a>(css: &'a str, name: &str) -> std::io::Result<&'a str> {
    match (
        css.find(&format!("/* {name}:")),
        css.find(&format!("/* {name} end */")),
    ) {
        (Some(from), Some(to)) if from < to => Ok(&css[from..to]),
        _ => Err(std::io::Error::other(format!(
            "reel.css has no {name} block"
        ))),
    }
}

fn copy_assets() -> std::io::Result<()> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let web = root.join("../../web/assets");
    let out = root.join("../ui/assets");
    // the app ships this folder whole, so no font an earlier build copied may stay in it
    match std::fs::remove_dir_all(out.join("fonts")) {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => return Err(e),
        _ => {}
    }
    std::fs::create_dir_all(out.join("fonts"))?;
    std::fs::copy(web.join("reel.css"), out.join("reel.css"))?;
    let css = std::fs::read_to_string(web.join("reel.css"))?;
    std::fs::write(out.join("tips.css"), block(&css, "tips")?)?;
    std::fs::write(out.join("nav.css"), block(&css, "nav")?)?;
    std::fs::write(out.join("fonts.css"), block(&css, "fonts")?)?;
    std::fs::copy(
        web.join("settings-icons.svg"),
        out.join("settings-icons.svg"),
    )?;
    println!(
        "cargo:rerun-if-changed={}",
        web.join("settings-icons.svg").display()
    );
    std::fs::create_dir_all(out.join("js"))?;
    for js in ["switch.js", "walk.js", "record.js", "appbar.js", "tip.js"] {
        std::fs::copy(web.join("js").join(js), out.join("js").join(js))?;
        println!(
            "cargo:rerun-if-changed={}",
            web.join("js").join(js).display()
        );
    }
    let mark = root.join("../../web/templates/mark.html");
    std::fs::write(
        out.join("js").join("mark.js"),
        format!(
            "export const MARK = {:?};\n",
            std::fs::read_to_string(&mark)?.trim()
        ),
    )?;
    println!("cargo:rerun-if-changed={}", mark.display());
    for entry in std::fs::read_dir(web.join("fonts"))? {
        let entry = entry?;
        std::fs::copy(entry.path(), out.join("fonts").join(entry.file_name()))?;
    }
    println!("cargo:rerun-if-changed={}", web.join("reel.css").display());
    println!("cargo:rerun-if-changed={}", web.join("fonts").display());
    Ok(())
}

/// Every command, so each gets its own permission (granted in capabilities/default.json).
const COMMANDS: &[&str] = &[
    "status_get",
    "settings_get",
    "standalone_cap",
    "library_get",
    "library_plan",
    "library_move",
    "library_copy_plan",
    "library_copy",
    "library_stop",
    "settings_save",
    "hotkey_try",
    "hotkeys_listen",
    "pair",
    "unpair",
    "obs_test",
    "cue_preview",
    "pick_folder",
    "pick_wav",
    "log_tail",
    "open_log_folder",
    "share_last",
    "save_clip",
    "save_and_share",
    "copy_link",
    "open_clip",
    "open_library",
    "open_page",
    "view_show",
    "view_get",
    "obs_state_get",
    "obs_apply",
    "upload_local",
    "open_folder",
    "pause_set",
    "recording_pause_set",
    "session_set",
    "upload_now",
    "obs_show",
    "obs_again",
    "obs_done",
    "obs_copy_again",
    "obs_copy_remove",
    "obs_audio",
    "audio_programs",
    "screens_get",
    "audio_devices",
    "obs_own_mic",
    "obs_mic_filters",
    "obs_volume",
    "system_memory",
    "obs_suggested_quality",
    "obs_video",
    "encoders_test",
    "encoders_seen",
    "obs_items",
    "obs_read",
    "obs_input_set",
    "obs_meters",
    "quit",
    "update_check",
    "update_install",
    "update_answer",
    "update_check_set",
    "open_releases",
    "uninstall",
    "app_status",
    "app_page_error",
    "app_share_last",
    "app_save_clip",
    "app_save_and_share",
    "app_pause_set",
    "app_recording_pause_set",
    "app_session_set",
    "app_obs_again",
    "app_setup_again",
    "app_open_settings",
    "app_open_docs",
    "app_open_link",
    "app_close_settings",
    "app_download_open",
    "app_library_open",
    "app_carry_pick",
    "carry_get",
    "carry_start",
    "carry_retry",
    "carry_dismiss",
    "carry_open",
    "carry_close",
    "carry_pick",
    "app_update_answer",
    "app_settings_history",
    "app_settings_revert",
    "offline_retry",
    "page_shape_get",
    "page_section",
    "programs_get",
    "steam_get",
    "program_set",
    "program_add",
    "program_remove",
    "program_add_back",
    "programs_running",
    "program_pick",
    "program_rename_plan",
    "program_rename",
];

fn main() {
    if let Err(e) = copy_assets() {
        println!("cargo:warning=reel.css was not copied into the window: {e}");
    }
    tauri_build::try_build(
        tauri_build::Attributes::new()
            .app_manifest(tauri_build::AppManifest::new().commands(COMMANDS)),
    )
    .expect("tauri build");
}
