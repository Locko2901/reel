//! The library on this PC to the paired server: the wizard's commands, and the run that takes
//! the clips one by one through the upload queue, waits until the server has made each clip's
//! edits, and moves the copy here to the library's trash when that was asked.
use crate::runtime::{Runtime, Up};
use crate::shell::View;
use crate::standalone::{Local, Outgoing};
use crate::status::{ClipRow, Made, Sending};
use reel_desktop_core::api::{Api, Created, NewUpload};
use reel_desktop_core::carry::{Pick, Plan, Planned, Step};
use reel_desktop_core::ledger::{ClipRecord, ClipState, Ledger};
use reel_desktop_core::settings::Mode;
use reel_desktop_core::uploader::{self, Carried, Control, Making, UploadMeta};
use reel_desktop_core::why::Why;
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;
use tauri::State as TauriState;

/// Who moved a copy to the library's trash, as its Trash page says it.
const REMOVED_BY: &str = "the app, once the server had it";

/// The run and the wizard's choices; the run is kept in its file.
pub struct State {
    pub plan: Plan,
    pub running: bool,
    /// The wizard sent the window to the library for a pick.
    pub wants_pick: bool,
    /// The clips picked there, for the wizard's next step.
    pub picked: Option<Vec<String>>,
    /// What this app run's run did, for its last word.
    pub sent: usize,
    pub failed: usize,
    /// The edits made of the clip the server has now: made, of.
    pub making: Option<(String, usize, usize)>,
    /// The clip the run is on.
    pub on: Option<String>,
    /// What the run waits for, in its row's words: the server away or busy.
    pub waiting: Option<String>,
}

impl State {
    pub fn load(file: &Path) -> State {
        let plan = Plan::load(file).unwrap_or_else(|e| {
            tracing::warn!(error = %e, "the library's run to the server was not read; it starts afresh");
            Plan::empty(file)
        });
        State {
            plan,
            running: false,
            wants_pick: false,
            picked: None,
            sent: 0,
            failed: 0,
            making: None,
            on: None,
            waiting: None,
        }
    }

    /// The clip the run is on, or takes next while it runs.
    fn on(&self) -> Option<&str> {
        self.on.as_deref().or_else(|| {
            self.plan
                .next()
                .filter(|_| self.running)
                .map(|c| c.id.as_str())
        })
    }
}

/// What a clip's row is drawn from besides the clip: the run, the upload going up, and whether
/// uploads are paused.
pub struct Rows<'a> {
    pub carry: &'a State,
    pub up: Option<&'a Up>,
    pub paused: bool,
}

impl Rows<'_> {
    /// A clip of the run, as its row in the wizard and in the Queue says it: the run's step, and
    /// while the clip waits for the run, its upload's.
    pub fn run(&self, c: &Planned, rec: Option<&ClipRecord>) -> ClipRow {
        let mut row = match &c.step {
            Step::Failed { reason } => ClipRow::failed(reason),
            Step::Removed => ClipRow::new("removed"),
            Step::Done => ClipRow::new("done"),
            Step::Server => ClipRow {
                making: self
                    .carry
                    .making
                    .as_ref()
                    .filter(|(id, _, _)| c.server_id.as_deref() == Some(id.as_str()))
                    .map(|&(_, made, of)| Made { made, of }),
                ..ClipRow::new("server")
            },
            Step::Waiting => rec
                .and_then(|r| self.upload(r))
                .filter(|r| matches!(r.state, "queued" | "paused" | "uploading"))
                .unwrap_or_else(|| ClipRow::new("waiting")),
        };
        if self.carry.on() == Some(c.id.as_str()) {
            row.waiting = self.carry.waiting.clone();
        }
        row
    }

    /// A record's upload as its row says it; None once the server has the file.
    pub fn upload(&self, rec: &ClipRecord) -> Option<ClipRow> {
        if let Some(u) = self.up.filter(|u| u.path == rec.path) {
            return Some(ClipRow {
                sending: Some(Sending {
                    sent: u.sent,
                    total: u.total,
                }),
                ..ClipRow::new(if u.held { "paused" } else { "uploading" })
            });
        }
        Some(match &rec.state {
            ClipState::Found => ClipRow::new("found"),
            ClipState::Queued if self.paused => ClipRow::new("paused"),
            ClipState::Queued => ClipRow::new("queued"),
            ClipState::Uploading => ClipRow {
                sending: Some(Sending {
                    sent: 0,
                    total: rec.size,
                }),
                ..ClipRow::new("uploading")
            },
            ClipState::Failed { reason } => ClipRow::failed(reason),
            ClipState::Confirmed | ClipState::Deleted | ClipState::Local => return None,
        })
    }

    /// A record's row in the Queue: a clip of the run until the run is done with it, any other
    /// until the server has it. None for the rest, which Last clips lists.
    pub fn queued(&self, rec: &ClipRecord) -> Option<ClipRow> {
        match of_run(&self.carry.plan, rec) {
            Some(c) => {
                Some(self.run(c, Some(rec))).filter(|r| !matches!(r.state, "done" | "removed"))
            }
            None => self.upload(rec),
        }
    }
}

impl Runtime {
    fn carry_save(&self) {
        if let Err(e) = self.lock().carry.plan.save() {
            tracing::warn!(error = %e, "the library's run to the server was not written");
        }
    }

    /// Sends the clips named to the server, each once; Upload to the server on Status, the
    /// library's Select bar and the wizard all come here. How many will go.
    pub fn carry_add(&self, picks: Vec<Pick>, remove: bool) -> Result<usize, String> {
        if self.api().is_none() {
            return Err("pair the app with a server first (Settings, Connection)".into());
        }
        let server = self.settings().server_url;
        let n = {
            let mut g = self.lock();
            let n = g.carry.plan.add(&server, &picks, remove);
            g.carry.picked = None;
            n
        };
        self.carry_save();
        tracing::info!(n, remove, "library: clips go to the server");
        self.carry_kick();
        self.push_status();
        Ok(n)
    }

    /// Starts the run when it has clips left and is not running; at the app's start too, where it
    /// goes on from where it stopped.
    pub fn carry_kick(&self) {
        {
            let mut g = self.lock();
            if g.carry.running || !g.carry.plan.open() {
                return;
            }
            g.carry.running = true;
        }
        let rt = self.clone();
        tauri::async_runtime::spawn(async move {
            rt.carry_run().await;
            rt.lock().carry.running = false;
            rt.carry_ended();
            rt.push_status();
        });
    }

    /// The wizard's Retry and the Queue's: see [`again`].
    pub fn carry_again(&self, id: Option<&str>) -> usize {
        let n = {
            let mut g = self.lock();
            let g = &mut *g;
            again(&mut g.carry.plan, &mut g.ledger, id)
        };
        tracing::info!(clip = ?id, n, "library: Retry");
        self.carry_save();
        self.carry_kick();
        self.push_status();
        n
    }

    /// The run's clip whose original `path` is: see [`run_clip`].
    pub fn carry_clip(&self, path: &Path) -> Option<String> {
        let g = self.lock();
        run_clip(&g.carry.plan, &g.ledger, path)
    }

