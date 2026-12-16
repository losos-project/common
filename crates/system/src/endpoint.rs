//! The names the daemon and its callers agree on.

/// Where the daemon is on the system bus.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Endpoint {
    /// Its well-known name.
    Name,
    /// The one object it serves.
    Path,
    /// That object's interface.
    Interface,
}

impl Endpoint {
    /// The name as D-Bus spells it.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Name | Self::Interface => "org.losos1.System",
            Self::Path => "/org/losos1/System",
        }
    }
}

/// What polkit is asked about, one action for each thing the daemon does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    /// Starting, stopping, restarting and reloading a unit.
    ManageUnits,
    /// Installing the newest version of the system.
    Update,
}

impl Action {
    /// The action's id in `data/polkit-1/actions/`.
    #[must_use]
    pub const fn id(self) -> &'static str {
        match self {
            Self::ManageUnits => "org.losos1.system.manage-units",
            Self::Update => "org.losos1.system.update",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_name_and_the_interface_are_the_same_string() {
        assert_eq!(Endpoint::Name.as_str(), Endpoint::Interface.as_str());
    }

    #[test]
    fn every_action_is_in_the_polkit_file() {
        let file = include_str!("../data/polkit-1/actions/org.losos1.system.policy");
        for action in [Action::ManageUnits, Action::Update] {
            assert!(file.contains(&format!("<action id=\"{}\">", action.id())));
        }
    }
}
