//! What a request's query string asks for.

use crate::catalogue::Catalogue;
use crate::query::{Limit, Query, Span};

/// The filter a logs page shows and sends back.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Filter {
    /// A group's id or a unit's name.
    pub unit: String,
    pub priority: u8,
    pub span: String,
    pub text: String,
    pub follow: bool,
}

/// A request's filter and paging.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Params {
    pub filter: Filter,
    pub before: Option<String>,
    pub after: Option<String>,
    pub limit: usize,
}

impl Params {
    /// The filter in `query`, `unit` when it names none, with as many lines
    /// as `limit` allows.
    ///
    /// # Errors
    ///
    /// A value the page never sends, named.
    pub fn parse(query: &str, unit: &str, limit: Limit) -> Result<Self, String> {
        let mut p = Self {
            filter: Filter {
                unit: unit.to_string(),
                priority: 6,
                span: "boot".to_string(),
                text: String::new(),
                follow: false,
            },
            before: None,
            after: None,
            limit: limit.default_lines(),
        };
        for (k, v) in form_urlencoded::parse(query.as_bytes()) {
            match &*k {
                "unit" if !v.is_empty() => p.filter.unit = v.into_owned(),
                "priority" => {
                    p.filter.priority = v.parse().ok().filter(|n| *n <= 7).ok_or("priority")?;
                }
                "span" => {
                    Span::parse(&v).ok_or("span")?;
                    p.filter.span = v.into_owned();
                }
                "q" => {
                    if v.chars().count() > 200 {
                        return Err("q".into());
                    }
                    p.filter.text = v.trim().to_string();
                }
                "follow" => p.filter.follow = v == "1",
                "before" if !v.is_empty() => {
                    Query::cursor(&v).then_some(()).ok_or("before")?;
                    p.before = Some(v.into_owned());
                }
                "after" if !v.is_empty() => {
                    Query::cursor(&v).then_some(()).ok_or("after")?;
                    p.after = Some(v.into_owned());
                }
                "limit" => {
                    p.limit = v
                        .parse::<usize>()
                        .ok()
                        .filter(|n| *n >= 1)
                        .ok_or("limit")?
                        .min(limit.max_lines());
                }
                _ => {}
            }
        }
        Ok(p)
    }

    /// The search these ask for.
    ///
    /// # Errors
    ///
    /// `"unit"`: the unit is neither a group of `catalogue` nor a unit's name.
    pub fn query(&self, catalogue: &Catalogue) -> Result<Query, String> {
        Ok(Query {
            units: catalogue
                .resolve(&self.filter.unit)
                .ok_or_else(|| "unit".to_string())?,
            priority: self.filter.priority,
            span: Span::parse(&self.filter.span),
            text: self.filter.text.clone(),
            // Following always shows the newest lines.
            before: self.before.clone().filter(|_| !self.filter.follow),
            after: self.after.clone(),
            until_usec: None,
            limit: self.limit,
        })
    }
}
