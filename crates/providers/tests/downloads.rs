//! Real downloads from a small server in this computer that fails on purpose.
#![allow(clippy::unwrap_used, clippy::panic)]

use std::collections::HashMap;
use std::io::{BufRead, BufReader, Write};
use std::net::{TcpListener, TcpStream};
use std::path::Path;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use gummi_core::{Game, Origin, Provider, Release, WebAddress};
use gummi_providers::{Downloads, Item, QueueError, Reach, Services, Stage, Web};
use gummi_storage::{DownloadId, Purpose, Request};
use sha2::{Digest, Sha256};

/// What the server received: the path and the range.
type Seen = Arc<Mutex<Vec<(String, Option<String>)>>>;

struct Server {
    address: String,
    seen: Seen,
}

impl Server {
    /// `answer` writes everything, from the path, how many times it has been asked for, and
    /// the headers.
    fn start(
        answer: impl Fn(&str, usize, &HashMap<String, String>, &mut TcpStream) + Send + Sync + 'static,
    ) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = format!("http://{}", listener.local_addr().unwrap());
        let seen = Seen::default();
        let (record, answer) = (Arc::clone(&seen), Arc::new(answer));
        thread::spawn(move || {
            for stream in listener.incoming() {
                let mut stream = stream.unwrap();
                let (record, answer) = (Arc::clone(&record), Arc::clone(&answer));
                thread::spawn(move || {
                    let mut lines = BufReader::new(stream.try_clone().unwrap()).lines();
                    let Some(Ok(first)) = lines.next() else {
                        return;
                    };
                    let path = first.split(' ').nth(1).unwrap().to_owned();
                    let headers: HashMap<_, _> = lines
                        .map_while(|line| line.ok().filter(|line| !line.is_empty()))
                        .filter_map(|line| {
                            let (name, value) = line.split_once(':')?;
                            Some((name.to_lowercase(), value.trim().to_owned()))
                        })
                        .collect();
                    let times = {
                        let mut seen = record.lock().unwrap();
                        seen.push((path.clone(), headers.get("range").cloned()));
                        seen.iter().filter(|(known, _)| *known == path).count()
                    };
                    answer(&path, times, &headers, &mut stream);
                });
            }
        });
        Self { address, seen }
    }

    fn ranges(&self) -> Vec<Option<String>> {
        let seen = self.seen.lock().unwrap();
        seen.iter().map(|(_, range)| range.clone()).collect()
    }
}

fn send(stream: &mut TcpStream, head: &str, body: &[u8]) {
    let _ = write!(stream, "HTTP/1.1 {head}\r\nconnection: close\r\n\r\n");
    let _ = stream.write_all(body);
}

/// A file as a good server gives it, up to the byte `end`.
fn serve(
    stream: &mut TcpStream,
    headers: &HashMap<String, String>,
    etag: &str,
    content: &[u8],
    end: usize,
) {
    let total = content.len();
    let same = headers.get("if-range").is_none_or(|known| known == etag);
    let range = headers.get("range").filter(|_| same);
    let start = range.map(|range| range[6..].trim_end_matches('-').parse::<usize>().unwrap());
    match start {
        Some(start) if start >= total => {
            send(
                stream,
                &format!("416 No\r\ncontent-range: bytes */{total}\r\ncontent-length: 0"),
                &[],
            );
        }
        Some(start) => {
            let (last, left) = (total - 1, total - start);
            let head = format!(
                "206 Part\r\netag: {etag}\r\ncontent-range: bytes {start}-{last}/{total}\r\ncontent-length: {left}"
            );
            send(stream, &head, &content[start..end.max(start)]);
        }
        None => {
            let head = format!("200 OK\r\netag: {etag}\r\ncontent-length: {total}");
            send(stream, &head, &content[..end]);
        }
    }
}

fn content(seed: u8) -> Vec<u8> {
    (0..300_000_u32).map(|n| (n % 251) as u8 ^ seed).collect()
}

fn request(folder: &Path, address: &str, content: Option<&[u8]>) -> Request {
    let release = Release {
        tag: "1.0".into(),
        file: "Mod.zip".into(),
    };
    Request {
        name: "Mod".into(),
        address: WebAddress::parse(address).unwrap(),
        size: content.map(|content| content.len() as u64),
        sha256: content.map(|content| Sha256::digest(content).into()),
        folder: folder.join("downloads"),
        purpose: Purpose::Import,
        game: Game::KingdomHearts3,
        profile: 1,
        origin: Origin::new(Provider::GitHub, "someone/mod", Some(release), None).unwrap(),
    }
}

