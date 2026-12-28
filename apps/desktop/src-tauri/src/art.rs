//! The official pictures of the games. They are read each time from what this computer already
//! has, Steam's own library and the installed game, and never copied or distributed.

use std::path::{Path, PathBuf};

use gummi_core::Game;
use gummi_games::{adapter, steam};
use gummi_library::Originals;
use gummi_storage::SettingsStore;
use tauri::State;
use tauri::ipc::Response;

use crate::SettingsFile;
use crate::appearance::read_picture;
use crate::mods::{Outcome, in_background};

/// Those of "HD 1.5+2.5 ReMIX", which has what its own menu shows in this package.
const REMIX: [Game; 4] = [
    Game::KingdomHearts1,
    Game::ReChainOfMemories,
    Game::KingdomHearts2,
    Game::BirthBySleep,
];
const MENU: &str = r"Image\Mare.hed";
const MENU_LOGOS: &str = "replace/launcher_l2d/title_launcher_other.png";
/// How opaque the panel under the logos is.
const PANEL: u8 = 66;
/// The part of each picture with a pattern, above the logo of the collection.
const PATTERN: Area = Area(750, 44, 515, 290);

/// Left, top, width and height.
#[derive(Clone, Copy)]
struct Area(usize, usize, usize, usize);

struct Pixels {
    width: usize,
    height: usize,
    /// Red, green, blue and opacity.
    bytes: Vec<u8>,
}

/// `kind` is "hero" or "logo" and `name` a game, or "cover" and one of the covers. Empty if this
/// computer does not have it.
#[tauri::command]
pub async fn load_artwork(
    file: State<'_, SettingsFile>,
    kind: String,
    name: String,
) -> Outcome<Response> {
    let settings = file.0.clone();
    in_background(move || {
        let found = match kind.as_str() {
            "hero" => Game::from_id(&name).and_then(|game| of_steam(game, "library_hero.jpg")),
            "logo" => Game::from_id(&name).and_then(|game| logo(&settings, game)),
            "cover" => cover(&settings, &name),
            _ => None,
        };
        Ok(Response::new(found.unwrap_or_default()))
    })
    .await
}

fn of_steam(game: Game, name: &str) -> Option<Vec<u8>> {
    let path = adapter(game)
        .steam()
        .artwork(&steam::locate_client()?, name)?;
    read_picture(&path).ok()
}

/// Its own, or that of the collection in which Steam sells it.
fn logo(settings: &Path, game: Game) -> Option<Vec<u8>> {
    let area = match game {
        Game::KingdomHearts1 => Some(Area(56, 1310, 193, 131)),
        Game::ReChainOfMemories => Some(Area(734, 1308, 196, 130)),
        Game::KingdomHearts2 => Some(Area(53, 1496, 201, 135)),
        Game::BirthBySleep => Some(Area(744, 1496, 194, 130)),
        _ => None,
    };
    let own = area.and_then(|area| {
        let sheet = from_png(&in_menu(settings, MENU_LOGOS)?)?;
        let mut logo = cut(&sheet, area)?;
        for pixel in logo.bytes.as_chunks_mut::<4>().0 {
            let above = u32::from(pixel[3].saturating_sub(PANEL));
            pixel[3] = (above * 255 / u32::from(u8::MAX - PANEL)) as u8;
        }
        to_png(&logo)
    });
    own.or_else(|| of_steam(game, "logo.png"))
}

/// A picture for a profile, with the shape that they are shown in.
fn cover(settings: &Path, name: &str) -> Option<Vec<u8>> {
    let (picture, is_pattern) = match name.strip_suffix("-pattern") {
        Some(picture) => (picture, true),
        None => (name, false),
    };
    let top = match picture {
        "kh3" => return of_steam(Game::KingdomHearts3, "library_hero.jpg"),
        "remix" => return of_steam(Game::KingdomHearts2, "library_hero.jpg"),
        "prologue" => return of_steam(Game::DreamDropDistance, "library_hero.jpg"),
        // Where the faces are.
        "khfm" => 110,
        "recom" => 130,
        "days" => 290,
        "kh2" => 215,
        "bbs" => 90,
        "recoded" => 120,
        _ => return None,
    };
    let whole = from_tim2(&in_menu(
        settings,
        &format!("uk/tim2/title/title_{picture}.tm2"),
    )?)?;
    let area = if is_pattern {
        PATTERN
    } else {
        Area(14, top, 684, 385)
    };
    to_png(&cut(&whole, area)?)
}

