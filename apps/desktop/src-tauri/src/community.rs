//! Commands about the network. While the user has it turned off, none of them connects.

use std::path::Path;

use gummi_community::{Access, Call, Refusal, Reply, Role, Submission, read_code};
use gummi_core::ProfileId;
use gummi_providers::{Community, CommunityError, WebError, web_reason};
use gummi_storage::SettingsStore;
use keyring::Entry;
use serde::{Deserialize, Serialize};
use tauri::State;
use tauri::ipc::Response;

use crate::SettingsFile;
use crate::friends;
use crate::mods::{Failure, Outcome, in_background};
use crate::packs::{PackView, look_at_pack, write_pack};

/// How Windows shows it among the credentials of the user.
const CREDENTIAL: &str = "GummiHub";

/// The only one. Its address can lead to another place without changing GummiHub.
const ADDRESS: &str = "https://gummihub.aruger.dev";
pub const NAME: &str = "GummiHub";
/// Puts another server in its place. Only for whoever develops.
#[cfg(debug_assertions)]
const ADDRESS_OVERRIDE: &str = "GUMMIHUB_NETWORK";

/// What this computer remembers of the network.
#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
struct Saved {
    /// Where the account is.
    address: String,
    /// Whoever signed in last from here.
    handle: Option<String>,
    /// The server said that they review or administer. It only decides what is shown and asked
    /// for here: the server checks it every time.
    team: bool,
    off: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CommunityView {
    address: String,
    signed_in: bool,
    /// Can bring mods from other places.
    team: bool,
}

impl From<CommunityError> for Failure {
    fn from(error: CommunityError) -> Self {
        let detail = error.to_string();
        let (reason, subject) = match error {
            // The network explains why it says no. This came from whatever is in front of it.
            CommunityError::Web(WebError::Status(300..=399 | 401 | 403 | 451)) => {
                ("networkClosed", None)
            }
            CommunityError::Web(error) => (web_reason(&error), None),
            CommunityError::Refused(refusal) => {
                let name = serde_json::to_value(refusal).ok();
                let name = name.and_then(|name| name.as_str().map(str::to_owned));
                ("community", name)
            }
            CommunityError::Unexpected(_) => ("unexpectedAnswer", None),
            CommunityError::NotReceived(_) => ("notReceived", None),
            CommunityError::Altered => ("altered", None),
            CommunityError::Disk(_) => ("disk", None),
        };
        Self {
            reason,
            subject,
            detail,
        }
    }
}

pub fn store(settings_file: &Path) -> Outcome<SettingsStore> {
    SettingsStore::open(settings_file).map_err(|error| Failure::new("settings", error))
}

pub fn official() -> Outcome<Community> {
    #[cfg_attr(not(debug_assertions), expect(unused_mut))]
    let mut address = ADDRESS.to_owned();
    #[cfg(debug_assertions)]
    if let Ok(other) = std::env::var(ADDRESS_OVERRIDE) {
        address = other;
    }
    Community::at(&address).ok_or_else(|| Failure::new("other", "it is not a valid address"))
}

fn saved(settings_file: &Path) -> Outcome<Saved> {
    let saved = store(settings_file)?.community();
    let saved = saved.map_err(|error| Failure::new("settings", error))?;
    Ok(saved
        .and_then(|text| serde_json::from_str(&text).ok())
        .unwrap_or_default())
}

fn save(settings_file: &Path, saved: &Saved) -> Outcome<()> {
    let text = serde_json::to_string(saved).map_err(|error| Failure::new("other", error))?;
    store(settings_file)?
        .set_community(&text)
        .map_err(|error| Failure::new("settings", error))
}

/// The network and the session there.
pub struct Visit {
    handle: Option<String>,
    team: bool,
    pub server: Community,
    credential: Entry,
}

impl Visit {
    /// `None` while it is turned off.
    pub fn current(settings_file: &Path) -> Outcome<Option<Self>> {
        let saved = saved(settings_file)?;
        if saved.off {
            return Ok(None);
        }
        let server = official()?;
        // An account of another server is not one of this one.
        let is_here = saved.address == server.address();
        Ok(Some(Self {
            handle: saved.handle.filter(|_| is_here),
            team: saved.team && is_here,
            credential: Entry::new(CREDENTIAL, server.address()).map_err(credentials)?,
            server,
        }))
    }

    pub fn needed(settings_file: &Path) -> Outcome<Self> {
        Self::current(settings_file)?.ok_or_else(|| Failure::new("networkOff", "it is turned off"))
    }

    pub fn token(&self) -> Outcome<Option<String>> {
        match self.credential.get_password() {
            Ok(token) => Ok(Some(token)),
            Err(keyring::Error::NoEntry) => Ok(None),
            Err(error) => Err(credentials(error)),
        }
    }

