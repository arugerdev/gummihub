//! What is said to whoever keeps the pictures of a community.
#![allow(clippy::unwrap_used)]

use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpListener;
use std::sync::mpsc;
use std::thread;

use gummi_community::{ModFile, Upload};
use gummi_contents::hex;
use gummi_providers::{Community, CommunityError};
use gummi_storage::fingerprint;

#[test]
fn a_picture_that_is_elsewhere_is_asked_for_without_saying_who_asks() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = format!("http://{}", listener.local_addr().unwrap());
    let place = address.clone();
    let (heard, asked) = mpsc::channel();
    thread::spawn(move || {
        for stream in listener.incoming() {
            let mut stream = stream.unwrap();
            let lines = BufReader::new(stream.try_clone().unwrap()).lines();
            let head: Vec<_> = lines
                .map(Result::unwrap)
                .take_while(|line| !line.is_empty())
                .collect();
            let answer = if head[0].starts_with("GET /v1/images/7 ") {
                format!(
                    "307 There\r\nlocation: {place}/store/7?key=a\r\ncontent-length: 0\r\nconnection: close\r\n\r\n"
                )
            } else {
                "200 OK\r\ncontent-length: 7\r\nconnection: close\r\n\r\npicture".into()
            };
            heard.send(head).unwrap();
            write!(stream, "HTTP/1.1 {answer}").unwrap();
        }
    });
    let community = Community::at(&address).unwrap();
    assert_eq!(community.image(7, Some("token")).unwrap(), b"picture");
    let says_who = |head: Vec<String>| {
        head.iter()
            .any(|line| line.to_lowercase().starts_with("authorization"))
    };
    assert!(says_who(asked.recv().unwrap()));
    let second = asked.recv().unwrap();
    assert!(second[0].starts_with("GET /store/7?key=a "));
    assert!(!says_who(second));
}

#[test]
fn a_mod_goes_and_comes_whole_and_its_keeper_never_knows_the_session() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = format!("http://{}", listener.local_addr().unwrap());
    let place = address.clone();
    let (heard, asked) = mpsc::channel();
    thread::spawn(move || {
        for stream in listener.incoming() {
            let mut stream = stream.unwrap();
            let mut reader = BufReader::new(stream.try_clone().unwrap());
            let head: Vec<String> = reader
                .by_ref()
                .lines()
                .map(Result::unwrap)
                .take_while(|line| !line.is_empty())
                .map(|line| line.to_lowercase())
                .collect();
            let length = head.iter().find_map(|l| l.strip_prefix("content-length: "));
            let mut body = vec![0; length.map_or(0, |length| length.parse().unwrap())];
            reader.read_exact(&mut body).unwrap();
            let answer = match head[0].split(' ').take(2).collect::<Vec<_>>()[..] {
                ["get", "/v1/files/3"] => {
                    format!("307 There\r\nlocation: {place}/store/3\r\ncontent-length: 0")
                }
                ["get", _] => "200 OK\r\ncontent-length: 5".into(),
                _ => "200 OK\r\ncontent-length: 0".into(),
            };
            let content = if head[0].starts_with("get /store") {
                "a mod"
            } else {
                ""
            };
            heard.send((head, body)).unwrap();
            write!(
                stream,
                "HTTP/1.1 {answer}\r\nconnection: close\r\n\r\n{content}"
            )
            .unwrap();
        }
    });
    let community = Community::at(&address).unwrap();
    let folder = tempfile::tempdir().unwrap();
    let sent = folder.path().join("sent.pak");
    std::fs::write(&sent, "a mod").unwrap();
    let upload = Upload {
        version: 3,
        address: Some(format!("{address}/store/3?key=a")),
    };
    community.upload(&upload, &sent, "token").unwrap();
    let content = fingerprint(&sent).unwrap();
    let mut wanted = ModFile {
        name: "sent.pak".into(),
        size: content.size,
        sha256: hex(&content.sha256),
    };
    let received = folder.path().join("received.pak");
    let fetch = |wanted: &ModFile| community.file(3, wanted, Some("token"), &received);
    fetch(&wanted).unwrap();
    assert_eq!(std::fs::read(&received).unwrap(), b"a mod");
    std::fs::remove_file(&received).unwrap();
    wanted.sha256 = "0".repeat(64);
    assert!(matches!(fetch(&wanted), Err(CommunityError::Altered)));
    assert!(!received.exists());

    let requests: Vec<_> = asked.try_iter().collect();
    assert!(requests[0].0[0].starts_with("put /store/3?key=a "));
    assert_eq!(requests[0].1, b"a mod");
    assert!(requests[1].0[0].starts_with("post /v1/files/3 "));
    for (head, _) in requests {
        let says_who = head.iter().any(|line| line.starts_with("authorization"));
        assert_eq!(says_who, head[0].contains("/v1/"), "{}", head[0]);
    }
}

#[test]
fn a_release_is_only_downloaded_from_its_own_server_and_with_its_hash() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = format!("http://{}", listener.local_addr().unwrap());
    let sha256 = "0a".repeat(32);
    let release = format!(
        r#"{{"code": "ABCD-2345", "number": 2, "version": 7, "label": "1.2", "title": "Reloj",
        "author": "Ana", "at": 1, "mods": 1, "needs": [],
        "file": {{"name": "reloj.zip", "size": 5, "sha256": "{sha256}"}}}}"#
    );
    thread::spawn(move || {
        for stream in listener.incoming() {
            let mut stream = stream.unwrap();
            let mut reader = BufReader::new(stream.try_clone().unwrap());
            let head: Vec<String> = reader
                .by_ref()
                .lines()
                .map(Result::unwrap)
                .take_while(|line| !line.is_empty())
                .map(|line| line.to_lowercase())
                .collect();
            let length = head.iter().find_map(|l| l.strip_prefix("content-length: "));
            let mut body = vec![0; length.unwrap().parse().unwrap()];
            reader.read_exact(&mut body).unwrap();
            let one = String::from_utf8(body).unwrap().contains("\"release\"");
            let answer = if one {
                format!(r#"{{"kind": "release", "value": {release}}}"#)
            } else {
                format!(r#"{{"kind": "releases", "value": [{release}]}}"#)
            };
            let size = answer.len();
            write!(
                stream,
                "HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: {size}\r\nconnection: close\r\n\r\n{answer}"
            )
            .unwrap();
        }
    });
    let community = Community::at(&address).unwrap();
    let mut release = community.release("ABCD-2345", None).unwrap();
    // It answered about another one.
    assert!(community.release("ZZZZ-2345", None).is_err());
    let file = community.published(&release).unwrap();
    assert_eq!(file.address.as_str(), format!("{address}/v1/files/7"));
    assert_eq!((file.size, file.sha256), (5, Some([10; 32])));
    let entry = &community.releases().unwrap()[0];
    assert_eq!(entry.releases[0].tag, "2");
    assert_eq!(entry.releases[0].files, [file]);
    release.file.as_mut().unwrap().sha256 = "short".into();
    assert!(community.published(&release).is_none());
}
