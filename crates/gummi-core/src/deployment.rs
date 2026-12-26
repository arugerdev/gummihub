//! Decides what has to change on disk. Pure: it neither reads nor writes files.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::path::PathBuf;

use crate::RelativePath;

/// Identity of a file's bytes.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Content {
    pub size: u64,
    pub sha256: [u8; 32],
}

impl fmt::Debug for Content {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} bytes ", self.size)?;
        self.sha256[..4]
            .iter()
            .try_for_each(|byte| write!(f, "{byte:02x}"))
    }
}

/// A file that should exist in the installation, and where to copy it from.
#[derive(Debug, Clone)]
pub struct DesiredFile {
    pub path: RelativePath,
    pub content: Content,
    pub source: PathBuf,
}

/// A file GummiHub put in the installation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ManagedFile {
    pub path: RelativePath,
    pub content: Content,
    /// What was there before. `None` when the place was empty.
    pub original: Option<Original>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Original {
    pub content: Content,
    /// Name of the backup inside GummiHub's folder.
    pub backup: String,
    pub backup_available: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Observed {
    Absent,
    File(Content),
    /// A folder or a link is in the way. Links are never followed.
    Obstructed,
}

/// The user's explicit answer to a conflict.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Resolution {
    /// Leave the file as it is and stop managing it.
    KeepExternal,
    /// Continue with the change. The external version is preserved.
    Proceed,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Change {
    pub path: RelativePath,
    pub kind: ChangeKind,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChangeKind {
    Add {
        after: Content,
    },
    /// A file GummiHub does not manage is backed up and replaced.
    Replace {
        before: Content,
        after: Content,
    },
    /// A managed file gets new content. Its original backup stays.
    Update {
        before: Option<Content>,
        after: Content,
    },
    Remove {
        before: Content,
    },
    RestoreOriginal {
        before: Option<Content>,
        original: Content,
    },
    /// The wanted content is already there, put by someone else. Only the record changes.
    Adopt {
        content: Content,
    },
    /// Only the record changes; the file on disk is not touched.
    Release {
        original_is_back: bool,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Conflict {
    pub path: RelativePath,
    pub kind: ConflictKind,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConflictKind {
    /// Another program changed or deleted a managed file.
    ChangedExternally,
    /// A folder or link occupies the place. `Proceed` cannot solve it.
    Obstructed,
    /// The original cannot be restored. `Proceed` removes the managed file anyway.
    BackupMissing,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Plan {
    pub changes: Vec<Change>,
    pub conflicts: Vec<Conflict>,
    /// Wanted files whose content is already in the installation, in the managed file given.
    pub reused: BTreeMap<RelativePath, RelativePath>,
    /// Free space needed on the installation's volume. Backups are moved, not copied.
    pub bytes_to_copy: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum PlanError {
    #[error("\"{0}\" is requested more than once")]
    Duplicate(RelativePath),
    #[error("\"{inner}\" cannot exist because \"{outer}\" is a file")]
    Nested {
        outer: RelativePath,
        inner: RelativePath,
    },
}

/// Compares what is wanted with what GummiHub manages and what is really on disk.
/// Every requested and managed path must appear in `observed`; a missing one is an obstacle.
pub fn plan(
    desired: &[DesiredFile],
    managed: &[ManagedFile],
    observed: &BTreeMap<RelativePath, Observed>,
    resolutions: &BTreeMap<RelativePath, Resolution>,
) -> Result<Plan, PlanError> {
    let mut wanted = BTreeMap::new();
    for file in desired {
        if wanted.insert(&file.path, file.content).is_some() {
            return Err(PlanError::Duplicate(file.path.clone()));
        }
    }
    for inner in wanted.keys() {
        if let Some(outer) = wanted.keys().find(|outer| inner.is_inside(outer)) {
            return Err(PlanError::Nested {
                outer: (*outer).clone(),
                inner: (*inner).clone(),
            });
        }
    }
    let owned: BTreeMap<_, _> = managed.iter().map(|file| (&file.path, file)).collect();
    let paths: BTreeSet<_> = wanted.keys().chain(owned.keys()).copied().collect();

    let present: Vec<_> = managed
        .iter()
        .filter(|file| observed.get(&file.path) == Some(&Observed::File(file.content)))
        .collect();

    let mut plan = Plan::default();
    for path in paths {
        let decision = decide(
            wanted.get(path).copied(),
            owned.get(path).copied(),
            observed.get(path).copied().unwrap_or(Observed::Obstructed),
            resolutions.get(path).copied(),
        );
        match decision {
            Decision::Nothing => {}
            Decision::Change(kind) => {
                if let ChangeKind::Add { after }
                | ChangeKind::Replace { after, .. }
                | ChangeKind::Update { after, .. } = kind
                {
                    match present.iter().find(|file| file.content == after) {
                        Some(file) => {
                            plan.reused.insert(path.clone(), file.path.clone());
                        }
                        None => {
                            plan.bytes_to_copy = plan.bytes_to_copy.saturating_add(after.size);
                        }
                    }
                }
                plan.changes.push(Change {
                    path: path.clone(),
                    kind,
                });
            }
            Decision::Conflict(kind) => plan.conflicts.push(Conflict {
                path: path.clone(),
                kind,
            }),
        }
    }
    Ok(plan)
}

enum Decision {
    Nothing,
    Change(ChangeKind),
    Conflict(ConflictKind),
}

fn decide(
    wanted: Option<Content>,
    owned: Option<&ManagedFile>,
    observed: Observed,
    resolution: Option<Resolution>,
) -> Decision {
    let release = Decision::Change(ChangeKind::Release {
        original_is_back: false,
    });
    let current = match observed {
        Observed::Absent => None,
        Observed::File(content) => Some(content),
        Observed::Obstructed => {
            return match (resolution, owned) {
                (Some(Resolution::KeepExternal), Some(_)) => release,
                (Some(Resolution::KeepExternal), None) => Decision::Nothing,
                _ => Decision::Conflict(ConflictKind::Obstructed),
            };
        }
    };
    let Some(owned) = owned else {
        return match (wanted, current) {
            (None, _) => Decision::Nothing,
            (Some(after), None) => Decision::Change(ChangeKind::Add { after }),
            (Some(after), Some(before)) if before == after => Decision::Nothing,
            (Some(_), Some(_)) if resolution == Some(Resolution::KeepExternal) => Decision::Nothing,
            // Asked for explicitly: it is set aside for good, not put back later.
            (Some(after), Some(_)) if resolution == Some(Resolution::Proceed) => {
                Decision::Change(ChangeKind::Update {
                    before: current,
                    after,
                })
            }
            (Some(after), Some(before)) => Decision::Change(ChangeKind::Replace { before, after }),
        };
    };

    if current == Some(owned.content) {
        return match wanted {
            Some(after) if after == owned.content => Decision::Nothing,
            Some(after) => Decision::Change(ChangeKind::Update {
                before: current,
                after,
            }),
            None => remove(owned, current, resolution),
        };
    }
    if let Some(content) = wanted
        && current == wanted
    {
        return Decision::Change(ChangeKind::Adopt { content });
    }
    if wanted.is_none() {
        match (current, &owned.original) {
            // The place is as it was, for example after Steam repaired the installation.
            (None, None) => {
                return Decision::Change(ChangeKind::Release {
                    original_is_back: true,
                });
            }
            (Some(content), Some(original)) if content == original.content => {
                return Decision::Change(ChangeKind::Release {
                    original_is_back: true,
                });
            }
            (None, Some(_)) => return remove(owned, None, resolution),
            _ => {}
        }
    }
    match (resolution, wanted, current) {
        (None, ..) => Decision::Conflict(ConflictKind::ChangedExternally),
        (Some(Resolution::KeepExternal), ..) => release,
        (Some(Resolution::Proceed), None, _) => remove(owned, current, resolution),
        // Without an original, the external version is an altered mod: putting it back when
        // the mod is removed would leave it loaded.
        (Some(Resolution::Proceed), Some(after), before) if owned.original.is_none() => {
            Decision::Change(ChangeKind::Update { before, after })
        }
        (Some(Resolution::Proceed), Some(after), Some(before)) => {
            Decision::Change(ChangeKind::Replace { before, after })
        }
        (Some(Resolution::Proceed), Some(after), None) => Decision::Change(ChangeKind::Update {
            before: None,
            after,
        }),
    }
}

fn remove(
    owned: &ManagedFile,
    before: Option<Content>,
    resolution: Option<Resolution>,
) -> Decision {
    let release = |original_is_back| Decision::Change(ChangeKind::Release { original_is_back });
    match (&owned.original, resolution) {
        (Some(original), _) if original.backup_available => {
            Decision::Change(ChangeKind::RestoreOriginal {
                before,
                original: original.content,
            })
        }
        (Some(_), None) => Decision::Conflict(ConflictKind::BackupMissing),
        (Some(_), Some(Resolution::KeepExternal)) => release(false),
        (None, _) | (Some(_), Some(Resolution::Proceed)) => match before {
            Some(before) => Decision::Change(ChangeKind::Remove { before }),
            None => release(true),
        },
    }
}
