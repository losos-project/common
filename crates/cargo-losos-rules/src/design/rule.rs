//! The design rules, by the names the record and the report use.

/// One design rule.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum DesignRule {
    GrayText,
    FixedSize,
    FixedColor,
    FixedFont,
    BareScroll,
    OwnFrame,
    TickBox,
    HardcodedAddress,
    HardcodedPath,
    HardcodedName,
    UnwantedCrate,
}

impl DesignRule {
    pub(crate) fn all() -> [DesignRule; 11] {
        [
            DesignRule::GrayText,
            DesignRule::FixedSize,
            DesignRule::FixedColor,
            DesignRule::FixedFont,
            DesignRule::BareScroll,
            DesignRule::OwnFrame,
            DesignRule::TickBox,
            DesignRule::HardcodedAddress,
            DesignRule::HardcodedPath,
            DesignRule::HardcodedName,
            DesignRule::UnwantedCrate,
        ]
    }

    /// Whether a rule has this name.
    pub(crate) fn is_known(name: &str) -> bool {
        Self::all().iter().any(|rule| rule.name() == name)
    }

    pub(crate) fn name(self) -> &'static str {
        match self {
            DesignRule::GrayText => "gray-text",
            DesignRule::FixedSize => "fixed-size",
            DesignRule::FixedColor => "fixed-color",
            DesignRule::FixedFont => "fixed-font",
            DesignRule::BareScroll => "bare-scroll",
            DesignRule::OwnFrame => "own-frame",
            DesignRule::TickBox => "tick-box",
            DesignRule::HardcodedAddress => "hardcoded-address",
            DesignRule::HardcodedPath => "hardcoded-path",
            DesignRule::HardcodedName => "hardcoded-name",
            DesignRule::UnwantedCrate => "unwanted-crate",
        }
    }

    /// The rule, and what to do instead.
    pub(crate) fn explain(self) -> &'static str {
        match self {
            DesignRule::GrayText => {
                "text has the theme's text colour; only an app's own description, a disabled \
                 item and the hint in an empty field are gray, each drawn by its one widget"
            }
            DesignRule::FixedSize => {
                "gaps, padding, heights and letter sizes come from `Measure`, which is smaller \
                 without a touchscreen; not from a number in `px` or from rems"
            }
            DesignRule::FixedColor => "a colour comes from the theme, never from a number",
            DesignRule::FixedFont => "a font comes from the theme, never from its name",
            DesignRule::BareScroll => "what scrolls is a `ScrollArea`, which shows its bar",
            DesignRule::OwnFrame => {
                "what is on a page has no frame, card or shadow; a warning and a field get \
                 theirs from the kit"
            }
            DesignRule::TickBox => {
                "what is on or off is a `Switch`, and the chosen one of several or a finished step \
                 has a dot; nothing has a tick box or a check mark"
            }
            DesignRule::HardcodedAddress => {
                "an address is a setting, or asked of the system; code does not hold it"
            }
            DesignRule::HardcodedPath => {
                "a path is a setting, or asked of the system (XDG, systemd's directories, PATH); \
                 code does not hold it"
            }
            DesignRule::HardcodedName => "ask the system for what nix/design-rules.json names",
            DesignRule::UnwantedCrate => "a crate that nix/design-rules.json gives up",
        }
    }
}

/// A rule broken once: where, and by what.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Breach {
    rule: DesignRule,
    line: usize,
    what: String,
}

impl Breach {
    pub(crate) fn new(rule: DesignRule, line: usize, what: impl Into<String>) -> Self {
        Breach {
            rule,
            line,
            what: what.into(),
        }
    }

    pub(crate) fn rule(&self) -> DesignRule {
        self.rule
    }

    pub(crate) fn line(&self) -> usize {
        self.line
    }

    pub(crate) fn what(&self) -> &str {
        &self.what
    }
}
