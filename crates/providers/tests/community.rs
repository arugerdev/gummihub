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
