//! The bundled OBS's lifetime: started hidden with the app, started again after a crash,
//! stopped cleanly on quit. On Windows it waits while the user's own OBS runs. While the replay
//! buffer runs only with a game, it runs only while something needs it, closed cleanly between.
use crate::updates::secs;
use reel_desktop_core::bundled::{Bundled, ObsSetup, Platform};
use reel_desktop_core::encoders::{self, Known, Sign};
use reel_desktop_core::obsproc;
use serde::Serialize;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tokio::sync::mpsc;

/// What the bundled OBS is doing, for Settings, Capture and the bar.
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct BoxLine {
    /// starting, running, silent, waiting, restarting, stopped, failed, gave_up; closing and
    /// closed while nothing needs it
    pub state: String,
    pub line: String,
    pub shown: bool,
    pub version: String,
    pub elevated: bool,
    /// The setup asks for the rights, and OBS runs without them: no task starts it.
    pub without_rights: bool,
    /// The app can show and hide OBS's window: not an OBS with the rights in its own tray.
    pub can_show: bool,
}

impl BoxLine {
    /// Closed, or closing, as nothing needs it: it starts once something does.
    pub fn closed(&self) -> bool {
        crate::status::closed(&self.state)
    }

    /// Running, starting, or closed as nothing needed it: OBS answers once asked, after its start
    /// at most.
    pub fn comes_up(&self) -> bool {
        self.closed() || matches!(self.state.as_str(), "starting" | "running")
    }

    /// The OBS that came with reel, in use, in `state`, for the tests of what it shows.
    #[cfg(test)]
    pub(crate) fn in_use(state: &str, line: &str) -> Self {
        BoxLine {
            state: state.into(),
            line: line.into(),
            shown: false,
            version: "33.0.1".into(),
            elevated: false,
            without_rights: false,
            can_show: true,
        }
    }
}

/// What needs reel's OBS, the first that does; while nothing does, it is closed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Need {
    /// The replay buffer runs at any time: OBS runs as long as the app.
    Always,
    /// A program that runs would have the replay buffer run.
    Game,
    /// A session recording runs or is asked for.
    Recording,
    /// The setup tries encoders in OBS.
    Setup,
    /// Hide OBS reads what OBS has.
    Reading,
    /// A page shows what OBS has: its meters, its lists.
    Page,
}

impl Need {
    pub fn words(self) -> &'static str {
        match self {
            Need::Always => "the replay buffer runs at any time",
            Need::Game => "a game runs",
            Need::Recording => "a session recording",
            Need::Setup => "the setup tries encoders in it",
            Need::Reading => "Hide OBS reads what it has",
            Need::Page => "a page shows its meters and lists",
        }
    }
}

/// What may need reel's OBS now, as the app knows it.
#[derive(Debug, Clone, Copy, Default)]
pub struct Needs {
    /// The replay buffer runs at any time.
    pub always: bool,
    /// A program that runs would have the replay buffer run (`programs::obs_needed`).
    pub game: bool,
    pub recording: bool,
    pub setup: bool,
    pub reading: bool,
    pub page: bool,
}

/// What needs reel's OBS: None closes it until something does.
pub fn need(n: &Needs) -> Option<Need> {
    [
        (n.always, Need::Always),
        (n.game, Need::Game),
        (n.recording, Need::Recording),
        (n.setup, Need::Setup),
        (n.reading, Need::Reading),
        (n.page, Need::Page),
    ]
    .into_iter()
    .find_map(|(yes, need)| yes.then_some(need))
}

/// How the app reaches the window of the OBS it runs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Reach {
    /// Its own OBS: the app shows, hides and closes it itself.
    Own,
    /// The copy's OBS with the rights, through reel-elevate and the second task.
    Task,
    /// OBS with the rights in its own tray: Task Scheduler ends it.
    Tray,
}

/// The setup, the clips folder and the Save hotkey a change of reel's started from.
type From = Option<Box<(ObsSetup, PathBuf, String)>>;

enum Cmd {
    /// A change of reel's own settings from `From`: written once OBS has exited, then OBS
    /// starts again with it; without `From`, only started again.
    Apply(Box<ObsSetup>, PathBuf, String, From),
    /// A setup kept for the next start; what changed was set in the running OBS already. While
    /// none runs, the change from `From` is written at its next start, as an Apply's.
    Update(Box<ObsSetup>, PathBuf, String, From),
    Show(bool),
    Stop(std::sync::mpsc::Sender<()>),
    /// Whether OBS's WebSocket answers the app.
    Answered(bool),
    /// A step in Program Files runs: OBS stops, and stays stopped until Release.
    Hold(std::sync::mpsc::Sender<()>),
    Release,
    /// Start again an OBS the app stopped starting.
    Again,
}

/// What the supervisor tells beyond its line, in a notification.
#[derive(Debug, Clone, PartialEq)]
pub enum Said {
    /// OBS kept stopping and is not started again until asked; the words say why.
    GaveUp(String),
    /// OBS stopped right after it started with the encoder `from`, one no replay was saved with
    /// yet, for `why`: the app changes the encoder back, which starts OBS again with the one it
    /// goes back to.
    FellBack { from: String, why: String },
}

/// OBS held stopped while a step in Program Files runs; released when dropped.
pub struct Hold(mpsc::UnboundedSender<Cmd>);

impl Drop for Hold {
    fn drop(&mut self) {
        let _ = self.0.send(Cmd::Release);
    }
}

#[derive(Clone)]
pub struct ObsBox {
    tx: mpsc::UnboundedSender<Cmd>,
    line: Arc<Mutex<BoxLine>>,
    /// An OBS runs that was not asked to close: the app's WebSocket may connect.
    ready: Arc<tokio::sync::watch::Sender<bool>>,
    /// What the app says after OBS's own line.
    note: Arc<Mutex<Option<String>>>,
    flags: Flags,
    /// Something needs OBS now: while not, it is closed, and started once something does.
    want: Arc<tokio::sync::watch::Sender<bool>>,
}

/// What the app sets for the supervisor's next starts.
#[derive(Clone, Default)]
struct Flags {
    /// The replay buffer is to stay off: OBS starts without it.
    paused: Arc<AtomicBool>,
    /// The starts try an encoder: an exit counts toward neither the fall back nor the tries.
    trial: Arc<AtomicBool>,
}

/// A run this long clears the count of stops in a row.
const CALM: Duration = Duration::from_secs(300);
/// Starts in a row that end before CALM, after which the app stops starting OBS.
pub const TRIES: u32 = 5;
/// A run that ends this soon stopped right after its start: an encoder that crashes OBS does
/// so as the replay buffer starts, seconds in.
const QUICK: Duration = Duration::from_secs(30);
/// How long a start again waits for the setup with x264 the app saves after a fall back.
const FALL_BACK_WAIT: Duration = Duration::from_secs(15);

/// Why the encoder is changed back, for the app's log.
pub fn fell_back_why(after_change: bool) -> String {
    format!(
        "OBS stopped within {} s of its start {}",
        QUICK.as_secs(),
        if after_change {
            "right after the encoder changed"
        } else {
            "twice in a row"
        }
    )
}
/// How long OBS gets to stop its outputs and exit before it is ended.
const GRACE: Duration = Duration::from_secs(10);
/// How long a started OBS may take to answer on its WebSocket before the app says so and
/// shows OBS's windows: an OBS that stops on an error waits on a dialog the app hid.
const SILENT: Duration = Duration::from_secs(15);
/// How long an OBS that answered may stay away on its WebSocket before it is taken for gone
/// (a crash dialog, a hang) and ended, to start again.
const DROPPED: Duration = Duration::from_secs(if cfg!(test) { 2 } else { 20 });
/// How often the app looks for a crash report of the running OBS.
const CRASH_CHECK: Duration = Duration::from_secs(3);
/// How often an OBS nothing needs, kept for its open window, is looked at again.
const WINDOW_CHECK: Duration = Duration::from_secs(if cfg!(test) { 1 } else { 5 });
/// The line while nothing needs OBS.
pub const CLOSED: &str = "closed until a game starts";

/// The unit of the pause before a start again.
const PAUSE: Duration = Duration::from_millis(if cfg!(test) { 50 } else { 1000 });

fn backoff(crashes: u32) -> Duration {
    (PAUSE * (2u32 << crashes.saturating_sub(1).min(5))).min(PAUSE * 60)
}

/// The words once OBS stopped TRIES times in a row, `last` the last time's.
fn gave_up_words(last: &str) -> String {
    format!(
        "{last}; it stopped {TRIES} times in a row, each within minutes of its start, so reel stopped starting it. Start OBS again, in the tray or in Settings, Capture, tries once more; the log has what OBS said"
    )
}

impl ObsBox {
    /// Starts the supervisor; `wanted` whether something needs OBS now, `changed` runs
    /// whenever the line changes, `said` with what the user is told of beyond it, `known` for
    /// what the app knows of the encoders now.
    pub fn start(
        (bundled, copy): (Bundled, Option<Bundled>),
        (setup, clips_dir, save_key): (ObsSetup, PathBuf, String),
        wanted: bool,
        changed: impl Fn() + Send + Sync + 'static,
        said: impl Fn(Said) + Send + Sync + 'static,
        known: impl Fn() -> Known + Send + Sync + 'static,
    ) -> ObsBox {
        let (tx, rx) = mpsc::unbounded_channel();
        let line = Arc::new(Mutex::new(BoxLine {
            state: "starting".into(),
            line: "starting OBS".into(),
            shown: false,
            version: reel_desktop_core::bundled::pinned().version,
            elevated: false,
            without_rights: false,
            can_show: true,
        }));
        let pid = Arc::new(AtomicU32::new(0));
        let me = ObsBox {
            tx,
            line: line.clone(),
            ready: Arc::new(tokio::sync::watch::Sender::new(false)),
            note: Arc::new(Mutex::new(None)),
            flags: Flags::default(),
            want: Arc::new(tokio::sync::watch::Sender::new(wanted)),
        };
        tauri::async_runtime::spawn(supervise(
            (bundled, copy),
            (setup, clips_dir, save_key),
            (rx, me.want.subscribe()),
            (line, pid, me.ready.clone()),
            me.flags.clone(),
            (Arc::new(changed), Arc::new(said), Arc::new(known)),
        ));
        me
    }

