//! Which strings take something for granted.

use crate::design::{literal::Literal, rule::DesignRule, settings::Settings};

fn breaks(text: &str) -> Option<DesignRule> {
    Literal::new(text).breaks()
}

#[test]
fn an_address_written_out_is_one() {
    for text in [
        "https://dl.flathub.org/repo/",
        "http://127.0.0.1:8787/mcp",
        "see https://github.com/losos-project for more",
        "10.0.2.3",
        "http://[::1]:11434",
    ] {
        assert_eq!(breaks(text), Some(DesignRule::HardcodedAddress), "{text}");
    }
}

#[test]
fn a_scheme_a_name_and_nobodys_host_are_no_address() {
    for text in [
        "https://",
        "https://{host}/v2",
        "https://*",
        "https://example.org/page",
        "https://files.example/a",
        "http://www.w3.org/2000/svg",
        "https://losos-project.github.io/xmlns/pm-machine/1",
        "127.0.0.1",
        "::",
        "1.2",
    ] {
        assert_eq!(breaks(text), None, "{text}");
    }
}

#[test]
fn a_path_of_one_machine_is_one() {
    for text in ["/run/media", "/var/lib/flatpak", "/nix/store", "/tmp"] {
        assert_eq!(breaks(text), Some(DesignRule::HardcodedPath), "{text}");
    }
    for text in [
        "/proc/self/exe",
        "/etc/os-release",
        "/home has two disks",
        "/",
        "/tmpfs",
        "share/icons",
    ] {
        assert_eq!(breaks(text), None, "{text}");
    }
}

#[test]
fn a_colour_has_six_or_eight_digits() {
    assert_eq!(breaks("#f97362"), Some(DesignRule::FixedColor));
    assert_eq!(breaks("#f9736280"), Some(DesignRule::FixedColor));
    assert_eq!(breaks("#378"), None);
    assert_eq!(breaks("#section"), None);
}

#[test]
fn a_name_is_found_as_a_word() {
    let settings: Settings = serde_json::from_value(serde_json::json!({
        "names": { "flathub": "the remotes", "📄": "the type's icon" }
    }))
    .expect("settings");
    for text in ["Flathub", "https://dl.flathub.org", "flathub_beta"] {
        assert_eq!(settings.named_in(text), Some(("flathub", "the remotes")));
    }
    assert!(settings.named_in("📄").is_some());
    assert_eq!(settings.named_in("myflathubs"), None);
}

#[test]
fn a_check_mark_is_found_as_a_letter_and_as_an_icon() {
    for text in ["✓", "☑ Done", "object-select-symbolic"] {
        assert_eq!(breaks(text), Some(DesignRule::TickBox), "{text}");
    }
    assert_eq!(breaks("object-rotate-left"), None);
}
