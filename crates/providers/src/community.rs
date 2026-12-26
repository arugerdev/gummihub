//! The client of a community server. Which one is chosen by the person.

use std::fs::{self, File};
use std::io;
use std::path::Path;

use gummi_community::{
    Access, Call, CloudChange, CloudItem, CloudLine, MAX_IMAGE_BYTES, ModFile, Refusal, Refused,
    Release, Reply, Sent, Session, Submission, Upload,
};
use gummi_contents::hex;
use gummi_core::WebAddress;
use gummi_storage::write_new;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};

use crate::listing::{self, Entry, File as Published, parse_hash};
use crate::web::{Reach, Response, Web, WebError, whole};

const MAX_ANSWER: u64 = 4 * 1024 * 1024;

#[derive(Debug, thiserror::Error)]
pub enum CommunityError {
    #[error(transparent)]
    Web(#[from] WebError),
    #[error("the server refused: {0:?}")]
    Refused(Refusal),
    #[error("it is not a community server")]
    NotACommunity,
    #[error("the answer is not what was expected: {0}")]
    Unexpected(String),
    #[error("the file did not arrive: {0}")]
    NotReceived(u16),
    #[error("it is not the file that was announced")]
    Altered,
    #[error(transparent)]
    Disk(io::Error),
}

type Result<T> = std::result::Result<T, CommunityError>;

pub struct Community {
    web: Web,
    address: WebAddress,
}

#[derive(Deserialize)]
struct About {
    service: String,
    name: String,
}

impl Community {
    /// `None` if it cannot be the address of a server.
    pub fn at(text: &str) -> Option<Self> {
        let text = text.trim().trim_end_matches('/');
        let full = if text.contains("://") {
            text.to_owned()
        } else {
            format!("https://{text}")
        };
        let address = WebAddress::parse(&full)?;
        if address.as_str().contains(['?', '#']) {
            return None;
        }
        // One of this same computer is for whoever develops or tries a server.
        let reach = if address.is_secure() {
            Reach::Internet
        } else {
            Reach::ThisComputer
        };
        Some(Self {
            web: Web::new(reach),
            address,
        })
    }

    pub fn address(&self) -> &str {
        self.address.as_str()
    }

    /// What its owner calls it.
    pub fn name(&self) -> Result<String> {
        let response = self.talk("", None, None, MAX_ANSWER)?;
        let about: Option<About> = serde_json::from_slice(&response.bytes).ok();
        match about {
            Some(about) if about.service == "gumminet" => Ok(about
                .name
                .chars()
                .filter(|c| !c.is_control())
                .take(60)
                .collect()),
            _ => Err(CommunityError::NotACommunity),
        }
    }

    pub fn access(&self, access: &Access, token: Option<&str>) -> Result<Option<Session>> {
        self.send("/account", access, token)
    }

    pub fn call(&self, call: &Call, token: Option<&str>) -> Result<Reply> {
        self.send("/call", call, token)
    }

    /// The last version of a mod, or the one with that number.
    pub fn release(&self, code: &str, number: Option<i64>) -> Result<Release> {
        let call = Call::Release {
            code: code.to_owned(),
            number,
        };
        match self.call(&call, None)? {
            Reply::Release(release) if release.code == code => Ok(*release),
            _ => Err(CommunityError::Unexpected("it is not that mod".into())),
        }
    }

    /// The last version of each mod, as any other source.
    pub fn releases(&self) -> Result<Vec<Entry>> {
        match self.call(&Call::Releases, None)? {
            Reply::Releases(releases) => Ok(releases.iter().map(|r| self.entry(r)).collect()),
            _ => Err(CommunityError::Unexpected("they are not mods".into())),
        }
    }

    fn entry(&self, release: &Release) -> Entry {
        Entry {
            project: release.code.clone(),
            name: release.title.clone(),
            author: release.author.clone(),
            summary: String::new(),
            category: None,
            page: self.address.to_string(),
            releases: vec![listing::Release {
                tag: release.number.to_string(),
                label: Some(release.label.clone()),
                date: None,
                preview: false,
                tested_on: Vec::new(),
                files: self.published(release).into_iter().collect(),
            }],
        }
    }

    /// Its file, to be downloaded. `None` if it is only a link, or if it could not be checked.
    pub fn published(&self, release: &Release) -> Option<Published> {
        let file = release.file.as_ref()?;
        Some(Published {
            name: file.name.clone(),
            address: self.within(&format!("/files/{}", release.version)).ok()?,
            size: file.size,
            sha256: Some(parse_hash(&file.sha256)?),
            downloads: None,
        })
    }

    pub fn publish(&self, submission: &Submission, token: &str) -> Result<Sent> {
        self.send("/publish", submission, Some(token))
    }

