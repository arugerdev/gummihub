//! Where the files are: a folder, or a bucket of any service that speaks as S3 does.

use std::fs::{self, File};
use std::io::{self, ErrorKind, Read, Write};
use std::path::{Path, PathBuf};
use std::time::Duration;

use gummi_core::Content;
use rusty_s3::actions::{CreateMultipartUpload, ListObjectsV2};
use rusty_s3::{Bucket, Credentials, S3Action, UrlStyle};
use sha2::{Digest, Sha256};
use ureq::{Agent, SendBody};

use crate::community::{Outcome, Trouble, other};

/// What this server uses at once, not what whoever gets an address does.
const OURS: Duration = Duration::from_secs(120);
/// The address of a picture stops working soon, also for whoever it was passed on to.
const THEIRS: Duration = Duration::from_secs(300);
/// To begin sending a file. It can take longer to arrive.
const SENDING: Duration = Duration::from_secs(900);
const MAX_FILE: u64 = 1 << 30;
/// A larger file goes in parts: there can be someone in between who does not take it whole, as
/// Cloudflare over 100 MB.
const PART: u64 = 64 << 20;
/// What is looked at of an answer that confirms a file.
const MAX_WORDS: u64 = 1 << 20;

pub enum Store {
    Folder(PathBuf),
    Bucket(Box<Remote>),
    /// The mods that have been checked are somewhere else than the rest.
    Apart {
        own: Box<Store>,
        mods: Box<Store>,
    },
}

pub struct Remote {
    bucket: Bucket,
    credentials: Credentials,
    agent: Agent,
}

/// How a file is given to whoever can have it.
pub enum Given {
    Bytes(Vec<u8>),
    /// To ask for it there, without passing through this server.
    At(String),
}

impl Store {
    pub fn bucket(
        endpoint: &str,
        region: &str,
        name: &str,
        key: &str,
        secret: &str,
    ) -> Outcome<Self> {
        let endpoint: url::Url = endpoint.parse().map_err(other)?;
        let here = matches!(endpoint.host_str(), Some("127.0.0.1" | "localhost"));
        if endpoint.scheme() != "https" && !here {
            return Err(other("the store has to be reached with https"));
        }
        let bucket = Bucket::new(endpoint, UrlStyle::Path, name.to_owned(), region.to_owned())
            .map_err(other)?;
        let config = Agent::config_builder()
            .max_redirects(0)
            .http_status_as_error(false)
            .timeout_connect(Some(Duration::from_secs(10)))
            .timeout_global(Some(OURS))
            .build();
        Ok(Self::Bucket(Box::new(Remote {
            bucket,
            credentials: Credentials::new(key, secret),
            agent: config.into(),
        })))
    }

    fn of<'a>(own: &'a Self, mods: &'a Self, key: &str) -> &'a Self {
        if folder_of(key) == MODS { mods } else { own }
    }

    pub fn put(&self, key: &str, bytes: &[u8]) -> Outcome<()> {
        match self {
            Self::Apart { own, mods } => Self::of(own, mods, key).put(key, bytes),
            Self::Folder(folder) => {
                let path = folder.join(key);
                let partial = path.with_extension("partial");
                let write = || {
                    fs::create_dir_all(path.parent().unwrap_or(folder))?;
                    fs::write(&partial, bytes)?;
                    fs::rename(&partial, &path)
                };
                write().map_err(other)
            }
            Self::Bucket(remote) => {
                let action = remote
                    .bucket
                    .put_object(Some(&remote.credentials), key)
                    .sign(OURS);
                let sent = remote.agent.put(action.as_str()).send(bytes);
                expect(sent, &[200]).map(drop)
            }
        }
    }

