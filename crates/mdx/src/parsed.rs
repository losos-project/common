//! A document read and parsed, where its links go, and what a page needs
//! to show it once it is written out.

use crate::date::Lang;
use crate::flavour::Flavour;
use crate::outcome::{Error, Heading, Link, Problem};
use crate::render::{Hook, Layout, Output};
use crate::sanitize::Allowlist;
use markdown::mdast::Node;
use serde::Serialize;
use std::collections::BTreeMap;

/// Attributes a pass adds to the element written for a node, keyed by the
/// node's start offset and the tag written for it.
pub type Attributes = BTreeMap<(usize, String), Vec<(String, String)>>;

/// Where the links in a document go. Notes, the knowledge-base pages and
/// Office each answer differently; the crate never decides.
pub trait Resolver {
    /// A note by the name a link gives it (`plan`, `trips/plan.md`), as its
    /// path, or None when there is none.
    fn note(&self, _target: &str) -> Option<String> {
        None
    }
    /// The address of a picture or other file the document names.
    fn file(&self, _target: &str) -> Option<String> {
        None
    }
    /// Where a note opens, with `heading` or `^block` when one is asked for.
    fn href(&self, path: &str, sub: &str) -> String {
        if sub.is_empty() {
            path.to_string()
        } else {
            format!("{path}#{sub}")
        }
    }
}

/// Links left as the document wrote them.
pub struct Plain;
impl Resolver for Plain {}

/// A document read and parsed, before it is written out. Notes' own syntax
/// (wikilinks, tags, callouts) is a pass over `tree` between
/// [`Flavour::parse`] and [`Parsed::render_with`].
#[derive(Clone, Debug)]
pub struct Parsed {
    pub flavour: Flavour,
    pub tree: Node,
    /// The front matter as written, without its fences.
    pub front_matter: Option<String>,
    pub problems: Vec<Problem>,
    /// `id`, `class` and `data-*` a pass adds on a paragraph, list item,
    /// heading, quote, table or code block. A list and its first item
    /// start at the same offset, so the tag is part of the key.
    pub attributes: Attributes,
    /// The reader's language, for what is written out in words (a
    /// `<Date>`) when the front matter names no `lang`. English else.
    pub lang: Option<String>,
}

/// What a page needs to show a document.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Rendered {
    pub html: String,
    /// The front matter as JSON, `{}` for an empty one, None without any or
    /// when it is not YAML this can read (then `properties_error` holds it).
    pub properties: Option<serde_json::Value>,
    pub properties_error: Option<String>,
    pub headings: Vec<Heading>,
    pub links: Vec<Link>,
    pub problems: Vec<Problem>,
}

impl Rendered {
    /// The document for an export: refused when anything in it was.
    ///
    /// # Errors
    /// [`Error::Refused`] with every problem, when there is one.
    pub fn strict(self) -> Result<Rendered, Error> {
        if self.problems.is_empty() {
            Ok(self)
        } else {
            Err(Error::Refused(self.problems))
        }
    }
}

impl Parsed {
    /// Writes the document out as sanitized HTML.
    #[must_use]
    pub fn render(&self, resolver: &dyn Resolver) -> Rendered {
        self.render_with(resolver, None)
    }

    /// Writes the document out, handing the reserved `losos:` elements a
    /// pass put in the tree to `hook`.
    #[must_use]
    pub fn render_with(&self, resolver: &dyn Resolver, hook: Option<&dyn Hook>) -> Rendered {
        self.finish(resolver, hook, Allowlist::Document, Layout::Screen)
    }

    /// Writes the document out for paper: each footnote in place, as
    /// `span.footnote-text`, for the layout to move to its page's foot.
    #[must_use]
    pub fn render_paged(&self, resolver: &dyn Resolver) -> Rendered {
        self.finish(resolver, None, Allowlist::Document, Layout::Paged)
    }

    /// Writes the tree out and runs an allowlist over the HTML.
    pub(crate) fn finish(
        &self,
        resolver: &dyn Resolver,
        hook: Option<&dyn Hook>,
        allowlist: Allowlist,
        layout: Layout,
    ) -> Rendered {
        let (properties, properties_error) = Self::properties(self.front_matter.as_deref());
        let lang = properties
            .as_ref()
            .and_then(|p| p.get("lang"))
            .and_then(|l| l.as_str())
            .or(self.lang.as_deref())
            .map_or(Lang::En, Lang::from_tag);
        let out = Output::write(self, resolver, hook, (lang, layout));
        let mut problems = self.problems.clone();
        problems.extend(out.problems);
        problems.sort_by_key(|p| (p.place.line, p.place.column));
        Rendered {
            html: allowlist.clean(&out.html),
            properties,
            properties_error,
            headings: out.headings,
            links: out.links,
            problems,
        }
    }

    /// Front matter as JSON. YAML that is not a mapping (a bare list, a
    /// string) is an error the page shows as written.
    fn properties(yaml: Option<&str>) -> (Option<serde_json::Value>, Option<String>) {
        let Some(yaml) = yaml else {
            return (None, None);
        };
        match serde_yaml::from_str::<serde_yaml::Value>(yaml) {
            Ok(serde_yaml::Value::Null) => (Some(serde_json::json!({})), None),
            Ok(v @ serde_yaml::Value::Mapping(_)) => match serde_json::to_value(v) {
                Ok(json) => (Some(json), None),
                Err(_) => (None, Some(yaml.to_string())),
            },
            _ => (None, Some(yaml.to_string())),
        }
    }

    /// The mdast as JSON (unist's shape, `type` on every node, positions
    /// kept), for the browser's editor.
    #[must_use]
    pub fn tree_json(&self) -> serde_json::Value {
        serde_json::to_value(&self.tree).unwrap_or(serde_json::Value::Null)
    }
}
