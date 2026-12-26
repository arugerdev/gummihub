//! What is said to whoever keeps the pictures of a community.
#![allow(clippy::unwrap_used)]

use std::io::{BufRead, BufReader, Write};
use std::net::TcpListener;
use std::sync::mpsc;
use std::thread;

use gummi_providers::Community;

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
