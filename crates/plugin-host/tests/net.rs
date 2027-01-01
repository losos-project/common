//! The `http` import: URLs held to the endpoints, heads parsed.

use losos_plugin_host::wit::Error;
use losos_plugin_host::wit::http::Outgoing;
use losos_plugin_host::{Endpoints, Head, Target};
use std::io::{BufRead, BufReader, Write};
use std::net::TcpListener;
use std::time::{Duration, Instant};

fn eps() -> Vec<String> {
    vec![
        "http://127.0.0.1:11434".to_string(),
        "unix:/run/losos-search/cloud.sock".to_string(),
    ]
}

#[test]
fn urls_are_held_to_the_endpoints() {
    let e = eps();
    let eps = Endpoints(&e);
    assert_eq!(
        eps.allow("http://127.0.0.1:11434/api/chat").unwrap(),
        Target {
            url: "http://127.0.0.1:11434/api/chat".to_string(),
            socket: None
        }
    );
    assert_eq!(
        eps.allow("unix:/run/losos-search/cloud.sock/search?q=a")
            .unwrap(),
        Target {
            url: "http://localhost/search?q=a".to_string(),
            socket: Some("/run/losos-search/cloud.sock".to_string())
        }
    );
    let bare = eps.allow("unix:/run/losos-search/cloud.sock").unwrap();
    assert_eq!(bare.url, "http://localhost/");
    for bad in [
        "http://127.0.0.1:114340/x",
        "http://127.0.0.1:11434.evil.example/x",
        "http://127.0.0.1:8082/api/apply",
        "unix:/run/losos-search/cloud.sockX/y",
        "unix:/run/other.sock/",
        "https://example.org/",
        "http://127.0.0.1:11434/a b",
        "http://127.0.0.1:11434/a\r\nX: y",
    ] {
        assert!(matches!(eps.allow(bad), Err(Error::Denied(_))), "{bad}");
    }
    let any = vec!["https://*".to_string()];
    let any = Endpoints(&any);
    assert!(any.allow("https://artifacthub.io/api").is_ok());
    assert!(any.allow("http://artifacthub.io/api").is_err());
    assert!(any.allow("https://user@evil/").is_err());
}

#[test]
fn heads_are_parsed() {
    let head = Head::parse("HTTP/1.1 201 Created\r\nContent-Type: text/plain\r\nX-A:  b ").unwrap();
    assert_eq!(head.status, 201);
    assert_eq!(
        head.headers[0],
        ("content-type".to_string(), "text/plain".to_string())
    );
    assert_eq!(head.headers[1], ("x-a".to_string(), "b".to_string()));
    assert!(Head::parse("garbage").is_none());
}

#[test]
fn braces_in_a_url_are_sent_as_they_are() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let endpoint = format!("http://{}", listener.local_addr().unwrap());
    let url = format!("{endpoint}/{{a,b}}[1-3]");
    let server = std::thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();
        let mut line = String::new();
        BufReader::new(&stream).read_line(&mut line).unwrap();
        let answer = b"HTTP/1.1 204 No Content\r\nConnection: close\r\n\r\n";
        stream.write_all(answer).unwrap();
        line
    });
    let request = Outgoing {
        method: "GET".to_string(),
        url,
        headers: vec![],
        body: vec![],
        timeout_ms: Some(5000),
    };
    let deadline = Instant::now() + Duration::from_secs(5);
    let answer = Endpoints(&[endpoint]).send(&request, deadline);
    assert_eq!(answer.map(|a| a.status).ok(), Some(204));
    assert_eq!(server.join().unwrap(), "GET /{a,b}[1-3] HTTP/1.1\r\n");
}
