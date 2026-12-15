//! Standalone mode: reel's own server in this process on the loopback, with the library under
//! the app's data folder and the ffmpeg next to the app.
use reel_core::config::{Config, Hwaccel};
use reel_pipeline::{Ctx, Layers};
use std::net::SocketAddr;
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// What the app tells the local server; the rest of the config is reel's default.
#[derive(Debug, Clone)]
pub struct LocalSettings {
    pub data_dir: PathBuf,
    pub hwaccel: String,
    pub cap_gb: u64,
    pub cap_keeps_unsent: bool,
    pub copies_on_hardware: bool,
}

/// The running local server and what the hardware probe found.
pub struct Local {
    pub ctx: Ctx,
    /// The server's state, for what the app asks reel in process.
    pub state: reel_server::AppState,
    pub addr: SocketAddr,
    pub url: String,
    pub backend: String,
    pub ffmpeg_version: Option<String>,
    pub notes: Vec<String>,
    handles: Vec<tokio::task::JoinHandle<()>>,
    server: tokio::task::JoinHandle<()>,
}

/// A sidecar next to the executable, where Tauri puts them, else the tool on the PATH.
pub fn sidecar(name: &str) -> PathBuf {
    let file = if cfg!(windows) {
        format!("{name}.exe")
    } else {
        name.to_string()
    };
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            let p = dir.join(&file);
            if p.is_file() {
                return p;
            }
        }
    }
    PathBuf::from(name)
}

fn free_port() -> anyhow::Result<u16> {
    let l = std::net::TcpListener::bind("127.0.0.1:0")?;
    Ok(l.local_addr()?.port())
}

fn hwaccel_of(s: &str) -> Hwaccel {
    match s {
        "nvenc" => Hwaccel::Nvenc,
        "amf" => Hwaccel::Amf,
        "qsv" => Hwaccel::Qsv,
        "vaapi" => Hwaccel::Vaapi,
        "none" => Hwaccel::None,
        _ => Hwaccel::Auto,
    }
}

#[allow(clippy::field_reassign_with_default)]
pub fn config_for(s: &LocalSettings) -> Config {
    let mut cfg = Config::default();
    cfg.make_standalone();
    cfg.site_name = "reel desktop".into();
    cfg.data_dir = s.data_dir.clone();
    cfg.ingest.incoming_dir = s.data_dir.join("incoming");
    cfg.ingest.originals_dir = s.data_dir.join("originals");
    cfg.media.ffmpeg = sidecar("ffmpeg").display().to_string();
    cfg.media.ffprobe = sidecar("ffprobe").display().to_string();
    cfg.media.hwaccel = hwaccel_of(&s.hwaccel);
    if cfg!(windows) {
        cfg.media.render_device = String::new();
    }
    cfg.media.copies_on_hardware = s.copies_on_hardware;
    cfg.storage.cap_gb = s.cap_gb;
    cfg.storage.cap_keeps_unsent = s.cap_keeps_unsent;
    cfg
}

impl Local {
    pub async fn start(s: &LocalSettings) -> anyhow::Result<Local> {
        Local::serve(config_for(s)).await
    }

    /// reel in this process with `cfg`, on a free port of the loopback.
    pub async fn serve(mut cfg: Config) -> anyhow::Result<Local> {
        let port = free_port()?;
        cfg.listen = format!("127.0.0.1:{port}");
        cfg.public_url = format!("http://127.0.0.1:{port}");
        cfg.ensure_dirs()?;
        let store = reel_store::Store::open(&cfg.db_path()).await?;
        store
            .set_setting("setup_done", "by the desktop app")
            .await?;
        let n = reel_pipeline::library::relative_originals(&store, &cfg).await?;
        if n > 0 {
            tracing::info!(
                n,
                "standalone: kept originals now by a path relative to the library"
            );
        }
        let ff = Arc::new(reel_media::Ffmpeg::new(
            &cfg.media.ffmpeg,
            &cfg.media.ffprobe,
            cfg.pipeline.nice,
            cfg.pipeline.job_timeout_minutes,
        ));
        let hw = reel_media::hw::detect(&ff, &cfg.media).await;
        let backend = hw.backend.name().to_string();
        let ffmpeg_version = hw.ffmpeg_version.clone();
        let notes = hw.notes.clone();
        tracing::info!(backend, ffmpeg = ?ffmpeg_version, notes = ?notes, "standalone: hardware probed");
        let listen = cfg.listen.clone();
        let url = cfg.public_url.clone();
        let ctx = Ctx::new(Layers::of(cfg), store, ff, hw, reel_core::events::new_bus()).await?;
        let handles = reel_pipeline::spawn_all(ctx.clone());
        let state = reel_server::AppState::new(ctx.clone()).await?;
        let (addr, server) =
            reel_server::bind(state.clone(), &listen, ctx.shutdown.clone()).await?;
        tracing::info!(%addr, "standalone: reel serves on the loopback");
        Ok(Local {
            ctx,
            state,
            addr,
            url,
            backend,
            ffmpeg_version,
            notes,
            handles,
            server,
        })
    }

