//! Where a mod is published. It can come from a shared file, so nothing in it is trusted.

use std::fmt;

const MAX_ADDRESS: usize = 2048;
const MAX_TEXT: usize = 255;
/// There is only one network, and its mods have no page outside GummiHub.
const NETWORK: &str = "https://gummihub.aruger.dev/";
/// The same limit as in the manifest of a mod.
const MAX_ID: usize = 64;

/// The address of a page or file. Always `https`, except for this same computer, which only
/// tests can reach.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct WebAddress(String);

impl WebAddress {
    pub fn parse(text: &str) -> Option<Self> {
        let text = text.trim();
        let allowed = |c: char| c.is_ascii_alphanumeric() || "-._~:/?#@!$&'()*+,;=%[]".contains(c);
        let (scheme, rest) = text.split_once("://")?;
        let end = rest.find(['/', '?', '#']).unwrap_or(rest.len());
        let (authority, _) = rest.split_at_checked(end)?;
        // Anything before "@" can make an address look like it belongs to someone else.
        if text.len() > MAX_ADDRESS || !text.chars().all(allowed) || authority.contains('@') {
            return None;
        }
        let (host, port) = authority.split_once(':').unwrap_or((authority, "443"));
        let named = host.contains('.') && host.split('.').all(is_label);
        let known_scheme = scheme.eq_ignore_ascii_case("https") || is_local(scheme, host);
        (named && port.parse::<u16>().is_ok() && known_scheme).then(|| {
            let (scheme, host) = (scheme.to_ascii_lowercase(), authority.to_ascii_lowercase());
            Self(format!(
                "{scheme}://{host}{}",
                rest.get(end..).unwrap_or("")
            ))
        })
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }

    pub fn host(&self) -> &str {
        let rest = self.0.split_once("://").map_or("", |(_, rest)| rest);
        rest.split(['/', '?', '#', ':']).next().unwrap_or("")
    }

    /// What follows the host, without the query.
    pub fn path(&self) -> &str {
        let rest = self.0.split_once("://").map_or("", |(_, rest)| rest);
        let path = rest.find('/').and_then(|start| rest.get(start..));
        path.unwrap_or("").split(['?', '#']).next().unwrap_or("")
    }

    pub fn is_secure(&self) -> bool {
        self.0.starts_with("https:")
    }
}

impl fmt::Display for WebAddress {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

fn is_local(scheme: &str, host: &str) -> bool {
    scheme.eq_ignore_ascii_case("http") && host == "127.0.0.1"
}

fn is_label(label: &str) -> bool {
    let inside = |byte: u8| byte.is_ascii_alphanumeric() || byte == b'-';
    (1..=63).contains(&label.len())
        && label.bytes().all(inside)
        && !label.starts_with('-')
        && !label.ends_with('-')
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Provider {
    /// The network of GummiHub, where a person has reviewed each file.
    Network,
    GitHub,
    /// A list of mods that someone publishes in the format of GummiHub.
    Catalog,
    /// Only their pages are opened. The person downloads the file.
    NexusMods,
    GameBanana,
}

impl Provider {
    pub const ALL: [Self; 5] = [
        Self::Network,
        Self::GitHub,
        Self::Catalog,
        Self::NexusMods,
        Self::GameBanana,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::Network => "gumminet",
            Self::GitHub => "github",
            Self::Catalog => "catalog",
            Self::NexusMods => "nexusmods",
            Self::GameBanana => "gamebanana",
        }
    }

    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|known| known.name() == name)
    }

    /// Whether GummiHub can download from it.
    pub fn offers_files(self) -> bool {
        matches!(self, Self::Network | Self::GitHub | Self::Catalog)
    }
}

/// The exact publication that a file comes from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Origin {
    provider: Provider,
    project: String,
    release: Option<Release>,
    page: WebAddress,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Release {
    /// What its author calls it.
    pub tag: String,
    pub file: String,
}