    pub fn needed_token(&self) -> Outcome<String> {
        let refused = CommunityError::Refused(Refusal::SignInNeeded);
        Ok(self.token()?.ok_or(refused)?)
    }

    /// Under what this computer keeps what it knows about the account. `None` without one.
    pub fn account(&self) -> Option<String> {
        let handle = self.handle.as_ref()?;
        Some(format!("{handle}@{}", self.server.address()))
    }

    fn remember(
        &mut self,
        settings_file: &Path,
        handle: Option<String>,
        team: bool,
    ) -> Outcome<()> {
        self.handle = handle;
        self.team = team;
        let saved = Saved {
            address: self.server.address().to_owned(),
            handle: self.handle.clone(),
            team,
            off: false,
        };
        save(settings_file, &saved)
    }

    fn is_signed_in(&self) -> Outcome<bool> {
        Ok(self.handle.is_some() && self.token()?.is_some())
    }

    /// Whoever brings mods to the network can get them from other places.
    pub fn may_look_elsewhere(settings_file: &Path) -> Outcome<bool> {
        match Self::current(settings_file)? {
            Some(visit) => Ok(visit.team && visit.is_signed_in()?),
            None => Ok(false),
        }
    }

    fn forget(&self) -> Outcome<()> {
        match self.credential.delete_credential() {
            Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
            Err(error) => Err(credentials(error)),
        }
    }

    /// A session that the server no longer knows is of no use.
    pub fn check<T>(&self, result: Result<T, CommunityError>) -> Outcome<T> {
        if matches!(result, Err(CommunityError::Refused(Refusal::SignInNeeded))) {
            self.forget()?;
        }
        Ok(result?)
    }

    fn view(&self) -> Outcome<CommunityView> {
        let signed_in = self.is_signed_in()?;
        Ok(CommunityView {
            address: self.server.address().to_owned(),
            team: self.team && signed_in,
            signed_in,
        })
    }
}

fn credentials(error: keyring::Error) -> Failure {
    Failure::new("credentials", error)
}

/// Without connecting.
#[tauri::command]
pub async fn load_community(file: State<'_, SettingsFile>) -> Outcome<Option<CommunityView>> {
    let path = file.0.clone();
    in_background(move || {
        let visit = Visit::current(&path)?;
        visit.as_ref().map(Visit::view).transpose()
    })
    .await
}

/// Turning it off does not connect either, so the session stays for when it is on again.
#[tauri::command]
pub async fn use_network(file: State<'_, SettingsFile>, on: bool) -> Outcome<()> {
    let path = file.0.clone();
    in_background(move || {
        if !on {
            friends::forget(&path);
        }
        let saved = saved(&path)?;
        save(&path, &Saved { off: !on, ..saved })
    })
    .await
}

fn sign_out(visit: &Visit) -> Outcome<()> {
    if let Some(token) = visit.token()? {
        let _ = visit.server.access(&Access::SignOut, Some(&token));
    }
    visit.forget()
}

/// What is only shown once.
#[derive(Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Shown {
    recovery_key: Option<String>,
    authenticator: Option<Authenticator>,
}

/// What an authenticator needs to give the codes of the account.
#[derive(Serialize)]
pub struct Authenticator {
    key: String,
    /// The dark squares of its QR code, as the path of a drawing.
    drawing: String,
    /// How many squares it has on each side.
    side: usize,
}

impl Authenticator {
    fn new(address: &str) -> Option<Self> {
        let (_, key) = address.split_once("secret=")?;
        let key = key.split('&').next()?.to_owned();
        let code = qrcode::QrCode::new(address).ok()?;
        let side = code.width();
        let dark = code.to_colors().into_iter().enumerate();
        let dark = dark.filter(|(_, color)| *color == qrcode::Color::Dark);
        let drawing = dark
            .map(|(place, _)| format!("M{} {}h1v1h-1z", place % side, place / side))
            .collect();
        Some(Self { key, drawing, side })
    }
}

/// The session stays in Windows, and the interface never has it.
#[tauri::command]
pub async fn community_access(file: State<'_, SettingsFile>, access: Access) -> Outcome<Shown> {
    let path = file.0.clone();
    in_background(move || {
        let mut visit = Visit::needed(&path)?;
        if matches!(access, Access::SignOut) {
            sign_out(&visit)?;
            friends::forget(&path);
            return Ok(Shown::default());
        }
        let entering = match &access {
            Access::Register { handle, .. }
            | Access::SignIn { handle, .. }
            | Access::Recover { handle, .. } => Some(handle.clone()),
            _ => None,
        };
        let erasing = matches!(access, Access::Erase { .. });
        let token = visit.token()?;
        let session = visit.server.access(&access, token.as_deref());
        let session = visit.check(session)?;
        if erasing || entering.is_some() {
            friends::forget(&path);
        }
        if erasing {
            if let Some(account) = visit.account() {
                store(&path)?
                    .forget_cloud(&account)
                    .map_err(|error| Failure::new("settings", error))?;
            }
            visit.forget()?;
            return Ok(Shown::default());
        }
        let session =
            session.ok_or_else(|| Failure::new("unexpectedAnswer", "there is no session"))?;
        visit
            .credential
            .set_password(&session.token)
            .map_err(credentials)?;
        if entering.is_some() {
            visit.remember(&path, entering, false)?;
        }
        let authenticator = session.authenticator.as_deref();
        Ok(Shown {
            recovery_key: session.recovery_key,
            authenticator: authenticator.and_then(Authenticator::new),
        })
    })
    .await
}

