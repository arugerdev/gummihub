//! Commands about where mods can be got from. The interface names what it wants from what it
//! was shown, and never gives an address to download.

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{SystemTime, UNIX_EPOCH};

use gummi_core::{Game, ModId, Origin, ProfileId, Provider};
use gummi_library::Library;
use gummi_providers::{
    Downloads, Entry, File, Link, Listing, ProviderError, QueueError, Release, Services, Web,
    WebError, web_reason,
};
use gummi_storage::{Source, SourceId, StorageError};
use serde::Serialize;
use tauri::{AppHandle, State, WebviewWindow};

use crate::SettingsFile;
use crate::commands::load_settings;
use crate::community::{NAME, Visit};
use crate::mods::{
    Failure, ImportReport, OriginView, Outcome, import, in_background, open_library, pick,
};
use crate::packs::installed_build;

/// Puts a server of this computer in the place of GitHub. Only for tests.
#[cfg(debug_assertions)]
const GITHUB_OVERRIDE: &str = "GUMMIHUB_GITHUB_API";

/// Everything that connects.
pub struct Network {
    pub services: Services,
    pub web: Web,
    database: PathBuf,
    downloads: Mutex<Option<Arc<Downloads>>>,
}

pub type Shared<'a> = State<'a, Arc<Network>>;

impl Network {
    pub fn new(database: PathBuf) -> Self {
        #[cfg_attr(not(debug_assertions), expect(unused_mut))]
        let mut services = Services::new(Game::default().code());
        #[cfg(debug_assertions)]
        if let Ok(address) = std::env::var(GITHUB_OVERRIDE) {
            services.github = address;
            services.reach = gummi_providers::Reach::ThisComputer;
        }
        Self {
            web: services.web(),
            services,
            database,
            downloads: Mutex::new(None),
        }
    }

    pub fn downloads(&self) -> Outcome<Arc<Downloads>> {
        let mut open = self
            .downloads
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        if let Some(downloads) = open.as_ref() {
            return Ok(Arc::clone(downloads));
        }
        let downloads = Arc::new(Downloads::start(&self.database, self.web.clone())?);
        *open = Some(Arc::clone(&downloads));
        Ok(downloads)
    }

    /// Those of other places. Nobody else follows them, even if they were added before.
    fn sources(&self, settings_file: &Path) -> Outcome<Vec<Known>> {
        if !Visit::may_look_elsewhere(settings_file)? {
            return Ok(Vec::new());
        }
        let mut known = self.known()?;
        known.retain(|known| known.provider != Provider::Network);
        Ok(known)
    }

    /// What the network had the last time that it was asked. It is not one of the sources that
    /// the person follows.
    fn network(&self, address: &str) -> Outcome<Option<Known>> {
        let mut known = self.known()?.into_iter();
        Ok(known.find(|k| k.provider == Provider::Network && k.source.project == address))
    }

    fn known(&self) -> Outcome<Vec<Known>> {
        let sources = self.downloads()?.with_store(|store| store.sources())?;
        Ok(sources.into_iter().filter_map(Known::read).collect())
    }

    /// What a source said of a project the last time.
    pub fn entry(&self, settings_file: &Path, provider: Provider, project: &str) -> Outcome<Entry> {
        let mut sources = self.sources(settings_file)?;
        sources.retain(|known| known.provider == provider);
        let mut entries = sources.into_iter().flat_map(|known| known.listing.entries);
        let found = entries.find(|entry| entry.project == project);
        found.ok_or_else(|| Failure::new("outdated", "no source has it now"))
    }
}

/// A source whose listing this version can read.
struct Known {
    source: Source,
    provider: Provider,
    listing: Listing,
}

impl Known {
    fn read(source: Source) -> Option<Self> {
        let provider = Provider::from_name(&source.provider)?;
        // One from another version is read again the next time.
        let listing = serde_json::from_str(&source.listing).unwrap_or_else(|_| Listing {
            name: source.project.clone(),
            entries: Vec::new(),
        });
        Some(Self {
            source,
            provider,
            listing,
        })
    }
}

impl From<StorageError> for Failure {
    fn from(error: StorageError) -> Self {
        Self::new("downloadsUnreadable", error)
    }
}