    /// Starts OBS once more after the app stopped starting it.
    pub fn again(&self) {
        let _ = self.tx.send(Cmd::Again);
    }

    /// Whether something needs OBS: while nothing does, nor is its window open (Show OBS), it is
    /// closed as at Quit, and it starts again once something does. An OBS with the rights in its
    /// own tray runs on regardless: only Task Scheduler ends it, as a crash would, without the
    /// close that lets it stop its outputs and keep its settings.
    pub fn want(&self, yes: bool) {
        self.want
            .send_if_modified(|w| std::mem::replace(w, yes) != yes);
    }

    /// Nothing needs OBS nor is its window open, and it is closed or closes, as it can be: not
    /// an OBS with the rights in its own tray.
    pub fn closing(&self) -> bool {
        let l = self.line();
        !*self.want.borrow() && l.can_show && !l.shown
    }

    /// Whether the replay buffer is to stay off, for the next start of OBS.
    pub fn paused(&self, yes: bool) {
        self.flags.paused.store(yes, Ordering::Relaxed);
    }

    /// While on, the starts try an encoder: OBS stopping is started again after the shortest
    /// pause and counts toward neither the fall back to x264 nor the five tries.
    pub fn trying(&self, yes: bool) {
        self.flags.trial.store(yes, Ordering::Relaxed);
    }

    pub fn line(&self) -> BoxLine {
        let mut l = self.line.lock().unwrap_or_else(|e| e.into_inner()).clone();
        if let Some(n) = self
            .note
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .as_deref()
        {
            l.line = format!("{}; {n}", l.line);
        }
        l
    }

    pub fn note(&self, words: Option<String>) {
        *self.note.lock().unwrap_or_else(|e| e.into_inner()) = words;
    }

    /// Whether the app's WebSocket may connect: not to an OBS asked to close.
    pub fn ready(&self) -> tokio::sync::watch::Receiver<bool> {
        self.ready.subscribe()
    }

    /// Starts OBS again with the setup, a change from `from` written first.
    pub fn apply(
        &self,
        setup: ObsSetup,
        clips_dir: PathBuf,
        save_key: String,
        from: Option<(ObsSetup, PathBuf, String)>,
    ) {
        let _ = self.tx.send(Cmd::Apply(
            Box::new(setup),
            clips_dir,
            save_key,
            from.map(Box::new),
        ));
    }

    pub fn show(&self, shown: bool) {
        let _ = self.tx.send(Cmd::Show(shown));
    }

    /// Keeps the setup for the next start, OBS running on as it is; while none runs, the change
    /// from `from` is written at its next start.
    pub fn update(
        &self,
        setup: ObsSetup,
        clips_dir: PathBuf,
        save_key: String,
        from: Option<(ObsSetup, PathBuf, String)>,
    ) {
        let _ = self.tx.send(Cmd::Update(
            Box::new(setup),
            clips_dir,
            save_key,
            from.map(Box::new),
        ));
    }

    /// Stops OBS until the Hold is dropped: an OBS running from the copy would write over, as it
    /// exits, the settings a step in Program Files writes.
    pub fn hold(&self) -> Hold {
        let (tx, rx) = std::sync::mpsc::channel();
        let most = GRACE + Duration::from_secs(3);
        if self.tx.send(Cmd::Hold(tx)).is_ok() && rx.recv_timeout(most).is_err() {
            tracing::warn!(after = %secs(most), "OBS's exit was not seen in time for the step in Program Files");
        }
        Hold(self.tx.clone())
    }

    /// The app's WebSocket connection to this OBS came up, or went down.
    pub fn answered(&self, yes: bool) {
        let _ = self.tx.send(Cmd::Answered(yes));
    }

    /// Stops OBS and waits for it, at most the grace period and a little.
    pub fn stop(&self) {
        let (tx, rx) = std::sync::mpsc::channel();
        let most = GRACE + Duration::from_secs(3);
        if self.tx.send(Cmd::Stop(tx)).is_ok() && rx.recv_timeout(most).is_err() {
            tracing::warn!(after = %secs(most), "OBS's exit was not seen in time; the app goes on without it");
        }
    }
}

fn set(line: &Mutex<BoxLine>, changed: &(dyn Fn() + Send + Sync), state: &str, words: String) {
    {
        let mut l = line.lock().unwrap_or_else(|e| e.into_inner());
        if l.state == state && l.line == words {
            return;
        }
        l.state = state.into();
        l.line = words;
        tracing::info!(state, line = %l.line, "the bundled OBS");
    }
    changed();
}

type Callbacks = (
    Arc<dyn Fn() + Send + Sync>,
    Arc<dyn Fn(Said) + Send + Sync>,
    Arc<dyn Fn() -> Known + Send + Sync>,
);

