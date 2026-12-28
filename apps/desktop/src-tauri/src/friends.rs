//! The friends of GummiNet, inside the game. GummiMulti shows them in the title menu and cannot
//! ask for them itself: the session never leaves GummiHub. Described in `docs/codigo.md`.

use std::path::Path;
use std::{fs, io, thread};

use gummi_community::{Call, Friend, Refusal, Reply};
use gummi_core::{ModVersion, Profile};
use gummi_games::steam;
use gummi_library::Library;
use gummi_providers::CommunityError;

use crate::commands::{detect, load_settings};
use crate::community::Visit;
use crate::mods::{Failure, Outcome};

/// The only mod that receives them.
const MOD: &str = "arugerdev.gummimulti";
/// In the folder of GummiHub in the game, which the mod reaches without knowing where it is.
const FILE: &str = r".gummihub\friends.txt";
const LIST: &str = "friends\n";

pub fn receives(version: &ModVersion) -> bool {
    version.manifest.as_ref().is_some_and(|m| m.id == MOD)
}

/// Whether the profile has the mod on.
pub fn are_wanted(library: &Library, profile: &Profile) -> bool {
    let Ok(mods) = library.catalog.mods() else {
        return false;
    };
    let versions = mods.iter().flat_map(|owner| &owner.versions);
    let mut mine = versions.filter(|version| receives(version));
    mine.any(|version| profile.enabled().any(|entry| entry.version == version.id))
}

/// Without waiting: the mod reads the file each time that it shows the list, and playing does not
/// depend on the network.
pub fn hand_over(settings_file: &Path, folder: &Path) {
    let (settings_file, folder) = (settings_file.to_owned(), folder.to_owned());
    thread::spawn(move || {
        let text = match ask(&settings_file) {
            Ok(text) => text,
            // The ones of the last time are better than none.
            Err(_) if has_friends(&folder) => return,
            Err(_) => "unreachable\n".to_owned(),
        };
        // The mod says that there is no list.
        let _ = write(&folder, &text);
    });
}

fn has_friends(folder: &Path) -> bool {
    fs::read_to_string(folder.join(FILE)).is_ok_and(|text| text.starts_with(LIST))
}

fn ask(settings_file: &Path) -> Outcome<String> {
    let Some(visit) = Visit::current(settings_file)? else {
        return Ok("off\n".to_owned());
    };
    let Some(token) = visit.token()? else {
        return Ok("signedOut\n".to_owned());
    };
    // To play together, each one has to know the Steam account of the other.
    let steam = steam::locate_client().and_then(|root| steam::account(&root));
    let answer = match steam {
        Some(steam) => {
            let steam = steam.to_string();
            match visit.server.call(&Call::Meet { steam }, Some(&token)) {
                // A network from before.
                Err(CommunityError::Refused(Refusal::BadRequest)) => {
                    visit.server.call(&Call::Me, Some(&token))
                }
                answer => answer,
            }
        }
        None => visit.server.call(&Call::Me, Some(&token)),
    };
    if matches!(answer, Err(CommunityError::Refused(Refusal::SignInNeeded))) {
        return Ok("signedOut\n".to_owned());
    }
    match answer? {
        Reply::Friends(friends) => Ok(list(&friends)),
        Reply::Me(me) => {
            let friends = me.friends.into_iter().map(|friend| Friend {
                handle: friend.handle,
                name: friend.name,
                steam: None,
            });
            Ok(list(&friends.collect::<Vec<_>>()))
        }
        _ => Err(Failure::new("unexpectedAnswer", "it is not the account")),
    }
}

/// The state in the first line and then a friend in each one: the handle, the name and the Steam
/// account, if it is known, with tabs between them.
fn list(friends: &[Friend]) -> String {
    let mut text = LIST.to_owned();
    for friend in friends {
        let name = friend.name.replace(char::is_control, " ");
        let steam = friend.steam.as_deref().unwrap_or_default();
        text += &format!("{}\t{name}\t{steam}\n", friend.handle);
    }
    text
}

/// At once, because the game may be reading it.
fn write(folder: &Path, text: &str) -> io::Result<()> {
    let place = folder.join(FILE);
    let part = place.with_extension("part");
    fs::write(&part, text)?;
    fs::rename(part, place)
}

/// They do not stay in the game without the mod.
pub fn take_back(folder: &Path) {
    let _ = fs::remove_file(folder.join(FILE));
}

/// Nor when the account leaves this computer.
pub fn forget(settings_file: &Path) {
    let settings = load_settings(settings_file).unwrap_or_default();
    if let Some(folder) = detect(&settings).folder {
        take_back(&folder);
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    #[test]
    fn a_name_cannot_pass_for_another_friend() {
        let friend = |handle: &str, name: &str, steam: Option<&str>| Friend {
            handle: handle.to_owned(),
            name: name.to_owned(),
            steam: steam.map(str::to_owned),
        };
        let text = list(&[
            friend("riku", "Ri\nku\tR", Some("76561197960265729")),
            friend("kairi", "Kairí", None),
        ]);
        assert_eq!(
            text,
            "friends\nriku\tRi ku R\t76561197960265729\nkairi\tKairí\t\n"
        );
    }

    #[test]
    fn the_list_goes_in_and_out_of_the_game() {
        let dir = tempfile::tempdir().unwrap();
        fs::create_dir(dir.path().join(".gummihub")).unwrap();
        write(dir.path(), "off\n").unwrap();
        write(dir.path(), "friends\n").unwrap();
        assert_eq!(fs::read(dir.path().join(FILE)).unwrap(), b"friends\n");
        take_back(dir.path());
        let left = fs::read_dir(dir.path().join(".gummihub")).unwrap();
        assert_eq!(left.count(), 0);
    }
}