impl From<QueueError> for Failure {
    fn from(error: QueueError) -> Self {
        match error {
            QueueError::Busy => Self::new("downloadsBusy", error),
            QueueError::Storage(error) => error.into(),
        }
    }
}

impl From<ProviderError> for Failure {
    fn from(error: ProviderError) -> Self {
        let reason = match &error {
            ProviderError::Web(error) => web_reason(error),
            ProviderError::NotACatalog(_) => "notACatalog",
            ProviderError::NewerCatalog(_) => "newerCatalog",
            ProviderError::OtherGame(_) => "catalogForAnotherGame",
            ProviderError::BadCatalog(_) => "badCatalog",
            ProviderError::Gone => "gone",
            ProviderError::UnknownLink => "unknownLink",
        };
        Self::new(reason, error)
    }
}

#[derive(Serialize)]
pub struct ExploreView {
    /// The version of the game that is installed.
    build: Option<String>,
    sources: Vec<SourceView>,
    entries: Vec<EntryView>,
    updates: Vec<UpdateView>,
    /// The mods of the network that are in the library.
    installed: Vec<InstalledView>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct InstalledView {
    code: String,
    profile: i64,
    mod_id: i64,
    /// The highest of the versions that are here.
    number: i64,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct SourceView {
    id: i64,
    provider: &'static str,
    project: String,
    name: String,
    checked_at: i64,
}

#[derive(Serialize)]
struct EntryView {
    source: i64,
    provider: &'static str,
    project: String,
    name: String,
    author: String,
    summary: String,
    category: Option<String>,
    downloads: Option<u64>,
    releases: Vec<ReleaseView>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ReleaseView {
    tag: String,
    date: Option<String>,
    preview: bool,
    tested_on: Vec<String>,
    files: Vec<FileView>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct FileView {
    name: String,
    size: u64,
    /// Its author published a hash to check it with.
    verifiable: bool,
    /// It is in the active profile.
    present: bool,
    /// The mods that it is another version of. A file can have several.
    version_of: Vec<ModRef>,
}

#[derive(Serialize)]
struct ModRef {
    id: i64,
    name: String,
}

/// A mod of the active profile with a later version in a source.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct UpdateView {
    mod_id: i64,
    provider: &'static str,
    project: String,
    tag: String,
    /// How its author calls that version.
    label: String,
    /// The one that takes the place of the current one, if there is no doubt.
    file: Option<String>,
    files: Vec<String>,
}

/// A version that a profile has and came from a source.
struct Owned {
    mod_id: ModId,
    name: String,
    /// The one that it uses.
    current: bool,
    origin: Origin,
}

impl Owned {
    fn is_from(&self, provider: Provider, project: &str) -> bool {
        self.origin.is_same_project(provider, project)
    }

    fn file(&self) -> Option<(&str, &str)> {
        let release = self.origin.release()?;
        Some((&release.tag, &release.file))
    }
}

fn owned(library: &Library, profile: ProfileId) -> Outcome<Vec<Owned>> {
    let origins = library.catalog.origins()?;
    let used = library.profile(profile)?;
    let brought = library.catalog.versions_in(profile)?;
    let mut owned = Vec::new();
    for item in library.catalog.mods()? {
        let Some(entry) = used.entries.iter().find(|entry| entry.mod_id == item.id) else {
            continue;
        };
        for version in item
            .versions
            .iter()
            .filter(|version| brought.contains(&version.id))
        {
            if let Some(origin) = origins.get(&version.content.sha256)
                && library.is_available(version)
            {
                owned.push(Owned {
                    mod_id: item.id,
                    name: item.name.clone(),
                    current: entry.version == version.id,
                    origin: origin.origin.clone(),
                });
            }
        }
    }
    Ok(owned)
}

/// The mods that a file can be another version of.
fn version_of(owned: &[&Owned], release: &Release, file: &File) -> Vec<ModRef> {
    let mut mods: Vec<_> = owned
        .iter()
        .filter(|known| {
            let earlier = known.file().map(|(_, name)| release.successor(name));
            earlier.flatten().is_some_and(|next| next.name == file.name)
        })
        .map(|known| (known.mod_id, &known.name))
        .collect();
    mods.dedup();
    let mods = mods.into_iter().map(|(id, name)| ModRef {
        id: id.0,
        name: name.clone(),
    });
    mods.collect()
}

fn entry_view(source: &Known, entry: &Entry, owned: &[Owned]) -> EntryView {
    let mine: Vec<_> = owned
        .iter()
        .filter(|known| known.is_from(source.provider, &entry.project))
        .collect();
    let file = |release: &Release, file: &File| FileView {
        name: file.name.clone(),
        size: file.size,
        verifiable: file.sha256.is_some(),
        present: mine
            .iter()
            .any(|known| known.file() == Some((&release.tag, &file.name))),
        version_of: version_of(&mine, release, file),
    };
    EntryView {
        source: source.source.id.0,
        provider: source.provider.name(),
        project: entry.project.clone(),
        name: entry.name.clone(),
        author: entry.author.clone(),
        summary: entry.summary.clone(),
        category: entry.category.clone(),
        downloads: entry.downloads(),
        releases: entry
            .releases
            .iter()
            .map(|release| ReleaseView {
                tag: release.tag.clone(),
                date: release.date.clone(),
                preview: release.preview,
                tested_on: release.tested_on.clone(),
                files: release.files.iter().map(|f| file(release, f)).collect(),
            })
            .collect(),
    }
}

impl UpdateView {
    fn new(current: &Owned, entry: &Entry, release: &Release) -> Self {
        Self {
            mod_id: current.mod_id.0,
            provider: current.origin.provider().name(),
            project: entry.project.clone(),
            tag: release.tag.clone(),
            label: release.label.as_ref().unwrap_or(&release.tag).clone(),
            file: None,
            files: release.files.iter().map(|f| f.name.clone()).collect(),
        }
    }
}

fn installed(profile: ProfileId, owned: &[Owned]) -> Vec<InstalledView> {
    let mut installed: Vec<InstalledView> = Vec::new();
    for known in owned {
        let (Provider::Network, Some((tag, _))) = (known.origin.provider(), known.file()) else {
            continue;
        };
        let Ok(number) = tag.parse() else { continue };
        let code = known.origin.project();
        match installed.iter_mut().find(|other| other.code == code) {
            Some(other) => other.number = other.number.max(number),
            None => installed.push(InstalledView {
                code: code.to_owned(),
                profile: profile.0,
                mod_id: known.mod_id.0,
                number,
            }),
        }
    }
    installed
}

fn updates(sources: &[Known], owned: &[Owned]) -> Vec<UpdateView> {
    let mut updates = Vec::new();
    for current in owned.iter().filter(|known| known.current) {
        let provider = current.origin.provider();
        let same = |known: &&Owned| {
            known.mod_id == current.mod_id && known.is_from(provider, current.origin.project())
        };
        let tags: Vec<_> = owned
            .iter()
            .filter(same)
            .filter_map(|known| Some(known.file()?.0))
            .collect();
        let entry = sources
            .iter()
            .filter(|source| source.provider == provider)
            .flat_map(|source| &source.listing.entries)
            .find(|entry| current.is_from(provider, &entry.project));
        let (Some(entry), Some((_, file))) = (entry, current.file()) else {
            continue;
        };
        // Other mods of the same project are not versions of this one.
        let is_of_others = |release: &Release| {
            let mut others = owned.iter().filter(|known| {
                known.mod_id != current.mod_id && known.is_from(provider, &entry.project)
            });
            others.any(|known| {
                known
                    .file()
                    .is_some_and(|(_, f)| release.successor(f).is_some())
            })
        };
        if provider == Provider::Network {
            // The one that was here may have been withdrawn, and an earlier one is not new.
            let newest = tags.iter().filter_map(|tag| tag.parse::<i64>().ok()).max();
            let release = entry.releases.first();
            let release = release.filter(|r| r.tag.parse().ok() > newest && !r.files.is_empty());
            updates.extend(release.map(|release| UpdateView {
                file: release.files.first().map(|file| file.name.clone()),
                ..UpdateView::new(current, entry, release)
            }));
            continue;
        }
        let newer: Vec<_> = entry.newer(&tags).collect();
        let follows = newer.iter().find(|r| r.successor(file).is_some());
        let doubtful = || newer.iter().find(|release| !is_of_others(release));
        if let Some(release) = follows.or_else(doubtful) {
            updates.push(UpdateView {
                file: release.successor(file).map(|file| file.name.clone()),
                ..UpdateView::new(current, entry, release)
            });
        }
    }
    updates
}

/// What the active profile has, and which mods of the network are in each one.
fn every_profile(library: &Library) -> Outcome<(Vec<Owned>, Vec<InstalledView>)> {
    let mut all = Vec::new();
    for profile in library.catalog.profiles()? {
        all.extend(installed(profile.id, &owned(library, profile.id)?));
    }
    Ok((owned(library, library.catalog.active_profile()?)?, all))
}

fn view(network: &Network, settings_file: &Path) -> Outcome<ExploreView> {
    let sources = network.sources(settings_file)?;
    // The sources can be looked at even if the library is not available.
    let (owned, installed) = open_library(settings_file)
        .and_then(|library| every_profile(&library))
        .unwrap_or_default();
    let server = Visit::current(settings_file)?;
    let from_network = match server {
        Some(visit) => network.network(visit.server.address())?,
        None => None,
    };
    let from_network = updates(from_network.as_slice(), &owned);
    let settings = load_settings(settings_file).ok();
    Ok(ExploreView {
        build: settings.as_ref().and_then(installed_build),
        updates: updates(&sources, &owned)
            .into_iter()
            .chain(from_network)
            .collect(),
        installed,
        entries: sources
            .iter()
            .flat_map(|source| {
                source
                    .listing
                    .entries
                    .iter()
                    .map(move |entry| (source, entry))
            })
            .map(|(source, entry)| entry_view(source, entry, &owned))
            .collect(),
        sources: sources
            .into_iter()
            .map(|known| SourceView {
                id: known.source.id.0,
                provider: known.provider.name(),
                name: known.listing.name,
                project: known.source.project,
                checked_at: known.source.checked_at,
            })
            .collect(),
    })
}

fn now() -> i64 {
    let elapsed = SystemTime::now().duration_since(UNIX_EPOCH);
    elapsed.map_or(0, |elapsed| i64::try_from(elapsed.as_secs()).unwrap_or(0))
}

/// Without connecting.
#[tauri::command]
pub async fn load_explore(
    file: State<'_, SettingsFile>,
    network: Shared<'_>,
) -> Outcome<ExploreView> {
    let (path, network) = (file.0.clone(), Arc::clone(&network));
    in_background(move || view(&network, &path)).await
}

#[derive(Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum Followed {
    /// It is now among the sources.
    Source { explore: ExploreView, name: String },
    /// GummiHub does not download from there. The person can, and then bring the file in.
    Page { origin: OriginView },
}

#[tauri::command]
pub async fn follow_link(
    file: State<'_, SettingsFile>,
    network: Shared<'_>,
    text: String,
) -> Outcome<Followed> {
    let (path, network) = (file.0.clone(), Arc::clone(&network));
    in_background(move || {
        needs_the_team(&path)?;
        let (provider, project) = match Link::parse(&text)? {
            Link::Page(origin) => {
                return Ok(Followed::Page {
                    origin: OriginView::from(&origin),
                });
            }
            Link::Source { provider, project } => (provider, project),
        };
        let fetched = network
            .services
            .fetch(&network.web, provider, &project, None)?;
        let listing = fetched
            .listing
            .ok_or_else(|| Failure::new("unexpectedAnswer", "there is no listing"))?;
        let project = match (provider, listing.entries.first()) {
            // With the letters that its owner writes it with.
            (Provider::GitHub, Some(entry)) => entry.project.clone(),
            _ => project,
        };
        save(
            &network,
            provider,
            &project,
            &listing,
            fetched.etag.as_deref(),
        )?;
        Ok(Followed::Source {
            explore: view(&network, &path)?,
            name: listing.name,
        })
    })
    .await
}

fn save(
    network: &Network,
    provider: Provider,
    project: &str,
    listing: &Listing,
    etag: Option<&str>,
) -> Outcome<()> {
    let text = serde_json::to_string(listing).map_err(|error| Failure::new("other", error))?;
    Ok(network
        .downloads()?
        .with_store(|store| store.save_source(provider.name(), project, &text, now(), etag))?)
}

#[derive(Serialize)]
pub struct RefreshReport {
    failures: Vec<FailedSource>,
    explore: ExploreView,
}

#[derive(Serialize)]
struct FailedSource {
    name: String,
    failure: Failure,
}

/// Asks all the sources what is new. One that fails keeps what was known of it.
#[tauri::command]
pub async fn refresh_sources(
    file: State<'_, SettingsFile>,
    network: Shared<'_>,
) -> Outcome<RefreshReport> {
    let (path, network) = (file.0.clone(), Arc::clone(&network));
    in_background(move || {
        let mut failures = Vec::new();
        let mut github_is_tired = false;
        for known in network.sources(&path)? {
            let is_github = known.provider == Provider::GitHub;
            let etag = known.source.etag.as_deref();
            let before = etag.filter(|_| !known.listing.entries.is_empty());
            let fetched = if is_github && github_is_tired {
                Err(ProviderError::Web(WebError::Limited { seconds: None }))
            } else {
                network.services.fetch(
                    &network.web,
                    known.provider,
                    &known.source.project,
                    before.map(|etag| (&known.listing, etag)),
                )
            };
            match fetched {
                Ok(fetched) => {
                    let listing = fetched.listing.as_ref().unwrap_or(&known.listing);
                    let etag = fetched.etag.as_deref().or(before);
                    save(
                        &network,
                        known.provider,
                        &known.source.project,
                        listing,
                        etag,
                    )?;
                }
                Err(error) => {
                    let limited = matches!(error, ProviderError::Web(WebError::Limited { .. }));
                    github_is_tired |= is_github && limited;
                    failures.push(FailedSource {
                        name: known.listing.name,
                        failure: error.into(),
                    });
                }
            }
        }
        if let Some(visit) = Visit::current(&path)? {
            match visit.server.releases() {
                Ok(entries) => {
                    let listing = Listing {
                        name: NAME.to_owned(),
                        entries,
                    };
                    let address = visit.server.address();
                    save(&network, Provider::Network, address, &listing, None)?;
                }
                Err(error) => failures.push(FailedSource {
                    name: NAME.to_owned(),
                    failure: error.into(),
                }),
            }
        }
        Ok(RefreshReport {
            failures,
            explore: view(&network, &path)?,
        })
    })
    .await
}

#[tauri::command]
pub async fn remove_source(
    file: State<'_, SettingsFile>,
    network: Shared<'_>,
    id: i64,
) -> Outcome<ExploreView> {
    let (path, network) = (file.0.clone(), Arc::clone(&network));
    in_background(move || {
        let downloads = network.downloads()?;
        downloads.with_store(|store| store.remove_source(SourceId(id)))?;
        view(&network, &path)
    })
    .await
}

#[derive(Serialize)]
pub struct ProjectView {
    project: String,
    name: String,
    author: String,
    summary: String,
}

#[tauri::command]
pub async fn search_github(
    file: State<'_, SettingsFile>,
    network: Shared<'_>,
    words: String,
) -> Outcome<Vec<ProjectView>> {
    let (path, network) = (file.0.clone(), Arc::clone(&network));
    in_background(move || {
        needs_the_team(&path)?;
        let found = network.services.search(&network.web, &words)?;
        let projects = found.into_iter().map(|item| ProjectView {
            project: item.project,
            name: item.name,
            author: item.author,
            summary: item.summary,
        });
        Ok(projects.collect())
    })
    .await
}

/// Opens in the browser the page of a mod or, without a project, the one of the game.
#[tauri::command]
pub async fn open_page(
    file: State<'_, SettingsFile>,
    network: Shared<'_>,
    provider: String,
    project: Option<String>,
) -> Outcome<()> {
    let (path, network) = (file.0.clone(), Arc::clone(&network));
    in_background(move || {
        let provider = parse_provider(&provider)?;
        let page = match (provider, project) {
            (Provider::NexusMods, None) => "https://www.nexusmods.com/kingdomhearts3".to_owned(),
            (Provider::GameBanana, None) => "https://gamebanana.com/games/9219".to_owned(),
            (Provider::Catalog, Some(project)) => match network.entry(&path, provider, &project) {
                Ok(entry) => entry.page,
                Err(failure) => {
                    // The source may have been removed, but the mod is still here.
                    let origins = open_library(&path)?.catalog.origins()?;
                    let known = origins.into_values().map(|known| known.origin);
                    let mut known = known.filter(|o| o.is_same_project(provider, &project));
                    known.next().ok_or(failure)?.page().to_string()
                }
            },
            (_, Some(project)) => page_origin(provider, &project)?.page().to_string(),
            (_, None) => return Err(Failure::new("outdated", "there is no such page")),
        };
        tauri_plugin_opener::open_url(page, None::<&str>)
            .map_err(|error| Failure::new("pageNotOpened", error))
    })
    .await
}

/// Brings in files that the person has downloaded from the page of a mod.
#[tauri::command]
pub async fn import_from_page(
    app: AppHandle,
    window: WebviewWindow,
    file: State<'_, SettingsFile>,
    network: Shared<'_>,
    provider: String,
    project: String,
    title: String,
) -> Outcome<Option<ImportReport>> {
    let (path, network) = (file.0.clone(), Arc::clone(&network));
    let (picked, origin) = in_background(move || {
        let provider = parse_provider(&provider)?;
        let origin = match provider {
            // Only the catalogue knows its page.
            Provider::Catalog => {
                let page = network.entry(&path, provider, &project)?.page;
                Origin::new(provider, &project, None, Some(&page))
            }
            _ => Origin::new(provider, &project, None, None),
        };
        let origin = origin.ok_or_else(|| Failure::new("outdated", "there is no such page"))?;
        Ok((pick(&app, &window, title, false, &path), origin))
    })
    .await?;
    if picked.is_empty() {
        return Ok(None);
    }
    Ok(Some(import(file, picked, Some(origin)).await?))
}

/// The server is what protects the others: whoever changes GummiHub can skip this.
pub fn needs_the_team(settings_file: &Path) -> Outcome<()> {
    if Visit::may_look_elsewhere(settings_file)? {
        return Ok(());
    }
    Err(Failure::new("onlyTheTeam", "only for those who review"))
}

pub fn parse_provider(name: &str) -> Outcome<Provider> {
    Provider::from_name(name).ok_or_else(|| Failure::new("outdated", "there is no such provider"))
}

fn page_origin(provider: Provider, project: &str) -> Outcome<Origin> {
    Origin::new(provider, project, None, None)
        .ok_or_else(|| Failure::new("outdated", "there is no such page"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_mod_of_the_network_is_only_updated_to_a_later_version_with_a_file() {
        let owned = |tag: &str, current| {
            let (tag, file) = (tag.to_owned(), "reloj.zip".to_owned());
            let release = gummi_core::Release { tag, file };
            Owned {
                mod_id: ModId(1),
                name: "Reloj".into(),
                current,
                origin: Origin::new(Provider::Network, "ABCD-2345", Some(release), None).unwrap(),
            }
        };
        let offered = |number: &str, files: &str| {
            let listing = format!(
                r#"{{"name": "Red", "entries": [{{"project": "ABCD-2345", "name": "Reloj",
                "author": "Ana", "summary": "", "category": null, "page": "",
                "releases": [{{"tag": "{number}", "label": "1.2", "date": null,
                "preview": false, "tested_on": [], "files": [{files}]}}]}}]}}"#
            );
            let source = Source {
                id: SourceId(1),
                provider: "gumminet".into(),
                project: "https://example.com".into(),
                listing,
                checked_at: 0,
                etag: None,
            };
            Known::read(source).unwrap()
        };
        let file = r#"{"name": "otro.zip", "address": "https://example.com/v1/files/7",
            "size": 5, "sha256": null, "downloads": null}"#;
        // The tenth is later than the ninth, and they went back to the second.
        let mine = [owned("9", false), owned("2", true)];
        let found = |number, files| updates(&[offered(number, files)], &mine);
        let update = &found("10", file)[0];
        assert_eq!((&*update.tag, &*update.label), ("10", "1.2"));
        assert_eq!(update.file.as_deref(), Some("otro.zip"));
        assert!(found("9", file).is_empty());
        assert!(found("8", file).is_empty());
        assert!(found("10", "").is_empty());
        assert_eq!(installed(ProfileId(1), &mine)[0].number, 9);
    }
}