    /// Sends the file of what was just published, and waits until it is checked.
    pub fn upload(&self, upload: &Upload, path: &Path, token: &str) -> Result<()> {
        let file = File::open(path).map_err(CommunityError::Disk)?;
        let own = self.within(&format!("/files/{}", upload.version))?;
        match &upload.address {
            Some(address) => {
                // It already says who it is from. The session is not for whoever keeps it.
                let address = WebAddress::parse(address).ok_or(WebError::Forbidden)?;
                let response = self.web.put(&address, None, &file, MAX_ANSWER)?;
                if !(200..300).contains(&response.status) {
                    return Err(CommunityError::NotReceived(response.status));
                }
            }
            None => {
                accept(self.web.put(&own, Some(token), &file, MAX_ANSWER)?)?;
            }
        }
        accept(self.web.order(&own, token, MAX_ANSWER)?)?;
        Ok(())
    }

    /// Leaves the file of a version in `to`, which cannot exist, only if it is `wanted`.
    pub fn file(
        &self,
        version: i64,
        wanted: &ModFile,
        token: Option<&str>,
        to: &Path,
    ) -> Result<()> {
        let own = self.within(&format!("/files/{version}"))?;
        let mut response = self.web.own_file(&own, token)?;
        if response.status() == 307 {
            let place = whole(&mut response, MAX_ANSWER)?.moved;
            let place = place.and_then(|place| WebAddress::parse(&place));
            response = self
                .web
                .own_file(&place.ok_or(WebError::Forbidden)?, None)?;
        }
        if response.status() != 200 {
            accept(whole(&mut response, MAX_ANSWER)?)?;
            return Err(CommunityError::Unexpected("there is no file".into()));
        }
        let mut body = response.body_mut().as_reader();
        let written = write_new(&mut body, to, wanted.size);
        let same = written.as_ref().is_ok_and(|content| {
            content.size == wanted.size && hex(&content.sha256) == wanted.sha256.to_lowercase()
        });
        if same {
            return Ok(());
        }
        let _ = fs::remove_file(to);
        Err(match written {
            Err(error) if error.get_ref().is_some() => WebError::from(error).into(),
            Err(error) => CommunityError::Disk(error),
            Ok(_) => CommunityError::Altered,
        })
    }

    pub fn save(&self, change: &CloudChange, token: &str) -> Result<CloudLine> {
        self.send("/cloud", change, Some(token))
    }

    pub fn saved(&self, id: &str, token: &str) -> Result<CloudItem> {
        let response = self.talk(&format!("/cloud/{id}"), Some(token), None, MAX_ANSWER)?;
        read(&accept(response)?)
    }

    pub fn pack(&self, code: &str) -> Result<String> {
        let response = self.talk(&format!("/packs/{code}"), None, None, MAX_ANSWER)?;
        String::from_utf8(accept(response)?)
            .map_err(|error| CommunityError::Unexpected(error.to_string()))
    }

    pub fn image(&self, id: i64, token: Option<&str>) -> Result<Vec<u8>> {
        let limit = MAX_IMAGE_BYTES as u64;
        let response = self.talk(&format!("/images/{id}"), token, None, limit)?;
        // The server says where it is. Who asks is not told there.
        let Some(place) = response.moved else {
            return accept(response);
        };
        let place = WebAddress::parse(&place).ok_or(WebError::Forbidden)?;
        accept(self.web.talk(&place, None, None, limit)?)
    }

    fn send<T: DeserializeOwned>(
        &self,
        path: &str,
        body: &impl Serialize,
        token: Option<&str>,
    ) -> Result<T> {
        let body = serde_json::to_string(body).map_err(unexpected)?;
        read(&accept(self.talk(path, token, Some(&body), MAX_ANSWER)?)?)
    }

    fn talk(
        &self,
        path: &str,
        token: Option<&str>,
        body: Option<&str>,
        limit: u64,
    ) -> Result<Response> {
        Ok(self.web.talk(&self.within(path)?, token, body, limit)?)
    }

    fn within(&self, path: &str) -> Result<WebAddress> {
        WebAddress::parse(&format!("{}/v1{path}", self.address))
            .ok_or(CommunityError::NotACommunity)
    }
}

fn unexpected(error: serde_json::Error) -> CommunityError {
    CommunityError::Unexpected(error.to_string())
}

fn read<T: DeserializeOwned>(bytes: &[u8]) -> Result<T> {
    serde_json::from_slice(bytes).map_err(unexpected)
}

fn accept(response: Response) -> Result<Vec<u8>> {
    if (200..300).contains(&response.status) {
        return Ok(response.bytes);
    }
    let refused = serde_json::from_slice::<Refused>(&response.bytes);
    Err(match refused {
        Ok(refused) => CommunityError::Refused(refused.refusal),
        Err(_) => CommunityError::Web(WebError::Status(response.status)),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_server_is_only_reached_with_encryption_or_in_this_computer() {
        let address = |text: &str| Community::at(text).map(|server| server.address().to_owned());
        assert_eq!(
            address(" Gummi.example.com/ ").as_deref(),
            Some("https://gummi.example.com")
        );
        assert_eq!(
            address("http://127.0.0.1:8790").as_deref(),
            Some("http://127.0.0.1:8790")
        );
        for other in [
            "",
            "http://gummi.example.com",
            "http://192.168.1.4",
            "https://someone@example.com",
            "https://example.com/?a=1",
            "file:///c:/x",
        ] {
            assert_eq!(address(other), None, "{other}");
        }
    }
}