impl Origin {
    /// `project` identifies the mod for its provider: its code in the network, where the tag of a
    /// release is its number, "owner/repository" on GitHub, "address#id" in a catalogue, and the end of its address on a site. `page` only counts
    /// for a catalogue. The others have theirs, so nobody can give another in their name.
    pub fn new(
        provider: Provider,
        project: &str,
        release: Option<Release>,
        page: Option<&str>,
    ) -> Option<Self> {
        let is_text = |text: &str| {
            (1..=MAX_TEXT).contains(&text.chars().count())
                && !text.chars().any(|c| c.is_control() || "<>\"\\".contains(c))
        };
        if let Some(release) = &release
            && !(is_text(&release.tag) && is_text(&release.file))
        {
            return None;
        }
        let page = match provider {
            Provider::Network => {
                let is_letter = |b: u8| b.is_ascii_uppercase() || b.is_ascii_digit();
                let (first, second) = project.split_once('-')?;
                let half = |half: &str| half.len() == 4 && half.bytes().all(is_letter);
                let numbered = release.as_ref().is_none_or(|r| is_number(&r.tag));
                (half(first) && half(second) && numbered).then(|| NETWORK.to_owned())?
            }
            Provider::GitHub => {
                let (owner, name) = project.split_once('/')?;
                let is_name = |c: char| c.is_ascii_alphanumeric() || "-._".contains(c);
                let valid = is_label(owner)
                    && owner.len() <= 39
                    && (1..=100).contains(&name.len())
                    && name.chars().all(is_name)
                    && !matches!(name, "." | "..");
                valid.then(|| format!("https://github.com/{project}/releases"))?
            }
            Provider::Catalog => {
                let (catalog, id) = project.split_once('#')?;
                WebAddress::parse(catalog)?;
                let known =
                    |c: char| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '.' || c == '-';
                if !(1..=MAX_ID).contains(&id.len()) || !id.chars().all(known) {
                    return None;
                }
                page?.to_owned()
            }
            Provider::NexusMods => {
                let (game, id) = project.split_once("/mods/")?;
                let is_game = !game.is_empty() && game.bytes().all(|b| b.is_ascii_alphanumeric());
                (is_game && is_number(id))
                    .then(|| format!("https://www.nexusmods.com/{project}"))?
            }
            Provider::GameBanana => {
                let id = project.strip_prefix("mods/")?;
                is_number(id).then(|| format!("https://gamebanana.com/{project}"))?
            }
        };
        Some(Self {
            provider,
            project: project.to_owned(),
            release: release.filter(|_| provider.offers_files()),
            page: WebAddress::parse(&page)?,
        })
    }

    /// The page of a mod on a site that GummiHub only opens. Everything else in the address,
    /// which can identify the person, is left out.
    pub fn from_page(address: &WebAddress) -> Option<Self> {
        let host = address.host();
        let host = host.strip_prefix("www.").unwrap_or(host);
        let mut parts = address.path().split('/').filter(|part| !part.is_empty());
        let (first, second, third) = (parts.next()?, parts.next()?, parts.next());
        match (host, first, second, third) {
            // The address of the site can also start with "/games".
            ("nexusmods.com", "games", game, Some("mods")) => {
                let project = format!("{game}/mods/{}", parts.next()?);
                Self::new(Provider::NexusMods, &project, None, None)
            }
            ("nexusmods.com", game, "mods", Some(id)) => {
                let project = format!("{game}/mods/{id}");
                Self::new(Provider::NexusMods, &project, None, None)
            }
            ("gamebanana.com", "mods", id, _) => {
                Self::new(Provider::GameBanana, &format!("mods/{id}"), None, None)
            }
            _ => None,
        }
    }

    pub fn provider(&self) -> Provider {
        self.provider
    }

    pub fn project(&self) -> &str {
        &self.project
    }

    pub fn release(&self) -> Option<&Release> {
        self.release.as_ref()
    }