    /// This library's check for new releases, as the app's setup or its App page sets it (Look
    /// for new versions on GitHub). Off is standalone's own default, so off takes the library's
    /// row away.
    pub async fn set_update_check(&self, on: bool) -> anyhow::Result<()> {
        const KEY: &str = "advanced.update_check";
        let was = self.ctx.config().advanced.update_check;
        if on {
            self.ctx.store.set_setting(KEY, "true").await?;
        } else {
            self.ctx.store.delete_setting(KEY).await?;
        }
        self.ctx
            .reload()
            .await
            .map_err(|e| anyhow::anyhow!("the settings were not read again: {e}"))?;
        if was != on {
            let (old, new) = (was.to_string(), on.to_string());
            self.ctx
                .store
                .add_setting_history(KEY, Some(&old), Some(&new), "the app")
                .await?;
        }
        tracing::info!(
            on,
            was,
            "standalone: the app set Look for new versions on GitHub"
        );
        Ok(())
    }

    /// This run's key, for the app's own requests that are not its window's.
    pub fn key(&self) -> &str {
        self.state
            .app_key
            .as_ref()
            .map(|k| k.secret())
            .unwrap_or_default()
    }

    /// Where the window opens a page of the library: the way in with a ticket of this run, which
    /// the library trades for the key as the window's cookie before it goes on to the page.
    pub fn page(&self, path: &str) -> String {
        let ticket = self
            .state
            .app_key
            .as_ref()
            .map(|k| k.ticket())
            .unwrap_or_default();
        match url::Url::parse(&format!("{}/app/open", self.url)) {
            Ok(mut u) => {
                u.query_pairs_mut()
                    .append_pair("ticket", &ticket)
                    .append_pair("to", path);
                u.to_string()
            }
            Err(_) => format!("{}{path}", self.url),
        }
    }

    /// Hands a clip OBS saved to the local pipeline; the file is taken into the library.
    pub async fn ingest(&self, path: &Path, t: Taken) -> anyhow::Result<String> {
        let mut new = reel_pipeline::enqueue::NewClip::new(path, "desktop");
        new.audio_names = t.audio_names;
        new.title = t.title;
        new.recorded_at = t.recorded_at;
        new.recorded_source = Some("desktop");
        new.game = t.game;
        new.keep_last = t.keep_last;
        new.kind = t.recording.then_some(reel_pipeline::enqueue::RECORDING);
        let (clip, _job) = reel_pipeline::enqueue::create_clip_for_file(&self.ctx, new).await?;
        Ok(clip.id)
    }

    /// The library's clips that can go to a server, newest first: published, out of the trash.
    pub async fn held(&self) -> anyhow::Result<Vec<Held>> {
        let mut out = Vec::new();
        for row in self.ctx.store.clips("", reel_store::Sort::Newest).await? {
            let c = row.clip;
            if c.state != "ready" {
                continue;
            }
            let bytes = match c.master_id.as_deref() {
                Some(m) => self.ctx.store.rendition(m).await?.and_then(|r| r.size),
                None => None,
            };
            let Some(bytes) = bytes else {
                continue;
            };
            out.push(Held {
                id: c.id,
                title: c.title,
                bytes: bytes.max(0) as u64,
                recorded_at: c.recorded_at.unwrap_or(c.created_at),
                sent_to: c.uploaded_to,
            });
        }
        Ok(out)
    }

