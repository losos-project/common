//! Who the host says made the call.

use crate::Config;
use crate::wit::types as w;
use std::borrow::Cow;

/// A person the host's sign-in knows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Person {
    pub name: String,
    pub display_name: String,
    pub groups: Vec<String>,
    pub admin: bool,
}

/// Who made the call.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Principal {
    Anonymous,
    Spare,
    Person(Person),
    Edge,
    Host,
}

/// The caller of one request, as the host has checked it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Caller {
    pub principal: Principal,
    pub remote: String,
    pub section: String,
}

impl Caller {
    /// The signed-in person, if a person made the call.
    #[must_use]
    pub fn person(&self) -> Option<&Person> {
        match &self.principal {
            Principal::Person(p) => Some(p),
            _ => None,
        }
    }

    /// The spare key, an administrator, or the host itself.
    #[must_use]
    pub fn is_admin(&self) -> bool {
        match &self.principal {
            Principal::Spare | Principal::Host => true,
            Principal::Person(p) => p.admin,
            Principal::Anonymous | Principal::Edge => false,
        }
    }

    /// The name the audit log and the journal use. The host itself goes
    /// by the name it gives ([`Config::host_name`]).
    #[must_use]
    pub fn name(&self) -> Cow<'_, str> {
        match &self.principal {
            Principal::Anonymous => Cow::Borrowed("anonymous"),
            Principal::Spare => Cow::Borrowed("spare-key"),
            Principal::Person(p) => Cow::Borrowed(&p.name),
            Principal::Edge => Cow::Borrowed("edge"),
            Principal::Host => Cow::Owned(Config::host_name()),
        }
    }

    pub(crate) fn from_wit(c: w::Caller) -> Self {
        let principal = match c.principal {
            w::Principal::Anonymous => Principal::Anonymous,
            w::Principal::Spare => Principal::Spare,
            w::Principal::Person(p) => Principal::Person(Person {
                name: p.name,
                display_name: p.display_name,
                groups: p.groups,
                admin: p.admin,
            }),
            w::Principal::Edge => Principal::Edge,
            w::Principal::Host => Principal::Host,
        };
        Caller {
            principal,
            remote: c.remote,
            section: c.section,
        }
    }

    pub(crate) fn into_wit(self) -> w::Caller {
        let principal = match self.principal {
            Principal::Anonymous => w::Principal::Anonymous,
            Principal::Spare => w::Principal::Spare,
            Principal::Person(p) => w::Principal::Person(w::Person {
                name: p.name,
                display_name: p.display_name,
                groups: p.groups,
                admin: p.admin,
            }),
            Principal::Edge => w::Principal::Edge,
            Principal::Host => w::Principal::Host,
        };
        w::Caller {
            principal,
            remote: self.remote,
            section: self.section,
        }
    }
}
