//! One machine, as its definition describes it.

use roxmltree::{Document, Node};

use crate::{Error, Result};

/// The XML namespaces of a definition's `<metadata>`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Namespace {
    /// What `LosOS` notes on a machine: its label, template and person.
    Machine,
}

impl Namespace {
    /// The namespace's name.
    #[must_use]
    pub fn uri(self) -> &'static str {
        match self {
            Namespace::Machine => "https://losos-project.github.io/xmlns/pm-machine/1",
        }
    }
}

/// One machine, as its definition describes it.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Machine {
    /// Its name.
    pub name: String,
    /// Its UUID, which a new machine under the same name does not get.
    pub uuid: String,
    /// Whether it runs.
    pub running: bool,
    /// Its vsock address, while it runs.
    pub cid: Option<u32>,
    /// The person it was made for, when it was made for one.
    pub person: Option<String>,
    /// The name of its label's colour, when it has one.
    pub label: Option<String>,
    /// The template it was made from, when it was made from one.
    pub template: Option<String>,
    /// Whether the OS runs a part of itself in it.
    pub service: bool,
}

impl Machine {
    /// Reads a machine from its definition, a libvirt domain's XML.
    ///
    /// # Errors
    /// The definition does not parse, or has no name or UUID.
    pub fn read(definition: &str, running: bool) -> Result<Machine> {
        let document =
            Document::parse(definition).map_err(|error| Error::Definition(error.to_string()))?;
        let domain = document.root_element();
        let required = |tag: &str| {
            Machine::text(Machine::child(domain, tag))
                .ok_or_else(|| Error::Definition(format!("it has no <{tag}>")))
        };
        let ours = Machine::child(domain, "metadata")
            .and_then(|metadata| Machine::noted(metadata, "machine"));
        let note = |tag: &str| ours.and_then(|ours| Machine::noted(ours, tag));
        Ok(Machine {
            name: required("name")?,
            uuid: required("uuid")?,
            running,
            cid: Machine::address(domain).filter(|_| running),
            person: Machine::text(note("person")),
            label: Machine::text(note("label")),
            template: note("template")
                .and_then(|template| template.attribute("name"))
                .map(str::to_owned),
            service: Machine::text(note("service")).as_deref() == Some("true"),
        })
    }

    /// The `address` of its `<vsock>`'s `<cid>`.
    fn address(domain: Node) -> Option<u32> {
        let devices = Machine::child(domain, "devices")?;
        let vsock = Machine::child(devices, "vsock")?;
        Machine::child(vsock, "cid")?
            .attribute("address")?
            .parse()
            .ok()
    }

    fn child<'a, 'input>(of: Node<'a, 'input>, tag: &str) -> Option<Node<'a, 'input>> {
        of.children().find(|node| node.has_tag_name(tag))
    }

    /// The child `tag` of `of` in this project's namespace.
    fn noted<'a, 'input>(of: Node<'a, 'input>, tag: &str) -> Option<Node<'a, 'input>> {
        of.children()
            .find(|node| node.has_tag_name((Namespace::Machine.uri(), tag)))
    }

    fn text(node: Option<Node>) -> Option<String> {
        node?
            .text()
            .map(str::trim)
            .filter(|text| !text.is_empty())
            .map(str::to_owned)
    }
}
