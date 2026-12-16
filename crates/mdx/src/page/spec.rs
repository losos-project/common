//! `blocks.json`: each page, and the blocks it has with their props.

use crate::{Element, Prop};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// What a block's prop may hold.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "lowercase")]
pub enum BlockProp {
    /// Any text, up to 500 characters.
    Text,
    /// One of these words.
    Choice { values: Vec<String> },
    /// A whole number from 1 to 1000.
    Number,
    /// Present or not.
    Flag,
    /// A link: http, https, mailto or a path.
    Url,
}

impl BlockProp {
    /// Whether the prop takes `value`, or what it should have been.
    pub(crate) fn accepts(&self, value: &str) -> Result<(), String> {
        match self {
            BlockProp::Text if value.chars().count() <= 500 => Ok(()),
            BlockProp::Text => Err("at most 500 characters".to_string()),
            BlockProp::Choice { values } if values.iter().any(|v| v == value) => Ok(()),
            BlockProp::Choice { values } => Err(format!("one of {}", values.join(", "))),
            BlockProp::Number if Prop::Number.accepts(value) => Ok(()),
            BlockProp::Number => Err("a whole number from 1 to 1000".to_string()),
            BlockProp::Flag => Err("written without a value".to_string()),
            BlockProp::Url => {
                let v = value.trim();
                let scheme = v
                    .split_once(':')
                    .filter(|(s, _)| {
                        !s.is_empty()
                            && s.bytes()
                                .all(|b| b.is_ascii_alphanumeric() || b"+-.".contains(&b))
                    })
                    .map(|(s, _)| s.to_ascii_lowercase());
                match scheme.as_deref() {
                    None | Some("http" | "https" | "mailto") if v.len() <= 2048 => Ok(()),
                    None | Some("http" | "https" | "mailto") => {
                        Err("a link of at most 2048 characters".to_string())
                    }
                    Some(_) => Err("a link: http, https, mailto or a path".to_string()),
                }
            }
        }
    }
}

/// A prop of a block, as `blocks.json` gives it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PropSpec {
    #[serde(flatten)]
    pub kind: BlockProp,
    /// Without it the block is not drawn.
    #[serde(default)]
    pub required: bool,
    /// What it does, for the editor.
    #[serde(default)]
    pub about: String,
}

/// One block a page has.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct BlockSpec {
    /// What it shows, for the editor.
    #[serde(default)]
    pub about: String,
    #[serde(default)]
    pub props: BTreeMap<String, PropSpec>,
    /// Whether it takes MDX inside it (`<Section>…</Section>`).
    #[serde(default)]
    pub children: bool,
}

/// One page, as `blocks.json` gives it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PageSpec {
    /// Its name in the editor's list.
    pub title: String,
    /// Where it opens, for the editor's link.
    #[serde(default)]
    pub path: String,
    #[serde(default)]
    pub blocks: BTreeMap<String, BlockSpec>,
}

/// `blocks.json`: every page and its blocks.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Registry {
    pub pages: BTreeMap<String, PageSpec>,
}

/// `blocks.json` as it is read, before its names are checked.
#[derive(Deserialize)]
struct File {
    pages: BTreeMap<String, PageSpec>,
}

impl Registry {
    /// Reads `blocks.json`, refusing a page or block name that is not
    /// plain, and a block named like one of the document components.
    ///
    /// # Errors
    /// The JSON's error, or the name refused and why.
    pub fn from_json(json: &str) -> Result<Registry, String> {
        let file: File = serde_json::from_str(json).map_err(|e| e.to_string())?;
        for (id, page) in &file.pages {
            if !Self::page_id_ok(id) {
                return Err(format!("{id:?} is not a page name"));
            }
            for name in page.blocks.keys() {
                if !Self::block_name_ok(name) {
                    return Err(format!("{id}: {name:?} is not a block name"));
                }
                if Element::find(name).is_some() {
                    return Err(format!("{id}: {name} is the name of a document component"));
                }
            }
        }
        Ok(Registry { pages: file.pages })
    }

    /// The page named `id`.
    #[must_use]
    pub fn page(&self, id: &str) -> Option<&PageSpec> {
        self.pages.get(id)
    }

    /// The longest name a page or block may have.
    fn max_name() -> usize {
        64
    }

    /// A page's name: lowercase words, digits and dashes, with `.` between
    /// parts (`overview`, `settings.storage`), so it is one segment of a
    /// path and one file name.
    #[must_use]
    pub fn page_id_ok(id: &str) -> bool {
        !id.is_empty()
            && id.len() <= Self::max_name()
            && id.split('.').all(|part| {
                !part.is_empty()
                    && part.starts_with(|c: char| c.is_ascii_lowercase())
                    && part
                        .bytes()
                        .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
            })
    }

    /// A block's name: a capital, then letters and digits.
    fn block_name_ok(name: &str) -> bool {
        name.len() <= Self::max_name()
            && name.starts_with(|c: char| c.is_ascii_uppercase())
            && name.bytes().all(|b| b.is_ascii_alphanumeric())
    }

    /// The component names a page may use besides its blocks, for the
    /// editor's list.
    #[must_use]
    pub fn component_names() -> Vec<&'static str> {
        Element::all()
            .iter()
            .filter(|e| !e.is_intrinsic())
            .map(|e| e.name())
            .collect()
    }
}
