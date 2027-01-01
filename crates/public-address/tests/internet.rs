//! The edges of every block that is not the internet.

use losos_public_address::Internet;

/// Whether the address written as `text` counts as public.
fn public(text: &str) -> bool {
    Internet::contains(text.parse().expect("an address"))
}

#[test]
fn ordinary_hosts_are_public() {
    for host in [
        "1.1.1.1",
        "9.255.255.255",
        "11.0.0.0",
        "100.63.255.255",
        "100.128.0.0",
        "172.15.255.255",
        "172.32.0.0",
        "192.0.1.1",
        "198.17.255.255",
        "198.20.0.0",
        "223.255.255.255",
        "2606:4700:4700::1111",
        "2001:200::1",
        "2001:4860:4860::8888",
        "3fff:1000::1",
    ] {
        assert!(public(host), "{host}");
    }
}

#[test]
fn special_ipv4_blocks_are_not() {
    for host in [
        "0.0.0.0",
        "0.1.2.3",
        "10.0.0.1",
        "100.64.0.1",
        "100.127.255.255",
        "127.0.0.1",
        "127.255.255.255",
        "169.254.169.254",
        "172.16.0.1",
        "172.31.255.255",
        "192.0.0.8",
        "192.0.2.1",
        "192.88.99.1",
        "192.168.1.7",
        "198.18.0.1",
        "198.19.255.255",
        "198.51.100.1",
        "203.0.113.9",
        "224.0.0.251",
        "240.0.0.1",
        "255.255.255.255",
    ] {
        assert!(!public(host), "{host}");
    }
}

#[test]
fn special_ipv6_blocks_are_not() {
    for host in [
        "::",
        "::1",
        "::10.0.0.1",
        "100::1",
        "fc00::1",
        "fd12::1",
        "fe80::1",
        "fec0::1",
        "ff02::fb",
        "2001::1",
        "2001:10::1",
        "2001:db8::1",
        "2002:a00:1::1",
        "3fff::1",
        "5f00::1",
        "64:ff9b:1::1",
    ] {
        assert!(!public(host), "{host}");
    }
}

#[test]
fn an_ipv4_address_inside_decides() {
    assert!(public("::ffff:1.1.1.1"));
    assert!(!public("::ffff:192.168.1.7"));
    assert!(public("64:ff9b::1.1.1.1"));
    assert!(!public("64:ff9b::10.0.0.1"));
}
