//! The two plain-text answers: a download, and an excerpt for a problem
//! report.

use crate::catalogue::Units;
use crate::entry::Entry;
use crate::gate::Gate;
use crate::http::{Reply, Request};
use crate::query::{Limit, Query};
use crate::service::Logs;

impl<G: Gate> Logs<G> {
    /// The lines `query` asks for as a file, `losos-<unit>-<time>.log`.
    /// Checks nobody: the caller has (the API's route does, through
    /// [`Logs::api_download`]).
    #[must_use]
    pub fn download(&self, query: &str) -> Reply {
        let (p, q) = match self
            .params(query, Limit::Download)
            .and_then(|p| p.query(self.catalogue()).map(|q| (p, q)))
        {
            Ok(pq) => pq,
            Err(e) => return Reply::bare(400, &format!("bad {e}\n")),
        };
        match self.search(&q) {
            Ok(page) => {
                let unit: String = p
                    .filter
                    .unit
                    .chars()
                    .map(|c| {
                        if c.is_ascii_alphanumeric() || c == '-' {
                            c
                        } else {
                            '_'
                        }
                    })
                    .collect();
                let mut reply = Reply::text(200, page.entries.iter().map(Entry::text).collect());
                reply.attachment = Some(format!(
                    "losos-{unit}-{}.log",
                    chrono::Local::now().format("%Y%m%d-%H%M")
                ));
                reply
            }
            Err(e) => Self::failed(&e),
        }
    }

    /// `GET /internal/logs/excerpt?unit=&until=&lines=&priority=`: up to
    /// `lines` lines (50, at most 200) of a group or unit up to `until`
    /// (microseconds since 1970), as text. Only for the machine itself:
    /// 404 for anything the front web server forwarded.
    #[must_use]
    pub fn excerpt(&self, req: &Request) -> Reply {
        if req.forwarded() {
            return Reply::bare(404, "");
        }
        let mut unit = None;
        let mut until = None;
        let mut lines = Limit::Excerpt.default_lines();
        let mut priority = 6u8;
        for (k, v) in form_urlencoded::parse(req.query().as_bytes()) {
            match &*k {
                "unit" => unit = self.catalogue().resolve(&v),
                "until" => until = v.parse::<u64>().ok(),
                "lines" => {
                    lines = v
                        .parse::<usize>()
                        .unwrap_or(Limit::Excerpt.default_lines())
                        .clamp(1, Limit::Excerpt.max_lines());
                }
                "priority" => priority = v.parse::<u8>().unwrap_or(6).min(7),
                _ => {}
            }
        }
        let Some(units) = unit.filter(|u| *u != Units::All) else {
            return Reply::bare(400, "bad unit\n");
        };
        let q = Query {
            units,
            priority,
            span: None,
            text: String::new(),
            before: None,
            after: None,
            until_usec: until,
            limit: lines,
        };
        match self.search(&q) {
            Ok(page) => Reply::text(200, page.entries.iter().map(Entry::text).collect()),
            Err(e) => Self::failed(&e),
        }
    }

    /// 502 with journalctl's complaint.
    fn failed(e: &str) -> Reply {
        let mut reply = Reply::bare(502, &format!("{e}\n"));
        reply.no_store = true;
        reply
    }
}
