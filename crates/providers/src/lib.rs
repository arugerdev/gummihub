//! Where mods can be got from, and the queue that downloads them. Nothing here connects unless
//! the user asks for something that needs it. Described in `docs/descargas.md`.

mod catalog;
mod community;
mod github;
mod listing;
mod queue;
mod transfer;
mod web;

use gummi_core::{Origin, Provider, WebAddress};

pub use catalog::MAX_BYTES as MAX_CATALOG_BYTES;
pub use community::{Community, CommunityError};
pub use github::{Fetched, Project};
pub use listing::{Entry, File, Listing, Release};
pub use queue::{Downloads, Item, QueueError, Stage, web_reason};
pub use web::{Reach, Web, WebError};

#[derive(Debug, thiserror::Error)]
pub enum ProviderError {
    #[error(transparent)]
    Web(#[from] WebError),
    #[error("it is not a catalogue: {0}")]
    NotACatalog(String),
    #[error("the catalogue uses schema {0}, which this version does not know")]
    NewerCatalog(u32),
    #[error("the catalogue is for another game: {0}")]
    OtherGame(String),
    #[error("the value of \"{0}\" is not valid")]
    BadCatalog(String),
    #[error("that release or file is no longer published")]
    Gone,
    #[error("it is not an address that GummiHub knows")]
    UnknownLink,
}

pub type Result<T> = std::result::Result<T, ProviderError>;

/// Who answers. Tests put another in the place of GitHub.
#[derive(Debug, Clone)]
pub struct Services {
    pub reach: Reach,
    pub github: String,
    /// Identifies the game in the catalogues.
    pub game: &'static str,
}

impl Services {
    pub fn new(game: &'static str) -> Self {
        Self {
            reach: Reach::Internet,
            github: "https://api.github.com".into(),
            game,
        }
    }

    pub fn web(&self) -> Web {
        Web::new(self.reach)
    }

    fn github(&self, path: &str) -> Result<WebAddress> {
        let address = WebAddress::parse(&format!("{}{path}", self.github));
        address.ok_or(ProviderError::UnknownLink)
    }

    /// Asks a source what it has. `known` is what it had, and its etag.
    pub fn fetch(
        &self,
        web: &Web,
        provider: Provider,
        project: &str,
        known: Option<(&Listing, &str)>,
    ) -> Result<Fetched> {
        match provider {
            Provider::GitHub => github::fetch(self, web, project, known),
            Provider::Catalog => {
                let address = WebAddress::parse(project).ok_or(ProviderError::UnknownLink)?;
                catalog::fetch(web, &address, self.game, known.map(|(_, etag)| etag))
            }
            // The network is asked through `Community`.
            Provider::Network | Provider::NexusMods | Provider::GameBanana => {
                Err(ProviderError::UnknownLink)
            }
        }
    }

    pub fn search(&self, web: &Web, words: &str) -> Result<Vec<Project>> {
        github::search(self, web, words)
    }

    /// The file that someone says that a mod came from.
    pub fn find(&self, web: &Web, origin: &Origin) -> Result<File> {
        let release = origin.release().ok_or(ProviderError::Gone)?;
        match origin.provider() {
            Provider::GitHub => {
                github::file(self, web, origin.project(), &release.tag, &release.file)
            }
            Provider::Catalog => {
                let (address, _) = origin.project().split_once('#').unwrap_or_default();
                let address = WebAddress::parse(address).ok_or(ProviderError::UnknownLink)?;
                let listing = catalog::fetch(web, &address, self.game, None)?.listing;
                let mut entries = listing.into_iter().flat_map(|listing| listing.entries);
                let entry = entries.find(|entry| entry.project == origin.project());
                let mut releases = entry.into_iter().flat_map(|entry| entry.releases);
                let found = releases.find(|known| known.tag == release.tag);
                let mut files = found.into_iter().flat_map(|found| found.files);
                files
                    .find(|file| file.name == release.file)
                    .ok_or(ProviderError::Gone)
            }
            Provider::Network | Provider::NexusMods | Provider::GameBanana => {
                Err(ProviderError::Gone)
            }
        }
    }
}

/// What an address that someone pastes leads to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Link {
    /// A source to follow.
    Source { provider: Provider, project: String },
    /// A mod whose file the person has to download.
    Page(Origin),
}

impl Link {
    pub fn parse(text: &str) -> Result<Self> {
        let text = text.trim();
        let full = if text.contains("://") {
            text.to_owned()
        } else {
            format!("https://{text}")
        };
        let address = WebAddress::parse(&full).ok_or(ProviderError::UnknownLink)?;
        if let Some(origin) = Origin::from_page(&address) {
            return Ok(Self::Page(origin));
        }
        if matches!(address.host(), "github.com" | "www.github.com") {
            let mut parts = address.path().split('/').filter(|part| !part.is_empty());
            let (owner, name) = (parts.next(), parts.next());
            let name = name.map(|name| name.strip_suffix(".git").unwrap_or(name));
            let project = format!("{}/{}", owner.unwrap_or(""), name.unwrap_or(""));
            return Origin::new(Provider::GitHub, &project, None, None)
                .map(|_| Self::Source {
                    provider: Provider::GitHub,
                    project,
                })
                .ok_or(ProviderError::UnknownLink);
        }
        if address.path().to_ascii_lowercase().ends_with(".json") {
            // What follows would not reach the server, and "#" separates the mods.
            let whole = address.as_str().split('#').next().unwrap_or_default();
            return Ok(Self::Source {
                provider: Provider::Catalog,
                project: whole.to_owned(),
            });
        }
        Err(ProviderError::UnknownLink)
    }
}
