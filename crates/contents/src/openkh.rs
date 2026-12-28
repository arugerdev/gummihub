//! What there is inside a file with mods for the games that OpenKH's Panacea opens. Each of its
//! mods describes itself in a `mod.yml`; others are only the folder of the game with what
//! changes, or loose scripts. What has to be mixed with a file of the game is kept as a recipe,
//! and refused if any part of it is not known. See docs/mods.md.

use std::collections::{BTreeMap, BTreeSet};
use std::io::Read;

use gummi_core::{Game, RelativePath, Role, StoredPath};
use gummi_mixing::{SHEET, Sheet};

use crate::manifest::Manifest;
use crate::package::{display_name, has_extension, inside, is_one_of, store, without_copy_number};
use crate::source::{Entries, Source};
use crate::{Package, PackageError, Result};

const MAX_SHEET_BYTES: u64 = 8 * 1024 * 1024;
const MAX_SHEETS: usize = 200;
const PANACEA: &str = "OpenKH.Panacea.dll";
/// What Panacea needs to play the sounds of the mods.
const DEPENDENCIES: [&str; 13] = [
    "avcodec-vgmstream-59.dll",
    "avformat-vgmstream-59.dll",
    "avutil-vgmstream-57.dll",
    "bass.dll",
    "bass_vgmstream.dll",
    "libatrac9.dll",
    "libcelt-0061.dll",
    "libcelt-0110.dll",
    "libg719_decode.dll",
    "libmpg123-0.dll",
    "libspeex-1.dll",
    "libvorbis.dll",
    "swresample-vgmstream-4.dll",
];
const SCRIPTS: &str = "scripts";
/// Folders that LuaBackend looks for next to the scripts.
const SCRIPT_LIBRARIES: [&str; 2] = ["io_packages", "io_load"];
/// How a game organises its files, to know where a mod without a description begins.
struct Layout {
    /// The folders of the game. Those that only differ in their number are here without it.
    folders: &'static [&'static str],
    /// What the game has outside its folders.
    loose: &'static [&'static str],
    /// Files that only this game has, and outside its folders. They say where it begins even
    /// without a folder.
    telling: &'static [&'static str],
}

/// The two that Panacea adds to every game.
const ADDED_FOLDERS: [&str; 2] = ["raw", "remastered"];

const KH1: Layout = Layout {
    folders: &[
        "amusic",
        "command2",
        "event_data",
        "eveffect",
        "eventse",
        "exchange",
        "gumi",
        "image",
        "map",
        "menu",
        "title",
        "voice",
        "worldmap",
    ],
    loose: &[
        "ard", "bin", "cnf", "dat", "dbt", "dpd", "dpx", "ev", "evm", "idx", "img", "knj", "mag",
        "mdls", "mset", "nam", "se", "set", "tm2", "wdt", "wpn",
    ],
    telling: &["ard", "evm", "mdls", "mset", "wpn"],
};

const RECOM: Layout = Layout {
    folders: &[
        "card", "effect", "enemy", "form", "gimmick", "map", "npc", "player", "stream", "sys",
        "world",
    ],
    loose: &[],
    telling: &[],
};

const KH2: Layout = Layout {
    folders: &[
        "anm",
        "ard",
        "bgm",
        "dbg",
        "effect",
        "event",
        "field2d",
        "file",
        "gumibattle",
        "gumiblock",
        "gumimenu",
        "icon",
        "itempic",
        "libretto",
        "limit",
        "magic",
        "map",
        "menu",
        "minigame",
        "mission",
        "movie",
        "msg",
        "msn",
        "npack",
        "obj",
        "save_image",
        "se",
        "vagstream",
        "voice",
        "zmovie",
    ],
    loose: &["2ld", "bar", "bin", "imd", "imz", "tm2", "x"],
    telling: &[],
};

const BBS: Layout = Layout {
    folders: &[
        "arc",
        "arc_de",
        "arc_en",
        "arc_es",
        "arc_fr",
        "arc_it",
        "chara",
        "debug",
        "effect",
        "event",
        "exp",
        "foreventjp",
        "item",
        "lua",
        "menu",
        "message",
        "minigame",
        "mission",
        "pic",
        "save_image",
        "sound",
    ],
    loose: &[],
    telling: &[],
};