    /// At the start: a master queued for the server by an app before the run existed joins it.
    pub fn carry_resume(&self) {
        let orphans: Vec<Pick> = {
            let g = self.lock();
            g.ledger
                .clips
                .iter()
                .filter(|c| c.keep && !c.carried)
                .filter(|c| {
                    matches!(
                        c.state,
                        ClipState::Found | ClipState::Queued | ClipState::Uploading
                    )
                })
                .filter_map(|c| {
                    let id = c.local_clip_id.clone()?;
                    g.carry.plan.get(&id).is_none().then(|| Pick {
                        id,
                        title: c.shown().to_string(),
                        bytes: c.size,
                    })
                })
                .collect()
        };
        if !orphans.is_empty() && self.api().is_some() {
            let _ = self.carry_add(orphans, false);
        }
        if self.carry_holds_library() && !self.is_standalone() {
            self.start_local();
        }
        self.carry_kick();
        self.carry_trash_watch();
    }

    /// Whether reel on this PC stays up beside a server: while clips are on their way there, and
    /// while copies the run moved to the trash wait there for the trash's days.
    pub fn carry_holds_library(&self) -> bool {
        let (open, removed, local) = {
            let g = self.lock();
            (g.carry.plan.open(), g.carry.plan.trashed(), g.local.clone())
        };
        open || (removed
            && match local {
                Some(l) => l.trash_holds(),
                None => {
                    let trash = crate::standalone::config_for(&self.local_settings()).trash_dir();
                    std::fs::read_dir(trash).is_ok_and(|mut d| d.next().is_some())
                }
            })
    }

    async fn carry_run(&self) {
        let Some((local, api, carries)) = self.carry_ready().await else {
            return;
        };
        loop {
            let next = self.lock().carry.plan.next().cloned();
            let Some(p) = next else {
                return;
            };
            self.lock().carry.on = Some(p.id.clone());
            let step = self.carry_one(&p, &local, &api, carries).await;
            let failed = matches!(step, Step::Failed { .. });
            if let Step::Failed { reason } = &step {
                tracing::warn!(clip = %p.id, reason, "library: a clip did not reach the server");
            }
            {
                let mut g = self.lock();
                if let Step::Failed { reason } = &step {
                    fail_in_queue(&mut g.ledger, &p.id, reason);
                }
                g.carry.plan.set(&p.id, step);
                g.carry.making = None;
                g.carry.on = None;
                g.carry.waiting = None;
                if failed {
                    g.carry.failed += 1;
                } else {
                    g.carry.sent += 1;
                }
            }
            self.carry_save();
            self.push_status();
        }
    }

    /// Reel on this PC up and the server's answer to whoami, waited for: the run goes on once
    /// both are there. None when they will not be, with every clip left failed with the reason.
    async fn carry_ready(&self) -> Option<(Arc<Local>, Api, bool)> {
        if self.local().is_none() {
            self.start_local();
        }
        let mut waited = 0;
        let local = loop {
            if let Some(l) = self.local() {
                break Some(l);
            }
            let away = self.lock().library_away.clone();
            if away.is_some() || waited >= 300 {
                break None;
            }
            tokio::time::sleep(Duration::from_secs(1)).await;
            waited += 1;
        };
        let Some(local) = local else {
            let line = self.lock().local_line.clone();
            tracing::warn!(line, "library: reel on this PC is not running");
            self.carry_fail_open(Why::LocalDown);
            return None;
        };
        let Some(api) = self.api() else {
            self.carry_fail_open(Why::NotPaired);
            return None;
        };
        let mut backoff = uploader::Backoff::new(Duration::from_secs(2), Duration::from_secs(60));
        let who = loop {
            match api.whoami().await {
                Ok(w) => break w,
                Err(e) if e.is_transient() => {
                    tracing::warn!(error = %e, "library: the server does not answer; the run waits");
                    self.carry_wait(Some(Why::api(&e)));
                    tokio::time::sleep(backoff.next_delay()).await;
                }
                Err(e) => {
                    tracing::warn!(error = %e, "library: the server refused the app");
                    self.carry_wait(None);
                    self.carry_fail_open(Why::api(&e));
                    return None;
                }
            }
        };
        self.carry_wait(None);
        Some((local, api, who.carries))
    }

    /// What the run waits for, on the row of the clip it is on.
    fn carry_wait(&self, why: Option<Why>) {
        let words = why.map(|w| w.to_string());
        let changed = {
            let mut g = self.lock();
            let changed = g.carry.waiting != words;
            g.carry.waiting = words;
            changed
        };
        if changed {
            self.push_status();
        }
    }

    fn carry_fail_open(&self, why: Why) {
        {
            let mut g = self.lock();
            let open: Vec<String> = g
                .carry
                .plan
                .clips
                .iter()
                .filter(|c| c.open())
                .map(|c| c.id.clone())
                .collect();
            let reason = why.to_string();
            for id in open {
                fail_in_queue(&mut g.ledger, &id, &reason);
                g.carry.plan.set(&id, why.clone().into());
            }
        }
        tracing::warn!(reason = %why, "library: the run to the server stops");
        self.carry_save();
    }

    async fn carry_one(
        &self,
        p: &reel_desktop_core::carry::Planned,
        local: &Local,
        api: &Api,
        carries: bool,
    ) -> Step {
        let out = match local.outgoing(&p.id).await {
            Ok(Some(o)) => o,
            Ok(None) => return Why::NotInLibrary.into(),
            Err(e) => {
                tracing::warn!(clip = %p.id, error = %e, "library: the clip was not read");
                return Why::LibraryUnread.into();
            }
        };
        let path = self.carry_record(&p.id, &out);
        if p.step == Step::Waiting {
            if let Err(why) = original(&out) {
                return why.into();
            }
            match self.carry_send(&path).await {
                Ok(server_id) => {
                    let mut g = self.lock();
                    g.carry.plan.set(&p.id, Step::Server);
                    g.carry.plan.set_server_id(&p.id, &server_id);
                }
                Err(reason) => return Step::Failed { reason },
            }
            self.carry_save();
            self.push_status();
        }
        let Some(server_id) = self
            .lock()
            .carry
            .plan
            .get(&p.id)
            .and_then(|c| c.server_id.clone())
        else {
            return Why::NoClip.into();
        };
        let rec = self.lock().ledger.get(&path).cloned().unwrap_or_default();
        let rt = self.clone();
        let shown = server_id.clone();
        let step = settle(
            local,
            api,
            Settle {
                id: &p.id,
                server_id: &server_id,
                out: &out,
                file_name: &rec.name,
                sha256: rec.sha256.as_deref(),
                carries,
                remove: p.remove,
            },
            move |m| {
                let changed = {
                    let mut g = rt.lock();
                    let (making, waiting) = match m {
                        Making::Made { made, of } => (Some((shown.clone(), made, of)), None),
                        Making::Waiting(why) => (g.carry.making.clone(), Some(why.to_string())),
                    };
                    let changed = g.carry.making != making || g.carry.waiting != waiting;
                    g.carry.making = making;
                    g.carry.waiting = waiting;
                    changed
                };
                if changed {
                    rt.push_status();
                }
            },
        )
        .await;
        match step {
            Step::Done => {
                let _ = self.lock().ledger.mark_carried(&path);
            }
            Step::Removed => {
                let mut g = self.lock();
                let _ = g.ledger.mark_carried(&path);
                let _ = g.ledger.mark_deleted(&path);
            }
            _ => {}
        }
        step
    }