fn wait(downloads: &Downloads, id: DownloadId, wanted: impl Fn(&Item) -> bool) -> Item {
    let start = Instant::now();
    loop {
        let list = downloads.list().unwrap();
        let item = list
            .into_iter()
            .find(|item| item.download.id == id)
            .unwrap();
        if wanted(&item) {
            return item;
        }
        // The retries alone wait 15 seconds, and the CI computers are slow.
        assert!(
            start.elapsed() < Duration::from_secs(60),
            "it stays as {item:?}"
        );
        thread::sleep(Duration::from_millis(20));
    }
}

fn has_ended(item: &Item) -> bool {
    matches!(item.stage, Stage::Ready | Stage::Failed { .. })
}

fn reason(item: &Item) -> &str {
    match &item.stage {
        Stage::Failed { reason, .. } => reason,
        other => panic!("it did not fail: {other:?}"),
    }
}

#[test]
fn a_cut_download_goes_on_from_where_it_was() {
    let home = tempfile::tempdir().unwrap();
    let server = Server::start(|_, times, headers, stream| {
        let all = content(1);
        let end = if times == 1 { 100_000 } else { all.len() };
        serve(stream, headers, "\"one\"", &all, end);
    });
    let downloads =
        Downloads::start(&home.path().join("d.db"), Web::new(Reach::ThisComputer)).unwrap();
    // Neither its size nor its hash are known: only the server can say that it is the same.
    let request = request(home.path(), &server.address, None);
    let id = downloads.add(&request).unwrap();
    assert_eq!(wait(&downloads, id, has_ended).stage, Stage::Ready);
    assert_eq!(server.ranges(), [None, Some("bytes=100000-".into())]);
    let (_, file) = downloads.ready(id).unwrap().unwrap();
    assert_eq!(file.file_name().unwrap(), "Mod.zip");
    assert_eq!(std::fs::read(file).unwrap(), content(1));
    downloads.remove(id).unwrap();
    assert!(!home.path().join("downloads").exists());
}

#[test]
fn two_versions_of_a_file_are_never_joined() {
    let home = tempfile::tempdir().unwrap();
    let server = Server::start(|path, times, headers, stream| {
        let (seed, etag) = if times == 1 {
            (1, "\"one\"")
        } else {
            (2, "\"two\"")
        };
        let all = content(seed);
        let end = if times == 1 { 100_000 } else { all.len() };
        // The second server says that it goes on, but with other bytes.
        let etag = if path == "/lies" { "\"same\"" } else { etag };
        serve(stream, headers, etag, &all, end);
    });
    let downloads =
        Downloads::start(&home.path().join("d.db"), Web::new(Reach::ThisComputer)).unwrap();
    for path in ["/honest", "/lies"] {
        let address = format!("{}{path}", server.address);
        let request = request(home.path(), &address, Some(&content(2)));
        let id = downloads.add(&request).unwrap();
        assert_eq!(
            wait(&downloads, id, has_ended).stage,
            Stage::Ready,
            "{path}"
        );
        let (_, file) = downloads.ready(id).unwrap().unwrap();
        assert_eq!(std::fs::read(file).unwrap(), content(2), "{path}");
    }
}

#[test]
fn a_server_that_does_not_compare_is_noticed_without_a_hash() {
    let home = tempfile::tempdir().unwrap();
    let server = Server::start(|_, times, headers, stream| {
        let (seed, etag, end) = match times {
            1 => (1, "\"one\"", 100_000),
            _ => (2, "\"two\"", 300_000),
        };
        let mut headers = headers.clone();
        headers.remove("if-range");
        serve(stream, &headers, etag, &content(seed), end);
    });
    let web = Web::new(Reach::ThisComputer);
    let downloads = Downloads::start(&home.path().join("d.db"), web).unwrap();
    let request = request(home.path(), &server.address, None);
    let id = downloads.add(&request).unwrap();
    assert_eq!(wait(&downloads, id, has_ended).stage, Stage::Ready);
    let (_, file) = downloads.ready(id).unwrap().unwrap();
    assert_eq!(std::fs::read(file).unwrap(), content(2));
}