/// A file of the menu of the collection, from where any of its games is installed.
fn in_menu(settings: &Path, name: &str) -> Option<Vec<u8>> {
    let client = steam::locate_client();
    let index = REMIX.into_iter().find_map(|game| {
        let chosen = SettingsStore::open(settings)
            .and_then(|store| store.load_for(game))
            .ok()
            .and_then(|settings| settings.game_folder);
        let found = adapter(game)
            .steam()
            .detect(client.as_deref(), chosen.as_deref());
        let index: PathBuf = found.folder?.join(MENU);
        index.is_file().then_some(index)
    })?;
    Originals::new(vec![index]).find(name).ok()?
}

fn cut(from: &Pixels, Area(left, top, width, height): Area) -> Option<Pixels> {
    if left + width > from.width {
        return None;
    }
    let mut bytes = Vec::with_capacity(width * height * 4);
    for row in top..top + height {
        let start = (row * from.width + left) * 4;
        bytes.extend_from_slice(from.bytes.get(start..start + width * 4)?);
    }
    Some(Pixels {
        width,
        height,
        bytes,
    })
}

/// The format of the pictures of the PlayStation 2: here, always one with all its colours.
fn from_tim2(file: &[u8]) -> Option<Pixels> {
    const FILE_HEADER: usize = 16;
    const ALL_COLOURS: u8 = 3;
    let picture = file.strip_prefix(b"TIM2")?.get(FILE_HEADER - 4..)?;
    let number = |at: usize| {
        Some(usize::from(u16::from_le_bytes(
            *picture.get(at..)?.first_chunk()?,
        )))
    };
    let (header, width, height) = (number(12)?, number(20)?, number(22)?);
    if *picture.get(19)? != ALL_COLOURS {
        return None;
    }
    let bytes = picture.get(header..header + width * height * 4)?.to_vec();
    Some(Pixels {
        width,
        height,
        bytes,
    })
}

fn from_png(file: &[u8]) -> Option<Pixels> {
    let mut reader = png::Decoder::new(std::io::Cursor::new(file))
        .read_info()
        .ok()?;
    let mut bytes = vec![0; reader.output_buffer_size()?];
    let info = reader.next_frame(&mut bytes).ok()?;
    let as_expected =
        (info.color_type, info.bit_depth) == (png::ColorType::Rgba, png::BitDepth::Eight);
    as_expected.then_some(Pixels {
        width: info.width as usize,
        height: info.height as usize,
        bytes,
    })
}

fn to_png(pixels: &Pixels) -> Option<Vec<u8>> {
    let mut file = Vec::new();
    let size = (
        u32::try_from(pixels.width).ok()?,
        u32::try_from(pixels.height).ok()?,
    );
    let mut encoder = png::Encoder::new(&mut file, size.0, size.1);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    encoder.set_compression(png::Compression::Fast);
    let mut writer = encoder.write_header().ok()?;
    writer.write_image_data(&pixels.bytes).ok()?;
    writer.finish().ok()?;
    Some(file)
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    #[test]
    fn a_part_of_a_picture_of_the_game_can_be_shown() {
        let mut file = b"TIM2\x04\0\x01\0\0\0\0\0\0\0\0\0".to_vec();
        let mut header = [0; 48];
        (header[12], header[19], header[20], header[22]) = (48, 3, 4, 2);
        file.extend(header);
        file.extend((0..4 * 2).flat_map(|pixel| [pixel, 0, 0, 255]));

        let whole = from_tim2(&file).unwrap();
        let part = cut(&whole, Area(2, 1, 2, 1)).unwrap();
        let shown = from_png(&to_png(&part).unwrap()).unwrap();
        assert_eq!((shown.width, shown.height), (2, 1));
        assert_eq!(shown.bytes, [6, 0, 0, 255, 7, 0, 0, 255]);

        assert!(cut(&whole, Area(3, 0, 2, 1)).is_none());
        assert!(cut(&whole, Area(0, 1, 4, 2)).is_none());
        assert!(from_tim2(&file[..file.len() - 1]).is_none());
    }
}