const DDD: Layout = Layout {
    folders: &[
        "_grpdef",
        "cam",
        "chara",
        "effect",
        "event",
        "font",
        "game",
        "item",
        "map",
        "menu",
        "message",
        "minigame",
        "mission",
        "motionNE",
        "save_image",
        "setdata",
        "sound",
        "system",
    ],
    loose: &[],
    telling: &[],
};

fn layout(game: Game) -> &'static Layout {
    match game {
        Game::KingdomHearts1 => &KH1,
        Game::ReChainOfMemories => &RECOM,
        Game::BirthBySleep => &BBS,
        Game::DreamDropDistance => &DDD,
        // The other two do not come here.
        Game::KingdomHearts2 | Game::KingdomHearts3 | Game::FragmentaryPassage => &KH2,
    }
}

impl Layout {
    fn has_folder(&self, name: &str) -> bool {
        let family = name.trim_end_matches(|digit: char| digit.is_ascii_digit());
        is_one_of(name, self.folders)
            || is_one_of(family, self.folders)
            || is_one_of(name, &ADDED_FOLDERS)
    }
}

type Files = BTreeMap<StoredPath, RelativePath>;

pub fn packages(
    source: &mut Source,
    entries: &Entries,
    stem: &str,
    game: Game,
    manifest: Option<Manifest>,
) -> Result<Vec<Package>> {
    let mut found = Vec::new();
    if let Some(panacea) = entries.keys().find(|path| is_named(path, PANACEA)) {
        found.push(take_panacea(entries, panacea));
    } else if let Some(backend) = take_backend(entries) {
        found.push(backend);
    } else {
        let sheets = read_sheets(source, entries)?;
        for (folder, sheet) in &sheets {
            found.extend(described(entries, folder, sheet, stem, game.code())?);
        }
        if sheets.is_empty() {
            found.extend(by_folders(entries, stem, game)?);
        }
    }
    if found.is_empty() {
        return Err(PackageError::NoGameFiles.into());
    }
    if let Some(manifest) = manifest {
        let [package] = found.as_mut_slice() else {
            return Err(PackageError::Ambiguous.into());
        };
        if package
            .files
            .iter()
            .any(|(place, _)| place.role.is_loader())
        {
            return Err(PackageError::Ambiguous.into());
        }
        package.name.clone_from(&manifest.name);
        package.manifest = Some(manifest);
    }
    Ok(found)
}

/// It comes with all the tools of OpenKH, which are left out.
fn take_panacea(entries: &Entries, panacea: &RelativePath) -> Package {
    let parts: Vec<_> = panacea.components().collect();
    let folder = &parts[..parts.len() - 1];
    let mut files: Vec<_> = store(Role::Loader, &["DBGHELP.dll"], panacea)
        .into_iter()
        .collect();
    for path in entries.keys() {
        if let Some([name]) = inside(path, folder).as_deref()
            && is_one_of(name, &DEPENDENCIES)
        {
            files.extend(store(Role::Loader, &["dependencies", name], path));
        }
    }
    Package {
        name: "OpenKH Panacea".to_owned(),
        files,
        manifest: None,
    }
}

/// It has the name with which Windows would start it, but here it is Panacea that does.
fn take_backend(entries: &Entries) -> Option<Package> {
    let library = entries.keys().find(|path| {
        let parts: Vec<_> = path.components().collect();
        let folder = &parts[..parts.len() - 1];
        let is_beside = |other: &RelativePath| {
            is_named(other, "LuaBackend.toml")
                && inside(other, folder).is_some_and(|rest| rest.len() == 1)
        };
        is_named(path, "DBGHELP.dll") && entries.keys().any(is_beside)
    })?;
    Some(Package {
        name: "LuaBackend".to_owned(),
        files: store(Role::ScriptLoader, &["LuaBackend.dll"], library)
            .into_iter()
            .collect(),
        manifest: None,
    })
}