#[tauri::command]
pub async fn community_call(file: State<'_, SettingsFile>, call: Call) -> Outcome<Reply> {
    let path = file.0.clone();
    in_background(move || {
        let mut visit = Visit::needed(&path)?;
        let token = visit.token()?;
        let reply = visit.check(visit.server.call(&call, token.as_deref()))?;
        if let Reply::Me(me) = &reply {
            let team = me.role != Role::Member && !me.locked;
            if team != visit.team {
                visit.remember(&path, Some(me.handle.clone()), team)?;
            }
        }
        Ok(reply)
    })
    .await
}

#[tauri::command]
pub async fn community_image(file: State<'_, SettingsFile>, id: i64) -> Outcome<Response> {
    let path = file.0.clone();
    in_background(move || {
        let visit = Visit::needed(&path)?;
        let token = visit.token()?;
        Ok(Response::new(
            visit.check(visit.server.image(id, token.as_deref()))?,
        ))
    })
    .await
}

/// With a profile, what is sent of it is written here and is the same as in a file. Its name
/// may be private, so it carries the title.
#[tauri::command]
pub async fn publish(
    file: State<'_, SettingsFile>,
    profile: Option<i64>,
    mut submission: Submission,
) -> Outcome<String> {
    let path = file.0.clone();
    in_background(move || {
        let pack =
            profile.map(|profile| write_pack(&path, ProfileId(profile), Some(&submission.title)));
        submission.pack = pack.transpose()?.map(|(_, text)| text);
        let visit = Visit::needed(&path)?;
        let token = visit.needed_token()?;
        let sent = visit.check(visit.server.publish(&submission, &token))?;
        Ok(sent.code)
    })
    .await
}

/// Looks at what someone published, as if it had come in a file.
#[tauri::command]
pub async fn open_shared(file: State<'_, SettingsFile>, code: String) -> Outcome<PackView> {
    let path = file.0.clone();
    in_background(move || {
        let code = read_code(&code).ok_or_else(|| Failure::new("badCode", "it is not a code"))?;
        let text = Visit::needed(&path)?.server.pack(&code)?;
        look_at_pack(&path, text)
    })
    .await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_key_of_an_authenticator_can_be_read_or_typed() {
        let address = "otpauth://totp/GummiHub:mod?secret=JBSWY3DPEHPK3PXP&issuer=GummiHub";
        let shown = Authenticator::new(address).unwrap();
        assert_eq!(shown.key, "JBSWY3DPEHPK3PXP");
        // The corner of every QR code.
        assert!(shown.drawing.starts_with("M0 0h1v1h-1zM1 0"));
        assert!(shown.side > 20);
    }

    #[test]
    fn a_network_that_does_not_let_in_is_not_taken_for_a_file() {
        let reason = |status| {
            let error = CommunityError::Web(WebError::Status(status));
            Failure::from(error).reason
        };
        assert_eq!([302, 401, 403].map(reason), ["networkClosed"; 3]);
        assert_eq!([404, 500].map(reason), ["gone", "serverProblem"]);
    }

    #[test]
    fn the_network_is_on_from_the_start_and_an_account_of_another_server_does_not_count() {
        let dir = tempfile::tempdir().unwrap();
        let settings = dir.path().join("settings.db");
        let known = |text: String| {
            store(&settings).unwrap().set_community(&text).unwrap();
            let visit = Visit::current(&settings).unwrap();
            visit.map(|visit| (visit.handle, visit.team))
        };
        let first = Visit::current(&settings).unwrap().unwrap();
        assert_eq!((first.handle, first.team), (None, false));

        // As it was kept when the server could be chosen.
        let before = r#"{"address":"https://otra.example.org","name":"Otra","handle":"ana"}"#;
        assert_eq!(known(before.into()), Some((None, false)));
        let team = |address: &str, off| {
            format!(r#"{{"address":"{address}","handle":"ana","team":true,"off":{off}}}"#)
        };
        let elsewhere = team("https://otra.example.org", false);
        assert_eq!(known(elsewhere), Some((None, false)));
        assert_eq!(
            known(team(ADDRESS, false)),
            Some((Some("ana".into()), true))
        );
        assert_eq!(known(team(ADDRESS, true)), None);
    }
}