    pub fn page(&self) -> &WebAddress {
        &self.page
    }

    pub fn is_same_project(&self, provider: Provider, project: &str) -> bool {
        self.provider == provider
            && match provider {
                // GitHub does not tell upper from lower case.
                Provider::GitHub => self.project.eq_ignore_ascii_case(project),
                _ => self.project == project,
            }
    }
}

fn is_number(text: &str) -> bool {
    (1..=18).contains(&text.len()) && text.bytes().all(|byte| byte.is_ascii_digit())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_addresses_that_say_where_they_lead_are_accepted() {
        let good = "HTTPS://Example.com:8443/a%20b/c.zip?x=1#y";
        let address = WebAddress::parse(good).unwrap();
        assert_eq!(address.host(), "example.com");
        assert_eq!(address.path(), "/a%20b/c.zip");
        assert!(
            address
                .as_str()
                .starts_with("https://example.com:8443/a%20b")
        );
        assert!(
            !WebAddress::parse("http://127.0.0.1:80/")
                .unwrap()
                .is_secure()
        );

        for bad in [
            "http://example.com/a.zip",
            "ftp://example.com/a.zip",
            "file:///C:/Windows/win.ini",
            "https://github.com@evil.example/a.zip",
            "https://localhost/a.zip",
            "https://example.com:99999/",
            "https://exa mple.com/",
            "https://example.com/\"&calc",
            "https:///a.zip",
            "javascript:alert(1)",
            "example.com/a.zip",
        ] {
            assert_eq!(WebAddress::parse(bad), None, "{bad}");
        }
    }

    #[test]
    fn a_known_site_never_gets_the_page_of_another() {
        let release = || {
            Some(Release {
                tag: "v1".into(),
                file: "a.zip".into(),
            })
        };
        let evil = Some("https://evil.example/");
        let origin = Origin::new(Provider::GitHub, "a-b/c.d", release(), evil).unwrap();
        assert_eq!(
            origin.page().as_str(),
            "https://github.com/a-b/c.d/releases"
        );
        assert!(origin.is_same_project(Provider::GitHub, "A-B/C.D"));
        for bad in ["a", "a/", "/b", "a/../b", "a/b/c", "a b/c", "a/b?c"] {
            assert_eq!(
                Origin::new(Provider::GitHub, bad, release(), None),
                None,
                "{bad}"
            );
        }
        let numbered = |tag: &str| {
            let file = "a.zip".into();
            Some(Release {
                tag: tag.into(),
                file,
            })
        };
        let network = |code, tag| Origin::new(Provider::Network, code, numbered(tag), evil);
        assert_eq!(network("ABCD-2345", "3").unwrap().page().as_str(), NETWORK);
        assert_eq!(network("ABCD-2345", "v3"), None);
        assert_eq!(network("abcd2345", "3"), None);

        let catalog = "https://example.com/mods.json#autora.mod";
        assert!(Origin::new(Provider::Catalog, catalog, release(), evil).is_some());
        assert_eq!(
            Origin::new(Provider::Catalog, catalog, release(), None),
            None
        );

        let page = |text: &str| {
            let address = WebAddress::parse(text).unwrap();
            Origin::from_page(&address).map(|origin| origin.page().to_string())
        };
        let nexus = Some("https://www.nexusmods.com/kingdomhearts3/mods/12".to_owned());
        let path = "kingdomhearts3/mods/12?tab=files&user=7";
        assert_eq!(page(&format!("https://www.nexusmods.com/{path}")), nexus);
        assert_eq!(page(&format!("https://nexusmods.com/games/{path}")), nexus);
        let banana = Some("https://gamebanana.com/mods/34".to_owned());
        assert_eq!(page("https://gamebanana.com/mods/34"), banana);
        assert_eq!(page("https://nexusmods.com.evil.example/a/mods/1"), None);
        assert_eq!(page("https://www.nexusmods.com/a/mods/x"), None);
    }
}