/// The descriptions, with the folder of each one. Those inside the folder of another mod are part
/// of it.
fn read_sheets(source: &mut Source, entries: &Entries) -> Result<Vec<(Vec<String>, Sheet)>> {
    let mut found: Vec<(Vec<String>, &RelativePath)> = Vec::new();
    let mut paths: Vec<_> = entries.keys().filter(|p| is_named(p, SHEET)).collect();
    paths.sort_by_key(|path| path.components().count());
    for path in paths {
        let is_inner = found.iter().any(|(folder, _)| {
            let folder: Vec<_> = folder.iter().map(String::as_str).collect();
            inside(path, &folder).is_some()
        });
        if !is_inner {
            let mut folder: Vec<_> = path.components().map(str::to_owned).collect();
            folder.pop();
            found.push((folder, path));
        }
    }
    if found.len() > MAX_SHEETS {
        return Err(PackageError::TooMany.into());
    }
    let mut sheets = Vec::new();
    for (folder, path) in found {
        let text = source.read(path, |file| {
            let mut text = Vec::new();
            file.take(MAX_SHEET_BYTES + 1).read_to_end(&mut text)?;
            Ok(text)
        })?;
        if text.len() as u64 > MAX_SHEET_BYTES {
            return Err(PackageError::BadSheet.into());
        }
        let text = String::from_utf8_lossy(&text);
        sheets.push((folder, Sheet::read(&text).ok_or(PackageError::BadSheet)?));
    }
    Ok(sheets)
}

fn described(
    entries: &Entries,
    folder: &[String],
    sheet: &Sheet,
    stem: &str,
    game: &str,
) -> Result<Option<Package>, PackageError> {
    if sheet.is_for_another(game) {
        return Err(PackageError::AnotherGame);
    }
    let parse = |path: &str| RelativePath::parse(path).map_err(|_| PackageError::BadSheet);
    let find = |name: &str| {
        let place = folder.iter().map(String::as_str).chain([name]);
        let place = parse(&place.collect::<Vec<_>>().join("\\"))?;
        Ok(entries.get_key_value(&place).map(|(from, _)| from))
    };
    let mut files = Files::new();
    for asset in sheet.assets(game) {
        if let Some(name) = asset.whole() {
            // OpenKH also goes on without the files that an author forgot.
            let Some(from) = find(name)? else { continue };
            for to in asset.targets() {
                let to = parse(to)?;
                files.extend(put(&to.components().collect::<Vec<_>>(), from)?);
            }
            continue;
        }
        if !asset.can_be_mixed() {
            return Err(PackageError::NeedsMixing);
        }
        for name in [SHEET].into_iter().chain(asset.ingredients()) {
            let from = find(name)?.ok_or(PackageError::MissingPart)?;
            let role = Role::Recipe;
            files.insert(
                StoredPath {
                    role,
                    path: parse(name)?,
                },
                from.clone(),
            );
        }
        for to in asset.targets() {
            let to = parse(to)?;
            // A script would run without the user knowing where it comes from.
            match put(&to.components().collect::<Vec<_>>(), &to)? {
                Some((place, _)) if place.role == Role::Asset => {}
                _ => return Err(PackageError::NeedsMixing),
            }
        }
    }
    let name = sheet.title.as_deref().unwrap_or_default();
    let folder = folder.last().map_or(stem, String::as_str);
    let name = if name.trim().is_empty() { folder } else { name };
    Ok(package(name, files))
}

