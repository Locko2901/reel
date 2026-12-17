//! The library on this PC on its way to a paired server: which clips, how far each is, and what
//! becomes of each copy here once the server has it. One JSON file, written atomically, so a run
//! goes on where it stopped after the app quits.
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(tag = "step", rename_all = "snake_case")]
pub enum Step {
    /// Not sent yet, or on its way up.
    Waiting,
    /// The server has the file; its edits are being made there.
    Server,
    /// The server has the clip with everything it brought along.
    Done,
    /// Done, and the copy here went to the library's trash.
    Removed,
    Failed {
        reason: String,
    },
}

impl From<crate::why::Why> for Step {
    /// A clip that failed, with the words its row shows.
    fn from(why: crate::why::Why) -> Step {
        Step::Failed {
            reason: why.to_string(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Planned {
    /// Its id in the library on this PC.
    pub id: String,
    pub title: String,
    pub bytes: u64,
    /// Removed from this PC once the server has it.
    pub remove: bool,
    #[serde(flatten)]
    pub step: Step,
    /// Its id on the server, once the server has it.
    #[serde(default)]
    pub server_id: Option<String>,
}

impl Planned {
    pub fn open(&self) -> bool {
        matches!(self.step, Step::Waiting | Step::Server)
    }
}

/// A clip to add, as the library lists it.
#[derive(Debug, Clone, PartialEq)]
pub struct Pick {
    pub id: String,
    pub title: String,
    pub bytes: u64,
}

/// A clip the server has from an earlier run, kept so it is not sent again.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Sent {
    pub id: String,
    /// Its copy here went to the library's trash.
    #[serde(default)]
    pub removed: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
#[serde(default)]
pub struct Plan {
    /// The run: the clips picked last, and how far each is.
    pub clips: Vec<Planned>,
    /// The server the run sends to; a run for another server starts afresh.
    pub server: String,
    /// What earlier runs got to the server.
    pub sent: Vec<Sent>,
    #[serde(skip)]
    file: Option<PathBuf>,
}

impl Plan {
    /// An empty plan kept in `file`, for one that could not be read.
    pub fn empty(file: &Path) -> Plan {
        Plan {
            file: Some(file.to_path_buf()),
            ..Default::default()
        }
    }

    pub fn load(file: &Path) -> anyhow::Result<Plan> {
        let mut p: Plan = match std::fs::read_to_string(file) {
            Ok(text) => serde_json::from_str(&text)?,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Plan::default(),
            Err(e) => return Err(e.into()),
        };
        p.file = Some(file.to_path_buf());
        Ok(p)
    }

    pub fn save(&self) -> anyhow::Result<()> {
        let Some(file) = &self.file else {
            return Ok(());
        };
        if let Some(parent) = file.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let part = crate::settings::part_path(file);
        std::fs::write(&part, serde_json::to_string_pretty(self)?)?;
        std::fs::rename(&part, file)?;
        Ok(())
    }

    /// Adds clips for `server`, each once: one there already keeps its place (one that failed
    /// goes again), and one the server has is not sent again. How many will go.
    pub fn add(&mut self, server: &str, picks: &[Pick], remove: bool) -> usize {
        if self.server != server {
            self.clips.retain(|c| c.open());
            self.sent.clear();
            self.server = server.to_string();
        }
        let mut n = 0;
        for p in picks
            .iter()
            .filter(|p| !self.sent.iter().any(|s| s.id == p.id))
        {
            match self.clips.iter_mut().find(|c| c.id == p.id) {
                Some(c) => match c.step {
                    Step::Done | Step::Removed => {}
                    Step::Failed { .. } => {
                        c.step = Step::Waiting;
                        c.remove = remove;
                        n += 1;
                    }
                    Step::Waiting | Step::Server => {
                        c.remove = remove;
                        n += 1;
                    }
                },
                None => {
                    self.clips.push(Planned {
                        id: p.id.clone(),
                        title: p.title.clone(),
                        bytes: p.bytes,
                        remove,
                        step: Step::Waiting,
                        server_id: None,
                    });
                    n += 1;
                }
            }
        }
        n
    }

    /// The next clip to work on: one the server has already first, then in the order picked.
    pub fn next(&self) -> Option<&Planned> {
        self.clips
            .iter()
            .find(|c| c.step == Step::Server)
            .or_else(|| self.clips.iter().find(|c| c.step == Step::Waiting))
    }

    pub fn get(&self, id: &str) -> Option<&Planned> {
        self.clips.iter().find(|c| c.id == id)
    }

    pub fn set(&mut self, id: &str, step: Step) {
        if let Some(c) = self.clips.iter_mut().find(|c| c.id == id) {
            c.step = step;
        }
    }

    pub fn set_server_id(&mut self, id: &str, server_id: &str) {
        if let Some(c) = self.clips.iter_mut().find(|c| c.id == id) {
            c.server_id = Some(server_id.to_string());
        }
    }

    /// Retry: the failed clip named, or every failed one, waits again. Their ids.
    pub fn retry(&mut self, id: Option<&str>) -> Vec<String> {
        let mut again = Vec::new();
        for c in self
            .clips
            .iter_mut()
            .filter(|c| id.is_none_or(|id| c.id == id))
        {
            if matches!(c.step, Step::Failed { .. }) {
                c.step = Step::Waiting;
                again.push(c.id.clone());
            }
        }
        again
    }

    pub fn open(&self) -> bool {
        self.clips.iter().any(Planned::open)
    }

    /// The run is put away once seen: what the server has stays known, so it is not sent again,
    /// and a clip that failed is dropped from it.
    pub fn dismiss(&mut self) {
        for c in &self.clips {
            if matches!(c.step, Step::Done | Step::Removed)
                && !self.sent.iter().any(|s| s.id == c.id)
            {
                self.sent.push(Sent {
                    id: c.id.clone(),
                    removed: c.step == Step::Removed,
                });
            }
        }
        self.clips.retain(Planned::open);
    }

    /// The ids the server has, for the wizard to leave out of a new run.
    pub fn sent(&self) -> impl Iterator<Item = &str> {
        self.clips
            .iter()
            .filter(|c| matches!(c.step, Step::Done | Step::Removed))
            .map(|c| c.id.as_str())
            .chain(self.sent.iter().map(|s| s.id.as_str()))
    }

    /// Whether a run moved a copy here to the library's trash.
    pub fn trashed(&self) -> bool {
        self.clips.iter().any(|c| c.step == Step::Removed) || self.sent.iter().any(|s| s.removed)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pick(id: &str) -> Pick {
        Pick {
            id: id.into(),
            title: format!("clip {id}"),
            bytes: 10,
        }
    }

    #[test]
    fn a_plan_goes_on_after_a_restart_and_sends_nothing_twice() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("carry.json");
        let mut p = Plan::load(&file).unwrap();
        assert!(!p.open());
        assert_eq!(
            p.add("https://s", &[pick("a"), pick("b"), pick("c")], true),
            3
        );
        p.set("a", Step::Server);
        p.set_server_id("a", "S1");
        p.set(
            "b",
            Step::Failed {
                reason: "no".into(),
            },
        );
        p.save().unwrap();
        let mut back = Plan::load(&file).unwrap();
        assert_eq!(back, p);
        assert_eq!(
            back.next().map(|c| c.id.as_str()),
            Some("a"),
            "the one half way first"
        );
        back.set("a", Step::Removed);
        assert_eq!(back.next().map(|c| c.id.as_str()), Some("c"));
        assert_eq!(
            back.add("https://s", &[pick("a"), pick("b")], false),
            1,
            "the server has a; b goes again"
        );
        assert_eq!(back.get("b").unwrap().step, Step::Waiting);
        assert!(!back.get("b").unwrap().remove, "kept, as asked now");
        back.set(
            "b",
            Step::Failed {
                reason: "no".into(),
            },
        );
        back.set(
            "c",
            Step::Failed {
                reason: "no".into(),
            },
        );
        assert_eq!(back.retry(Some("c")), ["c"]);
        assert_eq!(back.retry(None), ["b"]);
        back.set("b", Step::Done);
        back.set(
            "c",
            Step::Failed {
                reason: "no".into(),
            },
        );
        assert!(back.trashed(), "a went to the trash");
        back.dismiss();
        assert!(back.clips.is_empty(), "put away");
        assert!(back.trashed(), "and it is still known");
        let mut sent: Vec<&str> = back.sent().collect();
        sent.sort();
        assert_eq!(sent, ["a", "b"]);
        assert_eq!(
            back.add("https://s", &[pick("a"), pick("b"), pick("c")], false),
            1,
            "the next run lists only what the server lacks"
        );
        assert_eq!(back.clips.len(), 1);
        back.set("c", Step::Done);
        back.add("https://other", &[pick("a")], false);
        assert_eq!(back.clips.len(), 1, "another server: a run of its own");
        assert_eq!(back.get("a").unwrap().step, Step::Waiting);
    }
}
