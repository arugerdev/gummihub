//! Downloads one after another in the background. What is in the database is what the user
//! has decided; a transfer that is no longer wanted ends without changing it.

use std::collections::BTreeMap;
use std::fs::{self, File, OpenOptions, TryLockError};
use std::io;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
use std::thread::{self, JoinHandle};

use gummi_core::{Provider, RelativePath};
use gummi_storage::{Download, DownloadId, DownloadState, DownloadStore, Request, StorageError};

use crate::transfer::{Control, Expected, TransferError, UNSURE_BYTES, transfer};
use crate::web::{Reach, Web, WebError};

const AT_ONCE: usize = 2;
const PART: &str = "part";

/// Also decides what is shown while it is waiting.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Stage {
    Waiting,
    Downloading,
    Checking,
    Paused,
    Failed { reason: String, detail: String },
    Ready,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Item {
    pub download: Download,
    pub stage: Stage,
    pub received: u64,
    pub total: Option<u64>,
}

/// Closing it leaves the downloads as they are, to go on another day.
pub struct Downloads {
    shared: Arc<Shared>,
    threads: Vec<JoinHandle<()>>,
    /// Two windows would write the same files.
    _lock: File,
}

#[derive(Debug, thiserror::Error)]
pub enum QueueError {
    #[error("another window is using the downloads")]
    Busy,
    #[error(transparent)]
    Storage(#[from] StorageError),
}

struct Shared {
    web: Web,
    state: Mutex<State>,
    changed: Condvar,
}

struct State {
    store: DownloadStore,
    active: BTreeMap<DownloadId, Arc<Control>>,
    /// How some ended, when it could not be written, for example because the disk is full.
    unsaved: BTreeMap<DownloadId, DownloadState>,
    closing: bool,
}

type Result<T> = std::result::Result<T, StorageError>;

impl Downloads {
    pub fn start(database: &Path, web: Web) -> std::result::Result<Self, QueueError> {
        let store = DownloadStore::open(database)?;
        let lock = File::create(database.with_extension("lock")).map_err(StorageError::Io)?;
        lock.try_lock().map_err(|error| match error {
            TryLockError::WouldBlock => QueueError::Busy,
            TryLockError::Error(error) => StorageError::Io(error).into(),
        })?;
        for download in store.removed()? {
            forget(&store, &download)?;
        }
        for download in store.downloads()? {
            // It was on its way when GummiHub or the computer stopped.
            if download.state == DownloadState::Waiting && download.request.sha256.is_none() {
                cut_unsure(&download.folder().join(PART)).map_err(StorageError::Io)?;
            }
        }
        store.pause_all()?;
        let shared = Arc::new(Shared {
            web,
            state: Mutex::new(State {
                store,
                active: BTreeMap::new(),
                unsaved: BTreeMap::new(),
                closing: false,
            }),
            changed: Condvar::new(),
        });
        let start = |_| {
            let shared = Arc::clone(&shared);
            thread::spawn(move || shared.work())
        };
        Ok(Self {
            threads: (0..AT_ONCE).map(start).collect(),
            shared,
            _lock: lock,
        })
    }

    pub fn list(&self) -> Result<Vec<Item>> {
        let mut state = self.shared.lock();
        state.save_pending();
        let downloads = state.downloads()?;
        Ok(downloads
            .into_iter()
            .map(|download| {
                let active = state.active.get(&download.id);
                let stage = match (&download.state, active) {
                    (DownloadState::Waiting, Some(control)) if control.is_stopped() => {
                        Stage::Waiting
                    }
                    (DownloadState::Waiting, Some(control)) if control.is_checking() => {
                        Stage::Checking
                    }
                    (DownloadState::Waiting, Some(_)) => Stage::Downloading,
                    (DownloadState::Waiting, None) => Stage::Waiting,
                    (DownloadState::Paused, _) => Stage::Paused,
                    (DownloadState::Failed { reason, detail }, _) => Stage::Failed {
                        reason: reason.clone(),
                        detail: detail.clone(),
                    },
                    (DownloadState::Ready, _) => Stage::Ready,
                };
                let on_disk = || {
                    let part = fs::metadata(download.folder().join(PART));
                    part.map_or(0, |metadata| metadata.len())
                };
                Item {
                    received: match active {
                        _ if stage == Stage::Ready => download.request.size.unwrap_or(0),
                        Some(control) => control.received(),
                        None => on_disk(),
                    },
                    total: active
                        .and_then(|control| control.total())
                        .or(download.request.size),
                    stage,
                    download,
                }
            })
            .collect())
    }

