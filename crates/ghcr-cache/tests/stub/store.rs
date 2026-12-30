//! A key-value store with the five commands the proxy uses.

use std::{
    collections::HashMap,
    io::{BufRead, BufReader, Write},
    net::{TcpListener, TcpStream},
    thread,
};

#[derive(Default)]
pub(crate) struct StubStore(HashMap<String, String>);

impl StubStore {
    /// Its address, for the proxy's settings.
    pub(crate) fn start() -> String {
        let listener = TcpListener::bind("127.0.0.1:0").expect("bind the store");
        let address = listener.local_addr().expect("the store's address");
        thread::spawn(move || {
            let mut store = StubStore::default();
            for stream in listener.incoming() {
                store.serve(&stream.expect("a client"));
            }
        });
        format!("redis://{address}")
    }

    /// Answers one client until it leaves. No word here has a line break.
    fn serve(&mut self, mut stream: &TcpStream) {
        let mut lines = BufReader::new(stream).lines().map_while(Result::ok);
        while let Some(head) = lines.next() {
            let count = head.trim_start_matches('*').parse().expect("a count");
            let words: Vec<String> = lines.by_ref().skip(1).step_by(2).take(count).collect();
            let words: Vec<&str> = words.iter().map(String::as_str).collect();
            let answer = self.answer(&words);
            stream.write_all(answer.as_bytes()).expect("an answer");
        }
    }

    fn answer(&mut self, words: &[&str]) -> String {
        match *words {
            ["HSETNX", key, field, value] => {
                let held = self.0.entry(format!("{key} {field}"));
                held.or_insert_with(|| value.to_string());
                ":0\r\n".to_string()
            }
            ["HINCRBY", key, field, added] => {
                let held = self.0.entry(format!("{key} {field}")).or_default();
                let total = held.parse().unwrap_or(0) + added.parse::<u64>().expect("a number");
                *held = total.to_string();
                format!(":{total}\r\n")
            }
            ["SET", key, value, "EX", _seconds] => {
                self.0.insert(key.to_string(), value.to_string());
                "+OK\r\n".to_string()
            }
            ["GET", key] => self.text(key),
            ["HGET", key, field] => self.text(&format!("{key} {field}")),
            _ => "-ERR unknown command\r\n".to_string(),
        }
    }

    fn text(&self, key: &str) -> String {
        self.0.get(key).map_or("$-1\r\n".to_string(), |text| {
            format!("${}\r\n{text}\r\n", text.len())
        })
    }
}