/// Without a description, the names of the folders say where each file goes.
fn by_folders(entries: &Entries, stem: &str, game: Game) -> Result<Option<Package>, PackageError> {
    let layout = layout(game);
    let mut bases = BTreeSet::new();
    let mut files = Files::new();
    for path in entries.keys() {
        let parts: Vec<_> = path.components().collect();
        let folders = &parts[..parts.len() - 1];
        // `mod\kh2\obj`, or only `obj`. Scripts are often in `scripts\kh2`.
        let of_game = folders
            .iter()
            .position(|part| part.eq_ignore_ascii_case(game.code()));
        let known = |part: &&str| layout.has_folder(part);
        let after_game =
            of_game.filter(|at| *at == 0 || !folders[at - 1].eq_ignore_ascii_case(SCRIPTS));
        let base = match after_game {
            Some(at) => Some(at + 1),
            None if has_extension(path, "lua") => None,
            None => folders.iter().position(known),
        };
        let tells = |kind: &&str| has_extension(path, kind);
        let base = base.or_else(|| layout.telling.iter().any(tells).then_some(folders.len()));
        if let Some(base) = base {
            let folder = parts[..base].join("\\").to_lowercase();
            bases.insert(folder);
            files.extend(put(&parts[base..], path)?);
        } else if has_extension(path, "lua") {
            files.extend(put(&script_place(&parts), path)?);
        }
    }
    if bases.len() > 1 {
        return Err(PackageError::Ambiguous);
    }
    if let Some(base) = bases.first() {
        let base: Vec<_> = base.split('\\').filter(|part| !part.is_empty()).collect();
        for path in entries.keys() {
            if let Some([name]) = inside(path, &base).as_deref()
                && layout.loose.iter().any(|kind| has_extension(path, kind))
            {
                files.extend(put(&[name], path)?);
            }
        }
    }
    Ok(package(without_copy_number(stem), files))
}

/// Next to the others, unless it is a library of theirs.
fn script_place<'a>(parts: &[&'a str]) -> Vec<&'a str> {
    let library = parts
        .iter()
        .position(|part| is_one_of(part, &SCRIPT_LIBRARIES));
    let start = library.unwrap_or(parts.len() - 1);
    [SCRIPTS]
        .into_iter()
        .chain(parts[start..].iter().copied())
        .collect()
}

/// `parts` is from the folder of the game.
fn put(
    parts: &[&str],
    from: &RelativePath,
) -> Result<Option<(StoredPath, RelativePath)>, PackageError> {
    let is_library = |path: &RelativePath| has_extension(path, "dll") || has_extension(path, "exe");
    let to = RelativePath::parse(&parts.join("\\")).map_err(|_| PackageError::BadSheet)?;
    if is_library(from) || is_library(&to) {
        return Err(PackageError::Library);
    }
    Ok(match parts {
        [folder, rest @ ..] if folder.eq_ignore_ascii_case(SCRIPTS) => {
            if rest.is_empty() {
                return Err(PackageError::BadSheet);
            }
            store(Role::Script, rest, from)
        }
        _ => store(Role::Asset, parts, from),
    })
}

fn package(name: &str, files: Files) -> Option<Package> {
    (!files.is_empty()).then(|| Package {
        name: display_name(name),
        files: files.into_iter().collect(),
        manifest: None,
    })
}

