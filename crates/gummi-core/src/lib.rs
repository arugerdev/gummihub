//! Domain rules shared by every GummiHub front end. No UI, database or platform code.

mod deployment;
mod installation;
mod library;
mod origin;
mod relative_path;
mod session;
mod settings;

pub use deployment::{
    Change, ChangeKind, Conflict, ConflictKind, Content, DesiredFile, ManagedFile, Observed,
    Original, Plan, PlanError, Resolution, plan,
};
pub use installation::{
    BuildId, Detection, DownloadProgress, FileCheck, InstallState, LocationSource, PlatformRecord,
    SteamLibrary, SteamStatus,
};
pub use library::{
    ChangedMod, Comparison, GameNames, Mod, ModId, ModManifest, ModReference, ModVersion, Overlap,
    Problem, Profile, ProfileEntry, ProfileId, Reordered, RestorePoint, RestorePointId,
    RestoreReason, Role, Slot, StoredFile, StoredPath, VersionId,
};
pub use origin::{Origin, Provider, Release, WebAddress};
pub use relative_path::{PathError, RelativePath};
pub use session::{Blocker, GameSession};
pub use settings::{Family, Game, Language, Settings};
