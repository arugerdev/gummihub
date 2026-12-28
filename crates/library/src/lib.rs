//! The user's mods, kept outside the game. A mod's file never changes once it is here: its
//! name is its SHA-256, and profiles refer to exact versions.

mod comparison;
mod relations;

use std::collections::{BTreeMap, BTreeSet};
use std::fs::{self, File, TryLockError};
use std::io;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::time::{SystemTime, UNIX_EPOCH};

pub use gummi_contents::{
    Entries, MANIFEST, MANIFEST_SCHEMA, MAX_DEPTH, MAX_ENTRIES, MAX_MANIFEST_BYTES, Manifest,
    ManifestError, ManifestField, PackageError, PakError, SourceError, classify, folder_name,
    has_extension, is_from_macos, pak,
};
use gummi_contents::{
    InsideError, Package, Source, content_of, is_for, packages, pak_name, read_manifest,
};
use gummi_core::{
    Comparison, Content, DesiredFile, Family, Game, Mod, ModId, ModManifest, ModReference,
    ModVersion, PathError, Problem, Profile, ProfileId, RelativePath, Role, Slot, StoredFile,
    StoredPath, VersionId,
};
use gummi_mixing::{Asset, Pantry, SHEET, Sheet, mix};
pub use gummi_mixing::{MixError, Originals};
pub use gummi_storage::CatalogError;
use gummi_storage::{Catalog, NewVersion, StorageError, copy_new, fingerprint, holds, write_new};

/// Next to the settings, unless the user chooses another place.
pub const DEFAULT_FOLDER: &str = "library";
pub const CATALOG: &str = "library.db";
const PARTIAL_CATALOG: &str = "library.db.partial";
const FILES: &str = "files";
const INCOMING: &str = "incoming";
const LOCK: &str = "lock";
/// Exactly as Panacea writes it again after opening the game.
const PANACEA_SETTINGS: (&str, &str) = ("panacea_settings.txt", "mod_path=./GummiHub\r\n");
/// It is read from the folder of the game, and so is the path of the scripts.
const LUA_BACKEND_SETTINGS: &str = "LuaBackend.toml";
/// Added to the name of a file that is not what its name says.
const DAMAGED: &str = ".damaged";
/// Left free after an import, because the library is often on the system volume.
const SPACE_MARGIN: u64 = 256 * 1024 * 1024;