    /// A clip as it goes to a server: its master, and what it brings along besides.
    pub async fn outgoing(&self, clip_id: &str) -> anyhow::Result<Option<Outgoing>> {
        let store = &self.ctx.store;
        let Some(clip) = store.clip(clip_id).await? else {
            return Ok(None);
        };
        let versions = store.renditions_of(clip_id).await?;
        let Some(master) = versions
            .iter()
            .find(|r| Some(r.id.as_str()) == clip.master_id.as_deref())
            .filter(|m| m.is_ready())
        else {
            return Ok(None);
        };
        let file = self
            .ctx
            .config()
            .abs(master.path.as_deref().unwrap_or_default());
        let cuts: Vec<reel_core::carry::CarriedCut> = versions
            .iter()
            .filter(|r| r.kind == "cut" && r.is_ready())
            .filter_map(|r| {
                Some(reel_core::carry::CarriedCut {
                    key: r.id.clone(),
                    recipe: r.cut_recipe()?,
                })
            })
            .collect();
        let current = clip
            .current_id
            .clone()
            .filter(|c| cuts.iter().any(|k| &k.key == c));
        let carry = reel_core::Carry {
            description: clip.description.clone(),
            recorded_source: clip.recorded_source.clone(),
            poster_time: clip.poster_time,
            others_footage: clip.others_footage,
            starred: store.starred_by_anyone(clip_id).await?,
            collections: store.hand_collection_names(clip_id).await?,
            cuts,
            current,
        };
        Ok(Some(Outgoing {
            size: std::fs::metadata(&file).map(|m| m.len()).unwrap_or(0),
            master: file,
            recording: clip.is_recording(),
            title: clip.title,
            game: clip.game,
            recorded_at: clip.recorded_at,
            carry,
        }))
    }

    /// Moves a clip to the library's trash, as a delete in it does: kept there for the trash's
    /// days, where Restore brings it back.
    pub async fn remove(&self, clip_id: &str, by: &str) -> anyhow::Result<()> {
        let Some(clip) = self.ctx.store.clip(clip_id).await? else {
            return Ok(());
        };
        if clip.deleted_at.is_some() {
            return Ok(());
        }
        reel_pipeline::enqueue::trash_clip(&self.ctx, &clip).await?;
        self.ctx.store.set_deleted_by(clip_id, by).await?;
        Ok(())
    }

    /// Whether the library's trash holds anything, which reel on this PC empties by its days.
    pub fn trash_holds(&self) -> bool {
        std::fs::read_dir(self.ctx.config().trash_dir())
            .map(|mut d| d.next().is_some())
            .unwrap_or(false)
    }

    pub async fn mark_uploaded(&self, clip_id: &str, server: &str) -> anyhow::Result<()> {
        self.ctx.store.mark_uploaded(clip_id, server).await?;
        Ok(())
    }

    /// Heavy jobs wait while this is set (a game has the screen).
    pub fn hold(&self, held: bool) {
        self.ctx
            .hold_heavy
            .store(held, std::sync::atomic::Ordering::SeqCst);
    }

    pub fn stop(&self) {
        self.ctx.shutdown.cancel();
        self.server.abort();
        for h in &self.handles {
            h.abort();
        }
        tracing::info!("standalone: reel stopped");
    }

    /// Stops it and closes its database, so its folder can move.
    pub async fn close(&self) {
        self.stop();
        self.ctx.store.close().await;
        // an ffmpeg ended with its job lets go of its files a moment later on Windows
        tokio::time::sleep(std::time::Duration::from_secs(1)).await;
        tracing::info!("standalone: reel's database is closed");
    }
}

/// A clip of the library as the wizard that sends it to a server counts it.
#[derive(Debug, Clone, serde::Serialize)]
pub struct Held {
    pub id: String,
    pub title: String,
    /// Its master's, the file that goes up.
    pub bytes: u64,
    pub recorded_at: String,
    /// The server it went to before, when one has it.
    pub sent_to: Option<String>,
}

/// A clip of the library on its way to a server.
pub struct Outgoing {
    pub master: PathBuf,
    pub size: u64,
    pub title: String,
    pub game: Option<String>,
    pub recorded_at: Option<String>,
    pub recording: bool,
    pub carry: reel_core::Carry,
}

/// What the app knows of a clip it hands to the library on this PC.
pub struct Taken {
    pub title: Option<String>,
    pub recorded_at: Option<String>,
    pub game: Option<String>,
    pub keep_last: Option<f64>,
    pub audio_names: Option<Vec<String>>,
    pub recording: bool,
}

/// The pinned ffmpeg build this app carries, for the Status page.
pub fn ffmpeg_pin() -> serde_json::Value {
    #[cfg(windows)]
    let pin = include_str!("../../ffmpeg/pinned.json");
    #[cfg(not(windows))]
    let pin = include_str!("../../ffmpeg/pinned-linux.json");
    serde_json::from_str(pin).unwrap_or_default()
}
