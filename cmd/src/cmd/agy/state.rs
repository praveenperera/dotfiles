//! Which conversation databases and calls earlier runs uploaded, so a repeated run only reads
//! changed databases and only sends calls it has not sent

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use eyre::{Result, WrapErr};
use serde::{Deserialize, Serialize};

/// A file's size and modification time
#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Stamp(u64, u128);

impl Stamp {
    fn of(path: &Path) -> Option<Self> {
        let metadata = fs::metadata(path).ok()?;
        let modified = metadata
            .modified()
            .ok()?
            .duration_since(UNIX_EPOCH)
            .ok()?
            .as_nanos();
        Some(Self(metadata.len(), modified))
    }
}

/// A database and its write-ahead log, which holds its newest steps until SQLite checkpoints it
#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Fingerprint {
    db: Option<Stamp>,
    wal: Option<Stamp>,
}

impl Fingerprint {
    pub fn of(path: &Path) -> Self {
        Self {
            db: Stamp::of(path),
            wal: Stamp::of(&path.with_extension("db-wal")),
        }
    }

    /// When the database or its log was last written
    pub fn modified(&self) -> Option<SystemTime> {
        [self.db, self.wal]
            .into_iter()
            .flatten()
            .map(|Stamp(_, nanos)| {
                UNIX_EPOCH + Duration::from_nanos(u64::try_from(nanos).unwrap_or(u64::MAX))
            })
            .max()
    }
}

/// What earlier uploads sent of one conversation's calls
///
/// A call is final once sent and a newer call exists: Antigravity then strips what rebuilt it,
/// such as its system prompt, which only the newest call keeps, and the summaries of older
/// checkpoints, so rebuilding it again only makes it worse, and sending that would replace the
/// stored row. Only the newest call is sent again, when its row changes
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Sent {
    /// Every call before this `gen_metadata` index was sent, or has no row to send
    next: u32,
    /// The newest call when it was last sent, and its row's digest
    newest: Option<(u32, String)>,
}

impl Sent {
    /// What an upload leaves sent once it wrote every call `needs` asked for, given the
    /// conversation's newest call and its row's digest, if that call has a row
    pub fn after(newest: u32, newest_digest: Option<String>) -> Self {
        Self {
            next: newest,
            newest: newest_digest.map(|digest| (newest, digest)),
        }
    }

    /// What ClickHouse already holds of a conversation with no record here, as after an upgrade
    /// from a state file without calls: calls up to the highest stored index are final, except
    /// that one that is still the newest is sent again once
    pub fn stored(highest: Option<u32>, newest: u32) -> Self {
        let next = match highest {
            None => 0,
            Some(highest) if highest < newest => highest + 1,
            Some(highest) => highest,
        };

        Self { next, newest: None }
    }

    /// Whether call `index`, whose row now hashes to `digest`, still has to be sent; `newest`
    /// says it is the conversation's newest call
    pub fn needs(&self, index: u32, digest: &str, newest: bool) -> bool {
        match &self.newest {
            Some((sent, sent_digest)) if *sent == index => newest && sent_digest != digest,
            _ => index >= self.next,
        }
    }
}

#[derive(Default, Serialize, Deserialize)]
pub struct State {
    files: BTreeMap<PathBuf, Fingerprint>,
    /// By conversation id; state files from before calls were tracked have none
    #[serde(default)]
    conversations: BTreeMap<String, Sent>,
}

impl State {
    pub fn load(path: &Path) -> Result<Self> {
        match fs::read(path) {
            Ok(bytes) => serde_json::from_slice(&bytes)
                .wrap_err_with(|| format!("reading {}", path.display())),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(Self::default()),
            Err(error) => Err(error).wrap_err_with(|| format!("reading {}", path.display())),
        }
    }

    pub fn unchanged(&self, path: &Path, fingerprint: &Fingerprint) -> bool {
        self.files.get(path) == Some(fingerprint)
    }

    pub fn mark(&mut self, path: PathBuf, fingerprint: Fingerprint) {
        self.files.insert(path, fingerprint);
    }

    /// What earlier uploads sent of conversation `id`, if this state recorded it
    pub fn sent(&self, id: &str) -> Option<Sent> {
        self.conversations.get(id).cloned()
    }

    pub fn mark_sent(&mut self, id: String, sent: Sent) {
        self.conversations.insert(id, sent);
    }

    pub fn save(&self, path: &Path) -> Result<()> {
        if let Some(dir) = path.parent() {
            fs::create_dir_all(dir)?;
        }

        // write then rename, so an interrupted run never leaves a half-written state file
        let partial = path.with_extension("json.partial");
        fs::write(&partial, serde_json::to_vec_pretty(self)?)?;
        fs::rename(&partial, path).wrap_err_with(|| format!("writing {}", path.display()))
    }
}
