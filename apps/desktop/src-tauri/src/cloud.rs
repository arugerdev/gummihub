//! Keeps the profiles and settings that the user chooses equal on all their computers. Nothing
//! is sent until they turn one on, and what both sides changed waits for their decision.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;
use std::sync::{Mutex, PoisonError};

use gummi_community::{
    Call, CloudChange, CloudContent, CloudItem, CloudLine, ModFile, Refusal, Reply, SETTINGS_ID,
};
use gummi_core::{Game, Language, ModReference, ProfileId, Settings};
use gummi_library::Library;
use gummi_packages::Pack;
use gummi_providers::CommunityError;
use gummi_storage::{CloudLink, SettingsStore, read_content};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use tauri::{AppHandle, State, WebviewWindow};
use tauri_plugin_dialog::DialogExt;

use crate::SettingsFile;
use crate::appearance::{Preferences, preferences};
use crate::commands::load_settings;
use crate::community::{Visit, store};
use crate::mods::{Failure, Outcome, file_name, in_background, open_library};
use crate::packs::{ComparisonView, pack_of, write_whole};
use crate::review::safe_name;

/// Two at once would take what the other sends for a change of another computer.
static ONE_AT_A_TIME: Mutex<()> = Mutex::new(());

/// What the user decides about something. A revision is the one that they were looking at.
#[derive(Deserialize)]
#[serde(tag = "do", rename_all = "camelCase")]
pub enum Decision {
    /// Also sends it again if it is no longer in the cloud.
    Keep {
        id: String,
    },
    /// It stays in the cloud and here.
    Stop {
        id: String,
    },
    /// It stays here.
    Remove {
        id: String,
    },
    UseMine {
        id: String,
        revision: i64,
    },
    UseCloud {
        id: String,
        revision: i64,
    },
    /// What this computer has stays in another profile.
    KeepBoth {
        id: String,
        revision: i64,
        name: String,
    },
    /// Creates here a profile that is only in the cloud.
    Bring {
        id: String,
        name: String,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
enum Standing {
    Off,
    Same,
    /// It could not be sent yet.
    Waiting,
    Conflict,
    /// Removed from another computer, or lost by the server.
    Gone,
    OnlyInCloud,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ItemView {
    id: String,
    profile: Option<i64>,
    name: String,
    standing: Standing,
    cloud: Option<CloudLine>,
    /// From this computer to the cloud, when both changed.
    comparison: Option<ComparisonView>,
    failure: Option<Failure>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CloudView {
    items: Vec<ItemView>,
    /// Why the server could not be asked. What is known then is from the last time.
    failure: Option<Failure>,
    /// Some profile of this computer changed.
    library_changed: bool,
    /// The settings of this computer are now those of the cloud.
    settings_changed: bool,
}

#[derive(Serialize, Deserialize)]
struct SharedSettings {
    language: String,
    interface: Preferences,
}

/// Something of this computer that can be in the cloud.
struct Local {
    profile: Option<ProfileId>,
    name: String,
    mods: Vec<ModReference>,
    text: String,
    /// Identifies what is compared.
    content: Vec<u8>,
}

fn identify(text: &str) -> Outcome<Vec<u8>> {
    let content = read_content(&mut text.as_bytes()).map_err(|e| Failure::new("other", e))?;
    Ok(content.sha256.to_vec())
}

/// Only which files and in what order: each computer can call its profiles and mods its own way.
fn identify_mods(mods: &[ModReference]) -> Outcome<Vec<u8>> {
    let hashes: Vec<_> = mods.iter().map(|m| m.content.sha256).collect();
    identify(&format!("{hashes:?}"))
}

fn settings_error(error: impl ToString) -> Failure {
    Failure::new("settings", error)
}

fn known_settings(text: &str) -> Outcome<(Language, SharedSettings)> {
    let unexpected = |error: String| Failure::new("unexpectedAnswer", error);
    let shared: SharedSettings =
        serde_json::from_str(text).map_err(|error| unexpected(error.to_string()))?;
    let language = Language::from_code(&shared.language)
        .ok_or_else(|| unexpected(format!("language {}", shared.language)))?;
    Ok((language, shared))
}

fn settings_text(language: Language, interface: Preferences) -> Outcome<String> {
    let shared = SharedSettings {
        language: language.code().to_owned(),
        interface,
    };
    serde_json::to_string(&shared).map_err(|error| Failure::new("other", error))
}

/// What to do with something that is on, knowing how it was the last time that it was the same.
#[derive(Debug, PartialEq, Eq)]
enum Step {
    Nothing,
    Send,
    /// Someone changed it: it has to be read to know more.
    Read,
    Gone,
}

fn first_step(link: &CloudLink, here: &[u8], cloud: Option<&CloudLine>) -> Step {
    match cloud {
        None if link.revision.is_none() => Step::Send,
        None => Step::Gone,
        Some(line) if link.revision != Some(line.revision) => Step::Read,
        Some(_) if link.content == here => Step::Nothing,
        Some(_) => Step::Send,
    }
}

/// Whether what the cloud has can take the place of what is here without losing anything. After
/// going back to a copy, the server has something older than what it had.
fn can_receive(link: &CloudLink, here: &[u8], cloud: &CloudLine) -> bool {
    link.revision.is_some() && link.content == here && cloud.changed_at >= link.changed_at
}

struct Sync<'a> {
    settings_file: &'a Path,
    account: String,
    visit: Visit,
    token: String,
    store: SettingsStore,
    library: Library,
    settings: Settings,
    cloud: BTreeMap<String, CloudLine>,
    library_changed: bool,
    settings_changed: bool,
}

impl Sync<'_> {
    fn read(&self, id: &str) -> Outcome<CloudItem> {
        self.visit.check(self.visit.server.saved(id, &self.token))
    }

    fn here(&self) -> Outcome<BTreeMap<String, Local>> {
        let mut here = BTreeMap::new();
        for profile in self.library.catalog.profiles()? {
            let (name, text) = pack_of(&self.library, &self.settings, profile.id, None)?;
            let mods = self.library.catalog.references(profile.id)?;
            let local = Local {
                profile: Some(profile.id),
                name,
                content: identify_mods(&mods)?,
                mods,
                text,
            };
            here.insert(profile.pack_id, local);
        }
        let text = settings_text(self.settings.language, preferences(self.settings_file))?;
        let local = Local {
            profile: None,
            name: String::new(),
            mods: Vec::new(),
            content: identify(&text)?,
            text,
        };
        here.insert(SETTINGS_ID.to_owned(), local);
        Ok(here)
    }

    /// The settings are of none.
    fn game_of(&self, id: &str) -> Option<Game> {
        (id != SETTINGS_ID).then(|| self.library.game())
    }

    fn link(&self, line: &CloudLine, content: Vec<u8>) -> Outcome<()> {
        let link = CloudLink {
            revision: Some(line.revision),
            changed_at: line.changed_at,
            content,
        };
        self.store
            .set_cloud_link(&self.account, &line.id, self.game_of(&line.id), &link)
            .map_err(settings_error)
    }

    fn send(&mut self, local: &Local, after: Option<i64>) -> Outcome<()> {
        let text = local.text.clone();
        let content = match local.profile {
            Some(_) => CloudContent::Profile(text),
            None => CloudContent::Settings(text),
        };
        let change = CloudChange { after, content };
        let line = self
            .visit
            .check(self.visit.server.save(&change, &self.token))?;
        self.link(&line, local.content.clone())?;
        self.cloud.insert(line.id.clone(), line);
        Ok(())
    }

    /// What was here stays in a restore point. Answers whether it was done: it is not if it
    /// changed in the meantime.
    fn receive(&mut self, local: &Local, item: &CloudItem) -> Outcome<bool> {
        let content = content_of(item, self.library.game())?;
        if let Some(profile) = local.profile {
            let pack = Pack::parse(&item.text, self.library.game().code())?;
            let catalog = &mut self.library.catalog;
            if !catalog.replace_mods_seen(profile, &local.mods, &pack.mods)? {
                return Ok(false);
            }
            for (sha256, origin) in &pack.origins {
                catalog.set_origin(*sha256, origin, false)?;
            }
            self.library_changed = true;
        } else {
            let (language, shared) = known_settings(&item.text)?;
            let text = serde_json::to_string(&shared.interface);
            let text = text.map_err(|error| Failure::new("other", error))?;
            self.store.set_interface(&text).map_err(settings_error)?;
            self.store.set_language(language).map_err(settings_error)?;
            self.settings.language = language;
            self.settings_changed = true;
        }
        self.link(&item.line, content)?;
        Ok(true)
    }

    fn decide(&mut self, decision: Decision) -> Outcome<()> {
        let here = self.here()?;
        let local = |id: &str| {
            here.get(id)
                .ok_or_else(|| Failure::new("outdated", "it is not here"))
        };
        match decision {
            Decision::Keep { id } => {
                local(&id)?;
                self.store
                    .set_cloud_link(&self.account, &id, self.game_of(&id), &CloudLink::default())
                    .map_err(settings_error)
            }
            Decision::Stop { id } => self
                .store
                .forget_cloud_link(&self.account, &id)
                .map_err(settings_error),
            Decision::Remove { id } => {
                let call = Call::CloudRemove { id: id.clone() };
                self.visit
                    .check(self.visit.server.call(&call, Some(&self.token)))?;
                self.cloud.remove(&id);
                self.store
                    .forget_cloud_link(&self.account, &id)
                    .map_err(settings_error)
            }
            Decision::UseMine { id, revision } => {
                match self.send(local(&id)?, Some(revision)) {
                    // It is shown again as it is now.
                    Err(failure) if failure.subject.as_deref() == Some("changed") => self.ask(),
                    result => result,
                }
            }
            Decision::UseCloud { id, revision } => {
                let item = self.read(&id)?;
                if item.line.revision == revision {
                    self.receive(local(&id)?, &item)?;
                }
                self.cloud.insert(id, item.line);
                Ok(())
            }
            Decision::KeepBoth { id, revision, name } => {
                let item = self.read(&id)?;
                let mine = local(&id)?;
                if item.line.revision == revision && mine.profile.is_some() {
                    let catalog = &mut self.library.catalog;
                    // The identifier is taken, so it gets another.
                    catalog.create_profile_with(&name, &id, &mine.mods)?;
                    self.library_changed = true;
                    self.receive(mine, &item)?;
                }
                self.cloud.insert(id, item.line);
                Ok(())
            }
            Decision::Bring { id, name } => {
                let item = self.read(&id)?;
                let pack = Pack::parse(&item.text, self.library.game().code())?;
                if here.contains_key(&id) || pack.id != id {
                    return Err(Failure::new("outdated", "it is already here"));
                }
                let catalog = &mut self.library.catalog;
                catalog.create_profile_with(&name, &pack.id, &pack.mods)?;
                for (sha256, origin) in &pack.origins {
                    catalog.set_origin(*sha256, origin, false)?;
                }
                self.library_changed = true;
                self.link(&item.line, identify_mods(&pack.mods)?)
            }
        }
    }

    fn ask(&mut self) -> Outcome<()> {
        let reply = self.visit.server.call(&Call::Cloud, Some(&self.token));
        let Reply::Cloud(lines) = self.visit.check(reply)? else {
            return Err(Failure::new("unexpectedAnswer", "it is not the cloud"));
        };
        let lines = lines.into_iter().map(|line| (line.id.clone(), line));
        self.cloud = lines.collect();
        Ok(())
    }

    /// Brings one up to date, as far as it can be done without asking.
    fn settle(
        &mut self,
        id: &str,
        link: &CloudLink,
        local: &Local,
    ) -> Outcome<(Standing, Option<ComparisonView>)> {
        let line = self.cloud.get(id);
        match first_step(link, &local.content, line) {
            Step::Nothing => Ok((Standing::Same, None)),
            Step::Gone => Ok((Standing::Gone, None)),
            Step::Send => {
                let after = line.map(|line| line.revision);
                self.send(local, after)?;
                Ok((Standing::Same, None))
            }
            Step::Read => {
                let item = self.read(id)?;
                self.cloud.insert(id.to_owned(), item.line.clone());
                if content_of(&item, self.library.game())? == local.content {
                    self.link(&item.line, local.content.clone())?;
                    return Ok((Standing::Same, None));
                }
                if can_receive(link, &local.content, &item.line) && self.receive(local, &item)? {
                    return Ok((Standing::Same, None));
                }
                let comparison = match local.profile {
                    Some(_) => {
                        let cloud = Pack::parse(&item.text, self.library.game().code())?;
                        Some(self.library.compare(&local.mods, &cloud.mods)?.into())
                    }
                    None => None,
                };
                Ok((Standing::Conflict, comparison))
            }
        }
    }

    fn run(mut self, decision: Option<Decision>) -> Outcome<CloudView> {
        let mut failure = self.ask().err();
        if let Some(decision) = decision {
            let offline = matches!(decision, Decision::Keep { .. } | Decision::Stop { .. });
            match failure {
                Some(failure) if !offline => return Err(failure),
                _ => self.decide(decision)?,
            }
        }
        let here = self.here()?;
        let mut links = self
            .store
            .cloud_links(&self.account, self.library.game())
            .map_err(settings_error)?;
        let mut items = Vec::new();
        for (id, local) in &here {
            let link = links.remove(id);
            let mut item = ItemView {
                id: id.clone(),
                profile: local.profile.map(|profile| profile.0),
                name: local.name.clone(),
                standing: Standing::Off,
                cloud: None,
                comparison: None,
                failure: None,
            };
            if let Some(link) = link {
                let same = link.revision.is_some() && link.content == local.content;
                item.standing = if same {
                    Standing::Same
                } else {
                    Standing::Waiting
                };
                if failure.is_none() {
                    match self.settle(id, &link, local) {
                        Ok((standing, comparison)) => {
                            item.standing = standing;
                            item.comparison = comparison;
                        }
                        Err(trouble) if stops_everything(&trouble) => failure = Some(trouble),
                        Err(trouble) => {
                            item.standing = Standing::Waiting;
                            item.failure = Some(trouble);
                        }
                    }
                }
            }
            item.cloud = self.cloud.get(id).cloned();
            items.push(item);
        }
        // Their profiles were deleted here. What there is in the cloud is not touched.
        for id in links.into_keys() {
            self.store
                .forget_cloud_link(&self.account, &id)
                .map_err(settings_error)?;
        }
        for (id, line) in &self.cloud {
            if !here.contains_key(id) {
                items.push(ItemView {
                    id: id.clone(),
                    profile: None,
                    name: line.name.clone(),
                    standing: Standing::OnlyInCloud,
                    cloud: Some(line.clone()),
                    comparison: None,
                    failure: None,
                });
            }
        }
        Ok(CloudView {
            items,
            failure,
            library_changed: self.library_changed,
            settings_changed: self.settings_changed,
        })
    }
}

fn content_of(item: &CloudItem, game: Game) -> Outcome<Vec<u8>> {
    if item.line.id == SETTINGS_ID {
        // Written again, so what another version adds or orders in another way does not count.
        let (language, shared) = known_settings(&item.text)?;
        identify(&settings_text(language, shared.interface)?)
    } else {
        identify_mods(&Pack::parse(&item.text, game.code())?.mods)
    }
}

/// The rest would fail for the same reason.
fn stops_everything(failure: &Failure) -> bool {
    match failure.reason {
        "community" => matches!(failure.subject.as_deref(), Some("signInNeeded" | "tooFast")),
        "offline" | "timedOut" | "networkClosed" | "serverProblem" | "limited" => true,
        _ => false,
    }
}

/// Brings up to date what the user keeps in the cloud. `None` without a session, or if nobody
/// asked for it and there is nothing to keep: then it does not connect.
#[tauri::command]
pub async fn sync_cloud(
    file: State<'_, SettingsFile>,
    decision: Option<Decision>,
    by_itself: bool,
) -> Outcome<Option<CloudView>> {
    let path = file.0.clone();
    in_background(move || {
        let _turn = ONE_AT_A_TIME.lock().unwrap_or_else(PoisonError::into_inner);
        let Some(visit) = Visit::current(&path)? else {
            return Ok(None);
        };
        let (Some(account), Some(token)) = (visit.account(), visit.token()?) else {
            return Ok(None);
        };
        let store = store(&path)?;
        let game = store.load().map_err(settings_error)?.game;
        if by_itself
            && store
                .cloud_links(&account, game)
                .map_err(settings_error)?
                .is_empty()
        {
            return Ok(None);
        }
        let sync = Sync {
            settings_file: &path,
            account,
            visit,
            token,
            store,
            library: open_library(&path)?,
            settings: load_settings(&path).map_err(settings_error)?,
            cloud: BTreeMap::new(),
            library_changed: false,
            settings_changed: false,
        };
        sync.run(decision).map(Some)
    })
    .await
}

/// Leaves in a new folder all that the server keeps about the person, with their pictures.
/// Answers with the name of the folder, or nothing if the user cancelled.
#[tauri::command]
pub async fn export_account(
    app: AppHandle,
    window: WebviewWindow,
    file: State<'_, SettingsFile>,
    title: String,
) -> Outcome<Option<String>> {
    let path = file.0.clone();
    in_background(move || {
        let picked = app
            .dialog()
            .file()
            .set_title(title)
            .set_parent(&window)
            .blocking_pick_folder();
        let Some(parent) = picked.and_then(|folder| folder.into_path().ok()) else {
            return Ok(None);
        };
        let visit = Visit::needed(&path)?;
        let token = visit.token()?;
        let reply = visit.check(visit.server.call(&Call::Export, token.as_deref()))?;
        let Reply::Export(data) = reply else {
            return Err(Failure::new("unexpectedAnswer", "it is not the account"));
        };
        let failed = |error: std::io::Error| Failure::new("exportFailed", error);
        let folder = (1..100)
            .map(|number| match number {
                1 => parent.join("GummiNet"),
                number => parent.join(format!("GummiNet ({number})")),
            })
            .find(|folder| !folder.exists())
            .ok_or_else(|| Failure::new("exportFailed", "there are too many"))?;
        fs::create_dir(&folder).map_err(failed)?;
        let written = write_account(&visit, token.as_deref(), &data, &folder);
        written.inspect_err(|_| {
            let _ = fs::remove_dir_all(&folder);
        })?;
        Ok(Some(file_name(&folder)))
    })
    .await
}

fn write_account(visit: &Visit, token: Option<&str>, data: &Value, folder: &Path) -> Outcome<()> {
    let failed = |error: std::io::Error| Failure::new("exportFailed", error);
    let text = serde_json::to_string_pretty(data).map_err(|e| Failure::new("other", e))?;
    write_whole(&folder.join("account.json"), &text).map_err(failed)?;
    let images = data["images"].as_array().map_or(&[][..], Vec::as_slice);
    for id in images.iter().filter_map(|image| image["id"].as_i64()) {
        match visit.server.image(id, token) {
            Ok(bytes) => fs::write(folder.join(format!("{id}.webp")), bytes).map_err(failed)?,
            // It was deleted in the meantime.
            Err(CommunityError::Refused(Refusal::NotFound)) => {}
            Err(error) => return visit.check(Err(error)),
        }
    }
    let mods = data["mods"].as_array().map_or(&[][..], Vec::as_slice);
    for sheet in mods.iter().filter(|sheet| sheet["kept"] == true) {
        let version = sheet["version"].as_i64().unwrap_or_default();
        let wanted = ModFile {
            name: sheet["fileName"].as_str().unwrap_or_default().to_owned(),
            size: sheet["size"].as_u64().unwrap_or_default(),
            sha256: sheet["sha256"].as_str().unwrap_or_default().to_owned(),
        };
        let place = folder.join(format!("{version}-{}", safe_name(&wanted.name)));
        match visit.server.file(version, &wanted, token, &place) {
            Err(CommunityError::Refused(Refusal::NotFound)) => {}
            result => visit.check(result)?,
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nothing_that_only_one_side_has_is_replaced_without_asking() {
        let line = |revision, changed_at| CloudLine {
            id: "a".into(),
            name: "A".into(),
            mods: 1,
            revision,
            changed_at,
        };
        let link = CloudLink {
            revision: Some(7),
            changed_at: 50,
            content: vec![1],
        };
        let new = CloudLink::default();
        let same = line(7, 50);
        assert_eq!(first_step(&link, &[1], Some(&same)), Step::Nothing);
        assert_eq!(first_step(&link, &[2], Some(&same)), Step::Send);
        assert_eq!(first_step(&link, &[1], None), Step::Gone);
        assert_eq!(first_step(&new, &[1], None), Step::Send);
        assert_eq!(first_step(&new, &[1], Some(&same)), Step::Read);

        let newer = line(9, 60);
        assert_eq!(first_step(&link, &[1], Some(&newer)), Step::Read);
        assert!(can_receive(&link, &[1], &newer));
        // Changed here too, never equal before, or older than what this computer already had.
        assert!(!can_receive(&link, &[2], &newer));
        assert!(!can_receive(&new, &[], &newer));
        assert!(!can_receive(&link, &[1], &line(5, 40)));
    }
}
