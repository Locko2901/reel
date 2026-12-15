//! What stopped a clip on its way to the server, in the words its row shows: what happened, and
//! what to do where there is something to do. Every failure of an upload and of the library's
//! run to the server comes here; the raw error goes to the log, never into a row.
use crate::api::ApiError;
use crate::uploader::UploadError;
use std::fmt;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, PartialEq)]
pub enum Why {
    /// The app is not paired with a server.
    NotPaired,
    /// The server does not know this app any more.
    Unpaired,
    /// Reel on this PC, which the library's clips go up through, is not running.
    LocalDown,
    /// The library on this PC did not answer.
    LibraryUnread,
    /// The clip is gone from the library, or its original is not made yet.
    NotInLibrary,
    /// The library's original is not in the library's folder.
    OriginalGone(PathBuf),
    /// A file is not where it was.
    FileGone(PathBuf),
    /// The app may not read the file.
    FileLocked(PathBuf),
    /// The file could not be read otherwise.
    FileUnread(PathBuf),
    /// The file changed while it went up.
    FileChanged,
    /// The upload ended before the server had the whole file.
    UploadStopped,
    /// The server had the whole file, but named no clip.
    NoClip,
    /// The server lost track of the upload.
    ServerLost,
    /// The server did not take the request: its own words, when it gave them.
    Refused(Option<String>),
    /// The network or the server is down; it goes on by itself.
    Away,
    /// The server is busy or has trouble; it goes on by itself.
    Busy,
    /// The server could not read the file it has.
    ServerUnread,
    /// The server could not make some of the edits, also when asked again.
    EditsFailed { failed: usize, of: usize },
    /// The server has the clip, but did not take its edits.
    EditsNotTaken,
    /// The server has it, but the copy here did not go to the library's trash.
    TrashFailed,
    /// Anything else; the log has it.
    Unknown,
}

impl Why {
    /// An upload that ended, for its row; `path` is the file it sent.
    pub fn upload(e: &UploadError, path: &Path) -> Why {
        match e {
            UploadError::Cancelled => Why::UploadStopped,
            UploadError::Unauthorized => Why::Unpaired,
            UploadError::Io(e) => Why::file(e, path),
            UploadError::Changed(_) => Why::FileChanged,
            UploadError::Api(e) => Why::api(e),
            UploadError::Failed(_) => Why::Unknown,
        }
    }

    /// The server's answer, or none.
    pub fn api(e: &ApiError) -> Why {
        match e {
            ApiError::Unauthorized => Why::Unpaired,
            ApiError::Network(_) => Why::Away,
            ApiError::RateLimited(_) => Why::Busy,
            ApiError::Conflict { .. } | ApiError::NotFound => Why::ServerLost,
            ApiError::ChecksumMismatch => Why::FileChanged,
            ApiError::Server(code, _) if *code >= 500 => Why::Busy,
            ApiError::Server(code, said) if *code >= 400 => {
                let said = said.trim().trim_end_matches('.');
                Why::Refused((!said.is_empty()).then(|| said.to_string()))
            }
            ApiError::Server(..) | ApiError::Invalid(_) => Why::Unknown,
        }
    }

    /// A file that could not be read.
    pub fn file(e: &std::io::Error, path: &Path) -> Why {
        match e.kind() {
            ErrorKind::NotFound => Why::FileGone(path.to_path_buf()),
            ErrorKind::PermissionDenied => Why::FileLocked(path.to_path_buf()),
            _ => Why::FileUnread(path.to_path_buf()),
        }
    }

    /// The original of a clip of the library on this PC, which could not be read.
    pub fn original(e: &std::io::Error, path: &Path) -> Why {
        match e.kind() {
            ErrorKind::NotFound => Why::OriginalGone(path.to_path_buf()),
            _ => Why::file(e, path),
        }
    }
}