#[test]
fn what_is_not_the_published_file_is_not_kept() {
    let home = tempfile::tempdir().unwrap();
    let server = Server::start(|path, _, headers, stream| match path {
        "/other" => serve(stream, headers, "\"x\"", &content(9), content(9).len()),
        "/long" => send(stream, "200 OK", &[content(1), content(1)].concat()),
        "/page" => send(
            stream,
            "200 OK\r\ncontent-type: text/html; charset=utf-8",
            b"<html>",
        ),
        "/busy" => send(
            stream,
            "429 Slow\r\nretry-after: 900\r\ncontent-length: 0",
            &[],
        ),
        _ => send(stream, "404 No\r\ncontent-length: 0", &[]),
    });
    let downloads =
        Downloads::start(&home.path().join("d.db"), Web::new(Reach::ThisComputer)).unwrap();
    for (path, expected) in [
        ("/other", "altered"),
        ("/long", "altered"),
        ("/page", "notAFile"),
        ("/busy", "limited"),
        ("/none", "gone"),
    ] {
        let address = format!("{}{path}", server.address);
        let request = request(home.path(), &address, Some(&content(1)));
        let id = downloads.add(&request).unwrap();
        let item = wait(&downloads, id, has_ended);
        assert_eq!(reason(&item), expected, "{path}");
        assert_eq!(item.received, 0, "{path}");
        assert!(downloads.ready(id).unwrap().is_none());
    }
}

#[test]
fn pausing_takes_effect_at_once_and_survives_closing() {
    let home = tempfile::tempdir().unwrap();
    let database = home.path().join("d.db");
    let server = Server::start(|_, times, headers, stream| {
        let all = content(1);
        if times == 1 {
            serve(stream, headers, "\"one\"", &all, 100_000);
            // Connected but silent.
            thread::sleep(Duration::from_secs(60));
        } else {
            serve(stream, headers, "\"one\"", &all, all.len());
        }
    });
    let downloads = Downloads::start(&database, Web::new(Reach::ThisComputer)).unwrap();
    let request = request(home.path(), &server.address, Some(&content(1)));
    let id = downloads.add(&request).unwrap();
    assert_eq!(downloads.add(&request).unwrap(), id);
    wait(&downloads, id, |item| item.received == 100_000);

    downloads.pause(id).unwrap();
    let paused = wait(&downloads, id, |item| item.stage == Stage::Paused);
    assert_eq!((paused.received, paused.total), (100_000, Some(300_000)));
    let start = Instant::now();
    downloads.resume(id).unwrap();
    assert_eq!(wait(&downloads, id, has_ended).stage, Stage::Ready);
    assert!(start.elapsed() < Duration::from_secs(5));
    assert_eq!(server.ranges(), [None, Some("bytes=100000-".into())]);

    let slow = Server::start(|_, _, _, _| thread::sleep(Duration::from_secs(60)));
    let other = Request {
        address: WebAddress::parse(&slow.address).unwrap(),
        ..request
    };
    let other = downloads.add(&other).unwrap();
    wait(&downloads, other, |item| item.stage == Stage::Downloading);
    assert!(matches!(
        Downloads::start(&database, Web::new(Reach::ThisComputer)),
        Err(QueueError::Busy)
    ));
    drop(downloads);
    let downloads = Downloads::start(&database, Web::new(Reach::ThisComputer)).unwrap();
    assert_eq!(wait(&downloads, other, |_| true).stage, Stage::Paused);
    assert_eq!(wait(&downloads, id, |_| true).stage, Stage::Ready);
    downloads.remove(other).unwrap();
    let start = Instant::now();
    while home
        .path()
        .join("downloads")
        .join(other.0.to_string())
        .exists()
    {
        assert!(start.elapsed() < Duration::from_secs(5));
        thread::sleep(Duration::from_millis(20));
    }
}

#[test]
fn a_server_that_always_starts_over_is_left() {
    let home = tempfile::tempdir().unwrap();
    let server = Server::start(|_, times, headers, stream| {
        let all = vec![times as u8; 3_000_000];
        serve(stream, headers, &format!("\"{times}\""), &all, 2_000_000);
    });
    let web = Web::new(Reach::ThisComputer);
    let downloads = Downloads::start(&home.path().join("d.db"), web).unwrap();
    let id = downloads
        .add(&request(home.path(), &server.address, None))
        .unwrap();
    assert_eq!(reason(&wait(&downloads, id, has_ended)), "offline");
    assert_eq!(server.ranges().len(), 5);
}