    /// The ledger's record of the clip's master, made or brought up to date with the library's
    /// title and the rest; a raw file the library took is moved onto it.
    fn carry_record(&self, id: &str, out: &crate::standalone::Outgoing) -> PathBuf {
        let mut g = self.lock();
        let have = g.ledger.library_master(id).map(|c| c.path.clone());
        let path = match have {
            Some(p) if p == out.master => p,
            _ => {
                let raw = g
                    .ledger
                    .clips
                    .iter()
                    .find(|c| c.local_clip_id.as_deref() == Some(id) && !c.keep)
                    .map(|c| c.path.clone());
                let relinked = match &raw {
                    Some(r) => g.ledger.relink(r, &out.master).unwrap_or(false),
                    None => false,
                };
                if !relinked {
                    let _ = g.ledger.found(&out.master, out.size);
                }
                out.master.clone()
            }
        };
        if let Some(c) = g.ledger.get_mut(&path) {
            c.keep = true;
            c.local_clip_id = Some(id.to_string());
            c.title = Some(out.title.clone());
            c.game = out.game.clone();
            c.recorded_at = out.recorded_at.as_deref().and_then(|t| t.parse().ok());
            c.recording = out.recording;
            c.size = out.size;
        }
        let _ = g.ledger.save();
        path
    }

    /// Through the upload queue, as any clip goes; the server's id once it has the whole file,
    /// else the words the queue gave its failure.
    async fn carry_send(&self, path: &Path) -> Result<String, String> {
        let state = self.lock().ledger.get(path).map(|c| c.state.clone());
        if !matches!(state, Some(ClipState::Confirmed)) {
            self.back_to_found(path);
            self.enqueue(path);
            loop {
                tokio::time::sleep(Duration::from_millis(500)).await;
                let state = self.lock().ledger.get(path).map(|c| c.state.clone());
                match state {
                    Some(ClipState::Queued | ClipState::Uploading) => {}
                    Some(ClipState::Confirmed) => break,
                    Some(ClipState::Failed { reason }) => return Err(reason),
                    _ => return Err(Why::UploadStopped.to_string()),
                }
            }
        }
        self.lock()
            .ledger
            .get(path)
            .and_then(|c| c.clip_id.clone())
            .ok_or_else(|| Why::NoClip.to_string())
    }

    /// The run's last word, and reel on this PC stopped beside a server once nothing holds it.
    fn carry_ended(&self) {
        let (sent, failed) = {
            let mut g = self.lock();
            let counts = (g.carry.sent, g.carry.failed);
            g.carry.sent = 0;
            g.carry.failed = 0;
            counts
        };
        if sent + failed > 0 {
            let words = match (sent, failed) {
                (n, 0) => format!("{} on the server.", clips(n)),
                (0, f) => format!(
                    "{} did not reach the server; Settings, Connection, The library on this PC lists why.",
                    clips(f)
                ),
                (n, f) => format!(
                    "{} on the server; {f} did not get there: Settings, Connection, The library on this PC lists why.",
                    clips(n)
                ),
            };
            crate::notify::show(&self.app, "The library on this PC", &words);
        }
        if !self.is_standalone() && !self.carry_holds_library() {
            self.stop_local();
        }
        self.carry_trash_watch();
    }

    /// Beside a server, reel on this PC runs while the copies the run moved to the trash wait
    /// there; it stops once its housekeeping has let them go.
    fn carry_trash_watch(&self) {
        if self.is_standalone() || !self.carry_holds_library() {
            return;
        }
        let rt = self.clone();
        tauri::async_runtime::spawn(async move {
            loop {
                tokio::time::sleep(Duration::from_secs(600)).await;
                if rt.is_standalone() || rt.lock().carry.running {
                    return;
                }
                if !rt.carry_holds_library() {
                    tracing::info!(
                        "library: its trash is empty; reel on this PC stops beside the server"
                    );
                    rt.stop_local();
                    rt.push_status();
                    return;
                }
            }
        });
    }

    /// Just paired in standalone: the wizard opens when the library holds clips.
    pub fn carry_offer(&self) {
        if !self.is_standalone() {
            return;
        }
        let Some(local) = self.local() else {
            return;
        };
        let rt = self.clone();
        tauri::async_runtime::spawn(async move {
            let n = local.held().await.map(|h| h.len()).unwrap_or(0);
            if n > 0 {
                tracing::info!(
                    clips = n,
                    "library: paired with clips here; the wizard opens"
                );
                crate::shell::show(&rt.app, View::Carry, None);
            }
        });
    }

    /// What the wizard shows.
    pub async fn carry_view(&self) -> Value {
        let local = self.local();
        let held = match &local {
            Some(l) => l.held().await.unwrap_or_default(),
            None => Vec::new(),
        };
        let library = self.library_info().await;
        let g = self.lock();
        let server = g.settings.server_url.clone();
        let here = server_key(&server);
        let sent: std::collections::HashSet<&str> = if g.carry.plan.server == server {
            g.carry.plan.sent().collect()
        } else {
            Default::default()
        };
        let clips: Vec<Value> = held
            .iter()
            .map(|h| {
                let on_server = sent.contains(h.id.as_str())
                    || h.sent_to.as_deref().map(server_key).as_deref() == Some(here.as_str());
                json!({ "id": h.id, "title": h.title, "bytes": h.bytes, "recorded_at": h.recorded_at, "on_server": on_server })
            })
            .collect();
        let rows = Rows {
            carry: &g.carry,
            up: g.uploading.as_ref(),
            paused: g.paused_by_user || g.paused_fullscreen,
        };
        let run: Vec<Value> = g
            .carry
            .plan
            .clips
            .iter()
            .map(|c| {
                let step = match &c.step {
                    Step::Waiting => "waiting",
                    Step::Server => "server",
                    Step::Done => "done",
                    Step::Removed => "removed",
                    Step::Failed { .. } => "failed",
                };
                let mut row = json!(rows.run(c, g.ledger.library_master(&c.id)));
                row["id"] = json!(c.id);
                row["title"] = json!(c.title);
                row["bytes"] = json!(c.bytes);
                row["remove"] = json!(c.remove);
                row["step"] = json!(step);
                row
            })
            .collect();
        let trash_days = local
            .as_ref()
            .map(|l| l.ctx.config().share.trash_days)
            .unwrap_or(7);
        json!({
            "paired": g.api.is_some(),
            "server": g.who.as_ref().map(|w| w.server_name.clone()).filter(|n| !n.is_empty()).unwrap_or(server),
            "user": g.who.as_ref().map(|w| w.user.clone()),
            "carries": g.who.as_ref().map(|w| w.carries),
            "server_version": g.who.as_ref().map(|w| w.version.clone()),
            "standalone": g.settings.mode == Mode::Standalone,
            "local": local.is_some(),
            "local_line": g.local_line,
            "library": library,
            "clips": clips,
            "picked": g.carry.picked,
            "trash_days": trash_days,
            "run": run,
            "running": g.carry.running,
            "paused": g.paused_by_user || g.paused_fullscreen,
        })
    }

    /// The wizard's Pick in the library: the window goes there with its Select bar open.
    pub fn carry_pick(&self) -> Result<(), String> {
        if !self.is_standalone() {
            return Err("a pick is made in the library on this PC, which the window shows while Mode is standalone".into());
        }
        if self.local().is_none() {
            return Err("reel on this PC is not running yet".into());
        }
        self.lock().carry.wants_pick = true;
        self.open_library("/?select=server")
    }

