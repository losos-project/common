//! The units a caller may name and what it may ask of them.

/// What can be asked of a unit, as the bus and polkit's `$(verb)` name it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Verb {
    /// Start the unit.
    Start,
    /// Stop it.
    Stop,
    /// Stop it if it runs, then start it.
    Restart,
    /// Ask it to reload its configuration.
    Reload,
}

impl Verb {
    const ALL: [Self; 4] = [Self::Start, Self::Stop, Self::Restart, Self::Reload];

    /// The verb's name on the bus.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Start => "start",
            Self::Stop => "stop",
            Self::Restart => "restart",
            Self::Reload => "reload",
        }
    }

    /// The verb a name from [`Verb::as_str`] stands for.
    #[must_use]
    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|verb| verb.as_str() == name)
    }
}

/// A unit's name, checked: it carries a unit type's suffix and holds no
/// path, no option and no space.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Unit(String);

/// The suffixes systemd gives its unit types.
#[derive(Clone, Copy)]
enum Suffix {
    Service,
    Socket,
    Target,
    Timer,
    Path,
    Mount,
    Automount,
    Swap,
    Slice,
    Scope,
    Device,
}

impl Suffix {
    const ALL: [Self; 11] = [
        Self::Service,
        Self::Socket,
        Self::Target,
        Self::Timer,
        Self::Path,
        Self::Mount,
        Self::Automount,
        Self::Swap,
        Self::Slice,
        Self::Scope,
        Self::Device,
    ];

    const fn as_str(self) -> &'static str {
        match self {
            Self::Service => ".service",
            Self::Socket => ".socket",
            Self::Target => ".target",
            Self::Timer => ".timer",
            Self::Path => ".path",
            Self::Mount => ".mount",
            Self::Automount => ".automount",
            Self::Swap => ".swap",
            Self::Slice => ".slice",
            Self::Scope => ".scope",
            Self::Device => ".device",
        }
    }
}

impl Unit {
    /// The unit `name` stands for: itself when it has a suffix, otherwise
    /// that name as a service, as systemctl reads it.
    ///
    /// # Errors
    ///
    /// The name is empty, too long or starts with a dash, or holds a
    /// character systemd never allows in a unit name.
    pub fn parse(name: &str) -> Result<Self, String> {
        let allowed = |c: char| c.is_ascii_alphanumeric() || ":-_.\\@".contains(c);
        if name.is_empty()
            || name.len() > 255
            || name.starts_with('-')
            || !name.chars().all(allowed)
        {
            return Err(format!("{name:?} is not a unit name"));
        }
        if Suffix::ALL.iter().any(|s| name.ends_with(s.as_str())) {
            Ok(Self(name.to_owned()))
        } else {
            Ok(Self(format!("{name}{}", Suffix::Service.as_str())))
        }
    }

    /// The name, with its suffix.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_bare_name_is_a_service() {
        assert_eq!(Unit::parse("sshd").unwrap().as_str(), "sshd.service");
        assert_eq!(
            Unit::parse("getty@tty1").unwrap().as_str(),
            "getty@tty1.service"
        );
    }

    #[test]
    fn a_suffixed_name_is_kept() {
        assert_eq!(
            Unit::parse("multi-user.target").unwrap().as_str(),
            "multi-user.target"
        );
        assert_eq!(
            Unit::parse("fstrim.timer").unwrap().as_str(),
            "fstrim.timer"
        );
    }

    #[test]
    fn paths_options_and_spaces_are_not_unit_names() {
        for name in ["", "/etc/passwd", "--now", "a b", "a;b", "a\nb"] {
            assert!(Unit::parse(name).is_err(), "{name:?}");
        }
    }

    #[test]
    fn verbs_round_trip() {
        for verb in Verb::ALL {
            assert_eq!(Verb::from_name(verb.as_str()), Some(verb));
        }
        assert_eq!(Verb::from_name("enable"), None);
    }
}