#[test]
fn what_may_not_have_reached_the_disk_is_downloaded_again() {
    let home = tempfile::tempdir().unwrap();
    let database = home.path().join("d.db");
    let server = Server::start(|_, _, headers, stream| {
        serve(stream, headers, "\"one\"", &content(1), 100_000);
        thread::sleep(Duration::from_secs(60));
    });
    let start = || Downloads::start(&database, Web::new(Reach::ThisComputer)).unwrap();
    let downloads = start();
    let sure = request(home.path(), &server.address, Some(&content(1)));
    let unsure = request(home.path(), &format!("{}/b", server.address), None);
    let ids = [&sure, &unsure].map(|request| downloads.add(request).unwrap());
    for id in ids {
        wait(&downloads, id, |item| item.received == 100_000);
    }
    drop(downloads);
    let downloads = start();
    let received = ids.map(|id| wait(&downloads, id, |_| true).received);
    // Only the first one has a hash that would tell.
    assert_eq!(received, [100_000, 0]);
}

#[test]
fn a_failure_that_cannot_be_written_is_shown_and_leaves_nothing_behind() {
    let home = tempfile::tempdir().unwrap();
    let database = home.path().join("d.db");
    let server = Server::start(|_, _, headers, stream| {
        serve(stream, headers, "\"one\"", &content(1), 300_000);
    });
    let downloads = Downloads::start(&database, Web::new(Reach::ThisComputer)).unwrap();
    // Like a disk without room.
    let other = rusqlite::Connection::open(&database).unwrap();
    other
        .execute_batch(
            "CREATE TRIGGER full BEFORE UPDATE OF state ON download WHEN new.state = 'failed'
             BEGIN SELECT RAISE(ABORT, 'full'); END",
        )
        .unwrap();
    let wrong = request(home.path(), &server.address, Some(&content(2)));
    let id = downloads.add(&wrong).unwrap();
    assert_eq!(reason(&wait(&downloads, id, has_ended)), "altered");
    other.execute_batch("DROP TRIGGER full").unwrap();

    // Its author publishes it again, and now what the source says is true.
    let right = request(home.path(), &server.address, Some(&content(1)));
    let again = downloads.add(&right).unwrap();
    assert_eq!(wait(&downloads, again, has_ended).stage, Stage::Ready);
    assert_eq!(downloads.list().unwrap().len(), 1);
    downloads.remove(again).unwrap();
    assert!(!home.path().join("downloads").exists());
}

#[test]
fn github_gives_its_releases_and_says_when_nothing_changed() {
    let server = Server::start(|path, _, headers, stream| {
        let body = match path {
            "/repos/someone/mod" => {
                r#"{"full_name":"Someone/Mod","name":"Mod","description":"A\nmod","owner":{"login":"Someone"}}"#
            }
            "/repos/someone/mod/releases?per_page=20" => {
                if headers
                    .get("if-none-match")
                    .is_some_and(|etag| etag == "W/\"1\"")
                {
                    return send(stream, "304 Same\r\netag: W/\"1\"", &[]);
                }
                r#"[{"tag_name":"v2","prerelease":false,"draft":false,"published_at":"2026-12-01T10:00:00Z","assets":[
                    {"name":"Mod_v2.zip","size":5,"state":"uploaded","digest":"sha256:251ad0d1381a241750e036f5918cbf2b5d7ec58ebc608cb2dd09d459d0c81e45","browser_download_url":"https://github.com/Someone/Mod/releases/download/v2/Mod_v2.zip"},
                    {"name":"setup.exe","size":5,"state":"uploaded","digest":null,"browser_download_url":"https://github.com/Someone/Mod/releases/download/v2/setup.exe"}]}]"#
            }
            _ => return send(stream, "404 No\r\ncontent-length: 0", &[]),
        };
        send(
            stream,
            &format!("200 OK\r\netag: W/\"1\"\r\ncontent-length: {}", body.len()),
            body.as_bytes(),
        );
    });
    let services = Services {
        reach: Reach::ThisComputer,
        github: server.address.clone(),
        game: "kh3",
    };
    let web = services.web();
    let fetch = |known| {
        services
            .fetch(&web, Provider::GitHub, "someone/mod", known)
            .unwrap()
    };
    let first = fetch(None);
    let listing = first.listing.unwrap();
    let entry = &listing.entries[0];
    assert_eq!(
        (entry.project.as_str(), entry.summary.as_str()),
        ("Someone/Mod", "A mod")
    );
    let release = &entry.releases[0];
    assert_eq!(release.date.as_deref(), Some("2026-12-01"));
    // Programs are not offered.
    assert_eq!(release.files.len(), 1);
    assert!(release.files[0].sha256.is_some());
    assert!(
        fetch(Some((&listing, &first.etag.unwrap())))
            .listing
            .is_none()
    );
}