    /// The library's Select bar's Upload to the server: the pick goes to the wizard that asked
    /// for it, else straight to the server, the copies here kept.
    pub async fn carry_picked(&self, ids: Vec<String>) -> Result<Value, String> {
        let wizard = std::mem::take(&mut self.lock().carry.wants_pick);
        if wizard {
            let n = ids.len();
            self.lock().carry.picked = Some(ids);
            crate::shell::show(&self.app, View::Carry, None);
            return Ok(json!({ "to": "wizard", "n": n }));
        }
        let picks = self.carry_picks(Some(&ids)).await?;
        let n = self.carry_add(picks, false)?;
        Ok(json!({ "to": "server", "n": n }))
    }

    /// The library's clips by the ids given, or all of them, as the run takes them.
    pub async fn carry_picks(&self, ids: Option<&[String]>) -> Result<Vec<Pick>, String> {
        let local = self
            .local()
            .ok_or("reel on this PC is not running yet; the clips go up through it")?;
        let held = local.held().await.map_err(|e| e.to_string())?;
        Ok(held
            .into_iter()
            .filter(|h| ids.is_none_or(|ids| ids.contains(&h.id)))
            .map(|h| Pick {
                id: h.id,
                title: h.title,
                bytes: h.bytes,
            })
            .collect())
    }

    /// The wizard's Start: the clips, what becomes of the copies here, and Mode.
    pub async fn carry_start(
        &self,
        ids: Option<Vec<String>>,
        remove: bool,
        connected: bool,
    ) -> Result<usize, String> {
        let carries = self.lock().who.as_ref().is_some_and(|w| w.carries);
        if remove && !carries {
            return Err("this server keeps the clips but not all they bring along, so the copies here stay; update the server to remove them once it has them".into());
        }
        let mut picks = self.carry_picks(ids.as_deref()).await?;
        if ids.is_none() {
            let sent: Vec<String> = {
                let g = self.lock();
                g.carry.plan.sent().map(str::to_string).collect()
            };
            picks.retain(|p| !sent.contains(&p.id));
        }
        let n = self.carry_add(picks, remove)?;
        if connected && self.is_standalone() {
            let mut s = self.settings();
            s.mode = Mode::Connected;
            self.save_settings(s, None, reel_desktop_core::history::Source::Settings)?;
            tracing::info!("library: Mode is connected now, from the wizard");
        }
        Ok(n)
    }
}

/// What a clip of the library sends with its file: named as the library names it, with what it
/// brings along.
pub fn library_meta(out: &Outgoing) -> UploadMeta {
    UploadMeta {
        title: Some(out.title.clone()),
        game: out.game.clone(),
        recorded_at: out.recorded_at.clone(),
        kind: out.recording.then(|| "recording".to_string()),
        carry: Some(out.carry.clone()),
        ..Default::default()
    }
}

/// A clip whose file the server has, for the rest of its way.
pub struct Settle<'a> {
    pub id: &'a str,
    pub server_id: &'a str,
    pub out: &'a Outgoing,
    /// The file's name and hash as it went up, to send what it brings along again.
    pub file_name: &'a str,
    pub sha256: Option<&'a str>,
    /// The server keeps what it brings along.
    pub carries: bool,
    pub remove: bool,
}

/// Retry in the run: the failed clip named, or every failed one, waits again, and the row its
/// original has in the Queue says it is queued. How many.
pub fn again(plan: &mut Plan, ledger: &mut Ledger, id: Option<&str>) -> usize {
    let again = plan.retry(id);
    for id in &again {
        let failed = ledger
            .library_master(id)
            .filter(|c| matches!(c.state, ClipState::Failed { .. }))
            .map(|c| c.path.clone());
        if let Some(p) = failed {
            let _ = ledger.mark_queued(&p);
        }
    }
    again.len()
}

/// The run's clip whose original `path` is, while the run lists it.
pub fn run_clip(plan: &Plan, ledger: &Ledger, path: &Path) -> Option<String> {
    ledger
        .get(path)
        .and_then(|c| of_run(plan, c))
        .map(|c| c.id.clone())
}

/// The run's clip whose original `rec` records, while the run lists it.
fn of_run<'a>(plan: &'a Plan, rec: &ClipRecord) -> Option<&'a Planned> {
    plan.get(rec.local_clip_id.as_deref().filter(|_| rec.keep)?)
}

/// At the start: the records whose files are gone are forgotten, but not those of the clips
/// the run lists, so a failed clip's row in the Queue stays while the run's does.
pub fn forget_missing(plan: &Plan, ledger: &mut Ledger) -> anyhow::Result<usize> {
    ledger.forget_missing(|c| of_run(plan, c).is_some())
}

/// A clip of the run failed: the row its original has in the Queue while it waits there fails
/// too, with the run's words.
fn fail_in_queue(ledger: &mut Ledger, id: &str, reason: &str) {
    let waiting = ledger
        .library_master(id)
        .filter(|c| matches!(c.state, ClipState::Found | ClipState::Queued))
        .map(|c| c.path.clone());
    if let Some(p) = waiting {
        let _ = ledger.mark_failed(&p, reason);
    }
}

/// The clip's original can be read here, as its upload will read it.
pub fn original(out: &Outgoing) -> Result<(), Why> {
    std::fs::File::open(&out.master).map(drop).map_err(|e| {
        tracing::warn!(path = %out.master.display(), error = %e, "library: the clip's original was not read");
        Why::original(&e, &out.master)
    })
}

/// The server's word that it has made the clip's edits, then the copy here to the library's
/// trash when that was asked and the server keeps what the clip brings along.
pub async fn settle(local: &Local, api: &Api, s: Settle<'_>, on_step: impl FnMut(Making)) -> Step {
    if s.carries {
        if let Err(why) = confirm(api, &s, on_step).await {
            return why.into();
        }
    }
    if !(s.remove && s.carries) {
        return Step::Done;
    }
    match local.remove(s.id, REMOVED_BY).await {
        Ok(()) => {
            tracing::info!(clip = %s.id, server = %s.server_id, "library: on the server, and the copy here went to the trash");
            Step::Removed
        }
        Err(e) => {
            tracing::warn!(clip = %s.id, error = %e, "library: the copy here did not go to the trash");
            Why::TrashFailed.into()
        }
    }
}

/// Waits until the server has made every edit. A clip it had before they were sent, or an edit
/// it failed, is sent again once: the server adds what it lacks and makes a failed edit again.
async fn confirm(api: &Api, s: &Settle<'_>, mut on_step: impl FnMut(Making)) -> Result<(), Why> {
    let keys: Vec<String> = s.out.carry.cuts.iter().map(|c| c.key.clone()).collect();
    let (ctl, _paused) = Control::never_paused();
    let mut asked = false;
    loop {
        let failed = match uploader::carried(api, s.server_id, &keys, &ctl, &mut on_step).await {
            Ok(Carried::Done) => return Ok(()),
            Ok(Carried::Missing) => None,
            Ok(Carried::EditsFailed { failed, of, error }) => {
                tracing::warn!(clip = %s.server_id, failed, of, error, "library: the server could not make an edit");
                Some((failed, of))
            }
            Ok(Carried::ClipFailed(error)) => {
                tracing::warn!(clip = %s.server_id, error, "library: the server could not read the clip");
                return Err(Why::ServerUnread);
            }
            Err(e) => {
                tracing::warn!(clip = %s.server_id, error = %e, "library: the server's word on the clip was not read");
                return Err(Why::upload(&e, &s.out.master));
            }
        };
        if asked {
            return Err(match failed {
                Some((failed, of)) => Why::EditsFailed { failed, of },
                None => Why::EditsNotTaken,
            });
        }
        asked = true;
        ask_again(api, s, &mut on_step).await?;
    }
}