    /// Does not download twice what is already in the queue for the same profile. What failed
    /// gives way to the same file as it is published now.
    pub fn add(&self, request: &Request) -> Result<DownloadId> {
        let mut state = self.shared.lock();
        for known in state.downloads()? {
            let other = &known.request;
            let same = (&other.origin, other.profile, other.purpose)
                == (&request.origin, request.profile, request.purpose);
            let changed = (&other.address, other.size, other.sha256)
                != (&request.address, request.size, request.sha256);
            if same && changed && matches!(known.state, DownloadState::Failed { .. }) {
                state.remove(&known)?;
            }
        }
        let known = state.downloads()?.into_iter().find(|download| {
            let other = &download.request;
            (&other.address, other.profile, other.purpose, other.sha256)
                == (
                    &request.address,
                    request.profile,
                    request.purpose,
                    request.sha256,
                )
        });
        let id = match known {
            Some(known) => {
                if !matches!(known.state, DownloadState::Ready) {
                    state.set(known.id, &DownloadState::Waiting)?;
                }
                known.id
            }
            None => state.store.add_download(request)?,
        };
        drop(state);
        self.shared.changed.notify_all();
        Ok(id)
    }

    pub fn pause(&self, id: DownloadId) -> Result<()> {
        let mut state = self.shared.lock();
        let waiting = state.store.download(id)?;
        if waiting.is_some_and(|known| known.state == DownloadState::Waiting) {
            state.set(id, &DownloadState::Paused)?;
            if let Some(control) = state.active.get(&id) {
                control.stop();
            }
        }
        Ok(())
    }

    /// Also tries again one that failed.
    pub fn resume(&self, id: DownloadId) -> Result<()> {
        let mut state = self.shared.lock();
        state.save_pending();
        let known = state.store.download(id)?;
        if known.is_some_and(|known| known.state != DownloadState::Ready) {
            state.set(id, &DownloadState::Waiting)?;
        }
        drop(state);
        self.shared.changed.notify_all();
        Ok(())
    }

    /// Forgets it and deletes what had been received.
    pub fn remove(&self, id: DownloadId) -> Result<()> {
        let mut state = self.shared.lock();
        match state.store.download(id)? {
            Some(download) => state.remove(&download),
            None => Ok(()),
        }
    }

    /// A download that is complete, and its file.
    pub fn ready(&self, id: DownloadId) -> Result<Option<(Download, PathBuf)>> {
        let mut state = self.shared.lock();
        state.save_pending();
        let download = state.store.download(id)?;
        let download = download.filter(|known| known.state == DownloadState::Ready);
        let found = download.map(|download| {
            let file = download.folder().join(file_name(&download));
            (download, file)
        });
        match found {
            Some((download, file)) if !file.is_file() => {
                // Someone deleted it, so it has to be downloaded again.
                let state_now = DownloadState::Failed {
                    reason: "lost".into(),
                    detail: file.display().to_string(),
                };
                state.set(download.id, &state_now)?;
                Ok(None)
            }
            found => Ok(found),
        }
    }

    /// Access to the sources that the user follows, which are in the same database.
    pub fn with_store<T>(&self, work: impl FnOnce(&DownloadStore) -> Result<T>) -> Result<T> {
        work(&self.shared.lock().store)
    }
}

impl Drop for Downloads {
    fn drop(&mut self) {
        let mut state = self.shared.lock();
        state.closing = true;
        for control in state.active.values() {
            control.stop();
        }
        drop(state);
        self.shared.changed.notify_all();
        for thread in self.threads.drain(..) {
            let _ = thread.join();
        }
    }
}

impl State {
    /// As they are, even if it could not be written.
    fn downloads(&self) -> Result<Vec<Download>> {
        let mut downloads = self.store.downloads()?;
        for download in &mut downloads {
            if let Some(state) = self.unsaved.get(&download.id) {
                download.state = state.clone();
            }
        }
        Ok(downloads)
    }

    fn set(&mut self, id: DownloadId, state: &DownloadState) -> Result<()> {
        self.store.set_state(id, state)?;
        self.unsaved.remove(&id);
        Ok(())
    }

    fn save_pending(&mut self) {
        let store = &self.store;
        self.unsaved
            .retain(|id, state| store.set_state(*id, state).is_err());
    }

