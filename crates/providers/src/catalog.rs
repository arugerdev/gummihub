//! A list of mods that anyone can publish as one file. Described in `docs/catalogo.md`.

use std::collections::BTreeSet;

use gummi_core::{Origin, Provider, Release as Published, WebAddress};
use serde::Deserialize;

use crate::github::Fetched;
use crate::listing::{Entry, File, Listing, Release, is_usable, parse_hash};
use crate::web::Web;
use crate::{ProviderError, Result};

const SCHEMA: u32 = 1;
pub const MAX_BYTES: u64 = 4 * 1024 * 1024;
const MAX_MODS: usize = 5000;
const MAX_VERSIONS: usize = 100;
const MAX_FILES: usize = 50;
const MAX_BUILDS: usize = 50;
const MAX_NAME: usize = 60;
const MAX_CATEGORY: usize = 30;
const MAX_SUMMARY: usize = 300;
/// The largest integer that every JSON reader keeps exact.
const MAX_SIZE: u64 = (1 << 53) - 1;

#[derive(Deserialize)]
struct Header {
    schema: u32,
}

#[derive(Deserialize)]
struct Document {
    game: String,
    name: String,
    mods: Vec<Item>,
}

#[derive(Deserialize)]
struct Item {
    id: String,
    name: String,
    author: String,
    #[serde(default)]
    summary: String,
    category: Option<String>,
    page: String,
    #[serde(default)]
    versions: Vec<Version>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Version {
    version: String,
    date: Option<String>,
    #[serde(default)]
    preview: bool,
    #[serde(default)]
    tested_on: Vec<String>,
    files: Vec<Listed>,
}

#[derive(Deserialize)]
struct Listed {
    name: String,
    address: String,
    size: u64,
    sha256: String,
}

pub fn fetch(web: &Web, address: &WebAddress, game: &str, etag: Option<&str>) -> Result<Fetched> {
    let answer = web.text(address, &[], etag, MAX_BYTES)?;
    let listing = answer
        .text
        .map(|text| parse(&text, address, game))
        .transpose()?;
    Ok(Fetched {
        listing,
        etag: answer.etag,
    })
}

/// Anyone can write one, so everything is checked. A mistake refuses the whole list: half a
/// list would look complete.
pub fn parse(text: &str, address: &WebAddress, game: &str) -> Result<Listing> {
    let text = text.trim_start_matches('\u{feff}');
    let not_a_catalog = |error: serde_json::Error| ProviderError::NotACatalog(error.to_string());
    let header: Header = serde_json::from_str(text).map_err(not_a_catalog)?;
    match header.schema {
        SCHEMA => {}
        0 => return Err(ProviderError::NotACatalog("schema 0 does not exist".into())),
        newer => return Err(ProviderError::NewerCatalog(newer)),
    }
    let document: Document = serde_json::from_str(text).map_err(not_a_catalog)?;
    if document.game != game {
        return Err(ProviderError::OtherGame(document.game));
    }
    check(is_line(&document.name, 1, MAX_NAME), "name")?;
    check(document.mods.len() <= MAX_MODS, "mods")?;
    let mut seen = BTreeSet::new();
    let mut entries = Vec::with_capacity(document.mods.len());
    for (index, item) in document.mods.into_iter().enumerate() {
        check(seen.insert(item.id.clone()), &format!("mods[{index}].id"))?;
        entries.push(entry(item, address, &format!("mods[{index}]"))?);
    }
    Ok(Listing {
        name: document.name,
        entries,
    })
}

fn entry(item: Item, catalog: &WebAddress, at: &str) -> Result<Entry> {
    let field = |name: &str| format!("{at}.{name}");
    check(is_line(&item.name, 1, MAX_NAME), &field("name"))?;
    check(is_line(&item.author, 1, MAX_NAME), &field("author"))?;
    check(is_line(&item.summary, 0, MAX_SUMMARY), &field("summary"))?;
    let category = item.category.as_deref();
    let valid = category.is_none_or(|category| is_line(category, 1, MAX_CATEGORY));
    check(valid, &field("category"))?;
    let page = WebAddress::parse(&item.page).filter(WebAddress::is_secure);
    check(page.is_some(), &field("page"))?;
    check(item.versions.len() <= MAX_VERSIONS, &field("versions"))?;

    let project = format!("{catalog}#{}", item.id);
    let known = Origin::new(Provider::Catalog, &project, None, Some(&item.page));
    check(known.is_some(), &field("id"))?;
    let mut tags = BTreeSet::new();
    let mut releases = Vec::with_capacity(item.versions.len());
    for (index, version) in item.versions.into_iter().enumerate() {
        let at = format!("{at}.versions[{index}]");
        check(
            tags.insert(version.version.clone()),
            &format!("{at}.version"),
        )?;
        releases.push(release(version, &project, &item.page, &at)?);
    }
    Ok(Entry {
        project,
        name: item.name,
        author: item.author,
        summary: item.summary,
        category: item.category,
        page: item.page,
        releases,
    })
}

fn release(version: Version, project: &str, page: &str, at: &str) -> Result<Release> {
    let field = |name: &str| format!("{at}.{name}");
    let date = version.date.as_deref();
    check(date.is_none_or(is_date), &field("date"))?;
    let is_build = |build: &String| {
        (1..=20).contains(&build.len()) && build.bytes().all(|byte| byte.is_ascii_digit())
    };
    let builds = &version.tested_on;
    let valid = builds.len() <= MAX_BUILDS && builds.iter().all(is_build);
    check(valid, &field("testedOn"))?;
    let count = version.files.len();
    check((1..=MAX_FILES).contains(&count), &field("files"))?;

    let mut names = BTreeSet::new();
    let mut files = Vec::with_capacity(count);
    for (index, file) in version.files.into_iter().enumerate() {
        let field = |name: &str| format!("{at}.files[{index}].{name}");
        let published = Published {
            tag: version.version.clone(),
            file: file.name.clone(),
        };
        let origin = Origin::new(Provider::Catalog, project, Some(published), Some(page));
        check(origin.is_some(), &format!("{at}.version"))?;
        let valid = is_usable(&file.name) && names.insert(file.name.to_lowercase());
        check(valid, &field("name"))?;
        let address = WebAddress::parse(&file.address);
        let address = address.ok_or_else(|| invalid(&field("address")))?;
        check((1..=MAX_SIZE).contains(&file.size), &field("size"))?;
        let sha256 = parse_hash(&file.sha256).ok_or_else(|| invalid(&field("sha256")))?;
        files.push(File {
            name: file.name,
            address,
            size: file.size,
            sha256: Some(sha256),
            downloads: None,
        });
    }
    Ok(Release {
        label: None,
        tag: version.version,
        date: version.date,
        preview: version.preview,
        tested_on: version.tested_on,
        files,
    })
}

fn invalid(field: &str) -> ProviderError {
    ProviderError::BadCatalog(field.to_owned())
}

fn check(valid: bool, field: &str) -> Result<()> {
    if valid { Ok(()) } else { Err(invalid(field)) }
}

fn is_line(text: &str, shortest: usize, longest: usize) -> bool {
    text.trim() == text
        && (shortest..=longest).contains(&text.chars().count())
        && !text.chars().any(char::is_control)
}

/// "2026-12-25". It is only shown.
fn is_date(text: &str) -> bool {
    let bytes = text.as_bytes();
    let pattern = b"0000-00-00";
    bytes.len() == pattern.len()
        && bytes.iter().zip(pattern).all(|(byte, model)| match model {
            b'0' => byte.is_ascii_digit(),
            _ => byte == model,
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = include_str!("../../../docs/schemas/ejemplo-catalogo.json");

    #[test]
    fn a_list_from_anyone_is_checked_whole() {
        let address = WebAddress::parse("https://example.com/mods.json").unwrap();
        let parse = |text: &str| parse(text, &address, "kh3");
        let listing = parse(EXAMPLE).unwrap();
        let [first, second] = listing.entries.as_slice() else {
            panic!("the example has two mods");
        };
        assert_eq!(
            first.project,
            "https://example.com/mods.json#autora.espada-dorada"
        );
        assert_eq!(first.releases[0].files[0].name, "espada-dorada-1.2.0.zip");
        assert!(second.releases.is_empty());
        let kept = serde_json::to_string(&listing).unwrap();
        assert_eq!(serde_json::from_str::<Listing>(&kept).unwrap(), listing);

        for (from, to) in [
            ("\"autora.espada-dorada\"", "\"../x\""),
            (
                "https://example.com/espada-dorada\"",
                "http://example.com/\"",
            ),
            ("espada-dorada-1.2.0.zip\",", "a.exe\","),
            (
                "https://example.com/files/espada-dorada-1.2.0.zip",
                "file:///C:/x.zip",
            ),
            ("\"sha256\": \"", "\"sha256\": \"x"),
            ("\"2026-12-01\"", "\"ayer\""),
            ("\"1.1.0\"", "\"1.2.0\""),
            ("\"kh3\"", "\"kh2\""),
            ("\"schema\": 1", "\"schema\": 2"),
        ] {
            let changed = EXAMPLE.replacen(from, to, 1);
            assert_ne!(changed, EXAMPLE, "{from}");
            assert!(parse(&changed).is_err(), "{from} -> {to}");
        }
    }
}