    /// The same with one that is not held in memory.
    pub fn put_file(&self, key: &str, file: &File) -> Outcome<()> {
        match self {
            Self::Apart { own, mods } => Self::of(own, mods, key).put_file(key, file),
            Self::Folder(folder) => {
                let path = folder.join(key);
                let write = || {
                    fs::create_dir_all(path.parent().unwrap_or(folder))?;
                    let partial = path.with_extension("partial");
                    io::copy(&mut &*file, &mut File::create(&partial)?)?;
                    fs::rename(&partial, &path)
                };
                write().map_err(other)
            }
            Self::Bucket(remote) => {
                let size = file.metadata().map_err(other)?.len();
                if size > PART {
                    return remote.put_parts(key, file, size, PART);
                }
                let action = remote
                    .bucket
                    .put_object(Some(&remote.credentials), key)
                    .sign(OURS);
                let sent = remote.agent.put(action.as_str()).send(file);
                expect(sent, &[200]).map(drop)
            }
        }
    }

    /// Copies one to a new file, with one byte more than `size` at most. Says what it copied.
    pub fn fetch(&self, key: &str, to: &Path, size: u64) -> Outcome<Option<Content>> {
        let mut answer;
        let mut from: Box<dyn Read> = match self {
            Self::Apart { own, mods } => return Self::of(own, mods, key).fetch(key, to, size),
            Self::Folder(folder) => match File::open(folder.join(key)) {
                Ok(file) => Box::new(file),
                Err(error) if error.kind() == ErrorKind::NotFound => return Ok(None),
                Err(error) => return Err(other(error)),
            },
            Self::Bucket(remote) => {
                let action = remote
                    .bucket
                    .get_object(Some(&remote.credentials), key)
                    .sign(OURS);
                answer = right(remote.agent.get(action.as_str()).call(), &[200, 404])?;
                if answer.status().as_u16() == 404 {
                    return Ok(None);
                }
                Box::new(answer.body_mut().as_reader())
            }
        };
        let mut file = File::create_new(to).map_err(other)?;
        let mut hasher = Sha256::new();
        let mut buffer = vec![0; 256 * 1024];
        let mut content = 0;
        while content <= size {
            let read = from.read(&mut buffer).map_err(failed)?;
            if read == 0 {
                break;
            }
            hasher.update(&buffer[..read]);
            file.write_all(&buffer[..read]).map_err(other)?;
            content += read as u64;
        }
        Ok(Some(Content {
            size: content,
            sha256: hasher.finalize().into(),
        }))
    }

    /// Where whoever has the address can leave a file of exactly that size, without passing
    /// through this server. A folder has none.
    pub fn place(&self, key: &str, size: u64) -> Option<String> {
        let remote = match self {
            Self::Apart { own, mods } => return Self::of(own, mods, key).place(key, size),
            Self::Bucket(remote) => remote,
            Self::Folder(_) => return None,
        };
        let credentials = Some(&remote.credentials);
        let mut action = remote.bucket.put_object(credentials, key);
        let headers = action.headers_mut();
        headers.insert("content-length", size.to_string());
        Some(action.sign(SENDING).into())
    }

    pub fn get(&self, key: &str) -> Outcome<Option<Vec<u8>>> {
        match self {
            Self::Apart { own, mods } => Self::of(own, mods, key).get(key),
            Self::Folder(folder) => match fs::read(folder.join(key)) {
                Ok(bytes) => Ok(Some(bytes)),
                Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
                Err(error) => Err(other(error)),
            },
            Self::Bucket(remote) => {
                let action = remote
                    .bucket
                    .get_object(Some(&remote.credentials), key)
                    .sign(OURS);
                let got = remote.agent.get(action.as_str()).call();
                let (status, bytes) = expect(got, &[200, 404])?;
                Ok((status == 200).then_some(bytes))
            }
        }
    }

    pub fn give(&self, key: &str) -> Outcome<Option<Given>> {
        match self {
            Self::Apart { own, mods } => Self::of(own, mods, key).give(key),
            Self::Folder(_) => Ok(self.get(key)?.map(Given::Bytes)),
            Self::Bucket(remote) => {
                let action = remote
                    .bucket
                    .get_object(Some(&remote.credentials), key)
                    .sign(THEIRS);
                Ok(Some(Given::At(action.into())))
            }
        }
    }