#[derive(Debug, thiserror::Error)]
pub enum LibraryError {
    #[error(transparent)]
    Catalog(#[from] CatalogError),
    #[error(transparent)]
    Pak(#[from] PakError),
    #[error(transparent)]
    Source(#[from] SourceError),
    #[error(transparent)]
    Package(#[from] PackageError),
    #[error(transparent)]
    Manifest(#[from] ManifestError),
    #[error("it is a Blueprint mod")]
    Blueprint,
    #[error("there are several mods inside and none has the name of this one")]
    SeveralInside,
    #[error("the profile has code that the user has not accepted yet")]
    NotAllowed(Vec<String>),
    #[error("the mods of the profile cannot work together: {0:?}")]
    Problems(Vec<Problem>),
    #[error("that file is already in the library as another mod")]
    BelongsToAnother(String),
    #[error("according to its author, that file is another mod")]
    AnotherMod(String),
    #[error("{required} bytes are needed and {available} are free")]
    NoSpace { required: u64, available: u64 },
    #[error("the library is being used by another window")]
    Busy,
    #[error("there are mods here, but not the catalog that describes them")]
    CatalogMissing,
    #[error("the new folder is inside the current one or contains it")]
    Overlapping,
    #[error("the new folder is not empty")]
    NotEmpty,
    #[error("\"{0}\" is missing or damaged in the library")]
    Damaged(String),
    #[error("\"{name}\" cannot be mixed with the files of the game: {error}")]
    CannotMix { name: String, error: MixError },
    #[error("the profile needs mods that are not in the library")]
    Incomplete(Vec<String>),
    #[error("the profile has on another version of \"{0}\"")]
    OtherVersionOn(String),
    #[error("the profile is not missing that exact file")]
    NotMissing,
    #[error(transparent)]
    Path(#[from] PathError),
    #[error("{path}: {error}", path = path.display())]
    Io { path: PathBuf, error: io::Error },
}

impl From<StorageError> for LibraryError {
    fn from(error: StorageError) -> Self {
        Self::Catalog(error.into())
    }
}

impl From<InsideError> for LibraryError {
    fn from(error: InsideError) -> Self {
        match error {
            InsideError::Pak(error) => error.into(),
            InsideError::Source(error) => error.into(),
            InsideError::Package(error) => error.into(),
            InsideError::Manifest(error) => error.into(),
            InsideError::Blueprint => Self::Blueprint,
            InsideError::Io { path, error } => Self::Io { path, error },
            error @ (InsideError::Programs(_) | InsideError::TooLarge) => {
                SourceError::BadArchive(error.to_string()).into()
            }
        }
    }
}

type Result<T> = std::result::Result<T, LibraryError>;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Imported {
    pub mod_id: ModId,
    pub name: String,
    pub content: Content,
    pub arrival: ArrivalKind,
    /// Whether the active profile uses it now.
    pub enabled: bool,
    /// It has code, and the user has not accepted it.
    pub waits_for_consent: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArrivalKind {
    New,
    /// It was already in the library.
    Known,
    /// Another version of a mod that was there. The active profile uses it now.
    Update,
    /// Another UE4SS came with a mod. The active profile keeps the one it had.
    SpareLoader,
}

/// Between what is in a file and the mods of a profile.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Clashes {
    /// Files inside the PAKs that the other mod also has.
    pub overlaps: Vec<(String, Vec<String>)>,
    pub problems: Vec<Problem>,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Relocation {
    Moved,
    /// The folder already held a library, which is now used as it is.
    Adopted,
}

pub struct Library {
    root: PathBuf,
    game: Game,
    pub catalog: Catalog,
}

/// The author gives each one a different identity.
fn is_another(known: &Mod, arrival: &Arrival) -> bool {
    let mut identities = known.versions.iter().filter_map(|v| v.manifest.as_ref());
    match &arrival.manifest {
        Some(new) => identities.next().is_some_and(|known| known.id != new.id),
        None => false,
    }
}

impl Library {
    pub fn open(root: &Path, game: Game) -> Result<Self> {
        at(root, fs::create_dir_all(root))?;
        // An empty catalog would take these files for leftovers and delete them.
        if !at(root, fs::exists(root.join(CATALOG)))? && holds_mods(&root.join(FILES))? {
            return Err(LibraryError::CatalogMissing);
        }
        for folder in [FILES, INCOMING] {
            let path = root.join(folder);
            at(&path, fs::create_dir_all(&path))?;
        }
        Ok(Self {
            root: root.to_owned(),
            game,
            catalog: Catalog::open(&root.join(CATALOG), game.id())?,
        })
    }

    pub fn game(&self) -> Game {
        self.game
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    /// Brings in what there is in a PAK, a ZIP or a folder, and turns it on in the active
    /// profile. What has code waits for the user to accept it, and variants for them to choose.
    pub fn import(&mut self, source: &Path) -> Result<Vec<Imported>> {
        let active = self.catalog.active_profile()?;
        self.import_over(active, source, &[])
    }

    /// The same in a given profile, but what is called like one of the mods of `known` is
    /// another version of it. In a profile that had it, it stays on or off as it was.
    pub fn import_over(
        &mut self,
        profile: ProfileId,
        source: &Path,
        known: &[ModId],
    ) -> Result<Vec<Imported>> {
        let _lock = self.lock()?;
        let before = self.profile(profile)?;
        let arrivals = self.receive(source)?;
        let mut namesakes = self.catalog.mods()?;
        namesakes.retain(|other| known.contains(&other.id));
        let only_loader = arrivals.iter().all(|a| !a.has(Role::Script));
        let mut imported = Vec::new();
        for (index, arrival) in arrivals.iter().enumerate() {
            let shares = |other: &Arrival| arrival.paths.iter().any(|p| other.paths.contains(p));
            let is_variant = arrivals
                .iter()
                .enumerate()
                .any(|(other, arrival)| other != index && shares(arrival));
            self.store(arrival)?;
            let known = self.catalog.version_with(arrival.content)?;
            let relative = match known {
                Some((mod_id, _)) => Some(mod_id),
                None => self.earlier(arrival)?,
            };
            let namesake = namesakes.iter().find(|other| {
                relative.is_none()
                    && other.name.to_lowercase() == arrival.name.to_lowercase()
                    && !is_another(other, arrival)
            });
            let namesake = namesake.map(|other| other.id);
            let relative = relative.or(namesake);
            let loader = arrival.is_loader();
            let spare = loader && !only_loader && self.is_on(profile, relative)?;
            let (mod_id, version) = match (known, relative) {
                (Some(known), _) => known,
                (None, Some(mod_id)) => {
                    let version = arrival.as_version(self.game);
                    (mod_id, self.catalog.add_version(mod_id, version)?)
                }
                (None, None) => {
                    let version = arrival.as_version(self.game);
                    self.catalog.add_mod(&arrival.name, version)?;
                    let added = self.catalog.version_with(arrival.content)?;
                    added.ok_or(CatalogError::NotFound)?
                }
            };
            if spare {
                self.catalog.offer_version(profile, version)?;
            } else {
                self.catalog.use_version(profile, mod_id, version)?;
            }
            let was_here = before.entries.iter().any(|entry| entry.mod_id == mod_id);
            let (name, allowed) = self.describe(mod_id, arrival.content)?;
            if allowed && !is_variant && !spare && (namesake.is_none() || !was_here) {
                self.catalog.set_enabled(profile, mod_id, true)?;
            }
            imported.push(Imported {
                mod_id,
                name,
                content: arrival.content,
                arrival: match (known, relative) {
                    _ if spare => ArrivalKind::SpareLoader,
                    // Another profile may have it.
                    _ if !was_here => ArrivalKind::New,
                    (Some(_), _) => ArrivalKind::Known,
                    (None, _) => ArrivalKind::Update,
                },
                enabled: self.is_on(profile, Some(mod_id))?,
                waits_for_consent: !allowed,
            });
        }
        Ok(imported)
    }

    /// The mod that a new file is a version of, if it says so. There is only one UE4SS, so that
    /// two packages never replace each other's.
    fn earlier(&self, arrival: &Arrival) -> Result<Option<ModId>> {
        if let Some(manifest) = &arrival.manifest {
            return Ok(self.catalog.mod_with_manifest(&manifest.id)?);
        }
        let mods = self.catalog.mods()?;
        let role = [Role::Loader, Role::LoaderSettings, Role::ScriptLoader]
            .into_iter()
            .find(|role| arrival.has(*role));
        Ok(role.and_then(|role| {
            let same = mods
                .iter()
                .find(|other| other.versions.iter().any(|version| version.has(role)));
            same.map(|other| other.id)
        }))
    }

    fn is_on(&self, profile: ProfileId, mod_id: Option<ModId>) -> Result<bool> {
        let profile = self.profile(profile)?;
        Ok(profile.enabled().any(|entry| Some(entry.mod_id) == mod_id))
    }

    /// The name of a mod and whether one of its versions can run.
    fn describe(&self, mod_id: ModId, content: Content) -> Result<(String, bool)> {
        let mods = self.catalog.mods()?;
        let owner = mods.into_iter().find(|other| other.id == mod_id);
        let owner = owner.ok_or(CatalogError::NotFound)?;
        let version = owner.versions.iter().find(|v| v.content == content);
        let allowed = version.is_some_and(|version| version.allowed);
        Ok((owner.name, allowed))
    }

    /// Adds a version to a mod and uses it in a profile. The others keep the version they had.
    pub fn update(
        &mut self,
        profile: ProfileId,
        mod_id: ModId,
        source: &Path,
    ) -> Result<VersionId> {
        let _lock = self.lock()?;
        let mut arrivals = self.receive(source)?;
        let mods = self.catalog.mods()?;
        let owner = mods.iter().find(|other| other.id == mod_id);
        let owner = owner.ok_or(CatalogError::NotFound)?;
        if arrivals.len() > 1 {
            let is_loader = |role| owner.versions.iter().any(|version| version.has(role));
            arrivals.retain(|arrival| {
                arrival.name.to_lowercase() == owner.name.to_lowercase()
                    || (arrival.has(Role::Loader) && is_loader(Role::Loader))
            });
        }
        let [arrival] = arrivals.as_slice() else {
            return Err(LibraryError::SeveralInside);
        };
        if is_another(owner, arrival) {
            return Err(LibraryError::AnotherMod(arrival.name.clone()));
        }
        let other = match self.catalog.version_with(arrival.content)? {
            Some((owner, _)) => Some(owner),
            None => self.earlier(arrival)?,
        };
        if let Some(other) = other
            && other != mod_id
        {
            let other = mods.iter().find(|candidate| candidate.id == other);
            let name = other.map(|other| other.name.clone()).unwrap_or_default();
            return Err(LibraryError::BelongsToAnother(name));
        }
        self.store(arrival)?;
        let version = match self.catalog.version_with(arrival.content)? {
            Some((_, version)) => version,
            None => self
                .catalog
                .add_version(mod_id, arrival.as_version(self.game))?,
        };
        self.catalog.use_version(profile, mod_id, version)?;
        Ok(version)
    }

    /// Takes a mod out of a profile, and deletes its files if no other one needs them.
    pub fn take_out(&mut self, profile: ProfileId, mod_id: ModId) -> Result<()> {
        let _lock = self.lock()?;
        self.catalog.take_out(profile, mod_id)?;
        self.sweep()
    }

    /// With the mods that only it had.
    pub fn remove_profile(&mut self, profile: ProfileId) -> Result<()> {
        let _lock = self.lock()?;
        self.catalog.remove_profile(profile)?;
        self.catalog.forget_unused()?;
        self.sweep()
    }

    /// From every profile.
    pub fn remove_mod(&mut self, mod_id: ModId) -> Result<()> {
        let _lock = self.lock()?;
        self.catalog.remove_mod(mod_id)?;
        self.sweep()
    }

    pub fn remove_version(&mut self, profile: ProfileId, version: VersionId) -> Result<()> {
        let _lock = self.lock()?;
        self.catalog.remove_version(profile, version)?;
        self.catalog.forget_unused()?;
        self.sweep()
    }

    /// A quick look, without reading the whole file. Installing it does check it.
    pub fn is_available(&self, version: &ModVersion) -> bool {
        version.files.iter().all(|file| self.stores(file.content))
    }

    /// The files a profile puts in the game. `target` gives each one its place, and `originals`
    /// are the files of the game that some mods change by parts.
    pub fn desired_files(
        &self,
        profile: &Profile,
        originals: &Originals,
        target: impl Fn(&Slot<'_>) -> std::result::Result<RelativePath, PathError>,
    ) -> Result<Vec<DesiredFile>> {
        if !profile.missing.is_empty() {
            let names = profile.missing.iter().map(|m| m.name.clone()).collect();
            return Err(LibraryError::Incomplete(names));
        }
        let mods = self.catalog.mods()?;
        let enabled = enabled(&mods, profile)?;
        if let Some((owner, _)) = enabled.iter().find(|(_, v)| !self.is_available(v)) {
            return Err(LibraryError::Damaged(owner.name.clone()));
        }
        let waiting: Vec<_> = enabled
            .iter()
            .filter(|(_, version)| !version.allowed)
            .map(|(owner, _)| owner.name.clone())
            .collect();
        if !waiting.is_empty() {
            return Err(LibraryError::NotAllowed(waiting));
        }
        let problems = relations::problems(&enabled, self.game);
        if !problems.is_empty() {
            return Err(LibraryError::Problems(problems));
        }

        self.place(&enabled, Some(originals), target)
    }

    /// The same for a trial outside the game, where neither consent nor what is missing
    /// matters. Also returns why it could not be installed in the game.
    pub fn rehearse(
        &self,
        profile: &Profile,
        target: impl Fn(&Slot<'_>) -> std::result::Result<RelativePath, PathError>,
    ) -> Result<(Vec<DesiredFile>, Vec<Problem>)> {
        let mods = self.catalog.mods()?;
        let enabled = enabled(&mods, profile)?;
        let files = self.place(&enabled, None, target)?;
        Ok((files, relations::problems(&enabled, self.game)))
    }

    fn place(
        &self,
        enabled: &[(&Mod, &ModVersion)],
        originals: Option<&Originals>,
        target: impl Fn(&Slot<'_>) -> std::result::Result<RelativePath, PathError>,
    ) -> Result<Vec<DesiredFile>> {
        let mut desired: BTreeMap<RelativePath, (Role, usize, DesiredFile)> = BTreeMap::new();
        let mut mixtures = Mixtures::new();
        for ((owner, version), rank) in enabled.iter().rev().zip(1..) {
            for (part, file) in version.files.iter().enumerate() {
                if file.place.role == Role::Recipe {
                    continue;
                }
                let path = target(&Slot {
                    rank,
                    mod_id: owner.id,
                    name: &owner.name,
                    file,
                    part,
                })?;
                let role = file.place.role;
                // A mod can replace what the loader brings. Any other coincidence is the
                // same file, or there would be a problem.
                let stays = role == Role::Loader && desired.contains_key(&path);
                if !stays {
                    let wanted = DesiredFile {
                        path: path.clone(),
                        content: file.content,
                        source: self.file(file.content),
                    };
                    mixtures.remove(&path);
                    desired.insert(path, (role, rank, wanted));
                }
            }
            let Some(originals) = originals else { continue };
            // On top of what the mods below it leave.
            let recipe = self.recipe(version)?;
            let failed = |error| LibraryError::CannotMix {
                name: owner.name.clone(),
                error,
            };
            let mut found_any = false;
            for (name, asset) in &recipe {
                let path = target(&Slot {
                    rank,
                    mod_id: owner.id,
                    name: &owner.name,
                    file: &mixture_file(name)?,
                    part: 0,
                })?;
                let base = match (mixtures.remove(&path), desired.get(&path)) {
                    (Some((_, made)), _) => Some(made),
                    (None, Some((.., file))) => Some(at(&file.source, fs::read(&file.source))?),
                    (None, None) => originals.find(name).map_err(|e| failed(e.into()))?,
                };
                // A game does not have the files of every language.
                let Some(base) = base else { continue };
                found_any = true;
                let ingredient = |name: &str| {
                    let missing = || MixError::Missing(name.to_owned());
                    let path = RelativePath::parse(name).map_err(|_| missing())?;
                    let role = Role::Recipe;
                    let found = part_of(version, &StoredPath { role, path });
                    Ok(fs::read(self.file(found.ok_or_else(missing)?))?)
                };
                let pantry = Pantry {
                    originals,
                    ingredient: &ingredient,
                };
                let made = mix(asset, &base, &pantry).map_err(failed)?;
                mixtures.insert(path, (rank, made));
            }
            if let Some((name, _)) = recipe.first().filter(|_| !found_any) {
                return Err(failed(MixError::NotInGame(name.clone())));
            }
        }
        for (path, (rank, made)) in mixtures {
            let content = self.keep(&made)?;
            let wanted = DesiredFile {
                path: path.clone(),
                content,
                source: self.file(content),
            };
            desired.insert(path, (Role::Asset, rank, wanted));
        }
        for (owner, file) in self.loader_files(enabled)? {
            let path = target(&Slot {
                rank: 0,
                mod_id: owner.id,
                name: &owner.name,
                file: &file,
                part: 0,
            })?;
            let source = self.file(file.content);
            let content = file.content;
            let wanted = DesiredFile {
                path: path.clone(),
                content,
                source,
            };
            desired.insert(path, (Role::Loader, 0, wanted));
        }
        let mut desired: Vec<_> = desired.into_values().collect();
        desired.sort_by_key(|(_, rank, _)| *rank);
        Ok(desired.into_iter().map(|(.., file)| file).collect())
    }

    /// Why the mods that a profile has on cannot work together.
    pub fn problems(&self, profile: &Profile) -> Result<Vec<Problem>> {
        let mods = self.catalog.mods()?;
        Ok(relations::problems(&enabled(&mods, profile)?, self.game))
    }

    /// What would happen if the mods in a file joined the ones that a profile has on. Nothing
    /// is kept.
    pub fn clashes(&self, id: ProfileId, source: &Path) -> Result<Clashes> {
        let _lock = self.lock()?;
        let arrivals = self.receive(source)?;
        let mods = self.catalog.mods()?;
        let profile = self.profile(id)?;
        let mut same = BTreeSet::new();
        for arrival in &arrivals {
            let known = self.catalog.version_with(arrival.content)?;
            same.extend(known.map(|(owner, _)| owner).or(self.earlier(arrival)?));
        }
        let mut others = enabled(&mods, &profile)?;
        others.retain(|(owner, _)| !same.contains(&owner.id));

        let mut overlaps = Vec::new();
        for (owner, version) in &others {
            let theirs = self.catalog.paths(version.id)?;
            let shared: Vec<_> = arrivals
                .iter()
                .flat_map(|arrival| &arrival.paths)
                .filter(|path| theirs.contains(*path))
                .cloned()
                .collect();
            if !shared.is_empty() {
                overlaps.push((owner.name.clone(), shared));
            }
        }
        let newcomers: Vec<_> = arrivals.iter().map(Arrival::as_mod).collect();
        let mut together: Vec<_> = newcomers
            .iter()
            .flat_map(|owner| owner.versions.iter().map(move |version| (owner, version)))
            .collect();
        together.extend(&others);
        let before = relations::problems(&others, self.game);
        let mut problems = relations::problems(&together, self.game);
        problems.retain(|problem| !before.contains(problem));
        self.sweep()?;
        Ok(Clashes { overlaps, problems })
    }

    /// What GummiHub writes for the loaders that are on, so that they find the mods.
    fn loader_files<'a>(
        &self,
        enabled: &[(&'a Mod, &ModVersion)],
    ) -> Result<Vec<(&'a Mod, StoredFile)>> {
        let with = |role| enabled.iter().find(|(_, version)| version.has(role));
        let mut files = Vec::new();
        match self.game.family() {
            Family::Unreal => {
                if let Some((owner, loader)) = with(Role::Loader) {
                    let list = self.start_list(loader, &relations::start_order(enabled))?;
                    files.push((*owner, list));
                }
            }
            Family::OpenKh => {
                let (name, text) = PANACEA_SETTINGS;
                let settings = [
                    (Role::Loader, name, text.to_owned()),
                    (
                        Role::ScriptLoader,
                        LUA_BACKEND_SETTINGS,
                        lua_backend_settings(self.game),
                    ),
                ];
                for (role, name, text) in settings {
                    if let Some((owner, _)) = with(role) {
                        files.push((*owner, self.loader_file(name, &text)?));
                    }
                }
            }
        }
        Ok(files)
    }

    /// Writes the list of mods that UE4SS starts, from the one it brings.
    fn start_list(&self, loader: &ModVersion, folders: &[String]) -> Result<StoredFile> {
        let path = RelativePath::parse(relations::START_LIST)?;
        let place = StoredPath {
            role: Role::Loader,
            path,
        };
        let original = match loader.files.iter().find(|file| file.place == place) {
            Some(file) => {
                let path = self.file(file.content);
                String::from_utf8_lossy(&at(&path, fs::read(&path))?).into_owned()
            }
            None => String::new(),
        };
        self.loader_file(
            relations::START_LIST,
            &relations::start_list(&original, folders),
        )
    }

    fn loader_file(&self, path: &str, text: &str) -> Result<StoredFile> {
        let place = StoredPath {
            role: Role::Loader,
            path: RelativePath::parse(path)?,
        };
        let content = self.keep(text.as_bytes())?;
        Ok(StoredFile { place, content })
    }

    /// Like any file that no version has, the next import deletes it.
    fn keep(&self, mut bytes: &[u8]) -> Result<Content> {
        let whole = bytes;
        let content = at(&self.root, gummi_storage::read_content(&mut bytes))?;
        let file = self.file(content);
        if !at(&file, holds(&file, content))? {
            at(&file, fs::write(&file, whole))?;
        }
        Ok(content)
    }

    /// The files of the game that a version changes by parts, as if it had them whole.
    pub fn mixture_files(&self, version: &ModVersion) -> Result<Vec<StoredFile>> {
        let recipe = self.recipe(version)?;
        recipe.iter().map(|(name, _)| mixture_file(name)).collect()
    }

    /// What a version changes inside files of the game, with the name of each file.
    fn recipe(&self, version: &ModVersion) -> Result<Vec<(String, Rc<Asset>)>> {
        let role = Role::Recipe;
        let path = RelativePath::parse(SHEET)?;
        let Some(content) = part_of(version, &StoredPath { role, path }) else {
            return Ok(Vec::new());
        };
        read_recipe(&self.file(content), self.game)
    }

    pub fn profile(&self, id: ProfileId) -> Result<Profile> {
        let profiles = self.catalog.profiles()?;
        let found = profiles.into_iter().find(|profile| profile.id == id);
        Ok(found.ok_or(CatalogError::NotFound)?)
    }

    /// Brings in the files that a profile lacks, and only if they are exactly the same.
    pub fn locate(&mut self, id: ProfileId, source: &Path) -> Result<()> {
        let _lock = self.lock()?;
        let lacking = self.lacking(id)?;
        let wanted = |content: Content| {
            let mut lacking = lacking.iter();
            lacking.find(move |m| m.content.sha256 == content.sha256)
        };
        let is_pak = has_pak_name(source) && source.is_file();
        if is_pak && wanted(at(source, fingerprint(source))?).is_none() {
            return Err(LibraryError::NotMissing);
        }
        let mut found = false;
        for arrival in self.receive(source)? {
            let Some(wanted) = wanted(arrival.content) else {
                continue;
            };
            found = true;
            self.store(&arrival)?;
            let known = self.catalog.version_with(arrival.content)?;
            let (owner, version) = match (known, self.earlier(&arrival)?) {
                (Some(known), _) => known,
                (None, Some(owner)) => {
                    let version = arrival.as_version(self.game);
                    (owner, self.catalog.add_version(owner, version)?)
                }
                (None, None) => {
                    self.catalog
                        .add_mod(&wanted.name, arrival.as_version(self.game))?;
                    continue;
                }
            };
            self.catalog.fill_missing(version)?;
            let profile = self.profile(id)?;
            if profile
                .missing
                .iter()
                .any(|other| other.content.sha256 == arrival.content.sha256)
            {
                let (name, _) = self.describe(owner, arrival.content)?;
                return Err(LibraryError::OtherVersionOn(name));
            }
        }
        if found {
            Ok(())
        } else {
            Err(LibraryError::NotMissing)
        }
    }

    /// The mods a profile should have on but cannot install. The file may be here and still
    /// not count, if the profile has on another version of the same mod.
    pub fn lacking(&self, id: ProfileId) -> Result<Vec<ModReference>> {
        let missing = self.profile(id)?.missing;
        let wanted = self.catalog.references(id)?;
        let mods = self.catalog.mods()?;
        let stored: BTreeSet<_> = mods
            .iter()
            .flat_map(|owner| &owner.versions)
            .filter(|version| self.is_available(version))
            .map(|version| version.content.sha256)
            .collect();
        Ok(wanted
            .into_iter()
            .filter(|wanted| missing.contains(wanted) || !stored.contains(&wanted.content.sha256))
            .collect())
    }

    /// Leaves a profile without the mods it lacks.
    pub fn forget_lacking(&mut self, id: ProfileId) -> Result<()> {
        let mut mods = self.catalog.references(id)?;
        let lacking = self.lacking(id)?;
        mods.retain(|wanted| !lacking.contains(wanted));
        Ok(self.catalog.replace_mods(id, &mods)?)
    }

    /// Reads these files completely and returns the ones that are missing or altered. An
    /// altered one is set aside, so that nothing takes it for good.
    pub fn verify(&mut self, wanted: &[ModReference]) -> Result<Vec<ModReference>> {
        let _lock = self.lock()?;
        let mods = self.catalog.mods()?;
        let versions: BTreeMap<_, _> = mods
            .iter()
            .flat_map(|owner| &owner.versions)
            .map(|version| (version.content.sha256, version))
            .collect();
        let mut lacking = Vec::new();
        for reference in wanted {
            // The size of the reference is not trusted: only the hash names a file.
            let mut intact = versions.contains_key(&reference.content.sha256);
            let version = versions.get(&reference.content.sha256);
            for stored in version.iter().flat_map(|version| &version.files) {
                let file = self.file(stored.content);
                if !at(&file, fs::exists(&file))? {
                    intact = false;
                } else if at(&file, fingerprint(&file))? != stored.content {
                    at(&file, fs::rename(&file, damaged(&file)))?;
                    intact = false;
                }
            }
            if !intact {
                lacking.push(reference.clone());
            }
        }
        Ok(lacking)
    }

    pub fn compare(&self, before: &[ModReference], after: &[ModReference]) -> Result<Comparison> {
        let mods = self.catalog.mods()?;
        Ok(comparison::compare(&mods, before, after))
    }

    /// Moves the library to another folder. `switch` has to remember the new place; until it
    /// succeeds the current library stays complete. Mods whose file is missing or damaged are
    /// moved without it, and importing them again repairs them.
    pub fn relocate(
        self,
        target: &Path,
        switch: impl FnOnce(&Path) -> Result<()>,
    ) -> Result<Relocation> {
        let lock = self.lock()?;
        if at(target, fs::exists(target.join(CATALOG)))? {
            Self::open(target, self.game)?.catalog.ask_again()?;
            switch(target)?;
            return Ok(Relocation::Adopted);
        }
        at(target, fs::create_dir_all(target))?;
        let (from, to) = (
            at(&self.root, fs::canonicalize(&self.root))?,
            at(target, fs::canonicalize(target))?,
        );
        if from.starts_with(&to) || to.starts_with(&from) {
            return Err(LibraryError::Overlapping);
        }
        if at(target, fs::read_dir(target))?.next().is_some() {
            return Err(LibraryError::NotEmpty);
        }

        let copied = self.copy_into(target).and_then(|()| switch(target));
        if let Err(error) = copied {
            // The folder was empty, so everything in it is a copy.
            let _ = fs::remove_file(target.join(CATALOG));
            let _ = fs::remove_file(target.join(PARTIAL_CATALOG));
            let _ = fs::remove_dir_all(target.join(FILES));
            return Err(error);
        }
        let Self { root, catalog, .. } = self;
        drop((catalog, lock));
        let _ = fs::remove_file(root.join(LOCK));
        let _ = fs::remove_file(root.join(CATALOG));
        let _ = fs::remove_dir_all(root.join(FILES));
        let _ = fs::remove_dir_all(root.join(INCOMING));
        let _ = fs::remove_dir(&root);
        Ok(Relocation::Moved)
    }

    fn copy_into(&self, target: &Path) -> Result<()> {
        let mods = self.catalog.mods()?;
        // Files that several versions have are only once.
        let contents: BTreeMap<_, _> = mods
            .iter()
            .flat_map(|owner| &owner.versions)
            .flat_map(|version| &version.files)
            .filter(|file| self.stores(file.content))
            .map(|file| (file.content.sha256, file.content))
            .collect();
        let contents: Vec<Content> = contents.into_values().collect();
        require_space(target, contents.iter().map(|content| content.size).sum())?;
        let files = target.join(FILES);
        at(&files, fs::create_dir(&files))?;
        for content in contents {
            let source = self.file(content);
            let copy = files.join(file_name(content));
            let limit = content.size.saturating_add(1);
            if at(&source, copy_new(&source, &copy, limit))? != content {
                at(&copy, fs::remove_file(&copy))?;
            }
        }
        // Last and in one step: a folder with a catalog is a complete library.
        let partial = target.join(PARTIAL_CATALOG);
        self.catalog.copy_to(&partial)?;
        at(&partial, fs::rename(&partial, target.join(CATALOG)))
    }

    /// Copies what there is in the source next to the library and checks it. Nothing is part
    /// of the library until `store`.
    fn receive(&self, source: &Path) -> Result<Vec<Arrival>> {
        self.sweep()?;
        let picked = source.file_name().unwrap_or("mod".as_ref());
        let picked = picked.to_string_lossy().into_owned();
        let metadata = at(source, fs::metadata(source))?;
        if let Some(role) = self.loose_role(source).filter(|_| metadata.is_file()) {
            let size = metadata.len();
            if role == Role::Pak {
                // Before copying, so a wrong file is refused at once.
                read_mod(source)?;
            }
            require_space(&self.root, size)?;
            let incoming = self.root.join(INCOMING).join("0");
            let content = at(source, copy_new(source, &incoming, size.saturating_add(1)))?;
            let path = RelativePath::parse(&picked).or_else(|_| RelativePath::parse("mod.pak"))?;
            let place = StoredPath { role, path };
            let name = pak_name(&picked);
            let staged = vec![(incoming, StoredFile { place, content })];
            return Ok(vec![Arrival::new(
                name, staged, &picked, None, None, self.game,
            )?]);
        }

        let (mut opened, entries) = Source::open(source)?;
        let manifest = read_manifest(&mut opened, &entries)?;
        let stem = if source.is_dir() {
            source.file_name()
        } else {
            source.file_stem()
        };
        let stem = stem.unwrap_or_default().to_string_lossy();
        let packages = packages(&mut opened, &entries, &stem, self.game, manifest)?;
        let size_of = |path: &RelativePath| entries.get(path).copied().unwrap_or_default();
        let files = packages.iter().flat_map(|package| &package.files);
        let total = files.fold(0u64, |sum, (_, from)| sum.saturating_add(size_of(from)));
        require_space(&self.root, total)?;

        let mut packages_staged = Vec::new();
        let mut count = 0;
        for package in packages {
            let Package {
                name,
                files,
                manifest,
            } = package;
            let mut staged = Vec::new();
            for (place, from) in files {
                let incoming = self.root.join(INCOMING).join(count.to_string());
                count += 1;
                let size = size_of(&from);
                // Never more than it said, even if the archive lies.
                let limit = size.saturating_add(1);
                let content = opened.read(&from, |file| write_new(file, &incoming, limit))?;
                if content.size != size {
                    let detail = format!("\"{from}\" does not have the size it says");
                    return Err(SourceError::BadArchive(detail).into());
                }
                staged.push((incoming, StoredFile { place, content }));
            }
            packages_staged.push((name, staged, manifest));
        }
        let loader = packages_staged.iter().find_map(|(_, staged, _)| {
            let library = staged.iter().find(|(_, file)| {
                let name = file.place.path.file_name();
                file.place.role == Role::Loader && name.eq_ignore_ascii_case("UE4SS.dll")
            });
            library.map(|(_, file)| file.content.sha256)
        });
        packages_staged
            .into_iter()
            .map(|(name, staged, manifest)| {
                Arrival::new(name, staged, &picked, manifest, loader, self.game)
            })
            .collect()
    }

    /// What a file is by itself, without being in an archive.
    fn loose_role(&self, source: &Path) -> Option<Role> {
        match self.game.family() {
            Family::Unreal => has_pak_name(source).then_some(Role::Pak),
            Family::OpenKh => source
                .extension()
                .is_some_and(|extension| extension.eq_ignore_ascii_case("lua"))
                .then_some(Role::Script),
        }
    }

    /// Moves the files to the library, each one under its hash.
    fn store(&self, arrival: &Arrival) -> Result<()> {
        for (incoming, stored) in &arrival.staged {
            let file = self.file(stored.content);
            if at(&file, holds(&file, stored.content))? {
                at(incoming, fs::remove_file(incoming))?;
            } else {
                // Replaces a damaged copy, if there was one.
                at(&file, fs::rename(incoming, &file))?;
            }
        }
        Ok(())
    }

    /// Deletes unfinished copies and files that no version uses. Only touches names that the
    /// library itself gives.
    fn sweep(&self) -> Result<()> {
        let incoming = self.root.join(INCOMING);
        for entry in at(&incoming, fs::read_dir(&incoming))? {
            let path = at(&incoming, entry)?.path();
            at(&path, fs::remove_file(&path))?;
        }
        let mods = self.catalog.mods()?;
        let known: BTreeSet<String> = mods
            .iter()
            .flat_map(|owner| &owner.versions)
            .flat_map(|version| &version.files)
            .map(|file| file_name(file.content))
            .collect();
        let files = self.root.join(FILES);
        for entry in at(&files, fs::read_dir(&files))? {
            let entry = at(&files, entry)?;
            let name = entry.file_name();
            let Some(name) = name.to_str() else { continue };
            let leftover = match name.strip_suffix(DAMAGED) {
                // Kept until there is a good copy.
                Some(good) if is_file_name(good) => {
                    !known.contains(good) || files.join(good).is_file()
                }
                _ => is_file_name(name) && !known.contains(name),
            };
            if leftover {
                // Another program may have it open. The next sweep tries again.
                let _ = fs::remove_file(entry.path());
            }
        }
        Ok(())
    }

    fn stores(&self, content: Content) -> bool {
        fs::symlink_metadata(self.file(content))
            .is_ok_and(|metadata| metadata.is_file() && metadata.len() == content.size)
    }

    fn file(&self, content: Content) -> PathBuf {
        self.root.join(FILES).join(file_name(content))
    }

    /// Windows releases it when the process ends, however it ends.
    fn lock(&self) -> Result<File> {
        let path = self.root.join(LOCK);
        let file = at(
            &path,
            File::options()
                .create(true)
                .truncate(false)
                .write(true)
                .open(&path),
        )?;
        match file.try_lock() {
            Ok(()) => Ok(file),
            Err(TryLockError::WouldBlock) => Err(LibraryError::Busy),
            Err(TryLockError::Error(error)) => at(&path, Err(error)),
        }
    }
}

/// What the recipes have made so far, by its place, with the rank of the last mod that did it.
type Mixtures = BTreeMap<RelativePath, (usize, Vec<u8>)>;

fn part_of(version: &ModVersion, place: &StoredPath) -> Option<Content> {
    let found = version.files.iter().find(|file| file.place == *place);
    found.map(|file| file.content)
}

/// What comes out of a recipe goes where a whole file would. Its content is not known yet.
fn mixture_file(name: &str) -> Result<StoredFile> {
    Ok(StoredFile {
        place: StoredPath {
            role: Role::Asset,
            path: RelativePath::parse(name)?,
        },
        content: Content {
            size: 0,
            sha256: [0; 32],
        },
    })
}

/// How the catalog writes the files that a mod changes.
fn listed(path: &str) -> String {
    path.replace('\\', "/").to_lowercase()
}

fn read_recipe(sheet: &Path, game: Game) -> Result<Vec<(String, Rc<Asset>)>> {
    let text = at(sheet, fs::read(sheet))?;
    let read = Sheet::read(&String::from_utf8_lossy(&text)).ok_or(PackageError::BadSheet)?;
    let mut recipe = Vec::new();
    for asset in read.into_assets(game.code()) {
        if asset.whole().is_none() {
            let asset = Rc::new(asset);
            let names = asset.targets().map(|name| (name.to_owned(), asset.clone()));
            recipe.extend(names);
        }
    }
    Ok(recipe)
}

struct Arrival {
    name: String,
    /// Where each file waits.
    staged: Vec<(PathBuf, StoredFile)>,
    files: Vec<StoredFile>,
    content: Content,
    file_name: String,
    imported_at: i64,
    paths: Vec<String>,
    manifest: Option<ModManifest>,
    came_with: Option<[u8; 32]>,
}

impl Arrival {
    fn new(
        name: String,
        staged: Vec<(PathBuf, StoredFile)>,
        file_name: &str,
        manifest: Option<Manifest>,
        loader: Option<[u8; 32]>,
        game: Game,
    ) -> Result<Self> {
        let mut paths = BTreeSet::new();
        for (incoming, file) in &staged {
            match file.place.role {
                Role::Pak => paths.extend(read_mod(incoming)?),
                Role::Asset => {
                    paths.insert(listed(file.place.path.as_str()));
                }
                Role::Recipe if file.place.path.as_str().eq_ignore_ascii_case(SHEET) => {
                    let recipe = read_recipe(incoming, game)?;
                    paths.extend(recipe.iter().map(|(name, _)| listed(name)));
                }
                _ => {}
            }
        }
        let mut files: Vec<_> = staged.iter().map(|(_, file)| file.clone()).collect();
        files.sort_by(|a, b| a.place.cmp(&b.place));
        let content = content_of(&files, manifest.as_ref());
        let is_script = files.iter().any(|file| file.place.role == Role::Script);
        Ok(Self {
            name,
            staged,
            files,
            content,
            file_name: file_name.to_owned(),
            imported_at: SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map_or(0, |elapsed| elapsed.as_secs() as i64),
            paths: paths.into_iter().collect(),
            manifest: manifest.map(|manifest| ModManifest {
                id: manifest.id,
                version: manifest.version.to_string(),
                requires: manifest
                    .requires
                    .into_iter()
                    .map(|(id, range)| (id, range.to_string()))
                    .collect(),
                incompatible: manifest.incompatible.into_iter().collect(),
            }),
            came_with: loader.filter(|_| is_script),
        })
    }

    fn has(&self, role: Role) -> bool {
        self.files.iter().any(|file| file.place.role == role)
    }

    fn is_loader(&self) -> bool {
        self.files.iter().any(|file| file.place.role.is_loader())
    }

    /// As if it was already in the library, to compare it with the others.
    fn as_mod(&self) -> Mod {
        Mod {
            id: ModId(0),
            name: self.name.clone(),
            versions: vec![ModVersion {
                id: VersionId(0),
                content: self.content,
                file_name: self.file_name.clone(),
                imported_at: self.imported_at,
                file_count: 0,
                for_this_game: true,
                files: self.files.clone(),
                allowed: false,
                came_with: self.came_with,
                manifest: self.manifest.clone(),
            }],
        }
    }

    fn as_version(&self, game: Game) -> NewVersion<'_> {
        NewVersion {
            content: self.content,
            file_name: &self.file_name,
            imported_at: self.imported_at,
            for_this_game: is_for(game, &self.paths),
            paths: &self.paths,
            files: &self.files,
            came_with: self.came_with,
            manifest: self.manifest.as_ref(),
        }
    }
}

fn enabled<'a>(mods: &'a [Mod], profile: &Profile) -> Result<Vec<(&'a Mod, &'a ModVersion)>> {
    let versions: BTreeMap<VersionId, (&Mod, &ModVersion)> = mods
        .iter()
        .flat_map(|owner| owner.versions.iter().map(move |v| (v.id, (owner, v))))
        .collect();
    let found = profile.enabled().map(|entry| {
        let found = versions.get(&entry.version).copied();
        found.ok_or(LibraryError::Catalog(CatalogError::NotFound))
    });
    found.collect()
}

/// The names that LuaBackend expects. A game that is not in them starts without scripts.
fn lua_backend_settings(game: Game) -> String {
    let executable = match game {
        // LuaBackend does not run in these.
        Game::KingdomHearts3 | Game::FragmentaryPassage => "",
        Game::KingdomHearts1 => "KINGDOM HEARTS FINAL MIX.exe",
        Game::ReChainOfMemories => "KINGDOM HEARTS Re_Chain of Memories.exe",
        Game::KingdomHearts2 => "KINGDOM HEARTS II FINAL MIX.exe",
        Game::BirthBySleep => "KINGDOM HEARTS Birth by Sleep FINAL MIX.exe",
        Game::DreamDropDistance => "KINGDOM HEARTS Dream Drop Distance.exe",
    };
    let documents = match game {
        Game::DreamDropDistance => "KINGDOM HEARTS HD 2.8 Final Chapter Prologue",
        _ => "KINGDOM HEARTS HD 1.5+2.5 ReMIX",
    };
    let code = game.code();
    format!(
        "[{code}]\r\n\
         scripts = [{{ path = \"GummiHub/{code}/scripts\", relative = false }}]\r\n\
         exe = \"{executable}\"\r\n\
         game_docs = \"My Games/{documents}\"\r\n"
    )
}

fn has_pak_name(path: &Path) -> bool {
    path.extension()
        .is_some_and(|extension| extension.eq_ignore_ascii_case("pak"))
}

/// The files inside a PAK that the library would accept.
pub fn read_mod(path: &Path) -> Result<Vec<String>> {
    Ok(gummi_contents::read_mod(path)?)
}

fn require_space(folder: &Path, bytes: u64) -> Result<()> {
    let available = at(folder, fs4::available_space(folder))?;
    let required = bytes.saturating_add(SPACE_MARGIN);
    if available < required {
        return Err(LibraryError::NoSpace {
            required,
            available,
        });
    }
    Ok(())
}

/// Every file has the same ending, also the libraries: nothing here can be opened by mistake.
fn file_name(content: Content) -> String {
    let mut name: String = content
        .sha256
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect();
    name.push_str(".pak");
    name
}

fn damaged(file: &Path) -> PathBuf {
    let mut name = file.as_os_str().to_owned();
    name.push(DAMAGED);
    name.into()
}

fn holds_mods(files: &Path) -> Result<bool> {
    let entries = match fs::read_dir(files) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(false),
        entries => at(files, entries)?,
    };
    for entry in entries {
        let name = at(files, entry)?.file_name();
        if name.to_str().is_some_and(is_file_name) {
            return Ok(true);
        }
    }
    Ok(false)
}

fn is_file_name(name: &str) -> bool {
    name.strip_suffix(".pak")
        .is_some_and(|hash| hash.len() == 64 && hash.bytes().all(|byte| byte.is_ascii_hexdigit()))
}

fn at<T>(path: &Path, result: io::Result<T>) -> Result<T> {
    result.map_err(|error| LibraryError::Io {
        path: path.to_owned(),
        error,
    })
}
