//! A key-value store with the commands the proxy uses.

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

    /// Answers one client until it leaves.
    fn serve(&mut self, mut stream: &TcpStream) {
        let mut reader = BufReader::new(stream);
        while let Some(count) = Self::number(&mut reader) {
            let words: Vec<String> = (0..count).map(|_word| Self::word(&mut reader)).collect();
            let words: Vec<&str> = words.iter().map(String::as_str).collect();
            let answer = self.answer(&words);
            stream.write_all(answer.as_bytes()).expect("an answer");
        }
    }

    /// The number in a line such as `*3` or `$12`, None at the end.
    fn number(reader: &mut impl BufRead) -> Option<usize> {
        let mut line = String::new();
        reader.read_line(&mut line).ok().filter(|read| *read > 0)?;
        line[1..].trim_end().parse().ok()
    }

    fn word(reader: &mut impl BufRead) -> String {
        let length = Self::number(reader).expect("a length");
        let mut word = vec![0; length + 2];
        reader.read_exact(&mut word).expect("a word");
        word.truncate(length);
        String::from_utf8(word).expect("text")
    }

    fn answer(&mut self, words: &[&str]) -> String {
        match *words {
            ["HSET", key, field, value] => {
                self.0.insert(format!("{key} {field}"), value.to_string());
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
            ["SET", key, value, "XX", "KEEPTTL"] => {
                let Some(held) = self.0.get_mut(key) else {
                    return "$-1\r\n".to_string();
                };
                *held = value.to_string();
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
