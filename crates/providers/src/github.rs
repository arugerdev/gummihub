//! Releases of GitHub, with its official API and without an account.

use gummi_core::WebAddress;
use serde::Deserialize;

use crate::listing::{Entry, File, Listing, Release, is_usable, parse_hash};
use crate::web::{Web, WebError};
use crate::{ProviderError, Result, Services};

const HEADERS: [(&str, &str); 2] = [
    ("accept", "application/vnd.github+json"),
    ("x-github-api-version", "2026-03-10"),
];
/// A project with many files needs several megabytes.
const MAX_ANSWER: u64 = 16 * 1024 * 1024;
const RELEASES: u32 = 20;
const RESULTS: u32 = 20;
/// Only projects that name the game are of interest.
const ABOUT: &str = "kingdom hearts 3";

#[derive(Deserialize)]
struct Repository {
    full_name: String,
    name: String,
    description: Option<String>,
    owner: Owner,
}

#[derive(Deserialize)]
struct Owner {
    login: String,
}

#[derive(Deserialize)]
struct Found {
    items: Vec<Repository>,
}

#[derive(Deserialize)]
struct GitHubRelease {
    tag_name: String,
    prerelease: bool,
    #[serde(default)]
    draft: bool,
    published_at: Option<String>,
    assets: Vec<Asset>,
}

#[derive(Deserialize)]
struct Asset {
    name: String,
    size: u64,
    state: String,
    /// Not in the files from before June 2025.
    digest: Option<String>,
    download_count: Option<u64>,
    browser_download_url: String,
}

/// A project that a search found. It may have nothing to download.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Project {
    pub project: String,
    pub name: String,
    pub author: String,
    pub summary: String,
}

pub struct Fetched {
    /// `None` if nothing has changed.
    pub listing: Option<Listing>,
    pub etag: Option<String>,
}

pub fn fetch(
    services: &Services,
    web: &Web,
    project: &str,
    known: Option<(&Listing, &str)>,
) -> Result<Fetched> {
    let address = services.github(&format!("/repos/{project}/releases?per_page={RELEASES}"))?;
    let etag = known.map(|(_, etag)| etag);
    let answer = web.text(&address, &HEADERS, etag, MAX_ANSWER)?;
    let Some(text) = answer.text else {
        return Ok(Fetched {
            listing: None,
            etag: answer.etag,
        });
    };
    let releases: Vec<GitHubRelease> = parse(&text)?;
    // The name and description almost never change, and each request counts.
    let entry = match known.and_then(|(listing, _)| listing.entries.first()) {
        Some(entry) => entry.clone(),
        None => {
            let address = services.github(&format!("/repos/{project}"))?;
            let text = web.text(&address, &HEADERS, None, MAX_ANSWER)?.text;
            let found: Repository = parse(&text.unwrap_or_default())?;
            Entry {
                page: format!("https://github.com/{}/releases", found.full_name),
                project: found.full_name,
                name: short(&found.name, 60),
                author: short(&found.owner.login, 60),
                summary: short(&found.description.unwrap_or_default(), 300),
                category: None,
                releases: Vec::new(),
            }
        }
    };
    let releases = releases.into_iter().filter(|release| !release.draft);
    let listing = Listing {
        name: entry.name.clone(),
        entries: vec![Entry {
            releases: releases.map(convert).collect(),
            ..entry
        }],
    };
    Ok(Fetched {
        listing: Some(listing),
        etag: answer.etag,
    })
}

/// The projects about the game that have these words.
pub fn search(services: &Services, web: &Web, words: &str) -> Result<Vec<Project>> {
    // Signs have a meaning for the search of GitHub.
    let clean: String = words
        .chars()
        .map(|c| if c.is_alphanumeric() { c } else { ' ' })
        .collect();
    let query = format!("{clean} {ABOUT} in:name,description,topics fork:false archived:false");
    let query: Vec<_> = query.split_whitespace().map(encode).collect();
    let query = query.join("+");
    let address = services.github(&format!(
        "/search/repositories?q={query}&per_page={RESULTS}"
    ))?;
    let text = web.text(&address, &HEADERS, None, MAX_ANSWER)?.text;
    let found: Found = parse(&text.unwrap_or_default())?;
    let projects = found.items.into_iter().map(|item| Project {
        project: item.full_name,
        name: short(&item.name, 60),
        author: short(&item.owner.login, 60),
        summary: short(&item.description.unwrap_or_default(), 300),
    });
    Ok(projects.collect())
}

/// One exact file, which may no longer be among the newest.
pub fn file(services: &Services, web: &Web, project: &str, tag: &str, name: &str) -> Result<File> {
    let tag = encode(tag);
    let address = services.github(&format!("/repos/{project}/releases/tags/{tag}"))?;
    let text = web.text(&address, &HEADERS, None, MAX_ANSWER)?.text;
    let release: GitHubRelease = parse(&text.unwrap_or_default())?;
    let mut files = convert(release).files.into_iter();
    files
        .find(|file| file.name == name)
        .ok_or(ProviderError::Gone)
}

fn convert(release: GitHubRelease) -> Release {
    let usable = release
        .assets
        .into_iter()
        .filter(|asset| asset.state == "uploaded" && is_usable(&asset.name));
    let files = usable.filter_map(|asset| {
        let digest = asset.digest.as_deref();
        Some(File {
            address: WebAddress::parse(&asset.browser_download_url)?,
            size: asset.size,
            downloads: asset.download_count,
            sha256: digest.and_then(|digest| parse_hash(digest.strip_prefix("sha256:")?)),
            name: asset.name,
        })
    });
    Release {
        label: None,
        files: files.collect(),
        date: release
            .published_at
            .and_then(|date| date.get(..10).map(str::to_owned)),
        tag: release.tag_name,
        preview: release.prerelease,
        tested_on: Vec::new(),
    }
}

fn parse<'a, T: Deserialize<'a>>(text: &'a str) -> Result<T> {
    serde_json::from_str(text).map_err(|error| WebError::Unexpected(error.to_string()).into())
}

fn encode(text: &str) -> String {
    let plain = |byte: &u8| byte.is_ascii_alphanumeric() || b"-._~:,".contains(byte);
    text.bytes()
        .map(|byte| {
            if plain(&byte) {
                char::from(byte).to_string()
            } else {
                format!("%{byte:02X}")
            }
        })
        .collect()
}

/// A single line of a limited length.
fn short(text: &str, limit: usize) -> String {
    let clean: Vec<_> = text.split_whitespace().collect();
    let clean = clean.join(" ");
    let clean: String = clean.chars().filter(|c| !c.is_control()).collect();
    if clean.chars().count() <= limit {
        return clean;
    }
    clean.chars().take(limit - 1).chain(['…']).collect()
}
