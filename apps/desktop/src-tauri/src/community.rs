//! Commands about the community. Without a server chosen by the user, none of them connects.

use std::path::Path;

use gummi_community::{Access, Call, Refusal, Reply, Submission, read_code};
use gummi_core::ProfileId;
use gummi_providers::{Community, CommunityError, web_reason};
use gummi_storage::SettingsStore;
use keyring::Entry;
use serde::{Deserialize, Serialize};
use tauri::State;
use tauri::ipc::Response;

use crate::SettingsFile;
use crate::mods::{Failure, Outcome, in_background};
use crate::packs::{PackView, look_at_pack, write_pack};

/// How Windows shows it among the credentials of the user.
const CREDENTIAL: &str = "GummiHub";

#[derive(Serialize, Deserialize)]
struct Chosen {
    address: String,
    name: String,
    /// Whoever signed in last from here.
    #[serde(default)]
    handle: Option<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CommunityView {
    address: String,
    name: String,
    signed_in: bool,
}

impl From<CommunityError> for Failure {
    fn from(error: CommunityError) -> Self {
        let detail = error.to_string();
        let (reason, subject) = match error {
            CommunityError::Web(error) => (web_reason(&error), None),
            CommunityError::Refused(refusal) => {
                let name = serde_json::to_value(refusal).ok();
                let name = name.and_then(|name| name.as_str().map(str::to_owned));
                ("community", name)
            }
            CommunityError::NotACommunity => ("notACommunity", None),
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

/// The server that is in use and the session there.
pub struct Visit {
    pub name: String,
    handle: Option<String>,
    pub server: Community,
    credential: Entry,
}

impl Visit {
    fn new(server: Community, name: String, handle: Option<String>) -> Outcome<Self> {
        let credential = Entry::new(CREDENTIAL, server.address()).map_err(credentials)?;
        Ok(Self {
            name,
            handle,
            server,
            credential,
        })
    }

    pub fn current(settings_file: &Path) -> Outcome<Option<Self>> {
        let chosen = store(settings_file)?.community();
        let chosen = chosen.map_err(|error| Failure::new("settings", error))?;
        let chosen: Option<Chosen> = chosen.and_then(|text| serde_json::from_str(&text).ok());
        let Some(chosen) = chosen else {
            return Ok(None);
        };
        match Community::at(&chosen.address) {
            Some(server) => Self::new(server, chosen.name, chosen.handle).map(Some),
            None => Ok(None),
        }
    }

    pub fn needed(settings_file: &Path) -> Outcome<Self> {
        Self::current(settings_file)?.ok_or_else(|| Failure::new("outdated", "there is no server"))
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

    fn remember(&mut self, settings_file: &Path, handle: Option<String>) -> Outcome<()> {
        self.handle = handle;
        let chosen = Chosen {
            address: self.server.address().to_owned(),
            name: self.name.clone(),
            handle: self.handle.clone(),
        };
        let text = serde_json::to_string(&chosen).map_err(|error| Failure::new("other", error))?;
        store(settings_file)?
            .set_community(Some(&text))
            .map_err(|error| Failure::new("settings", error))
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
        Ok(CommunityView {
            address: self.server.address().to_owned(),
            name: self.name.clone(),
            signed_in: self.handle.is_some() && self.token()?.is_some(),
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

#[tauri::command]
pub async fn connect_community(
    file: State<'_, SettingsFile>,
    address: String,
) -> Outcome<CommunityView> {
    let path = file.0.clone();
    in_background(move || {
        let server = Community::at(&address)
            .ok_or_else(|| Failure::new("badServerAddress", "it is not a valid address"))?;
        let name = server.name()?;
        let mut visit = Visit::new(server, name, None)?;
        visit.remember(&path, None)?;
        visit.view()
    })
    .await
}

/// Ends the session, even if the server does not answer.
#[tauri::command]
pub async fn leave_community(file: State<'_, SettingsFile>) -> Outcome<()> {
    let path = file.0.clone();
    in_background(move || {
        if let Some(visit) = Visit::current(&path)? {
            sign_out(&visit)?;
        }
        store(&path)?
            .set_community(None)
            .map_err(|error| Failure::new("settings", error))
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
            visit.remember(&path, entering)?;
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
        let visit = Visit::needed(&path)?;
        let token = visit.token()?;
        visit.check(visit.server.call(&call, token.as_deref()))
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
}