fn is_named(path: &RelativePath, name: &str) -> bool {
    path.file_name().eq_ignore_ascii_case(name)
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use std::fs;

    use super::*;
    use crate::InsideError;

    /// Each package with its files, as `role place < source`.
    fn look(files: &[(&str, &str)]) -> Result<Vec<(String, Vec<String>)>> {
        look_for(Game::KingdomHearts2, files)
    }

    fn look_for(game: Game, files: &[(&str, &str)]) -> Result<Vec<(String, Vec<String>)>> {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().join("Download (1)");
        for (path, text) in files {
            let path = root.join(path);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, text).unwrap();
        }
        let (mut source, entries) = Source::open(&root).unwrap();
        let found = packages(&mut source, &entries, "Download (1)", game, None)?;
        let list = |package: Package| {
            let files = package.files.into_iter();
            let files = files.map(|(place, from)| format!("{place} < {from}").replace('\\', "/"));
            (package.name, files.collect())
        };
        Ok(found.into_iter().map(list).collect())
    }

    fn refusal(files: &[(&str, &str)]) -> PackageError {
        match look(files) {
            Err(InsideError::Package(error)) => error,
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn a_described_mod_puts_each_file_where_it_says() {
        let sheet = "
title: Riku
game: kh2
unknown: [1, 2]
assets:
- name: obj/P_EX100.mdlx
  multi:
  - name: obj/P_EX100_NM.mdlx
  method: copy
  source:
  - name: files/riku.mdlx
- name: scripts/riku.lua
  method: copy
  source: [{ name: riku.lua }]
- name: msg/jp/sys.bar
  method: copy
  source: [{ name: forgotten.bar }]
- name: obj/other.mdlx
  platform: ps2
  method: listpatch
  source: [{ name: files/riku.mdlx }]
- name: xa_ex_0010.mdls
  game: kh1
  method: kh1ardresource
";
        let found = look(&[
            ("riku-main/mod.yml", sheet),
            ("riku-main/files/riku.mdlx", "model"),
            ("riku-main/riku.lua", "script"),
            ("riku-main/icon.png", ""),
        ]);
        let files = [
            "script/riku.lua < riku-main/riku.lua",
            "asset/obj/P_EX100.mdlx < riku-main/files/riku.mdlx",
            "asset/obj/P_EX100_NM.mdlx < riku-main/files/riku.mdlx",
        ];
        let files = files.map(str::to_owned).to_vec();
        assert_eq!(found.unwrap(), [("Riku".to_owned(), files)]);
    }

    #[test]
    fn what_cannot_be_put_as_it_is_is_refused() {
        let asset = |fields: &str| format!("assets:\n- name: 03system.bin\n  {fields}\n");
        let refused = |sheet: &str| refusal(&[("mod.yml", sheet), ("a.bin", ""), ("a.dll", "")]);
        let unknown = asset("method: bdscript\n  source: [{ name: a.bin }]");
        assert_eq!(refused(&unknown), PackageError::NeedsMixing);
        let texts = "method: kh2msg\n  source: [{ name: a.yml, language: en }]";
        assert_eq!(refused(&asset(texts)), PackageError::MissingPart);
        let script = "assets:\n- name: scripts/a.lua\n  source: [{ name: b.lua, type: internal }]";
        assert_eq!(refused(script), PackageError::NeedsMixing);
        let library = asset("source: [{ name: a.dll }]");
        assert_eq!(refused(&library), PackageError::Library);
        let outside = asset("source: [{ name: ../a.bin }]");
        assert_eq!(refused(&outside), PackageError::BadSheet);
        assert_eq!(refused("game: bbs\nassets: []"), PackageError::AnotherGame);
        assert_eq!(refused("assets: ["), PackageError::BadSheet);
        assert_eq!(refused("title: Empty"), PackageError::NoGameFiles);
        assert_eq!(refusal(&[("mod.pak", "")]), PackageError::NoGameFiles);
        let several = [("one/obj/a.mdlx", ""), ("two/obj/a.mdlx", "")];
        assert_eq!(refusal(&several), PackageError::Ambiguous);
    }

    #[test]
    fn what_changes_parts_of_a_file_is_kept_as_a_recipe() {
        let sheet = "
assets:
- name: 03system.bin
  method: binarc
  source:
  - name: trsr
    type: list
    method: listpatch
    source: [{ name: lists/chests.yml, type: trsr }]
- name: obj/a.mdlx
  source: [{ name: 00battle.bin, type: internal }]
- name: obj/b.mdlx
  source: [{ name: b.mdlx }]
";
        let found = look(&[
            ("mod/mod.yml", sheet),
            ("mod/lists/chests.yml", ""),
            ("mod/b.mdlx", ""),
        ]);
        let files = [
            "asset/obj/b.mdlx < mod/b.mdlx",
            "recipe/lists/chests.yml < mod/lists/chests.yml",
            "recipe/mod.yml < mod/mod.yml",
        ];
        assert_eq!(found.unwrap()[0].1, files);
    }

    #[test]
    fn without_a_description_the_folders_say_it() {
        let found = look(&[
            ("mod/kh2/obj/a.mdlx", ""),
            ("mod/kh2/03system.bin", ""),
            ("mod/kh2/scripts/b.lua", ""),
            ("read me.txt", ""),
        ]);
        let files = [
            "script/b.lua < mod/kh2/scripts/b.lua",
            "asset/03system.bin < mod/kh2/03system.bin",
            "asset/obj/a.mdlx < mod/kh2/obj/a.mdlx",
        ];
        let files = files.map(str::to_owned).to_vec();
        assert_eq!(found.unwrap(), [("Download".to_owned(), files)]);

        let found = look(&[
            ("Pack/scripts/kh2/a.lua", ""),
            ("Pack/scripts/kh2/io_packages/kh2lib.lua", ""),
            ("Pack/remastered/obj/a.mdlx/0.dds", ""),
            ("Pack/00objentry.bin", ""),
        ]);
        let files = [
            "script/a.lua < Pack/scripts/kh2/a.lua",
            "script/io_packages/kh2lib.lua < Pack/scripts/kh2/io_packages/kh2lib.lua",
            "asset/00objentry.bin < Pack/00objentry.bin",
            "asset/remastered/obj/a.mdlx/0.dds < Pack/remastered/obj/a.mdlx/0.dds",
        ];
        assert_eq!(found.unwrap()[0].1, files);
    }

    #[test]
    fn each_game_has_its_own_folders() {
        let files = |game, files: &[&str]| {
            let files: Vec<_> = files.iter().map(|file| (*file, "")).collect();
            look_for(game, &files).map(|found| found[0].1.clone())
        };
        let found = files(
            Game::KingdomHearts1,
            &[
                "Pack/xa_ex_0010.mdls",
                "Pack/btltbl.bin",
                "Pack/remastered/xa_ex_0010.mdls/-1.dds",
                "Pack/scripts/kh1/a.lua",
                "Pack/preview.png",
            ],
        );
        let expected = [
            "script/a.lua < Pack/scripts/kh1/a.lua",
            "asset/btltbl.bin < Pack/btltbl.bin",
            "asset/remastered/xa_ex_0010.mdls/-1.dds < Pack/remastered/xa_ex_0010.mdls/-1.dds",
            "asset/xa_ex_0010.mdls < Pack/xa_ex_0010.mdls",
        ];
        assert_eq!(found.unwrap(), expected);
        let found = files(Game::ReChainOfMemories, &["Pack/WORLD07/a.bin"]);
        assert_eq!(found.unwrap(), ["asset/WORLD07/a.bin < Pack/WORLD07/a.bin"]);
        let found = files(
            Game::BirthBySleep,
            &["Pack/lua/Aqua.lub", "Pack/arc/boss/b.arc"],
        );
        let expected = [
            "asset/arc/boss/b.arc < Pack/arc/boss/b.arc",
            "asset/lua/Aqua.lub < Pack/lua/Aqua.lub",
        ];
        assert_eq!(found.unwrap(), expected);
        assert!(files(Game::BirthBySleep, &["Pack/obj/a.mdlx"]).is_err());
        let found = files(Game::DreamDropDistance, &["Pack/motionne/a.bin"]);
        assert_eq!(
            found.unwrap(),
            ["asset/motionne/a.bin < Pack/motionne/a.bin"]
        );
    }

    #[test]
    fn the_loaders_are_taken_out_of_their_downloads() {
        let found = look(&[
            ("openkh/Apps/OpenKH.Panacea.dll", ""),
            ("openkh/Apps/bass.dll", ""),
            ("openkh/Apps/OpenKh.Tools.exe", ""),
            ("openkh/Apps/obj/a.mdlx", ""),
        ]);
        let files = [
            "loader/DBGHELP.dll < openkh/Apps/OpenKH.Panacea.dll",
            "loader/dependencies/bass.dll < openkh/Apps/bass.dll",
        ];
        let files = files.map(str::to_owned).to_vec();
        assert_eq!(found.unwrap(), [("OpenKH Panacea".to_owned(), files)]);

        let found = look(&[("DBGHELP.dll", ""), ("LuaBackend.toml", "")]);
        let files = vec!["script-loader/LuaBackend.dll < DBGHELP.dll".to_owned()];
        assert_eq!(found.unwrap(), [("LuaBackend".to_owned(), files)]);
    }
}