async fn supervise(
    (bundled, copy): (Bundled, Option<Bundled>),
    (mut setup, mut clips, mut save_key): (ObsSetup, PathBuf, String),
    (mut rx, mut want): (
        mpsc::UnboundedReceiver<Cmd>,
        tokio::sync::watch::Receiver<bool>,
    ),
    (line, pid, ready): (
        Arc<Mutex<BoxLine>>,
        Arc<AtomicU32>,
        Arc<tokio::sync::watch::Sender<bool>>,
    ),
    Flags { paused, trial }: Flags,
    (changed, said, known): Callbacks,
) {
    let mut crashes = 0u32;
    let mut gave_up: Option<String> = None;
    // Runs in a row with this encoder that stopped right after their start.
    let mut quick_in_row = 0u32;
    let mut last_encoder: Option<String> = None;
    // Starts through the task that did not bring OBS up, in a row.
    let mut unstarted = 0u32;
    let mut stop_reply: Option<std::sync::mpsc::Sender<()>> = None;
    let mut held = false;
    let mut hold_reply: Option<std::sync::mpsc::Sender<()>> = None;
    let mut pending: From = None;
    // Show OBS while it was not running: its window stays once it is up.
    let mut shown_next = false;
    let here = std::env::current_exe()
        .ok()
        .and_then(|e| e.parent().map(std::path::Path::to_path_buf));
    'run: loop {
        ready.send_replace(false);
        if let Some(r) = hold_reply.take() {
            let _ = r.send(());
        }
        if held {
            // one closed as nothing needs it stays so: the step leaves it as it is
            match *want.borrow() || shown_next {
                true => set(
                    &line,
                    &*changed,
                    "waiting",
                    "OBS starts again once the step in Program Files is done".into(),
                ),
                false => set(&line, &*changed, "closed", CLOSED.into()),
            }
            match rx.recv().await {
                Some(Cmd::Release) => {
                    held = false;
                    tracing::info!("the step in Program Files is done; OBS starts again");
                }
                Some(Cmd::Hold(r)) => {
                    let _ = r.send(());
                }
                Some(Cmd::Apply(s, c, k, f)) | Some(Cmd::Update(s, c, k, f)) => {
                    pending = pending.or(f);
                    setup = *s;
                    clips = c;
                    save_key = k;
                }
                Some(Cmd::Show(_)) | Some(Cmd::Answered(_)) | Some(Cmd::Again) => {}
                Some(Cmd::Stop(reply)) => {
                    let _ = reply.send(());
                    break 'run;
                }
                None => break 'run,
            }
            continue 'run;
        }
        if let Some(why) = gave_up.clone() {
            set(&line, &*changed, "gave_up", why);
            match rx.recv().await {
                Some(Cmd::Again) => tracing::info!("OBS is started again, as asked"),
                Some(Cmd::Apply(s, c, k, f)) => {
                    pending = pending.or(f);
                    setup = *s;
                    clips = c;
                    save_key = k;
                    tracing::info!("the setup changed: OBS is started again");
                }
                Some(Cmd::Update(s, c, k, f)) => {
                    pending = pending.or(f);
                    setup = *s;
                    clips = c;
                    save_key = k;
                    continue 'run;
                }
                Some(Cmd::Show(_)) | Some(Cmd::Answered(_)) | Some(Cmd::Release) => continue 'run,
                Some(Cmd::Hold(r)) => {
                    held = true;
                    let _ = r.send(());
                    continue 'run;
                }
                Some(Cmd::Stop(reply)) => {
                    let _ = reply.send(());
                    break 'run;
                }
                None => break 'run,
            }
            gave_up = None;
            crashes = 0;
            continue 'run;
        }
        if here
            .as_deref()
            .is_some_and(reel_desktop_core::install::installing)
        {
            set(
                &line,
                &*changed,
                "waiting",
                "reel is being installed; OBS starts once the installer is done".into(),
            );
            tokio::select! {
                _ = tokio::time::sleep(Duration::from_secs(2)) => continue 'run,
                cmd = rx.recv() => match cmd {
                    Some(Cmd::Apply(s, c, k, f)) => { pending = pending.or(f); setup = *s; clips = c; save_key = k; continue 'run; }
                    Some(Cmd::Update(s, c, k, f)) => { pending = pending.or(f); setup = *s; clips = c; save_key = k; continue 'run; }
                    Some(Cmd::Show(_)) | Some(Cmd::Answered(_)) | Some(Cmd::Again) => continue 'run,
                    Some(Cmd::Stop(reply)) => { let _ = reply.send(()); break 'run; }
                    Some(Cmd::Hold(r)) => { held = true; let _ = r.send(()); continue 'run; }
                    Some(Cmd::Release) => { held = false; continue 'run; }
                    None => break 'run,
                },
            }
        }
        let asked = setup.elevated && cfg!(windows);
        let copy_there = asked && copy.as_ref().is_some_and(|c| c.exe.is_file());
        let missing = match asked {
            true => rights_missing(copy_there).await,
            false => None,
        };
        let elevated = asked && missing.is_none();
        let from_copy = elevated && copy_there;
        let run = |s: &ObsSetup| ObsSetup {
            elevated: s.elevated && missing.is_none(),
            ..s.clone()
        };
        let reach = match (elevated, from_copy) {
            (false, _) => Reach::Own,
            (true, true)
                if tokio::task::spawn_blocking(obsproc::window_task_exists)
                    .await
                    .unwrap_or(false) =>
            {
                Reach::Task
            }
            _ => Reach::Tray,
        };
        let obs: &Bundled = match (&copy, from_copy) {
            (Some(c), true) => c,
            _ => &bundled,
        };
        let running = reel_running(obs, &bundled, copy.as_ref(), elevated).await;
        // An OBS with the rights in its own tray stops only as Task Scheduler ends it, as a crash
        // would: it runs on whatever needs it.
        if reach != Reach::Tray && !*want.borrow_and_update() && !shown_next {
            for p in running.ours {
                close_unneeded(p, reach, elevated).await;
            }
            if let Ok(mut l) = line.lock() {
                l.shown = false;
            }
            set(&line, &*changed, "closed", CLOSED.into());
            loop {
                tokio::select! {
                    w = want.changed() => {
                        if w.is_err() {
                            break 'run;
                        }
                        if *want.borrow_and_update() {
                            tracing::info!("the bundled OBS starts: something needs it");
                            continue 'run;
                        }
                    }
                    cmd = rx.recv() => match cmd {
                        Some(Cmd::Apply(s, c, k, f)) | Some(Cmd::Update(s, c, k, f)) => {
                            pending = pending.or(f);
                            setup = *s;
                            clips = c;
                            save_key = k;
                        }
                        Some(Cmd::Show(v)) => {
                            shown_next = v;
                            if v {
                                tracing::info!("the bundled OBS starts: its window is asked for");
                                continue 'run;
                            }
                        }
                        Some(Cmd::Answered(_)) | Some(Cmd::Again) | Some(Cmd::Release) => {}
                        Some(Cmd::Hold(r)) => {
                            held = true;
                            let _ = r.send(());
                            continue 'run;
                        }
                        Some(Cmd::Stop(reply)) => {
                            let _ = reply.send(());
                            break 'run;
                        }
                        None => break 'run,
                    },
                }
            }
        }
        let mut adopt = None;
        for p in running.ours {
            if elevated {
                adopt = Some(p);
            } else {
                tracing::info!(pid = p, "a bundled OBS left from before is ended");
                obsproc::kill(p);
            }
        }
        // On Linux reel's OBS is a second one with settings of its own, beside the user's; on
        // Windows the two would capture the same games at once.
        let beside = bundled.platform == Platform::Linux;
        if let (None, Some(other), false) = (adopt, running.others.first(), beside) {
            set(
                &line,
                &*changed,
                "waiting",
                format!("your own OBS is running ({other}); reel's OBS starts once it is closed, so the two do not capture at once"),
            );
            tokio::select! {
                _ = tokio::time::sleep(Duration::from_secs(10)) => continue 'run,
                cmd = rx.recv() => match cmd {
                    Some(Cmd::Apply(s, c, k, f)) => { pending = pending.or(f); setup = *s; clips = c; save_key = k; continue 'run; }
                    Some(Cmd::Update(s, c, k, f)) => { pending = pending.or(f); setup = *s; clips = c; save_key = k; continue 'run; }
                    Some(Cmd::Show(_)) | Some(Cmd::Answered(_)) | Some(Cmd::Again) => continue 'run,
                    Some(Cmd::Stop(reply)) => { let _ = reply.send(()); break 'run; }
                    Some(Cmd::Hold(r)) => { held = true; let _ = r.send(()); continue 'run; }
                    Some(Cmd::Release) => { held = false; continue 'run; }
                    None => break 'run,
                },
            }
        }
        bundled.link_plugins();
        // The copy's settings only its elevated step writes.
        let from = pending.take();
        let written = if from_copy {
            Ok(())
        } else {
            let change = match &from {
                Some(f) => bundled.put(&bundled.change(
                    &bundled,
                    (&run(&f.0), &f.1, &f.2),
                    (&run(&setup), &clips, &save_key),
                )),
                None => Ok(()),
            };
            // An OBS written for the rights takes the Save hotkey and keeps a tray icon: both
            // go while it runs without them.
            let without = match missing.is_some() && bundled.read_files().is_some() {
                true => bundled.put(&bundled.change(
                    &bundled,
                    (&setup, &clips, &save_key),
                    (&run(&setup), &clips, &save_key),
                )),
                false => Ok(()),
            };
            change
                .and(without)
                .and_then(|_| bundled.ensure(&run(&setup), &clips, &save_key))
        };
        if written.is_err() {
            pending = from;
        }
        if let Err(e) = written {
            set(
                &line,
                &*changed,
                "failed",
                format!("OBS's settings could not be written: {e}"),
            );
            tokio::select! {
                _ = tokio::time::sleep(Duration::from_secs(30)) => continue 'run,
                cmd = rx.recv() => match cmd {
                    Some(Cmd::Stop(reply)) => { let _ = reply.send(()); break 'run; }
                    Some(Cmd::Hold(r)) => { held = true; let _ = r.send(()); continue 'run; }
                    Some(Cmd::Release) => { held = false; continue 'run; }
                    None => break 'run,
                    Some(Cmd::Apply(s, c, k, f)) => { pending = pending.or(f); setup = *s; clips = c; save_key = k; continue 'run; }
                    Some(Cmd::Update(s, c, k, f)) => { pending = pending.or(f); setup = *s; clips = c; save_key = k; continue 'run; }
                    Some(Cmd::Show(_)) | Some(Cmd::Answered(_)) | Some(Cmd::Again) => continue 'run,
                },
            }
        }
        if let Ok(mut l) = line.lock() {
            l.shown = std::mem::take(&mut shown_next);
        }
        let started_pid = if let Some(p) = adopt {
            tracing::info!(
                pid = p,
                "the bundled OBS the task started at sign-in is taken over"
            );
            Ok((p, None))
        } else if elevated {
            start_through_task(obs, from_copy).await.map(|p| (p, None))
        } else {
            obsproc::spawn(&bundled, !paused.load(Ordering::Relaxed))
                .map(|p| (p.pid, Some(p)))
                .map_err(|e| e.to_string())
        };
        let (p, child) = match started_pid {
            Ok(x) => x,
            Err(e) if elevated => {
                // The app cannot start an OBS with the rights itself: it takes one over once it
                // runs (the task at sign-in, the Start menu) and asks the task again meanwhile.
                unstarted += 1;
                let wait = backoff(unstarted).max(PAUSE * 10);
                tracing::warn!(error = %e, unstarted, "OBS with the highest rights did not start through its task; the app waits for it");
                set(
                    &line,
                    &*changed,
                    "waiting",
                    format!(
                        "waiting for OBS with the highest rights: {e}; reel takes it over once it runs, and asks its task again in {} s",
                        wait.as_secs()
                    ),
                );
                tokio::select! {
                    _ = tokio::time::sleep(wait) => continue 'run,
                    // nothing needs it any more: closed instead of started again
                    _ = want.wait_for(|w| !*w), if reach != Reach::Tray && !shown_next => continue 'run,
                    cmd = rx.recv() => match cmd {
                        Some(Cmd::Stop(reply)) => { let _ = reply.send(()); break 'run; }
                        Some(Cmd::Hold(r)) => { held = true; let _ = r.send(()); continue 'run; }
                        Some(Cmd::Release) => { held = false; continue 'run; }
                        None => break 'run,
                        Some(Cmd::Apply(s, c, k, f)) => { pending = pending.or(f); setup = *s; clips = c; save_key = k; continue 'run; }
                        Some(Cmd::Update(s, c, k, f)) => { pending = pending.or(f); setup = *s; clips = c; save_key = k; continue 'run; }
                        Some(Cmd::Show(_)) | Some(Cmd::Answered(_)) | Some(Cmd::Again) => continue 'run,
                    },
                }
            }
            Err(e) => {
                crashes += 1;
                if crashes >= TRIES {
                    let words = gave_up_words(&format!("OBS did not start: {e}"));
                    tracing::warn!(crashes, "the bundled OBS does not start; reel stops trying");
                    said(Said::GaveUp(words.clone()));
                    gave_up = Some(words);
                    continue 'run;
                }
                let wait = backoff(crashes);
                set(
                    &line,
                    &*changed,
                    "failed",
                    format!(
                        "OBS did not start: {e}; trying again in {} s (try {} of {TRIES})",
                        wait.as_secs(),
                        crashes + 1
                    ),
                );
                tokio::select! {
                    _ = tokio::time::sleep(wait) => continue 'run,
                    // nothing needs it any more: closed instead of started again
                    _ = want.wait_for(|w| !*w), if reach != Reach::Tray && !shown_next => continue 'run,
                    cmd = rx.recv() => match cmd {
                        Some(Cmd::Stop(reply)) => { let _ = reply.send(()); break 'run; }
                        Some(Cmd::Hold(r)) => { held = true; let _ = r.send(()); continue 'run; }
                        Some(Cmd::Release) => { held = false; continue 'run; }
                        None => break 'run,
                        Some(Cmd::Apply(s, c, k, f)) => { pending = pending.or(f); setup = *s; clips = c; save_key = k; continue 'run; }
                        Some(Cmd::Update(s, c, k, f)) => { pending = pending.or(f); setup = *s; clips = c; save_key = k; continue 'run; }
                        Some(Cmd::Show(_)) | Some(Cmd::Answered(_)) | Some(Cmd::Again) => continue 'run,
                    },
                }
            }
        };
        let started = Instant::now();
        unstarted = 0;
        let encoder = setup.encoder_id().to_string();
        let after_change = last_encoder.as_ref().is_some_and(|e| *e != encoder);
        last_encoder = Some(encoder.clone());
        if after_change {
            quick_in_row = 0;
        }
        pid.store(p, Ordering::Relaxed);
        ready.send_replace(true);
        let version = match from_copy {
            true => reel_desktop_core::elevated::copy_version(obs),
            false => None,
        }
        .unwrap_or_else(|| reel_desktop_core::bundled::pinned().version);
        if let Ok(mut l) = line.lock() {
            l.elevated = elevated;
            l.without_rights = missing.is_some();
            l.version = version.clone();
            l.can_show = reach != Reach::Tray;
        }
        tracing::info!(pid = p, exe = %obs.exe.display(), elevated, from_copy, reach = ?reach, version, "the bundled OBS started");
        let words = running_words(&bundled, reach, from_copy, missing.as_deref(), &version);
        if reach == Reach::Task && reel_desktop_core::elevated::tray_on(obs) == Some(true) {
            tracing::warn!(
                settings = %obs.config_root.join("obs-studio").join("user.ini").display(),
                "the copy's OBS has its tray icon on in its settings, not as the step wrote them; Update the copy writes them again"
            );
        }
        set(&line, &*changed, "running", words.clone());
        let started_at = std::time::SystemTime::now();
        let hurry = Arc::new(AtomicBool::new(false));
        let watched = hurry.clone();
        let waiter = tokio::task::spawn_blocking(move || match child {
            Some(c) => obsproc::wait(c),
            None => obsproc::wait_pid(p, &watched),
        });
        tokio::pin!(waiter);
        let silence = tokio::time::sleep(SILENT);
        tokio::pin!(silence);
        let mut answered = false;
        let mut silent = false;
        let mut shown_for_silence = false;
        let mut hidden_once = false;
        let mut restarting = false;
        // Closed as nothing needs it: a restart that stops at the closed state.
        let mut closing = false;
        let mut want_gone = false;
        let mut stopping = false;
        let mut asked: Option<Instant> = None;
        let gone = tokio::time::sleep(DROPPED);
        tokio::pin!(gone);
        // OBS writes its crash report before its crash dialog, which keeps the process alive.
        let mut crash_check = tokio::time::interval(CRASH_CHECK);
        crash_check.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
        let mut dropped = false;
        // Why the app ended this OBS itself, for the words after its exit.
        let mut ended: Option<String> = None;
        // Nothing needs OBS, but its window is open (on Linux from OBS's own tray icon): it runs
        // on, looked at again until the window is gone.
        let mut kept_for_window = false;
        let mut recheck = tokio::time::interval(WINDOW_CHECK);
        recheck.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
        loop {
            // nothing needs OBS, nor is its window open
            let mut unneeded = false;
            tokio::select! {
                _ = crash_check.tick(), if ended.is_none() && !stopping && !restarting => {
                    if let Some((report, _)) = obs.crash_report(started_at, 1) {
                        let p = pid.load(Ordering::Relaxed);
                        obs.log_what_obs_said(started_at, &format!("the bundled OBS (pid {p}) crashed: it wrote {}, and is ended", report.display()));
                        ended = Some("OBS crashed (it wrote a crash report), so reel ended it".into());
                        dropped = false;
                        end(reach, p);
                    }
                }
                _ = &mut gone, if dropped && !stopping && !restarting => {
                    let p = pid.load(Ordering::Relaxed);
                    let theirs = line.lock().map(|l| l.shown && !shown_for_silence).unwrap_or(false);
                    if theirs {
                        gone.as_mut().reset(tokio::time::Instant::now() + DROPPED);
                        set(&line, &*changed, "silent", "OBS's WebSocket does not answer; reel starts OBS again once its window is hidden".into());
                    } else {
                        dropped = false;
                        let why = format!("OBS stopped answering for {} s, so reel ended it", DROPPED.as_secs());
                        obs.log_what_obs_said(started_at, &format!("the bundled OBS (pid {p}) stopped answering on its WebSocket and is ended"));
                        ended = Some(why);
                        end(reach, p);
                    }
                }
                _ = &mut silence, if !answered && !silent && !dropped && ended.is_none() && !stopping && !restarting => {
                    silent = true;
                    let p = pid.load(Ordering::Relaxed);
                    let words = not_answering(obs, p, started_at, reach);
                    if reach != Reach::Tray {
                        if let Ok(mut l) = line.lock() {
                            shown_for_silence = !l.shown;
                            l.shown = true;
                        }
                        show(reach, p, true);
                    }
                    set(&line, &*changed, "silent", words);
                }
                code = &mut waiter => {
                    ready.send_replace(false);
                    let code = code.unwrap_or(-1);
                    let p = pid.swap(0, Ordering::Relaxed);
                    match asked {
                        Some(a) => tracing::info!(pid = p, code, after = %secs(a.elapsed()), "the bundled OBS exited, after it was asked to close"),
                        None if ended.is_some() => tracing::info!(pid = p, code, "the bundled OBS exited, ended by the app"),
                        None => {
                            tracing::info!(pid = p, code, "the bundled OBS exited");
                            obs.log_what_obs_said(started_at, &format!("the bundled OBS exited by itself (exit code {code})"));
                        }
                    }
                    if stopping {
                        set(&line, &*changed, "stopped", "stopped with the app".into());
                        if let Some(r) = stop_reply.take() { let _ = r.send(()); }
                        break 'run;
                    }
                    if restarting {
                        if started.elapsed() >= QUICK {
                            quick_in_row = 0;
                        }
                        // a close the app asked for is no stop of OBS's own: a calm run before it
                        // clears the count as a stop after it would
                        if closing && started.elapsed() >= CALM {
                            crashes = 0;
                        }
                        continue 'run;
                    }
                    if started.elapsed() >= CALM {
                        crashes = 0;
                    }
                    let why = ended.take().unwrap_or_else(|| format!("OBS stopped (exit code {code})"));
                    let trying = trial.load(Ordering::Relaxed);
                    if !trying {
                        crashes += 1;
                        quick_in_row = if started.elapsed() < QUICK { quick_in_row + 1 } else { 0 };
                    }
                    let mut wait = backoff(crashes.max(1));
                    let mut fell_back = None;
                    let stopped = Sign::StoppedQuickly { in_row: quick_in_row, after_change };
                    let words = if trying {
                        tracing::info!(encoder, "OBS stopped while an encoder is tried");
                        format!("{why} while an encoder is tried; starting it again in {} s", wait.as_secs())
                    } else if encoders::undo(&known(), &encoder, None, stopped) {
                        tracing::warn!(from = encoder, after_change, quick_in_row, "OBS stopped right after it started; its encoder is changed back");
                        quick_in_row = 0;
                        crashes = crashes.min(TRIES - 1);
                        wait = wait.max(FALL_BACK_WAIT);
                        fell_back = Some(Said::FellBack { from: encoder.clone(), why: fell_back_why(after_change) });
                        format!("{why} right after it started with {}; reel changes the encoder back", reel_desktop_core::obs::encoder_word(&encoder))
                    } else if crashes >= TRIES {
                        let words = gave_up_words(&why);
                        tracing::warn!(crashes, "the bundled OBS keeps stopping; reel stops starting it");
                        said(Said::GaveUp(words.clone()));
                        gave_up = Some(words);
                        continue 'run;
                    } else {
                        format!("{why}; starting it again in {} s (try {} of {TRIES})", wait.as_secs(), crashes + 1)
                    };
                    set(&line, &*changed, "restarting", words);
                    // told after the line: the app's watch over a new encoder reads it first, so
                    // a stop both see is changed back once, the same way each time
                    if let Some(s) = fell_back {
                        said(s);
                    }
                    tokio::select! {
                        _ = tokio::time::sleep(wait) => continue 'run,
                        // nothing needs it any more: closed instead of started again
                        _ = want.wait_for(|w| !*w), if reach != Reach::Tray && !shown_next => continue 'run,
                        cmd = rx.recv() => match cmd {
                            Some(Cmd::Stop(reply)) => { let _ = reply.send(()); break 'run; }
                            Some(Cmd::Hold(r)) => { held = true; let _ = r.send(()); continue 'run; }
                            Some(Cmd::Release) => { held = false; continue 'run; }
                            None => break 'run,
                            Some(Cmd::Apply(s, c, k, f)) => { pending = pending.or(f); setup = *s; clips = c; save_key = k; continue 'run; }
                            Some(Cmd::Update(s, c, k, f)) => { pending = pending.or(f); setup = *s; clips = c; save_key = k; continue 'run; }
                            Some(Cmd::Show(v)) => { shown_next = v; continue 'run; }
                            Some(Cmd::Answered(_)) | Some(Cmd::Again) => continue 'run,
                        },
                    }
                }
                _ = recheck.tick(), if kept_for_window && !restarting && !stopping && ended.is_none() => {
                    let shown = line.lock().map(|l| l.shown).unwrap_or(false);
                    unneeded = !*want.borrow() && !shown;
                    kept_for_window = unneeded;
                }
                w = want.changed(), if !want_gone => {
                    if w.is_err() {
                        want_gone = true;
                    } else {
                        let shown = line.lock().map(|l| l.shown).unwrap_or(false);
                        unneeded = !*want.borrow_and_update() && !shown;
                    }
                }
                cmd = rx.recv() => {
                    match cmd {
                        Some(Cmd::Apply(s, c, k, f)) => {
                            pending = pending.or(f);
                            setup = *s;
                            clips = c;
                            save_key = k;
                            restarting = true;
                            asked = Some(Instant::now());
                            hurry.store(true, Ordering::Relaxed);
                            ready.send_replace(false);
                            set(&line, &*changed, "starting", "starting OBS again with the new setup".into());
                            close_then_end(&pid, reach);
                        }
                        Some(Cmd::Show(v)) if restarting => shown_next = v,
                        Some(Cmd::Show(v)) if reach != Reach::Tray => {
                            tracing::debug!(shown = v, "OBS's window shown or hidden");
                            if let Ok(mut l) = line.lock() { l.shown = v; }
                            show(reach, pid.load(Ordering::Relaxed), v);
                            changed();
                            unneeded = !v && !*want.borrow();
                        }
                        Some(Cmd::Show(_)) => {}
                        Some(Cmd::Update(s, c, k, f)) => {
                            // one that has not answered yet did not take the change either
                            if !answered {
                                pending = pending.or(f);
                            }
                            setup = *s;
                            clips = c;
                            save_key = k;
                        }
                        Some(Cmd::Answered(true)) => {
                            answered = true;
                            if std::mem::take(&mut dropped) {
                                tracing::info!("OBS's WebSocket answers again");
                                set(&line, &*changed, "running", words.clone());
                            }
                            // its main window is there by the first answer, and goes unless
                            // someone asked to see it
                            if reach != Reach::Tray && !hidden_once && !beside {
                                hidden_once = true;
                                let keep = line.lock().map(|l| l.shown && !shown_for_silence).unwrap_or(false);
                                if !keep {
                                    if let Ok(mut l) = line.lock() { l.shown = false; }
                                }
                                // Show OBS asked before it ran: shown here, as its start hid it
                                show(reach, pid.load(Ordering::Relaxed), keep);
                            }
                            if silent {
                                silent = false;
                                if shown_for_silence && reach != Reach::Tray {
                                    if let Ok(mut l) = line.lock() { l.shown = false; }
                                    show(reach, pid.load(Ordering::Relaxed), false);
                                }
                                shown_for_silence = false;
                                set(&line, &*changed, "running", words.clone());
                            }
                        }
                        Some(Cmd::Answered(false)) => {
                            if let Some(a) = asked {
                                tracing::info!(after = %secs(a.elapsed()), "OBS's WebSocket closed while it stops");
                            }
                            // an OBS that answered and went away is gone unless it is back soon;
                            // the silence is for a start that never answered
                            if answered && !stopping && !restarting {
                                answered = false;
                                dropped = true;
                                gone.as_mut().reset(tokio::time::Instant::now() + DROPPED);
                                tracing::warn!(after = %secs(started.elapsed()), "OBS's WebSocket went away; OBS is ended unless it answers again within {} s", DROPPED.as_secs());
                            }
                        }
                        Some(Cmd::Hold(r)) => {
                            held = true;
                            hold_reply = Some(r);
                            restarting = true;
                            asked = Some(Instant::now());
                            hurry.store(true, Ordering::Relaxed);
                            ready.send_replace(false);
                            set(&line, &*changed, "waiting", "OBS stops for the step in Program Files".into());
                            close_then_end(&pid, reach);
                        }
                        Some(Cmd::Release) | Some(Cmd::Again) => {}
                        Some(Cmd::Stop(reply)) => {
                            stopping = true;
                            stop_reply = Some(reply);
                            asked = Some(Instant::now());
                            hurry.store(true, Ordering::Relaxed);
                            ready.send_replace(false);
                            close_then_end(&pid, reach);
                        }
                        None => {
                            stopping = true;
                            hurry.store(true, Ordering::Relaxed);
                            ready.send_replace(false);
                            close_then_end(&pid, reach);
                        }
                    }
                }
            }
            if unneeded && !restarting && !stopping && ended.is_none() && reach != Reach::Tray {
                let p = pid.load(Ordering::Relaxed);
                if tokio::task::spawn_blocking(move || obsproc::main_shown(p))
                    .await
                    .unwrap_or(false)
                {
                    if !std::mem::replace(&mut kept_for_window, true) {
                        tracing::info!(
                            pid = p,
                            "the bundled OBS stays while its window is open, though nothing else needs it"
                        );
                    }
                    continue;
                }
                kept_for_window = false;
                closing = true;
                restarting = true;
                asked = Some(Instant::now());
                hurry.store(true, Ordering::Relaxed);
                ready.send_replace(false);
                tracing::info!(
                    pid = pid.load(Ordering::Relaxed),
                    "the bundled OBS closes: nothing needs it now"
                );
                set(
                    &line,
                    &*changed,
                    "closing",
                    "closing, as nothing needs it now".into(),
                );
                close_then_end(&pid, reach);
            }
        }
    }
    let p = pid.swap(0, Ordering::Relaxed);
    if p != 0 {
        obsproc::kill(p);
    }
}

/// The words for an OBS that does not answer; the end of its own log goes in the app's log,
/// since the user may not reach OBS's folder.
fn not_answering(
    bundled: &Bundled,
    pid: u32,
    since: std::time::SystemTime,
    reach: Reach,
) -> String {
    let titles = obsproc::window_titles(pid);
    let wrote = bundled.log_tail(since, 1).is_some();
    bundled.log_what_obs_said(
        since,
        &format!("the bundled OBS (pid {pid}) does not answer"),
    );
    tracing::warn!(pid, ?titles, "the bundled OBS's windows");
    let mut words = format!(
        "OBS started but does not answer after {} s; it may be showing an error",
        SILENT.as_secs()
    );
    let titles: Vec<&String> = titles.iter().filter(|t| !t.is_empty()).collect();
    if !titles.is_empty() {
        let quoted: Vec<String> = titles.iter().map(|t| format!("\"{t}\"")).collect();
        words.push_str(&format!(" (its windows: {})", quoted.join(", ")));
    }
    if !wrote {
        words.push_str("; it wrote no log of this start, so it stopped before it could");
    }
    words.push_str(if reach == Reach::Tray {
        "; its tray icon opens it"
    } else {
        "; its windows are shown, and the app's log has the details"
    });
    words
}

/// Ends an OBS that does not answer: one with the highest rights through its task, as the
/// app may not end it itself.
fn end(reach: Reach, pid: u32) {
    match reach {
        Reach::Own => obsproc::kill(pid),
        Reach::Task | Reach::Tray => {
            obsproc::task_end();
            obsproc::kill(pid);
        }
    }
}

/// An OBS of reel's found running while nothing needs it: one with the highest rights (the
/// task's at sign-in) is closed through its task, as at Quit; one left from before is ended, as
/// a start would end it.
async fn close_unneeded(p: u32, reach: Reach, elevated: bool) {
    if !elevated {
        tracing::info!(pid = p, "a bundled OBS left from before is ended");
        obsproc::kill(p);
        return;
    }
    tracing::info!(
        pid = p,
        "the bundled OBS the task started at sign-in is closed: nothing needs it now"
    );
    let cell = Arc::new(AtomicU32::new(p));
    close_then_end(&cell, reach);
    let gone = tokio::task::spawn_blocking(move || obsproc::gone(p, GRACE))
        .await
        .unwrap_or(false);
    cell.store(0, Ordering::Relaxed);
    if !gone {
        tracing::warn!(pid = p, "OBS did not close in time and is ended");
        end(reach, p);
    }
}

fn show(reach: Reach, pid: u32, shown: bool) {
    use reel_desktop_core::elevated::Window;
    match reach {
        Reach::Own => obsproc::set_shown(pid, shown),
        Reach::Task => {
            if let Err(e) = obsproc::window_run(if shown { Window::Show } else { Window::Hide }) {
                tracing::warn!(error = %e, shown, "OBS's window with the rights");
            }
        }
        Reach::Tray => {}
    }
}

/// Asks OBS to close and ends it after the grace period, unless the cell was cleared on exit;
/// an OBS with the highest rights is reached through a task: Windows' UIPI drops the app's messages.
fn close_then_end(cell: &Arc<AtomicU32>, reach: Reach) {
    let pid = cell.load(Ordering::Relaxed);
    if pid == 0 {
        return;
    }
    let t = Instant::now();
    match reach {
        Reach::Task => match obsproc::window_run(reel_desktop_core::elevated::Window::Close) {
            Ok(()) => {
                tracing::info!(pid, took = %secs(t.elapsed()), "OBS with the highest rights asked to close through the second task");
                return;
            }
            Err(e) => {
                tracing::warn!(error = %e, "OBS with the highest rights could not be asked to close; Task Scheduler ends it")
            }
        },
        Reach::Tray => {}
        Reach::Own => {
            obsproc::close(pid);
            tracing::info!(pid, took = %secs(t.elapsed()), "OBS asked to close");
            let cell = cell.clone();
            std::thread::spawn(move || {
                // An OBS still starting has no main window to take the close: asked again each
                // second; one that is closing already lets the next ask go.
                let until = Instant::now() + GRACE;
                while Instant::now() < until {
                    std::thread::sleep(Duration::from_secs(1));
                    if cell.load(Ordering::Relaxed) != pid {
                        return;
                    }
                    obsproc::close(pid);
                }
                if cell.load(Ordering::Relaxed) == pid {
                    tracing::warn!(pid, "OBS did not close in time and is ended");
                    obsproc::kill(pid);
                }
            });
            return;
        }
    }
    obsproc::task_end();
    tracing::info!(pid, took = %secs(t.elapsed()), "OBS with the highest rights asked to stop through Task Scheduler");
}

fn running_words(
    obs: &Bundled,
    reach: Reach,
    from_copy: bool,
    missing: Option<&str>,
    version: &str,
) -> String {
    if obs.platform == Platform::Linux {
        return format!(
            "running in its own tray icon: {}, with settings of its own",
            obs.which()
        );
    }
    let words = match (reach, from_copy) {
        (Reach::Task, _) => {
            "running with the highest rights from its copy in Program Files, hidden"
        }
        (Reach::Tray, true) => {
            "running with the highest rights from its copy in Program Files, in its own tray"
        }
        (Reach::Tray, false) => "running with the highest rights, in its own tray",
        (Reach::Own, _) => "running, hidden",
    };
    let wanted = reel_desktop_core::bundled::pinned().version;
    match missing {
        Some(why) => format!("{words}, without the highest rights, so games that run as administrator are not captured: {why}"),
        None if from_copy && version != wanted => format!(
            "{words}; the copy is OBS {version}, and this version of reel brought OBS {wanted}: Settings, Capture, Update the copy"
        ),
        None => words.to_string(),
    }
}

/// Why OBS cannot run with the highest rights the setup asks for.
async fn rights_missing(copy_there: bool) -> Option<String> {
    let task = tokio::task::spawn_blocking(obsproc::task_exists)
        .await
        .unwrap_or(false);
    match (task, copy_there) {
        (true, _) => None,
        (false, true) => Some(
            "the task that starts its copy in Program Files is missing; Settings, Capture, Update the copy puts it back".into(),
        ),
        (false, false) => Some(
            "the copy of OBS in Program Files is not there; Settings, Capture, Put it in place".into(),
        ),
    }
}

/// `obs`'s processes and the user's own OBS; one with the highest rights shows no path while
/// reel's task runs, and reel's other OBS is ended rather than taken for the user's.
async fn reel_running(
    obs: &Bundled,
    bundled: &Bundled,
    copy: Option<&Bundled>,
    elevated: bool,
) -> obsproc::Running {
    let mut running = obsproc::running(obs);
    if elevated
        && running.ours.is_empty()
        && !running.unreadable.is_empty()
        && tokio::task::spawn_blocking(obsproc::task_running)
            .await
            .unwrap_or(false)
    {
        let p = running.unreadable[0];
        tracing::info!(
            pid = p,
            "an OBS runs whose path Windows does not show, while reel's task runs: taken for the task's"
        );
        running.ours.push(p);
        if let Some(i) = running
            .others
            .iter()
            .position(|o| reel_desktop_core::bundled::is_obs_exe(o))
        {
            running.others.remove(i);
        }
    }
    for other in [Some(bundled), copy].into_iter().flatten() {
        if other.exe == obs.exe {
            continue;
        }
        let key = reel_desktop_core::install::path_key(&other.exe.to_string_lossy());
        let left = obsproc::running(other).ours;
        if !left.is_empty() {
            tracing::info!(exe = %other.exe.display(), "reel's other OBS, left from before, is ended");
            if copy.is_some_and(|c| c.exe == other.exe) {
                obsproc::task_end();
            }
            for p in left {
                obsproc::kill(p);
            }
        }
        running
            .others
            .retain(|o| reel_desktop_core::install::path_key(o) != key);
    }
    running
}

/// Starts OBS through the task and finds its process, the task giving no process id back.
async fn start_through_task(b: &Bundled, from_copy: bool) -> Result<u32, String> {
    if !obsproc::task_exists() {
        return Err("the task for games that run as administrator is missing; turn Capture games that run as administrator off and on again".into());
    }
    obsproc::task_run()?;
    for _ in 0..40 {
        tokio::time::sleep(Duration::from_millis(500)).await;
        let r = obsproc::running(b);
        if let Some(p) = r.ours.first() {
            return Ok(*p);
        }
        if from_copy && !r.unreadable.is_empty() {
            return Ok(r.unreadable[0]);
        }
    }
    Err("the task ran, and no OBS came up in twenty seconds".into())
}

#[cfg(test)]
mod tests {
    use super::backoff;
    #[cfg(target_os = "linux")]
    use reel_desktop_core::encoders::{Known, Verdict, X264};
    #[cfg(target_os = "linux")]
    use std::sync::{Arc, Mutex};
    #[cfg(target_os = "linux")]
    use std::time::Duration;

    /// A stand-in OBS that writes "start" as it starts and "stop" when asked to close, with
    /// what it wrote and a wait for it.
    #[cfg(target_os = "linux")]
    struct Standin {
        dir: tempfile::TempDir,
        exe: std::path::PathBuf,
        log: std::path::PathBuf,
    }

    #[cfg(target_os = "linux")]
    impl Standin {
        fn new() -> Standin {
            Standin::running(
                "echo start >> {log}\ntrap 'echo stop >> {log}; exit 0' TERM\nwhile :; do sleep 0.1; done",
            )
        }

        /// A stand-in running `body`, {log} in it the file it writes to.
        fn running(body: &str) -> Standin {
            use std::os::unix::fs::PermissionsExt;
            let dir = tempfile::tempdir().unwrap();
            let log = dir.path().join("log");
            let exe = dir.path().join("standin-obs");
            let body = body.replace("{log}", &log.display().to_string());
            std::fs::write(&exe, format!("#!/bin/sh\n{body}\n")).unwrap();
            std::fs::set_permissions(&exe, std::fs::Permissions::from_mode(0o755)).unwrap();
            Standin { dir, exe, log }
        }

        fn said(&self) -> String {
            std::fs::read_to_string(&self.log).unwrap_or_default()
        }

        fn wait_for(&self, want: &str) {
            for _ in 0..100 {
                if self.said() == want {
                    return;
                }
                std::thread::sleep(Duration::from_millis(100));
            }
            panic!("the stand-in said {:?}, not {want:?}", self.said());
        }

        fn start(&self, setup: reel_desktop_core::bundled::ObsSetup) -> super::ObsBox {
            self.start_telling(setup, |_| {})
        }

        fn start_telling(
            &self,
            setup: reel_desktop_core::bundled::ObsSetup,
            said: impl Fn(super::Said) + Send + Sync + 'static,
        ) -> super::ObsBox {
            self.start_knowing(setup, said, Known::default())
        }

        /// Started with `known` as what the app knows of the encoders.
        fn start_knowing(
            &self,
            setup: reel_desktop_core::bundled::ObsSetup,
            said: impl Fn(super::Said) + Send + Sync + 'static,
            known: Known,
        ) -> super::ObsBox {
            self.start_with(setup, true, said, known)
        }

        /// Started while nothing needs OBS.
        fn start_unneeded(&self, setup: reel_desktop_core::bundled::ObsSetup) -> super::ObsBox {
            self.start_with(setup, false, |_| {}, Known::default())
        }

        fn start_with(
            &self,
            setup: reel_desktop_core::bundled::ObsSetup,
            wanted: bool,
            said: impl Fn(super::Said) + Send + Sync + 'static,
            known: Known,
        ) -> super::ObsBox {
            super::ObsBox::start(
                (
                    reel_desktop_core::bundled::Bundled::linux(self.exe.clone(), self.dir.path()),
                    None,
                ),
                (setup, self.dir.path().join("clips"), "F9".into()),
                wanted,
                || {},
                said,
                move || known.clone(),
            )
        }
    }

    /// The box's line once it is in `state`.
    #[cfg(target_os = "linux")]
    fn line_in(bx: &super::ObsBox, state: &str) -> super::BoxLine {
        for _ in 0..200 {
            let l = bx.line();
            if l.state == state {
                return l;
            }
            std::thread::sleep(Duration::from_millis(50));
        }
        panic!("the line is {:?}, not in {state}", bx.line());
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn an_obs_whose_websocket_goes_away_is_ended_and_started_again() {
        let st = Standin::new();
        let bx = st.start(Default::default());
        st.wait_for("start\n");
        bx.answered(true);
        bx.answered(false);
        let l = line_in(&bx, "restarting");
        assert!(
            l.line.starts_with(
                "OBS stopped answering for 2 s, so reel ended it; starting it again in "
            ),
            "{}",
            l.line
        );
        st.wait_for("start\nstart\n");
        bx.answered(true);
        bx.answered(false);
        bx.answered(true);
        std::thread::sleep(super::DROPPED + Duration::from_secs(1));
        assert_eq!(st.said(), "start\nstart\n", "back in time: left running");
        assert_eq!(bx.line().state, "running");
        bx.stop();
        st.wait_for("start\nstart\nstop\n");
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn an_obs_that_wrote_a_crash_report_is_ended_though_its_process_lives_on() {
        let st = Standin::running(
            "echo start >> {log}\nc=$(dirname {log})/obs/obs-studio/crashes\nmkdir -p \"$c\"\necho 'Unhandled exception: c0000005' > \"$c/Crash $(date +%s%N).txt\"\ntrap 'exit 0' TERM\nwhile :; do sleep 0.1; done",
        );
        let bx = st.start(Default::default());
        let l = line_in(&bx, "restarting");
        assert!(
            l.line.starts_with(
                "OBS crashed (it wrote a crash report), so reel ended it; starting it again in "
            ),
            "{}",
            l.line
        );
        st.wait_for("start\nstart\n");
        bx.stop();
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn an_obs_that_keeps_stopping_is_started_a_few_times_then_once_more_when_asked() {
        let st = Standin::running("echo start >> {log}\nexit 3");
        let told = Arc::new(Mutex::new(Vec::new()));
        let t = told.clone();
        let bx = st.start_telling(Default::default(), move |s| t.lock().unwrap().push(s));
        let l = line_in(&bx, "gave_up");
        assert_eq!(st.said(), "start\n".repeat(super::TRIES as usize));
        assert!(
            l.line.starts_with("OBS stopped (exit code 3); it stopped 5 times in a row, each within minutes of its start, so reel stopped starting it. Start OBS again"),
            "{}",
            l.line
        );
        assert_eq!(
            *told.lock().unwrap(),
            [super::Said::GaveUp(l.line.clone())],
            "told once"
        );
        std::thread::sleep(Duration::from_secs(1));
        assert_eq!(st.said().lines().count(), 5, "not started by itself");
        bx.again();
        std::thread::sleep(Duration::from_millis(300));
        let l = line_in(&bx, "gave_up");
        assert_eq!(st.said().lines().count(), 10, "a few tries again");
        assert_eq!(told.lock().unwrap().len(), 2, "{}", l.line);
        bx.stop();
    }

    /// What the app knows of AMF: its test passed, and the last replay was saved with it when
    /// `proven`, else with x264.
    #[cfg(target_os = "linux")]
    fn amf_known(proven: bool) -> Known {
        Known {
            tested: vec![Verdict {
                id: "h264_texture_amf".into(),
                ok: true,
                why: String::new(),
            }],
            worked: if proven { "h264_texture_amf" } else { X264 }.into(),
        }
    }

    /// A stand-in OBS that crashes at once while its profile names AMF, and runs otherwise; the
    /// box's `said` saves x264 as the app does, and what it said is kept.
    #[cfg(target_os = "linux")]
    fn crashing_with_amf(
        first: &str,
        known: Known,
    ) -> (Standin, super::ObsBox, Arc<Mutex<Vec<super::Said>>>) {
        let st = Standin::running(
            "p=$(dirname {log})/obs/obs-studio/basic/profiles/reel/basic.ini\nenc=$(sed -n 's/^RecEncoder=//p' \"$p\")\necho \"start $enc\" >> {log}\n[ \"$enc\" = h264_texture_amf ] && exit 3\ntrap 'exit 0' TERM\nwhile :; do sleep 0.1; done",
        );
        let told = Arc::new(Mutex::new(Vec::new()));
        let cell: Arc<std::sync::OnceLock<super::ObsBox>> = Arc::default();
        let (t, c, clips) = (told.clone(), cell.clone(), st.dir.path().join("clips"));
        let setup = |encoder: &str| reel_desktop_core::bundled::ObsSetup {
            encoder: encoder.into(),
            ..Default::default()
        };
        let told_by = move |said| {
            if let super::Said::FellBack { from, .. } = &said {
                let bx = c.get().expect("the box");
                bx.apply(
                    setup(X264),
                    clips.clone(),
                    "F9".into(),
                    Some((setup(from), clips.clone(), "F9".into())),
                );
            }
            t.lock().unwrap().push(said);
        };
        let bx = st.start_knowing(setup(first), told_by, known);
        let _ = cell.set(bx.clone());
        (st, bx, told)
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn an_obs_that_crashes_twice_right_after_its_start_starts_with_x264() {
        let (st, bx, told) = crashing_with_amf("h264_texture_amf", amf_known(false));
        st.wait_for("start h264_texture_amf\nstart h264_texture_amf\nstart obs_x264\n");
        assert_eq!(line_in(&bx, "running").state, "running");
        let told = told.lock().unwrap().clone();
        assert_eq!(
            told,
            [super::Said::FellBack {
                from: "h264_texture_amf".into(),
                why: super::fell_back_why(false),
            }]
        );
        bx.stop();
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn while_an_encoder_is_tried_obs_stopping_counts_toward_nothing() {
        let (st, bx, told) = crashing_with_amf("h264_texture_amf", amf_known(false));
        bx.trying(true);
        std::thread::sleep(Duration::from_secs(2));
        let starts = st.said().lines().count();
        assert!(starts > super::TRIES as usize, "{starts} starts");
        assert!(
            told.lock().unwrap().is_empty(),
            "{:?}",
            told.lock().unwrap()
        );
        bx.trying(false);
        let n = st.said().lines().count();
        for _ in 0..100 {
            if st.said().ends_with("start obs_x264\n") {
                break;
            }
            std::thread::sleep(Duration::from_millis(100));
        }
        assert!(st.said().ends_with("start obs_x264\n"), "{}", st.said());
        assert!(
            st.said().lines().count() <= n + 3,
            "two stops after the try, then x264"
        );
        assert_eq!(told.lock().unwrap().len(), 1);
        bx.stop();
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn an_encoder_change_that_crashes_obs_right_away_falls_back_after_one_crash() {
        let (st, bx, told) = crashing_with_amf(X264, amf_known(false));
        st.wait_for("start obs_x264\n");
        to_amf(&st, &bx);
        st.wait_for("start obs_x264\nstart h264_texture_amf\nstart obs_x264\n");
        assert!(matches!(
            told.lock().unwrap().as_slice(),
            [super::Said::FellBack { from, .. }] if from == "h264_texture_amf"
        ));
        bx.stop();
    }

    /// The setup's encoder changed from x264 to AMF, as Settings does it.
    #[cfg(target_os = "linux")]
    fn to_amf(st: &Standin, bx: &super::ObsBox) {
        let setup = |encoder: &str| reel_desktop_core::bundled::ObsSetup {
            encoder: encoder.into(),
            ..Default::default()
        };
        let clips = st.dir.path().join("clips");
        bx.apply(
            setup("h264_texture_amf"),
            clips.clone(),
            "F9".into(),
            Some((setup(X264), clips, "F9".into())),
        );
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn a_crash_loop_with_the_encoder_of_the_last_replay_keeps_it_and_gives_up_after_five() {
        let (st, bx, told) = crashing_with_amf("h264_texture_amf", amf_known(true));
        let l = line_in(&bx, "gave_up");
        assert_eq!(
            st.said(),
            "start h264_texture_amf\n".repeat(super::TRIES as usize),
            "five tries, all with AMF"
        );
        assert!(
            l.line
                .starts_with("OBS stopped (exit code 3); it stopped 5 times in a row"),
            "{}",
            l.line
        );
        assert_eq!(
            *told.lock().unwrap(),
            [super::Said::GaveUp(l.line.clone())],
            "no change back"
        );
        bx.again();
        std::thread::sleep(Duration::from_millis(300));
        line_in(&bx, "gave_up");
        assert_eq!(
            st.said(),
            "start h264_texture_amf\n".repeat(2 * super::TRIES as usize),
            "Start OBS again: a few tries more, still with AMF"
        );
        bx.stop();
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn a_change_to_the_encoder_of_the_last_replay_that_crashes_obs_is_not_changed_back() {
        let (st, bx, told) = crashing_with_amf(X264, amf_known(true));
        st.wait_for("start obs_x264\n");
        to_amf(&st, &bx);
        let l = line_in(&bx, "gave_up");
        assert_eq!(
            st.said(),
            format!(
                "start obs_x264\n{}",
                "start h264_texture_amf\n".repeat(super::TRIES as usize)
            )
        );
        assert_eq!(
            *told.lock().unwrap(),
            [super::Said::GaveUp(l.line.clone())],
            "no change back"
        );
        bx.stop();
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn while_recording_is_paused_obs_starts_without_its_replay_buffer() {
        let st = Standin::running(
            "echo \"start $*\" >> {log}\ntrap 'exit 0' TERM\nwhile :; do sleep 0.1; done",
        );
        let bx = st.start(Default::default());
        let starts = |n: usize| {
            for _ in 0..100 {
                if st.said().lines().count() >= n {
                    break;
                }
                std::thread::sleep(Duration::from_millis(100));
            }
            st.said().lines().map(str::to_string).collect::<Vec<_>>()
        };
        assert!(
            starts(1)[0].contains(" --startreplaybuffer "),
            "{:?}",
            st.said()
        );
        bx.paused(true);
        bx.apply(
            Default::default(),
            st.dir.path().join("clips"),
            "F9".into(),
            None,
        );
        let lines = starts(2);
        assert!(
            lines.len() == 2 && !lines[1].contains("--startreplaybuffer"),
            "{lines:?}"
        );
        bx.paused(false);
        bx.apply(
            Default::default(),
            st.dir.path().join("clips"),
            "F9".into(),
            None,
        );
        assert!(
            starts(3)[2].contains(" --startreplaybuffer "),
            "{:?}",
            st.said()
        );
        bx.stop();
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn a_held_obs_stays_stopped_until_released_then_starts_once() {
        use reel_desktop_core::bundled::ObsSetup;
        let st = Standin::new();
        let (said, wait_for) = (|| st.said(), |w: &str| st.wait_for(w));
        let clips = st.dir.path().join("clips");
        let bx = st.start(ObsSetup::default());
        wait_for("start\n");
        let held = bx.hold();
        assert_eq!(said(), "start\nstop\n", "out before the hold returns");
        bx.apply(
            ObsSetup {
                clip_seconds: 45,
                ..ObsSetup::default()
            },
            clips,
            "F9".into(),
            None,
        );
        std::thread::sleep(Duration::from_secs(3));
        assert_eq!(said(), "start\nstop\n", "not started again while held");
        assert_eq!(bx.line().state, "waiting");
        drop(held);
        wait_for("start\nstop\nstart\n");
        std::thread::sleep(Duration::from_secs(2));
        assert_eq!(said(), "start\nstop\nstart\n", "started once");
        bx.stop();
        wait_for("start\nstop\nstart\nstop\n");
    }

    /// The stand-in's starts and stops so far.
    #[cfg(target_os = "linux")]
    fn counts(st: &Standin) -> (usize, usize) {
        let said = st.said();
        (
            said.lines().filter(|l| *l == "start").count(),
            said.lines().filter(|l| *l == "stop").count(),
        )
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn an_obs_nothing_needs_is_closed_as_at_quit_and_started_again_with_no_count_of_stops() {
        let st = Standin::new();
        let bx = st.start(Default::default());
        st.wait_for("start\n");
        line_in(&bx, "running");
        for n in 1..=super::TRIES as usize + 2 {
            bx.want(false);
            let l = line_in(&bx, "closed");
            assert_eq!(l.line, super::CLOSED);
            assert!(l.closed() && bx.closing());
            assert_eq!(counts(&st), (n, n), "closed with SIGTERM, as at Quit");
            std::thread::sleep(Duration::from_millis(300));
            assert_eq!(counts(&st), (n, n), "not started again by itself");
            bx.want(true);
            st.wait_for(&format!("{}start\n", "start\nstop\n".repeat(n)));
            line_in(&bx, "running");
        }
        assert_ne!(
            bx.line().state,
            "gave_up",
            "a close the app asked for is no stop"
        );
        bx.stop();
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn a_box_started_while_nothing_needs_obs_starts_none_and_a_change_reaches_its_next_start() {
        use reel_desktop_core::bundled::ObsSetup;
        let st = Standin::new();
        let clips = st.dir.path().join("clips");
        let bx = st.start_unneeded(ObsSetup::default());
        line_in(&bx, "closed");
        let ready = bx.ready();
        let profile = st
            .dir
            .path()
            .join("obs/obs-studio/basic/profiles/reel/basic.ini");
        let scenes = st.dir.path().join("obs/obs-studio/basic/scenes/reel.json");
        std::thread::sleep(Duration::from_millis(300));
        assert_eq!(st.said(), "", "no OBS started");
        assert!(!*ready.borrow(), "nothing to connect to");
        assert!(!profile.exists(), "nothing written");
        bx.want(true);
        st.wait_for("start\n");
        bx.want(false);
        st.wait_for("start\nstop\n");
        line_in(&bx, "closed");
        let written = std::fs::read_to_string(&profile).unwrap();
        // a setting of reel's changed while it is closed (a restart's change), then a volume (a
        // change the running OBS would take over its WebSocket)
        let longer = ObsSetup {
            clip_seconds: 45,
            ..ObsSetup::default()
        };
        bx.apply(
            longer.clone(),
            clips.clone(),
            "F9".into(),
            Some((ObsSetup::default(), clips.clone(), "F9".into())),
        );
        let mut louder = longer.clone();
        louder.volumes.insert("Desktop audio".into(), -6.0);
        bx.update(
            louder,
            clips.clone(),
            "F9".into(),
            Some((longer, clips.clone(), "F9".into())),
        );
        drop(bx.hold());
        std::thread::sleep(Duration::from_millis(500));
        assert_eq!(st.said(), "start\nstop\n", "not started for them");
        assert_eq!(
            std::fs::read_to_string(&profile).unwrap(),
            written,
            "written at the next start, not before"
        );
        bx.want(true);
        st.wait_for("start\nstop\nstart\n");
        let p = std::fs::read_to_string(&profile).unwrap();
        assert!(
            p.contains("RecRBTime=45"),
            "the clip length changed while closed:\n{p}"
        );
        let c: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(&scenes).unwrap()).unwrap();
        let desktop = c["sources"]
            .as_array()
            .unwrap()
            .iter()
            .find(|s| s["name"] == "Desktop audio")
            .expect("the desktop audio");
        let want = reel_desktop_core::bundled::volume_mul(-6.0);
        assert!(
            (desktop["volume"].as_f64().unwrap() - want).abs() < 1e-9,
            "the volume set while closed: {}",
            desktop["volume"]
        );
        bx.stop();
        st.wait_for("start\nstop\nstart\nstop\n");
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn show_obs_starts_a_closed_obs_and_its_window_keeps_it_until_hidden() {
        let st = Standin::new();
        let bx = st.start_unneeded(Default::default());
        line_in(&bx, "closed");
        bx.show(true);
        st.wait_for("start\n");
        let l = line_in(&bx, "running");
        assert!(l.shown, "shown as it starts");
        assert!(!bx.closing());
        bx.answered(true);
        std::thread::sleep(Duration::from_millis(300));
        assert_eq!(
            st.said(),
            "start\n",
            "its window keeps it, nothing else needing it"
        );
        bx.show(false);
        st.wait_for("start\nstop\n");
        line_in(&bx, "closed");
        bx.want(true);
        st.wait_for("start\nstop\nstart\n");
        bx.show(true);
        for _ in 0..100 {
            if bx.line().shown {
                break;
            }
            std::thread::sleep(Duration::from_millis(20));
        }
        bx.want(false);
        std::thread::sleep(Duration::from_millis(300));
        assert_eq!(bx.line().state, "running", "shown: it runs on");
        assert_eq!(st.said(), "start\nstop\nstart\n");
        bx.stop();
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn quit_and_a_step_in_program_files_while_obs_is_closed_wait_for_nothing() {
        let st = Standin::new();
        let bx = st.start_unneeded(Default::default());
        line_in(&bx, "closed");
        let t = std::time::Instant::now();
        let held = bx.hold();
        drop(held);
        bx.stop();
        assert!(t.elapsed() < Duration::from_secs(1), "{:?}", t.elapsed());
        assert_eq!(st.said(), "");
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn an_obs_that_stops_by_itself_while_nothing_needs_it_any_more_is_left_closed() {
        let st = Standin::running("echo start >> {log}\nsleep 0.3\nexit 3");
        let bx = st.start(Default::default());
        line_in(&bx, "restarting");
        bx.want(false);
        line_in(&bx, "closed");
        let n = counts(&st).0;
        std::thread::sleep(Duration::from_secs(1));
        assert_eq!(counts(&st).0, n, "not started again");
        bx.stop();
    }

    #[test]
    fn what_needs_reels_obs_and_what_closes_it() {
        use super::{need, Need, Needs};
        assert_eq!(need(&Needs::default()), None, "nothing: closed");
        let all = Needs {
            always: true,
            game: true,
            recording: true,
            setup: true,
            reading: true,
            page: true,
        };
        assert_eq!(need(&all), Some(Need::Always), "always: as long as the app");
        let some = |f: fn(&mut Needs)| {
            let mut n = Needs::default();
            f(&mut n);
            need(&n)
        };
        assert_eq!(some(|n| n.game = true), Some(Need::Game));
        assert_eq!(some(|n| n.recording = true), Some(Need::Recording));
        assert_eq!(some(|n| n.setup = true), Some(Need::Setup));
        assert_eq!(some(|n| n.reading = true), Some(Need::Reading));
        assert_eq!(some(|n| n.page = true), Some(Need::Page));
        assert_eq!(
            Need::Game.words(),
            "a game runs",
            "said in the log as OBS starts"
        );
    }

    #[test]
    fn the_line_says_why_obs_runs_without_the_rights_and_which_obs_the_copy_is() {
        use super::{running_words, Reach};
        let b = reel_desktop_core::bundled::Bundled::windows(std::path::Path::new(r"C:\reel"));
        let wanted = reel_desktop_core::bundled::pinned().version;
        assert_eq!(
            running_words(&b, Reach::Own, false, None, &wanted),
            "running, hidden"
        );
        let why =
            "the copy of OBS in Program Files is not there; Settings, Capture, Put it in place";
        assert_eq!(
            running_words(&b, Reach::Own, false, Some(why), &wanted),
            format!("running, hidden, without the highest rights, so games that run as administrator are not captured: {why}")
        );
        assert_eq!(
            running_words(&b, Reach::Task, true, None, &wanted),
            "running with the highest rights from its copy in Program Files, hidden"
        );
        assert_eq!(
            running_words(&b, Reach::Task, true, None, "32.2.2"),
            format!("running with the highest rights from its copy in Program Files, hidden; the copy is OBS 32.2.2, and this version of reel brought OBS {wanted}: Settings, Capture, Update the copy")
        );
    }

    #[test]
    fn why_a_crash_loop_changed_the_encoder_back() {
        assert_eq!(
            super::fell_back_why(true),
            "OBS stopped within 30 s of its start right after the encoder changed"
        );
        assert_eq!(
            super::fell_back_why(false),
            "OBS stopped within 30 s of its start twice in a row"
        );
    }

    #[test]
    fn the_pause_before_a_restart_grows_until_the_app_stops_trying() {
        let units = |n| backoff(n).as_millis() / super::PAUSE.as_millis();
        let pauses: Vec<u128> = (1..super::TRIES).map(units).collect();
        assert_eq!(pauses, [2, 4, 8, 16], "a few tries, half a minute in all");
        assert_eq!((units(0), units(9)), (2, 60));
    }
}