    /// It is also right if there was none.
    pub fn delete(&self, key: &str) -> Outcome<()> {
        match self {
            Self::Apart { own, mods } => Self::of(own, mods, key).delete(key),
            Self::Folder(folder) => match fs::remove_file(folder.join(key)) {
                Err(error) if error.kind() != ErrorKind::NotFound => Err(other(error)),
                _ => Ok(()),
            },
            Self::Bucket(remote) => {
                let action = remote
                    .bucket
                    .delete_object(Some(&remote.credentials), key)
                    .sign(OURS);
                let done = remote.agent.delete(action.as_str()).call();
                expect(done, &[200, 204, 404]).map(drop)
            }
        }
    }

    /// The names of what is directly in one of its folders.
    pub fn names(&self, folder: &str) -> Outcome<Vec<String>> {
        match self {
            Self::Apart { own, mods } => Self::of(own, mods, folder).names(folder),
            Self::Folder(root) => names_in(&root.join(folder)),
            Self::Bucket(remote) => {
                let prefix = format!("{folder}/");
                let mut found = Vec::new();
                let mut next: Option<String> = None;
                loop {
                    let mut action = remote.bucket.list_objects_v2(Some(&remote.credentials));
                    action.with_prefix(prefix.as_str());
                    if let Some(next) = next.take() {
                        action.with_continuation_token(next);
                    }
                    let got = remote.agent.get(action.sign(OURS).as_str()).call();
                    let text = String::from_utf8(expect(got, &[200])?.1).map_err(other)?;
                    let page = ListObjectsV2::parse_response(&text)
                        .map_err(|_| other("the store does not say what it has"))?;
                    let names = page.contents.iter();
                    found.extend(
                        names.filter_map(|file| file.key.strip_prefix(&prefix).map(str::to_owned)),
                    );
                    next = page.next_continuation_token;
                    if next.is_none() {
                        return Ok(found);
                    }
                }
            }
        }
    }
}

impl Remote {
    fn put_parts(&self, key: &str, file: &File, size: u64, part: u64) -> Outcome<()> {
        let credentials = Some(&self.credentials);
        let action = self.bucket.create_multipart_upload(credentials, key);
        let begun = self.agent.post(action.sign(OURS).as_str()).send_empty();
        let (_, begun) = expect(begun, &[200])?;
        let begun = String::from_utf8(begun).map_err(other)?;
        let begun = CreateMultipartUpload::parse_response(&begun)
            .map_err(|_| other("the store does not begin a file in parts"))?;
        let id = begun.upload_id();
        let sent = self.send_parts(key, id, file, size, part);
        if sent.is_err() {
            // Otherwise what did arrive would go on taking room.
            let action = self.bucket.abort_multipart_upload(credentials, key, id);
            let _ = self.agent.delete(action.sign(OURS).as_str()).call();
        }
        sent
    }

    fn send_parts(&self, key: &str, id: &str, file: &File, size: u64, part: u64) -> Outcome<()> {
        let credentials = Some(&self.credentials);
        let mut marks = Vec::new();
        for (number, start) in (1..).zip((0..size).step_by(part as usize)) {
            let action = self.bucket.upload_part(credentials, key, number, id);
            let length = part.min(size - start);
            let mut content = file.take(length);
            let request = self.agent.put(action.sign(OURS).as_str());
            let request = request.header("content-length", length.to_string());
            let answer = request.send(SendBody::from_reader(&mut content));
            let answer = right(answer, &[200])?;
            let mark = answer.headers().get("etag");
            let mark = mark.and_then(|mark| mark.to_str().ok());
            let mark = mark.ok_or_else(|| other("the store does not confirm a part"))?;
            marks.push(mark.to_owned());
        }
        let marks = marks.iter().map(String::as_str);
        let action = self
            .bucket
            .complete_multipart_upload(credentials, key, id, marks);
        let address = action.sign(OURS);
        let done = self.agent.post(address.as_str()).send(action.body());
        let mut done = right(done, &[200])?;
        // It can say that it failed with the status of a success.
        let mut words = String::new();
        let mut body = done.body_mut().as_reader().take(MAX_WORDS);
        body.read_to_string(&mut words).map_err(failed)?;
        let whole = words.contains("CompleteMultipartUploadResult");
        if whole {
            Ok(())
        } else {
            Err(other("the store does not join the parts"))
        }
    }
}