/// What the clip brings along, sent again for the clip the server has.
async fn ask_again(api: &Api, s: &Settle<'_>, on_step: &mut impl FnMut(Making)) -> Result<(), Why> {
    let Some(sha256) = s.sha256 else {
        return Err(Why::EditsNotTaken);
    };
    let again = NewUpload {
        file_name: s.file_name.to_string(),
        size: s.out.size,
        sha256: sha256.to_string(),
        title: Some(s.out.title.clone()),
        carry: Some(s.out.carry.clone()),
        ..Default::default()
    };
    let mut backoff = uploader::Backoff::new(Duration::from_secs(2), Duration::from_secs(60));
    loop {
        match api.create_upload(&again).await {
            Ok(Created::Exists { .. }) => {
                tracing::info!(clip = %s.server_id, "library: the server had the clip; what it brings along was sent again");
                return Ok(());
            }
            Ok(_) => return Err(Why::EditsNotTaken),
            Err(e) if e.is_transient() => {
                on_step(Making::Waiting(Why::api(&e)));
                tokio::time::sleep(backoff.next_delay()).await;
            }
            Err(e) => {
                tracing::warn!(clip = %s.server_id, error = %e, "library: what the clip brings along was not sent again");
                return Err(Why::api(&e));
            }
        }
    }
}

/// The Server page's line on the run: how many the server has of how many, and the failed.
pub fn line(plan: &Plan) -> String {
    let all = plan.clips.len();
    if all == 0 {
        return String::new();
    }
    let done = plan
        .clips
        .iter()
        .filter(|c| matches!(c.step, Step::Done | Step::Removed))
        .count();
    let failed = plan
        .clips
        .iter()
        .filter(|c| matches!(c.step, Step::Failed { .. }))
        .count();
    let mut words = format!("{done} of {} on the server", clips(all));
    if failed > 0 {
        words.push_str(&format!(", {failed} failed"));
    }
    if plan.open() {
        words.push_str(", on the way");
    }
    words
}

fn clips(n: usize) -> String {
    if n == 1 {
        "1 clip".into()
    } else {
        format!("{n} clips")
    }
}

/// A server's address as two can be compared: no scheme's case, no trailing slash.
fn server_key(url: &str) -> String {
    url.trim().trim_end_matches('/').to_ascii_lowercase()
}

type R<T> = Result<T, String>;

#[tauri::command]
pub async fn carry_get(rt: TauriState<'_, Runtime>) -> R<Value> {
    Ok(rt.carry_view().await)
}

#[tauri::command]
pub async fn carry_start(
    rt: TauriState<'_, Runtime>,
    ids: Option<Vec<String>>,
    remove: bool,
    connected: bool,
) -> R<usize> {
    rt.carry_start(ids, remove, connected).await
}

#[tauri::command]
pub fn carry_retry(rt: TauriState<'_, Runtime>, id: Option<String>) -> R<usize> {
    Ok(rt.carry_again(id.as_deref()))
}

#[tauri::command]
pub fn carry_dismiss(rt: TauriState<'_, Runtime>) -> R<()> {
    rt.lock().carry.plan.dismiss();
    rt.carry_save();
    Ok(())
}

/// The wizard opens: reel on this PC is up for it to count the clips, also beside a server.
#[tauri::command]
pub fn carry_open(rt: TauriState<'_, Runtime>) -> R<()> {
    if rt.local().is_none() {
        rt.start_local();
    }
    Ok(())
}

/// The wizard closes: beside a server, reel on this PC stops again unless the run holds it.
#[tauri::command]
pub fn carry_close(rt: TauriState<'_, Runtime>) -> R<()> {
    {
        let mut g = rt.lock();
        g.carry.picked = None;
        g.carry.wants_pick = false;
    }
    if !rt.is_standalone() && !rt.carry_holds_library() {
        rt.stop_local();
    }
    Ok(())
}

#[tauri::command]
pub fn carry_pick(rt: TauriState<'_, Runtime>) -> R<()> {
    rt.carry_pick()
}

