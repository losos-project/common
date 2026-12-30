use ghcr_cache_core::{Reply, StoreAddress};

#[test]
fn an_address_has_a_host_and_maybe_a_password() {
    let plain = StoreAddress::parse("redis://red-abc:6379").expect("an address");
    assert_eq!((plain.host(), plain.password()), ("red-abc:6379", None));
    let locked = StoreAddress::parse("redis://user:s3cret@store/0").expect("an address");
    assert_eq!(locked.host(), "store:6379");
    assert_eq!(locked.password(), Some("s3cret"));
    assert!(!format!("{locked:?}").contains("s3cret"));
}

#[test]
fn other_text_is_no_address() {
    for other in [
        "",
        "store:6379",
        "http://store",
        "redis://",
        "redis://store:x",
    ] {
        assert_eq!(StoreAddress::parse(other), None, "{other}");
    }
}

#[test]
fn a_command_gives_each_word_its_length() {
    let bytes = Reply::command(&["GET", "a key"]);
    assert_eq!(bytes, b"*2\r\n$3\r\nGET\r\n$5\r\na key\r\n");
}

#[test]
fn answers_are_read_one_by_one() {
    let all = b"+OK\r\n:12\r\n$2\r\nhi\r\n$-1\r\n-ERR no\r\n";
    let (mut rest, mut replies) = (&all[..], Vec::new());
    while let Some((reply, length)) = Reply::read(rest) {
        replies.push(reply);
        rest = &rest[length..];
    }
    let text = |word: &str| Reply::Text(word.to_string());
    let refused = Reply::Refused("ERR no".to_string());
    assert_eq!(
        replies,
        [
            text("OK"),
            Reply::Number(12),
            text("hi"),
            Reply::Nothing,
            refused
        ]
    );
}

#[test]
fn half_an_answer_waits_for_the_rest() {
    for half in ["", ":1", "$2\r\nh", "$2\r\nhi", "$2\r\nhi\r"] {
        assert_eq!(Reply::read(half.as_bytes()), None, "{half}");
    }
}
