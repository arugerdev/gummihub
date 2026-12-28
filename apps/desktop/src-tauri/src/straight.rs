//! For the games that Steam sells inside a collection: a line in the settings of the loader makes
//! it open the game and not the menu. The loader takes the line away, so it is only there while
//! the game opens, and it does not count as a change of the file.

use std::path::Path;
use std::{fs, io};

use gummi_core::{ManagedFile, RelativePath};
use gummi_games::Adapter;
use gummi_storage::read_content;

/// Asks for it. Without the loader there is no file, and the menu opens.
pub fn ask(game: &dyn Adapter, folder: &Path) -> io::Result<()> {
    let Some((file, line)) = game.straight_to_game() else {
        return Ok(());
    };
    let place = folder.join(file);
    match fs::read_to_string(&place) {
        Ok(text) => fs::write(&place, without(&text, line) + line + "\r\n"),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(error),
    }
}

/// Leaves the file as it was if the loader never read it.
pub fn withdraw(game: &dyn Adapter, folder: &Path) -> io::Result<()> {
    let Some((file, line)) = game.straight_to_game() else {
        return Ok(());
    };
    let place = folder.join(file);
    match fs::read_to_string(&place) {
        Ok(text) if text.lines().any(|found| key(found) == key(line)) => {
            fs::write(&place, without(&text, line))
        }
        Err(error) if error.kind() != io::ErrorKind::NotFound => Err(error),
        _ => Ok(()),
    }
}

/// Whether the file only differs from ours in that line.
pub fn is_only_asked(game: &dyn Adapter, folder: &Path, ours: &ManagedFile) -> bool {
    game.straight_to_game().is_some_and(|(file, line)| {
        let is_it = RelativePath::parse(file).is_ok_and(|path| path == ours.path);
        is_it
            && fs::read_to_string(folder.join(file)).is_ok_and(|text| {
                let text = without(&text, line);
                read_content(&mut text.as_bytes()).is_ok_and(|content| content == ours.content)
            })
    })
}

/// Without the line, also if it asked for another game of the collection.
fn without(text: &str, line: &str) -> String {
    let kept = text.split_inclusive('\n');
    kept.filter(|found| key(found) != key(line)).collect()
}

fn key(line: &str) -> &str {
    line.split_once('=').map_or(line, |(key, _)| key).trim()
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use gummi_core::Game;
    use gummi_games::adapter;

    #[test]
    fn the_line_is_only_there_while_the_game_opens() {
        let dir = tempfile::tempdir().unwrap();
        let game = adapter(Game::KingdomHearts2);
        ask(game, dir.path()).unwrap();
        withdraw(game, dir.path()).unwrap();
        assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 0);

        let (file, line) = game.straight_to_game().unwrap();
        let place = dir.path().join(file);
        let settings = "mod_path=./GummiHub\r\n";
        fs::write(&place, settings).unwrap();
        for other in [Game::KingdomHearts1, Game::KingdomHearts2] {
            ask(adapter(other), dir.path()).unwrap();
            ask(game, dir.path()).unwrap();
            let text = fs::read_to_string(&place).unwrap();
            assert_eq!(text, format!("{settings}{line}\r\n"));
        }
        let ours = |text: &str| ManagedFile {
            path: RelativePath::parse(file).unwrap(),
            content: read_content(&mut text.as_bytes()).unwrap(),
            original: None,
        };
        assert!(is_only_asked(game, dir.path(), &ours(settings)));
        assert!(!is_only_asked(
            game,
            dir.path(),
            &ours("mod_path=other\r\n")
        ));
        withdraw(game, dir.path()).unwrap();
        assert_eq!(fs::read_to_string(&place).unwrap(), settings);
    }
}