/// Where the mods that have been checked are.
pub const MODS: &str = "mods";

pub fn folder_of(key: &str) -> &str {
    key.split('/').next().unwrap_or(key)
}

pub fn names_in(folder: &Path) -> Outcome<Vec<String>> {
    let entries = match fs::read_dir(folder) {
        Ok(entries) => entries,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(other(error)),
    };
    let mut names = Vec::new();
    for entry in entries {
        names.extend(entry.map_err(other)?.file_name().into_string());
    }
    Ok(names)
}

type Answer = Result<ureq::http::Response<ureq::Body>, ureq::Error>;

/// The errors do not have the address, which works as a key.
fn failed(error: impl std::fmt::Display) -> Trouble {
    other(format!("the store fails: {error}"))
}

fn right(answer: Answer, right: &[u16]) -> Outcome<ureq::http::Response<ureq::Body>> {
    let answer = answer.map_err(failed)?;
    let status = answer.status().as_u16();
    if !right.contains(&status) {
        return Err(other(format!("the store answers {status}")));
    }
    Ok(answer)
}

fn expect(answer: Answer, statuses: &[u16]) -> Outcome<(u16, Vec<u8>)> {
    let mut answer = right(answer, statuses)?;
    let status = answer.status().as_u16();
    let mut bytes = Vec::new();
    let mut body = answer.body_mut().as_reader().take(MAX_FILE);
    body.read_to_end(&mut bytes).map_err(failed)?;
    Ok((status, bytes))
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;
    use std::sync::{Arc, Mutex};

    use axum::Router;
    use axum::body::Bytes;
    use axum::extract::{Path, Query, State};
    use axum::http::StatusCode;
    use axum::routing::{get, put};

    use super::*;

    type Files = State<Arc<Mutex<BTreeMap<String, Bytes>>>>;

    async fn list(files: Files, Query(asked): Query<BTreeMap<String, String>>) -> String {
        assert_eq!(asked["list-type"], "2");
        let files = files.lock().unwrap();
        let after = asked.get("continuation-token").cloned();
        let mut left = files
            .keys()
            .filter(|key| key.starts_with(&asked["prefix"]) && after.as_ref() < Some(key));
        let key = left.next().unwrap();
        let next = left
            .next()
            .map(|_| format!("<NextContinuationToken>{key}</NextContinuationToken>"));
        format!(
            "<ListBucketResult xmlns=\"http://s3.amazonaws.com/doc/2006-03-01/\"><Contents><Key>{key}</Key><Size>1</Size><ETag>a</ETag>\
             <LastModified>2026-01-01T00:00:00.000Z</LastModified></Contents>{}</ListBucketResult>",
            next.unwrap_or_default()
        )
    }

    async fn join(
        files: Files,
        Path(key): Path<String>,
        Query(asked): Query<BTreeMap<String, String>>,
        said: String,
    ) -> String {
        let answer = |name: &str, inside: &str| {
            let space = "http://s3.amazonaws.com/doc/2006-03-01/";
            format!("<{name} xmlns=\"{space}\">{inside}</{name}>")
        };
        if asked.contains_key("uploads") {
            let id = "<UploadId>one</UploadId>";
            return answer("InitiateMultipartUploadResult", id);
        }
        assert_eq!(asked["uploadId"], "one");
        let mut files = files.lock().unwrap();
        let parts = said.matches("<PartNumber>").count();
        let parts = (1..=parts).map(|number| files.remove(&format!("parts/{number}")).unwrap());
        let whole = parts.collect::<Vec<_>>().concat();
        files.insert(key, whole.into());
        answer("CompleteMultipartUploadResult", "<ETag>all</ETag>")
    }

    /// One that keeps things as S3 does, and gives the names one by one.
    fn bucket() -> Store {
        let router = Router::new()
            .route("/town/", get(list))
            .route(
                "/town/{*key}",
                put(
                    async |files: Files,
                           Path(key): Path<String>,
                           Query(asked): Query<BTreeMap<String, String>>,
                           bytes: Bytes| {
                        // The parts are kept apart until they are joined.
                        let part = asked.get("partNumber").map(|n| format!("parts/{n}"));
                        files.lock().unwrap().insert(part.unwrap_or(key), bytes);
                        [("etag", "\"a part\"")]
                    },
                )
                .post(join)
                .get(async |files: Files, Path(key): Path<String>| {
                    let found = files.lock().unwrap().get(&key).cloned();
                    found.ok_or(StatusCode::NOT_FOUND)
                })
                .delete(async |files: Files, Path(key): Path<String>| {
                    files.lock().unwrap().remove(&key);
                    StatusCode::NO_CONTENT
                }),
            )
            .with_state(Arc::default());
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let address = format!("http://{}", listener.local_addr().unwrap());
        std::thread::spawn(move || {
            listener.set_nonblocking(true).unwrap();
            tokio::runtime::Runtime::new().unwrap().block_on(async {
                let listener = tokio::net::TcpListener::from_std(listener).unwrap();
                axum::serve(listener, router).await.unwrap();
            });
        });
        Store::bucket(&address, "auto", "town", "key", "secret").unwrap()
    }

    #[test]
    fn a_large_file_goes_in_parts() {
        let dir = tempfile::TempDir::new().unwrap();
        let path = dir.path().join("sent");
        std::fs::write(&path, "seven..").unwrap();
        let store = bucket();
        let Store::Bucket(remote) = &store else {
            panic!("it is a bucket");
        };
        let file = File::open(&path).unwrap();
        remote.put_parts("mods/1", &file, 7, 3).unwrap();
        assert_eq!(store.get("mods/1").unwrap().unwrap(), b"seven..");
        assert_eq!(store.names("mods").unwrap(), ["1"]);
    }

    #[test]
    fn a_folder_and_a_bucket_do_the_same() {
        let dir = tempfile::TempDir::new().unwrap();
        let folder = |name| Store::Folder(dir.path().join(name));
        let apart = Store::Apart {
            own: Box::new(folder("own")),
            mods: Box::new(bucket()),
        };
        for store in [folder("files"), bucket(), apart] {
            assert_eq!(store.get("images/1").unwrap(), None);
            for key in ["images/1", "images/2", "images/3", "copies/a b"] {
                store.put(key, key.as_bytes()).unwrap();
            }
            assert_eq!(store.get("copies/a b").unwrap().unwrap(), b"copies/a b");
            let mut names = store.names("images").unwrap();
            names.sort();
            assert_eq!(names, ["1", "2", "3"]);
            let work = tempfile::TempDir::new().unwrap();
            let path = |name: &str| work.path().join(name);
            std::fs::write(path("sent"), "a mod").unwrap();
            store
                .put_file("mods/7", &File::open(path("sent")).unwrap())
                .unwrap();
            let got = store.fetch("mods/7", &path("got"), 5).unwrap().unwrap();
            assert_eq!(got.sha256, <[u8; 32]>::from(Sha256::digest("a mod")));
            // Whoever sends more than what was said is noticed without taking it all.
            let long = store.fetch("mods/7", &path("long"), 2).unwrap().unwrap();
            assert!(long.size > 2);
            assert!(store.fetch("mods/8", &path("none"), 5).unwrap().is_none());
            if let Some(place) = store.place("incoming/9", 5) {
                let signed = "X-Amz-SignedHeaders=content-length%3Bhost";
                assert!(place.contains(signed), "{place}");
                ureq::put(&place).send("a mod").unwrap();
                assert_eq!(store.get("incoming/9").unwrap().unwrap(), b"a mod");
            }
            store.delete("images/1").unwrap();
            store.delete("images/1").unwrap();
            assert_eq!(store.get("images/1").unwrap(), None);
        }
        assert!(Store::bucket("http://example.com", "auto", "town", "key", "secret").is_err());
    }
}
