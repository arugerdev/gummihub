use std::fs::{self, File, TryLockError};
use std::path::Path;
use std::thread;
use std::time::Duration;

use crate::{DeployError, FOLDER, Result, files};

const ATTEMPTS: u32 = 10;
const PAUSE: Duration = Duration::from_millis(100);

/// Keeps other GummiHub processes out of an installation. Windows releases it when the
/// process ends, however it ends, so there is never a stale lock to clean up.
pub struct InstallationLock {
    _file: File,
}

impl InstallationLock {
    pub fn acquire(root: &Path) -> Result<Self> {
        let folder = root.join(FOLDER);
        match fs::create_dir(&folder) {
            Err(error) if !files::exists(&folder)? => return files::at(&folder, Err(error)),
            _ => files::require_real_folder(&folder)?,
        }
        let path = folder.join("lock");
        let file = files::at(
            &path,
            File::options()
                .create(true)
                .truncate(false)
                .write(true)
                .open(&path),
        )?;
        // Checking the status takes the lock for an instant, so one failure means little.
        for attempt in 1..=ATTEMPTS {
            match file.try_lock() {
                Ok(()) => return Ok(Self { _file: file }),
                Err(TryLockError::WouldBlock) if attempt < ATTEMPTS => thread::sleep(PAUSE),
                Err(TryLockError::WouldBlock) => break,
                Err(TryLockError::Error(error)) => return files::at(&path, Err(error)),
            }
        }
        Err(DeployError::Busy)
    }
}
