//! The log reader: the journal, the unit list, redaction and the sign-in,
//! answering the three routes of [`crate`].

use crate::catalogue::Catalogue;
use crate::gate::{Access, Gate};
use crate::http::{Reply, Request};
use crate::journal::{Journal, Page};
use crate::params::Params;
use crate::query::{Limit, Query};
use losos_redact::Redactor;
use serde_json::json;

/// Everything the reader knows at start.
#[derive(Debug)]
pub struct Logs<G> {
    journal: Journal,
    catalogue: Catalogue,
    redactor: Redactor,
    gate: G,
    /// The group shown when a request names none.
    unit: String,
}

impl<G: Gate> Logs<G> {
    /// A reader of `journal` over `catalogue`, behind `gate`, showing
    /// `unit` (a group's id) when a request names none.
    #[must_use]
    pub fn new(journal: Journal, catalogue: Catalogue, gate: G, unit: &str) -> Self {
        Self {
            journal,
            catalogue,
            redactor: Redactor::new(losos_redact::Source::Log),
            gate,
            unit: unit.to_string(),
        }
    }

    #[must_use]
    pub fn catalogue(&self) -> &Catalogue {
        &self.catalogue
    }

    #[must_use]
    pub fn gate(&self) -> &G {
        &self.gate
    }

    /// The redactor for this request, hiding the gate's secrets too.
    #[must_use]
    pub fn redactor(&self) -> Redactor {
        self.redactor.clone().with_literals(self.gate.secrets())
    }

    /// The filter in `query`, with the reader's own default unit.
    ///
    /// # Errors
    ///
    /// A value the page never sends, named.
    pub fn params(&self, query: &str, limit: Limit) -> Result<Params, String> {
        Params::parse(query, &self.unit, limit)
    }

    /// Runs `q`, redacted. Blocks while journalctl runs.
    ///
    /// # Errors
    ///
    /// journalctl's complaint, redacted.
    pub fn search(&self, q: &Query) -> Result<Page, String> {
        self.journal.read(q, &self.redactor())
    }

    /// `GET /api/logs`: a page of lines as JSON, for an administrator.
    #[must_use]
    pub fn lines(&self, req: &Request) -> Reply {
        if let Some(refusal) = self.refusal(req) {
            return refusal;
        }
        let bad = |what: String| Reply::json(400, &json!({ "error": format!("bad {what}") }));
        let p = match self.params(req.query(), Limit::Page) {
            Ok(p) => p,
            Err(e) => return bad(e),
        };
        let q = match p.query(&self.catalogue) {
            Ok(q) => q,
            Err(e) => return bad(e),
        };
        let (page, error) = match self.search(&q) {
            Ok(page) => (page, None),
            Err(e) => (Page::default(), Some(e)),
        };
        let lines: Vec<serde_json::Value> = page
            .entries
            .iter()
            .map(|e| {
                let at = e.stamp();
                json!({
                    "cursor": e.cursor,
                    "date": at.date,
                    "time": at.time,
                    "stamp": at.rfc3339,
                    "unit": e.unit,
                    "pid": e.pid,
                    "priority": e.priority,
                    "message": e.message,
                })
            })
            .collect();
        Reply::json(
            200,
            &json!({
                "sources": self.catalogue.ids(),
                "unit": p.filter.unit,
                "lines": lines,
                "older": page.older,
                "newer": page.newer,
                "error": error,
            }),
        )
    }

    /// `GET /api/logs/download`: the lines as a file, for an administrator.
    #[must_use]
    pub fn api_download(&self, req: &Request) -> Reply {
        self.refusal(req)
            .unwrap_or_else(|| self.download(req.query()))
    }

    /// 401 for nobody, 403 for someone who is not an administrator.
    fn refusal(&self, req: &Request) -> Option<Reply> {
        let error = match self.gate.access(req) {
            Access::Admin => return None,
            Access::Refused => (403, "adminOnly"),
            Access::Nobody => (401, "signIn"),
        };
        Some(Reply::json(error.0, &json!({ "error": error.1 })))
    }
}