    fn remove(&mut self, download: &Download) -> Result<()> {
        self.store.mark_removed(download.id)?;
        self.unsaved.remove(&download.id);
        match self.active.get(&download.id) {
            // Its thread still has the file open, and deletes it when it ends.
            Some(control) => {
                control.stop();
                Ok(())
            }
            None => forget(&self.store, download),
        }
    }
}

impl Shared {
    fn lock(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn work(&self) {
        while let Some((download, control)) = self.next() {
            let id = download.id;
            let result = self.bring(&download, &control);
            let mut state = self.lock();
            state.active.remove(&id);
            let end = match result {
                Ok(()) => Some(DownloadState::Ready),
                // Whoever stopped it has already written what they wanted.
                Err(_) if control.is_stopped() => None,
                Err(error) => Some(DownloadState::Failed {
                    reason: reason(&error).into(),
                    detail: error.to_string(),
                }),
            };
            if let Ok(None) = state.store.download(id) {
                // If it does not work now, it will the next time that GummiHub starts.
                let _ = forget(&state.store, &download);
            } else if let Some(end) = end
                && state.set(id, &end).is_err()
            {
                state.unsaved.insert(id, end);
            }
            drop(state);
            self.changed.notify_all();
        }
    }

    fn next(&self) -> Option<(Download, Arc<Control>)> {
        let mut state = self.lock();
        while !state.closing {
            let waiting = state.downloads().unwrap_or_default();
            let next = waiting.into_iter().find(|download| {
                download.state == DownloadState::Waiting && !state.active.contains_key(&download.id)
            });
            if let Some(download) = next {
                let control = Arc::new(Control::default());
                state.active.insert(download.id, Arc::clone(&control));
                return Some((download, control));
            }
            state = self
                .changed
                .wait(state)
                .unwrap_or_else(PoisonError::into_inner);
        }
        None
    }

    fn bring(
        &self,
        download: &Download,
        control: &Control,
    ) -> std::result::Result<(), TransferError> {
        let folder = download.folder();
        fs::create_dir_all(&folder).map_err(TransferError::Disk)?;
        let part = folder.join(PART);
        let expected = Expected {
            size: download.request.size,
            sha256: download.request.sha256,
        };
        // The network can be in this computer, for whoever develops or tries it. The person has
        // chosen that server, but not where the other sources lead.
        let request = &download.request;
        let is_network = request.origin.provider() == Provider::Network;
        let own = is_network && !request.address.is_secure();
        let near = own.then(|| Web::new(Reach::ThisComputer));
        transfer(
            near.as_ref().unwrap_or(&self.web),
            &download.request.address,
            &part,
            download.validator.clone(),
            expected,
            control,
            &mut |validator| {
                // Without it, another day it will start from the beginning.
                let _ = self.lock().store.set_validator(download.id, validator);
            },
        )?;
        // The name of a mod comes from the one of its file.
        fs::rename(&part, folder.join(file_name(download))).map_err(TransferError::Disk)
    }
}

/// The name that it was published with, if Windows can have it.
fn file_name(download: &Download) -> String {
    let published = download
        .request
        .origin
        .release()
        .map(|release| release.file.as_str());
    let published = published.unwrap_or("mod.zip");
    let safe = RelativePath::parse(published)
        .is_ok_and(|path| path.file_name() == published && published != PART);
    if safe {
        published.to_owned()
    } else if published.to_ascii_lowercase().ends_with(".pak") {
        "mod.pak".to_owned()
    } else {
        "mod.zip".to_owned()
    }
}

/// Leaves out the end, which may not have reached the disk.
fn cut_unsure(part: &Path) -> io::Result<()> {
    let file = match OpenOptions::new().write(true).open(part) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(()),
        file => file?,
    };
    let sure = file.metadata()?.len().saturating_sub(UNSURE_BYTES);
    file.set_len(sure)
}

/// Its row goes last, to try again another day if its files could not be deleted.
fn forget(store: &DownloadStore, download: &Download) -> Result<()> {
    clean(download);
    if download.folder().exists() {
        return Ok(());
    }
    store.remove_download(download.id)
}

/// Only what GummiHub put there.
fn clean(download: &Download) {
    let folder = download.folder();
    let _ = fs::remove_file(folder.join(PART));
    let _ = fs::remove_file(folder.join(file_name(download)));
    let _ = fs::remove_dir(&folder);
    // If it was the last one.
    let _ = fs::remove_dir(&download.request.folder);
}

fn reason(error: &TransferError) -> &'static str {
    match error {
        TransferError::Web(error) => web_reason(error),
        TransferError::Altered(_) => "altered",
        TransferError::NotAFile => "notAFile",
        TransferError::NoSpace { .. } => "noSpace",
        TransferError::Disk(error) if error.kind() == io::ErrorKind::StorageFull => "noSpace",
        TransferError::Disk(_) => "disk",
        TransferError::Stopped => "stopped",
    }
}

/// How the interface knows each problem of a connection.
pub fn web_reason(error: &WebError) -> &'static str {
    match error {
        WebError::Offline(_) => "offline",
        WebError::TimedOut => "timedOut",
        WebError::Status(404 | 410) => "gone",
        WebError::Status(401 | 403 | 451) => "refused",
        WebError::Status(_) => "serverProblem",
        WebError::Limited { .. } => "limited",
        WebError::Forbidden => "forbiddenAddress",
        WebError::TooLarge | WebError::Unexpected(_) => "unexpectedAnswer",
    }
}
