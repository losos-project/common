//! The browser's way in: the static methods of the JavaScript class `Mdx`.
//! `Mdx.render(source, flavour, resolver, lang)` gives the [`Rendered`]
//! result as JSON, and `Mdx.tree(source, flavour)` the mdast the WYSIWYG
//! editor builds its document from. The resolver is a plain JS object with
//! `note`, `file` and `href` methods, each optional.

use crate::notes::Note;
use crate::page::Registry;
use crate::{Equation, Flavour, Lang, Plain, Rendered, Resolver};
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
extern "C" {
    /// `{ note?(target), file?(target), href?(path, sub) }` from the page.
    pub type JsResolver;

    #[wasm_bindgen(method, structural, catch, js_name = note)]
    fn js_note(this: &JsResolver, target: &str) -> Result<JsValue, JsValue>;
    #[wasm_bindgen(method, structural, catch, js_name = file)]
    fn js_file(this: &JsResolver, target: &str) -> Result<JsValue, JsValue>;
    #[wasm_bindgen(method, structural, catch, js_name = href)]
    fn js_href(this: &JsResolver, path: &str, sub: &str) -> Result<JsValue, JsValue>;
}

impl Resolver for JsResolver {
    fn note(&self, target: &str) -> Option<String> {
        self.js_note(target).ok().and_then(|v| v.as_string())
    }
    fn file(&self, target: &str) -> Option<String> {
        self.js_file(target).ok().and_then(|v| v.as_string())
    }
    fn href(&self, path: &str, sub: &str) -> String {
        self.js_href(path, sub)
            .ok()
            .and_then(|v| v.as_string())
            .unwrap_or_else(|| Plain.href(path, sub))
    }
}

/// The crate as JavaScript sees it.
#[wasm_bindgen(js_name = Mdx)]
pub struct Exports;

impl Exports {
    /// "md" is Markdown; anything else MDX.
    fn flavour(name: &str) -> Flavour {
        if name == "md" {
            Flavour::Md
        } else {
            Flavour::Mdx
        }
    }

    fn json(rendered: &Rendered) -> Result<String, JsError> {
        serde_json::to_string(rendered).map_err(|e| JsError::new(&e.to_string()))
    }

    fn error(e: impl std::fmt::Display) -> JsError {
        JsError::new(&e.to_string())
    }
}

#[wasm_bindgen(js_class = Mdx)]
impl Exports {
    /// A document as `Rendered` JSON; `flavour` is "mdx" or "md". A document
    /// that does not parse throws, with the place in the message.
    ///
    /// # Errors
    /// What [`Flavour::parse`] refuses.
    pub fn render(
        source: &str,
        flavour: &str,
        resolver: Option<JsResolver>,
        lang: Option<String>,
    ) -> Result<String, JsError> {
        let mut parsed = Self::flavour(flavour).parse(source).map_err(Self::error)?;
        parsed.lang = lang;
        let rendered = match resolver {
            Some(r) => parsed.render(&r),
            None => parsed.render(&Plain),
        };
        Self::json(&rendered)
    }

    /// The parse of a document, as `{ tree, problems }` JSON: mdast with
    /// positions, and the reserved names already refused.
    ///
    /// # Errors
    /// What [`Flavour::parse`] refuses.
    pub fn tree(source: &str, flavour: &str) -> Result<String, JsError> {
        let parsed = Self::flavour(flavour).parse(source).map_err(Self::error)?;
        serde_json::to_string(&serde_json::json!({
            "tree": parsed.tree_json(),
            "problems": parsed.problems,
        }))
        .map_err(Self::error)
    }

    /// An equation as `MathML`, the same the server writes; undefined for
    /// `TeX` that does not read, which the page then shows as it is.
    #[must_use]
    pub fn mathml(tex: &str, block: bool) -> Option<String> {
        Equation::mathml(tex, block).ok()
    }

    /// A `<Date>`'s words, the same the server writes.
    #[must_use]
    pub fn date(value: &str, long: bool, tag: &str) -> String {
        Lang::from_tag(tag).format_date(value, long)
    }

    /// A note as `Rendered` JSON, Obsidian's syntax and all; `flavour` is
    /// "mdx" (a `.note`) or "md".
    ///
    /// # Errors
    /// What [`Note::render`] refuses.
    #[wasm_bindgen(js_name = renderNote)]
    pub fn render_note(
        source: &str,
        flavour: &str,
        resolver: Option<JsResolver>,
    ) -> Result<String, JsError> {
        let flavour = Self::flavour(flavour);
        let rendered = match resolver {
            Some(r) => Note::render(source, flavour, &r),
            None => Note::render(source, flavour, &Plain),
        }
        .map_err(Self::error)?;
        Self::json(&rendered)
    }

    /// A `.md` note's text as a `.note`'s.
    ///
    /// # Errors
    /// What [`Note::from_markdown`] refuses, with the line.
    #[wasm_bindgen(js_name = toNote)]
    pub fn to_note(source: &str) -> Result<String, JsError> {
        Note::from_markdown(source).map_err(Self::error)
    }

    /// A page as `Rendered` JSON, against `registry` (`blocks.json`'s text)
    /// for the page named `page`.
    ///
    /// # Errors
    /// A registry that does not read, a page it lacks, or one that does not parse.
    pub fn page(source: &str, registry: &str, page: &str) -> Result<String, JsError> {
        let registry = Registry::from_json(registry).map_err(Self::error)?;
        let spec = registry
            .page(page)
            .ok_or_else(|| JsError::new(&format!("no page {page}")))?;
        Self::json(&spec.render(source).map_err(Self::error)?)
    }
}
