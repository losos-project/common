//! A manifest's routes: methods, patterns, body limits.

use super::Manifest;
use super::raw::RawRoute;
use super::rules::Rules;
use super::types::Route;
use crate::bound::Bound;
use crate::error::{LoadError, LoadResult};

impl Manifest {
    pub(super) fn routes(raw: Vec<RawRoute>) -> LoadResult<Vec<Route>> {
        let mut routes: Vec<Route> = Vec::new();
        for r in raw {
            let method = r.method.to_ascii_uppercase();
            if !matches!(method.as_str(), "GET" | "POST" | "PUT" | "DELETE" | "PATCH") {
                return Err(LoadError::new(format!(
                    "route {} {}: unknown method",
                    r.method, r.path
                )));
            }
            if !(r.path.starts_with("/api/") || r.path.starts_with("/internal/"))
                || !Rules::is_route_pattern(&r.path)
            {
                return Err(LoadError::new(format!(
                    "route {}: not an /api/ or /internal/ path pattern",
                    r.path
                )));
            }
            let ceiling = Bound::MaxBodyCeiling.bytes();
            let max_body = r.max_body.unwrap_or(Bound::DefaultMaxBody.bytes());
            if max_body > ceiling {
                return Err(LoadError::new(format!(
                    "route {}: maxBody is over {ceiling}",
                    r.path
                )));
            }
            if r.unguarded && method != "GET" {
                return Err(LoadError::new(format!(
                    "route {method} {}: only a GET may be unguarded",
                    r.path
                )));
            }
            if routes
                .iter()
                .any(|x| x.method == method && x.path == r.path)
            {
                return Err(LoadError::new(format!(
                    "route {method} {} is listed twice",
                    r.path
                )));
            }
            routes.push(Route {
                method,
                path: r.path,
                max_body,
                unguarded: r.unguarded,
            });
        }
        Ok(routes)
    }
}