impl fmt::Display for Why {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Why::NotPaired => write!(
                f,
                "pair the app with a server first (Settings, Connection), then Retry"
            ),
            Why::Unpaired => write!(
                f,
                "the server does not know this app any more: pair it again under Settings, Connection, then Retry"
            ),
            Why::LocalDown => write!(
                f,
                "reel on this PC is not running, and the clips go up through it: the Status page says why; Retry once it runs"
            ),
            Why::LibraryUnread => write!(
                f,
                "the library on this PC could not be read: Retry, and restart the app if that fails too"
            ),
            Why::NotInLibrary => write!(
                f,
                "it is no longer in the library on this PC, or its original is not made yet: Retry once it is there"
            ),
            Why::OriginalGone(p) => write!(
                f,
                "its original is not in the library's folder: {}; put it back there, then Retry",
                p.display()
            ),
            Why::FileGone(p) => write!(
                f,
                "its file is not at {} any more: put it back, then Retry",
                p.display()
            ),
            Why::FileLocked(p) => write!(
                f,
                "the app may not read {}: check the file's permissions, or close what holds it, then Retry",
                p.display()
            ),
            Why::FileUnread(p) => write!(
                f,
                "{} could not be read: the app's log says why; Retry once it can be",
                p.display()
            ),
            Why::FileChanged => write!(
                f,
                "its file changed while it went up: Retry once nothing writes to it"
            ),
            Why::UploadStopped => write!(
                f,
                "the upload stopped before the server had the whole file: Retry sends the rest"
            ),
            Why::NoClip => write!(
                f,
                "the server did not say which clip it made: Retry asks again"
            ),
            Why::ServerLost => write!(
                f,
                "the server lost track of the upload: Retry sends it again"
            ),
            Why::Refused(Some(said)) => write!(
                f,
                "the server did not take it: {said}; Retry once that is changed"
            ),
            Why::Refused(None) => write!(
                f,
                "the server did not take it: the app's log has its answer"
            ),
            Why::Away => write!(
                f,
                "the server does not answer right now: this goes on by itself once it does"
            ),
            Why::Busy => write!(
                f,
                "the server cannot take it right now: this goes on by itself once it can"
            ),
            Why::ServerUnread => write!(
                f,
                "the server could not read its file: the server's log says why"
            ),
            Why::EditsFailed { of: 1, .. } => write!(
                f,
                "the server could not make its edit, also when asked again: the server's log says why, and Retry asks once more"
            ),
            Why::EditsFailed { failed, of } => write!(
                f,
                "the server could not make {failed} of its {of} edits, also when asked again: the server's log says why, and Retry asks once more"
            ),
            Why::EditsNotTaken => write!(
                f,
                "the server has the clip, but did not take its edits: Retry sends them again"
            ),
            Why::TrashFailed => write!(
                f,
                "the server has it, but the copy here did not go to the library's trash: the app's log says why; Retry tries again"
            ),
            Why::Unknown => write!(
                f,
                "it did not reach the server: the app's log says why; Retry sends it again"
            ),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Error;

    /// No row carries what only a programmer reads: an os error, a status line, a chain.
    fn plain(w: &Why) -> String {
        let s = w.to_string();
        for raw in [
            "os error",
            "error:",
            "Error",
            "HTTP",
            "Payload Too Large",
            "Bad Gateway",
            "<",
            "Caused by",
        ] {
            assert!(!s.contains(raw), "{raw:?} in {s:?}");
        }
        s
    }

    #[test]
    fn each_failure_reads_as_what_happened_and_what_to_do() {
        let p = Path::new("/lib/library/01AB/master.mp4");
        let gone = Error::from(ErrorKind::NotFound);
        assert_eq!(
            plain(&Why::original(&gone, p)),
            "its original is not in the library's folder: /lib/library/01AB/master.mp4; put it back there, then Retry"
        );
        assert_eq!(
            Why::upload(&UploadError::Io(Error::from(ErrorKind::NotFound)), p),
            Why::FileGone(p.into())
        );
        assert_eq!(
            Why::upload(
                &UploadError::Io(Error::from(ErrorKind::PermissionDenied)),
                p
            ),
            Why::FileLocked(p.into())
        );
        assert_eq!(
            Why::upload(&UploadError::Io(Error::other("disk on fire")), p),
            Why::FileUnread(p.into())
        );
        let said = ApiError::Server(400, "a collection's name is 1 to 80 characters".into());
        assert_eq!(
            plain(&Why::upload(&UploadError::Api(said), p)),
            "the server did not take it: a collection's name is 1 to 80 characters; Retry once that is changed"
        );
        // an answer without the server's own words: a proxy's page, a bare status
        assert_eq!(
            Why::api(&ApiError::Server(413, String::new())),
            Why::Refused(None)
        );
        assert_eq!(
            Why::api(&ApiError::Network("no connection".into())),
            Why::Away
        );
        assert_eq!(Why::api(&ApiError::Server(502, String::new())), Why::Busy);
        assert_eq!(Why::api(&ApiError::RateLimited(5)), Why::Busy);
        assert_eq!(Why::upload(&UploadError::Unauthorized, p), Why::Unpaired);
        assert_eq!(Why::upload(&UploadError::Cancelled, p), Why::UploadStopped);
        assert_eq!(
            Why::upload(&UploadError::Changed("shrank".into()), p),
            Why::FileChanged
        );
        assert_eq!(
            Why::upload(&UploadError::Failed("a raw chain: x: y".into()), p),
            Why::Unknown
        );
        assert_eq!(
            plain(&Why::EditsFailed { failed: 1, of: 2 }),
            "the server could not make 1 of its 2 edits, also when asked again: the server's log says why, and Retry asks once more"
        );
        for w in [
            Why::NotPaired,
            Why::Unpaired,
            Why::LocalDown,
            Why::LibraryUnread,
            Why::NotInLibrary,
            Why::FileGone(p.into()),
            Why::FileLocked(p.into()),
            Why::FileUnread(p.into()),
            Why::FileChanged,
            Why::UploadStopped,
            Why::NoClip,
            Why::ServerLost,
            Why::Refused(None),
            Why::Away,
            Why::Busy,
            Why::ServerUnread,
            Why::EditsFailed { failed: 1, of: 1 },
            Why::EditsNotTaken,
            Why::TrashFailed,
            Why::Unknown,
        ] {
            plain(&w);
        }
    }
}