/// The library's Select bar on this PC: Upload to the server for the clips picked.
#[tauri::command]
pub async fn app_carry_pick(rt: TauriState<'_, Runtime>, ids: Vec<String>) -> R<Value> {
    if ids.is_empty() || ids.len() > 10_000 {
        return Err("pick a clip first".into());
    }
    rt.carry_picked(ids).await
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::standalone::{LocalSettings, Taken};
    use reel_desktop_core::uploader::{upload_file, Progress};
    use reel_media::synth::Synth;
    use reel_pipeline::enqueue::{request_cut, CutTarget};
    use reel_store::models::{Clip, Collection, PairCode};
    use tokio::sync::mpsc;

    fn settings(dir: &Path) -> LocalSettings {
        LocalSettings {
            data_dir: dir.to_path_buf(),
            hwaccel: "none".into(),
            cap_gb: 0,
            cap_keeps_unsent: true,
            copies_on_hardware: false,
        }
    }

    async fn clip_when(local: &Local, id: &str, ok: impl Fn(&Clip) -> bool) -> Clip {
        for _ in 0..600 {
            if let Some(c) = local.ctx.store.clip(id).await.unwrap() {
                assert_ne!(c.state, "failed", "{:?}", c.error);
                if ok(&c) {
                    return c;
                }
            }
            tokio::time::sleep(Duration::from_millis(200)).await;
        }
        panic!("clip {id} never got there");
    }

    async fn idle(local: &Local) {
        for _ in 0..900 {
            if local.ctx.store.job_counts().await.unwrap() == (0, 0) {
                return;
            }
            tokio::time::sleep(Duration::from_millis(200)).await;
        }
        panic!("the jobs never ended");
    }

    async fn user(local: &Local) -> String {
        let cfg = local.ctx.config();
        reel_server::accounts::user_on_sight(&local.ctx.store, &cfg, &cfg.auth.dev_user, None)
            .await
            .unwrap()
            .unwrap()
            .id
    }

    /// A library on this PC of `n` clips; None without an ffmpeg to make them with.
    async fn library(dir: &Path, n: usize) -> Option<(Local, Vec<String>)> {
        let local = Local::start(&settings(&dir.join("pc"))).await.unwrap();
        if local.ffmpeg_version.is_none() {
            eprintln!("no ffmpeg here: the library is not made");
            return None;
        }
        let mut ids = Vec::new();
        for i in 0..n {
            let raw = dir.join(format!("Replay 2026-11-0{} 21-00-00.mp4", i + 1));
            let spec = Synth::small(8.0, &format!("clip {i}"));
            local
                .ctx
                .ff
                .run(&spec.args(&raw), spec.seconds, None)
                .await
                .unwrap();
            let taken = Taken {
                title: Some(format!("Round {}", i + 1)),
                recorded_at: Some(format!("2026-11-0{}T20:00:00Z", i + 1)),
                game: Some("Ember Pass".into()),
                keep_last: None,
                audio_names: None,
                recording: i == 2,
            };
            ids.push(local.ingest(&raw, taken).await.unwrap());
        }
        for id in &ids {
            clip_when(&local, id, |c| c.state == "ready").await;
        }
        idle(&local).await;
        Some((local, ids))
    }

    async fn cut(local: &Local, id: &str, recipe: reel_core::CutRecipe) {
        let clip = local.ctx.store.clip(id).await.unwrap().unwrap();
        request_cut(&local.ctx, &clip, recipe, CutTarget::Version)
            .await
            .unwrap();
        idle(local).await;
    }

    /// A server of its own, with this PC paired to it.
    async fn server(dir: &Path) -> (Local, Api) {
        let mut cfg = crate::standalone::config_for(&settings(&dir.join("server")));
        cfg.storage.standalone = false;
        let srv = Local::serve(cfg).await.unwrap();
        let owner = user(&srv).await;
        let code = reel_core::auth::new_pair_code();
        let now = jiff::Timestamp::now();
        srv.ctx
            .store
            .insert_pair_code(&PairCode {
                code_hash: reel_server::device::code_hash(&code),
                user_id: owner,
                created_at: now.to_string(),
                expires_at: (now + jiff::SignedDuration::from_mins(10)).to_string(),
                used_at: None,
                device_id: None,
            })
            .await
            .unwrap();
        let paired = Api::pair(&srv.url, &code, "pc").await.unwrap();
        let api = Api::new(&srv.url, Some(paired.token)).unwrap();
        assert!(api.whoami().await.unwrap().carries);
        (srv, api)
    }

    /// One clip as the run takes it, its upload straight through the uploader the queue runs.
    async fn send(local: &Local, api: &Api, id: &str, ctl: &Control, remove: bool) -> Step {
        let out = local.outgoing(id).await.unwrap().unwrap();
        if let Err(why) = original(&out) {
            return why.into();
        }
        let (tx, _rx) = mpsc::unbounded_channel();
        let up = match upload_file(api, &out.master, library_meta(&out), ctl, tx).await {
            Ok(u) => u,
            Err(e) => return Why::upload(&e, &out.master).into(),
        };
        let s = Settle {
            id,
            server_id: &up.clip_id,
            out: &out,
            file_name: "master.mp4",
            sha256: Some(&up.sha256),
            carries: true,
            remove,
        };
        settle(local, api, s, |_| {}).await
    }

    /// Retry on the Queue's row of a clip of the run is the run's own Retry: the run's row and
    /// the Queue's go again together, and an upload of no run is left to the queue.
    #[test]
    fn retry_in_the_queue_is_the_runs_own_retry() {
        let dir = tempfile::tempdir().unwrap();
        let mut plan = Plan::empty(&dir.path().join("carry.json"));
        plan.add("https://s", &[round("a"), round("b")], false);
        let mut ledger = Ledger::load(&dir.path().join("ledger.json")).unwrap();
        let master = master(&mut ledger, dir.path(), "a");
        let lone = dir.path().join("Replay 2026-12-17 16-00-00.mkv");
        ledger.found(&lone, 10).unwrap();
        ledger.mark_failed(&lone, "no").unwrap();

        let gone = Why::OriginalGone(master.clone()).to_string();
        fail_in_queue(&mut ledger, "a", &gone);
        plan.set(
            "a",
            Step::Failed {
                reason: gone.clone(),
            },
        );
        assert_eq!(
            ledger.get(&master).unwrap().state,
            ClipState::Failed { reason: gone },
            "the Queue's row says what the run's row says"
        );

        let id = run_clip(&plan, &ledger, &master);
        assert_eq!(id.as_deref(), Some("a"));
        assert_eq!(run_clip(&plan, &ledger, &lone), None);
        assert_eq!(again(&mut plan, &mut ledger, id.as_deref()), 1);
        assert_eq!(plan.get("a").unwrap().step, Step::Waiting);
        assert_eq!(ledger.get(&master).unwrap().state, ClipState::Queued);
        assert_eq!(plan.get("b").unwrap().step, Step::Waiting);
        assert_eq!(ledger.get(&lone).unwrap().state.word(), "failed");
    }

    fn round(id: &str) -> Pick {
        Pick {
            id: id.into(),
            title: format!("Round {id}"),
            bytes: 10,
        }
    }

    /// The ledger's record of the run's clip `id`, as the run makes it before it sends the clip.
    fn master(ledger: &mut Ledger, dir: &Path, id: &str) -> PathBuf {
        let path = dir.join("library").join(id).join("master.mp4");
        let c = ledger.found(&path, 10).unwrap();
        c.keep = true;
        c.local_clip_id = Some(id.into());
        c.title = Some(format!("Round {id}"));
        ledger.save().unwrap();
        path
    }

    fn queue(ledger: &Ledger, rows: &Rows) -> Vec<(String, ClipRow)> {
        crate::runtime::queue_items(ledger, rows)
            .into_iter()
            .map(|q| (q.name, q.row))
            .collect()
    }

    /// A clip whose file the server has and whose edits it could not make: the Queue lists it
    /// until the run is done with it, failed with the run's words and Retry as the run's, and
    /// Last clips does not say it is on the server.
    #[test]
    fn a_clip_whose_edits_failed_after_its_upload_stays_in_the_queue_with_the_runs_words() {
        let dir = tempfile::tempdir().unwrap();
        let mut carry = State::load(&dir.path().join("carry.json"));
        carry.plan.add("https://s", &[round("a")], false);
        let mut ledger = Ledger::load(&dir.path().join("ledger.json")).unwrap();
        let path = master(&mut ledger, dir.path(), "a");
        ledger.mark_confirmed(&path, "S1", false).unwrap();
        carry.plan.set("a", Step::Server);
        carry.plan.set_server_id("a", "S1");
        carry.making = Some(("S1".into(), 1, 2));
        let rows = |carry: &State, ledger: &Ledger| -> (Vec<(String, ClipRow)>, ClipRow, bool) {
            let r = Rows {
                carry,
                up: None,
                paused: false,
            };
            let run = r.run(carry.plan.get("a").unwrap(), ledger.library_master("a"));
            let in_last_clips = r.queued(ledger.get(&path).unwrap()).is_none();
            (queue(ledger, &r), run, in_last_clips)
        };

        let making = ClipRow {
            making: Some(Made { made: 1, of: 2 }),
            ..ClipRow::new("server")
        };
        assert_eq!(
            rows(&carry, &ledger),
            (vec![("Round a".into(), making.clone())], making, false),
            "while the server makes its edits"
        );

        let why = Why::EditsFailed { failed: 1, of: 2 }.to_string();
        fail_in_queue(&mut ledger, "a", &why);
        carry
            .plan
            .set("a", Why::EditsFailed { failed: 1, of: 2 }.into());
        carry.making = None;
        assert_eq!(
            ledger.get(&path).unwrap().state,
            ClipState::Confirmed,
            "the server has the file"
        );
        assert_eq!(
            rows(&carry, &ledger),
            (
                vec![("Round a".into(), ClipRow::failed(&why))],
                ClipRow::failed(&why),
                false
            ),
            "failed in both, with the same words, and not on the server in Last clips"
        );

        let id = run_clip(&carry.plan, &ledger, &path);
        assert_eq!(
            id.as_deref(),
            Some("a"),
            "Retry on the Queue's row is the run's"
        );
        assert_eq!(again(&mut carry.plan, &mut ledger, id.as_deref()), 1);
        let waiting = ClipRow::new("waiting");
        assert_eq!(
            rows(&carry, &ledger),
            (vec![("Round a".into(), waiting.clone())], waiting, false)
        );

        carry.plan.set("a", Step::Done);
        assert_eq!(
            rows(&carry, &ledger),
            (vec![], ClipRow::new("done"), true),
            "the run is done with it: out of the Queue, into Last clips"
        );
    }

    /// After a restart, a failed clip of the run whose original is gone keeps its record, so its
    /// row in the Queue and the run's still say the same; a lone failed file of no run goes.
    #[test]
    fn after_a_restart_a_failed_clip_of_the_run_keeps_its_row_in_the_queue() {
        let dir = tempfile::tempdir().unwrap();
        let plan_file = dir.path().join("carry.json");
        let ledger_file = dir.path().join("ledger.json");
        let mut carry = State::load(&plan_file);
        carry.plan.add("https://s", &[round("a")], false);
        let mut ledger = Ledger::load(&ledger_file).unwrap();
        let path = master(&mut ledger, dir.path(), "a");
        let lone = dir.path().join("Replay 2026-12-21 20-00-00.mkv");
        ledger.found(&lone, 10).unwrap();
        ledger
            .mark_failed(&lone, "the server did not take it")
            .unwrap();
        let gone = Why::OriginalGone(path.clone()).to_string();
        fail_in_queue(&mut ledger, "a", &gone);
        carry.plan.set(
            "a",
            Step::Failed {
                reason: gone.clone(),
            },
        );
        carry.plan.save().unwrap();
        assert!(!path.exists() && !lone.exists());

        // the app starts again
        let carry = State::load(&plan_file);
        let mut ledger = Ledger::load(&ledger_file).unwrap();
        assert_eq!(
            forget_missing(&carry.plan, &mut ledger).unwrap(),
            1,
            "the lone file of no run"
        );
        let rows = Rows {
            carry: &carry,
            up: None,
            paused: false,
        };
        assert_eq!(
            queue(&ledger, &rows),
            [("Round a".to_string(), ClipRow::failed(&gone))]
        );
        assert_eq!(
            rows.run(carry.plan.get("a").unwrap(), ledger.library_master("a")),
            ClipRow::failed(&gone),
            "the run's row says the same"
        );
        let back = Ledger::load(&ledger_file).unwrap();
        assert!(back.get(&path).is_some() && back.get(&lone).is_none());
    }

    fn fast() -> Control {
        let (mut ctl, _) = Control::never_paused();
        ctl.retry_base = Duration::from_millis(50);
        ctl.retry_max = Duration::from_millis(200);
        ctl.poll_every = Duration::from_millis(200);
        ctl
    }

    async fn on_server(srv: &Local, title: &str) -> Clip {
        let rows = srv
            .ctx
            .store
            .clips("", reel_store::Sort::Newest)
            .await
            .unwrap();
        let mut found: Vec<Clip> = rows
            .into_iter()
            .map(|r| r.clip)
            .filter(|c| c.title == title)
            .collect();
        assert_eq!(found.len(), 1, "one clip titled {title}");
        found.remove(0)
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn a_library_of_three_reaches_a_server_with_all_it_had_and_goes_on_after_a_stop() {
        let dir = tempfile::tempdir().unwrap();
        let Some((local, ids)) = library(dir.path(), 3).await else {
            return;
        };
        let me = user(&local).await;
        let store = &local.ctx.store;
        cut(
            &local,
            &ids[0],
            reel_core::CutRecipe {
                start: Some(2.0),
                end: Some(6.0),
                ..Default::default()
            },
        )
        .await;
        cut(
            &local,
            &ids[1],
            reel_core::CutRecipe {
                mute: true,
                ..Default::default()
            },
        )
        .await;
        cut(
            &local,
            &ids[1],
            reel_core::CutRecipe {
                start: Some(3.0),
                ..Default::default()
            },
        )
        .await;
        store.star(&me, &ids[0]).await.unwrap();
        let best = Collection::new("Best of", Some(me.clone()));
        store.insert_collection(&best).await.unwrap();
        store.add_to_collection(&best.id, &ids[0]).await.unwrap();
        store
            .update_clip_text(&ids[0], None, Some("the comeback"))
            .await
            .unwrap();
        let first = store.clip(&ids[0]).await.unwrap().unwrap();
        reel_pipeline::enqueue::set_poster(&local.ctx, &first, 1.5)
            .await
            .unwrap();
        store.set_others_footage(&ids[2], true).await.unwrap();
        let (srv, api) = server(dir.path()).await;

        let plan_file = dir.path().join("carry.json");
        let mut plan = Plan::load(&plan_file).unwrap();
        let picks = local
            .held()
            .await
            .unwrap()
            .into_iter()
            .map(|h| Pick {
                id: h.id,
                title: h.title,
                bytes: h.bytes,
            })
            .collect::<Vec<_>>();
        assert_eq!(plan.add(&srv.url, &picks, false), 3);
        plan.save().unwrap();

        // the app stops in the middle of the first upload
        let first_up = plan.next().unwrap().id.clone();
        let mut stopping = fast();
        stopping.chunk_bytes = Some(16 * 1024);
        let out = local.outgoing(&first_up).await.unwrap().unwrap();
        let (tx, mut rx) = mpsc::unbounded_channel();
        let cancel = stopping.cancel.clone();
        let watch = tokio::spawn(async move {
            while let Some(p) = rx.recv().await {
                if matches!(p, Progress::Uploading { sent, .. } if sent > 0) {
                    cancel.cancel();
                }
            }
        });
        let stopped = upload_file(&api, &out.master, library_meta(&out), &stopping, tx).await;
        watch.abort();
        assert!(stopped.is_err(), "stopped half way");
        let device = srv.ctx.store.devices().await.unwrap()[0].device.id.clone();
        let sha = reel_desktop_core::hash::sha256_file(&out.master, |_| {})
            .await
            .unwrap();
        let open = srv
            .ctx
            .store
            .open_upload_by_hash(&device, &sha)
            .await
            .unwrap()
            .expect("an upload left open on the server");
        assert!(open.received > 0 && open.received < open.size, "{open:?}");

        // the next start reads the plan and goes on where it stopped
        let mut plan = Plan::load(&plan_file).unwrap();
        while let Some(p) = plan.next().cloned() {
            let step = send(&local, &api, &p.id, &fast(), p.remove).await;
            plan.set(&p.id, step);
            plan.save().unwrap();
        }
        assert!(
            plan.clips.iter().all(|c| c.step == Step::Done),
            "{:?}",
            plan.clips
        );
        let went_on = srv.ctx.store.upload(&open.id).await.unwrap().unwrap();
        assert_eq!(
            went_on.state, "done",
            "the stopped upload went on, no second one"
        );
        let uploads = || async { srv.ctx.store.devices().await.unwrap()[0].uploads };
        assert_eq!(uploads().await, 3);

        let owner = user(&srv).await;
        let one = on_server(&srv, "Round 1").await;
        assert_eq!(one.description, "the comeback");
        assert_eq!(one.game.as_deref(), Some("Ember Pass"));
        assert_eq!(
            one.recorded_at
                .as_deref()
                .and_then(reel_core::format::parse),
            reel_core::format::parse("2026-11-01T20:00:00Z")
        );
        assert_eq!(
            one.recorded_source.as_deref(),
            Some("device"),
            "the app gave it"
        );
        assert!(srv.ctx.store.is_starred(&owner, &one.id).await.unwrap());
        let set = srv
            .ctx
            .store
            .own_collection_named(&owner, "Best of")
            .await
            .unwrap()
            .unwrap();
        assert!(srv
            .ctx
            .store
            .collections_of_clip(&one.id)
            .await
            .unwrap()
            .contains(&set.id));
        assert_eq!(one.poster_time, Some(1.5));
        assert!(!one.others_footage && one.kind.is_none());
        let two = on_server(&srv, "Round 2").await;
        assert!(!srv.ctx.store.is_starred(&owner, &two.id).await.unwrap());
        let three = on_server(&srv, "Round 3").await;
        assert!(three.others_footage);
        assert_eq!(three.kind.as_deref(), Some("recording"));
        idle(&srv).await;
        for (clip, edits, len) in [(&one, 1, 4.0), (&two, 2, 5.0), (&three, 0, 0.0)] {
            let clip = srv.ctx.store.clip(&clip.id).await.unwrap().unwrap();
            let cuts: Vec<_> = srv
                .ctx
                .store
                .renditions_of(&clip.id)
                .await
                .unwrap()
                .into_iter()
                .filter(|r| r.kind == "cut")
                .collect();
            assert_eq!(cuts.len(), edits, "{}", clip.title);
            if let Some(last) = cuts.last() {
                assert_eq!(
                    clip.current_id.as_deref(),
                    Some(last.id.as_str()),
                    "the edit current here is current there"
                );
                let file = srv.ctx.config().abs(last.path.as_deref().unwrap());
                let probe = srv.ctx.ff.probe(&file).await.expect("the edit plays");
                assert!((probe.duration - len).abs() < 0.6, "{} s", probe.duration);
            }
            for c in &cuts {
                assert_eq!(c.state, "ready", "{c:?}");
            }
        }
        let muted = srv.ctx.store.renditions_of(&two.id).await.unwrap();
        let muted = muted
            .iter()
            .find(|r| r.kind == "cut" && r.seq == 1)
            .unwrap();
        let file = srv.ctx.config().abs(muted.path.as_deref().unwrap());
        assert!(
            srv.ctx.ff.probe(&file).await.unwrap().acodec.is_none(),
            "the muted edit plays silent"
        );

        // kept: every copy is still in the library here
        for id in &ids {
            assert!(store.clip(id).await.unwrap().unwrap().deleted_at.is_none());
        }
        // run again: nothing doubles
        let mut again = Plan::load(&plan_file).unwrap();
        assert_eq!(
            again.add(&srv.url, &picks, false),
            0,
            "the plan sends none twice"
        );
        for id in &ids {
            assert_eq!(send(&local, &api, id, &fast(), false).await, Step::Done);
        }
        idle(&srv).await;
        let rows = srv
            .ctx
            .store
            .clips("", reel_store::Sort::Newest)
            .await
            .unwrap();
        let mut cuts = 0;
        for r in &rows {
            let all = srv.ctx.store.renditions_of(&r.clip.id).await.unwrap();
            cuts += all.iter().filter(|v| v.kind == "cut").count();
        }
        assert_eq!(
            (rows.len(), cuts, uploads().await),
            (3, 3, 3),
            "sent again, nothing doubles"
        );
        local.close().await;
        srv.close().await;
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn remove_takes_only_the_copies_the_server_has() {
        let dir = tempfile::tempdir().unwrap();
        let Some((local, ids)) = library(dir.path(), 3).await else {
            return;
        };
        cut(
            &local,
            &ids[1],
            reel_core::CutRecipe {
                start: Some(1.0),
                ..Default::default()
            },
        )
        .await;
        let (srv, api) = server(dir.path()).await;
        let lost = local.outgoing(&ids[2]).await.unwrap().unwrap().master;
        std::fs::remove_file(&lost).unwrap();
        let mut steps = Vec::new();
        for id in &ids {
            steps.push(send(&local, &api, id, &fast(), true).await);
        }
        assert_eq!(steps[0], Step::Removed);
        assert_eq!(steps[1], Step::Removed);
        // the row of the clip whose original went away says so, and what to do, not the os error
        let Step::Failed { reason } = &steps[2] else {
            panic!("{:?}", steps[2]);
        };
        assert_eq!(
            reason,
            &format!(
                "its original is not in the library's folder: {}; put it back there, then Retry",
                lost.display()
            )
        );
        // and when it goes while it is being sent, the upload's row says it as plainly
        let (tx, _rx) = mpsc::unbounded_channel();
        let gone = upload_file(&api, &lost, UploadMeta::default(), &fast(), tx)
            .await
            .unwrap_err();
        assert!(gone.to_string().contains("os error"), "{gone}");
        let words = Why::upload(&gone, &lost).to_string();
        assert_eq!(
            words,
            format!(
                "its file is not at {} any more: put it back, then Retry",
                lost.display()
            )
        );
        let store = &local.ctx.store;
        for (id, gone) in ids.iter().zip([true, true, false]) {
            let c = store.clip(id).await.unwrap().unwrap();
            assert_eq!(c.deleted_at.is_some(), gone, "{}", c.title);
        }
        let trashed = store.trashed_clip(&ids[0]).await.unwrap().unwrap();
        assert_eq!(trashed.deleted_by.as_deref(), Some(REMOVED_BY));
        assert!(local.trash_holds(), "in the library's trash, by its rule");
        local.close().await;
        srv.close().await;
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn an_edit_the_server_failed_is_asked_for_again_and_made() {
        let dir = tempfile::tempdir().unwrap();
        let Some((local, ids)) = library(dir.path(), 1).await else {
            return;
        };
        cut(
            &local,
            &ids[0],
            reel_core::CutRecipe {
                start: Some(1.0),
                ..Default::default()
            },
        )
        .await;
        let (srv, api) = server(dir.path()).await;
        assert_eq!(
            send(&local, &api, &ids[0], &fast(), false).await,
            Step::Done
        );
        // the edit fails there afterwards, as the server's encoder might
        let clip = on_server(&srv, "Round 1").await;
        let edits = || async {
            srv.ctx
                .store
                .renditions_of(&clip.id)
                .await
                .unwrap()
                .into_iter()
                .filter(|r| r.kind == "cut")
                .collect::<Vec<_>>()
        };
        let failed = edits().await.remove(0);
        srv.ctx
            .store
            .rendition_state(&failed.id, "failed", Some("Conversion failed!"))
            .await
            .unwrap();
        // Retry: the clip is settled again, its failed edit asked for again once, and made
        let out = local.outgoing(&ids[0]).await.unwrap().unwrap();
        let sha = reel_desktop_core::hash::sha256_file(&out.master, |_| {})
            .await
            .unwrap();
        let mut made = Vec::new();
        let step = settle(
            &local,
            &api,
            Settle {
                id: &ids[0],
                server_id: &clip.id,
                out: &out,
                file_name: "master.mp4",
                sha256: Some(&sha),
                carries: true,
                remove: false,
            },
            |m| made.push(m),
        )
        .await;
        assert_eq!(step, Step::Done, "{made:?}");
        idle(&srv).await;
        let now = edits().await;
        assert_eq!(now.len(), 1, "made again in its place, not doubled");
        assert_eq!(now[0].state, "ready");
        assert_ne!(now[0].id, failed.id);
        local.close().await;
        srv.close().await;
    }
}
