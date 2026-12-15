//! The path rule itself (the handbook's `edge-federation.md`, "The box").

use crate::{Bans, Chosen, ClusterView, Edge, EdgePath, PathRule, Source, Tier};

impl PathRule<'_> {
    /// The edge to use: a gateway of the box's own secondary cluster, else
    /// an official edge (the current one, else the heaviest by
    /// [`PathRule::weight`]), else the configured edge, else none. Bans
    /// outrank everything, a live domain's hold outranks the rest, and the
    /// answer does not depend on the order of `edges`.
    #[must_use]
    pub fn choose(&self, edges: &[Edge]) -> Chosen {
        let no_bans = Bans::default();
        let bans = self.bans.unwrap_or(&no_bans);
        let open = Self::open(edges, bans);
        let current_banned = self.current_banned(edges, bans);
        let mut left_banned = self.current.filter(|_| current_banned).map(str::to_string);
        let current = self.current.filter(|_| !current_banned);
        if let Some(held) = self.hold {
            if bans.banned(&held.url, held.official_cluster.as_deref()) {
                left_banned = Some(held.url.clone());
            } else {
                return self.keep_hold(held, &open);
            }
        }
        let membership = self.membership(edges, &open);
        let secondary = membership
            .as_deref()
            .and_then(|cluster| Self::secondary(&open, cluster, current));
        let path = secondary.or_else(|| self.tertiary(&open, current));
        Chosen {
            path,
            cluster: membership,
            left_banned,
        }
    }

    /// The edges that may be chosen at all, in a canonical order so no pick
    /// depends on the order they arrived in.
    fn open<'e>(edges: &'e [Edge], bans: &Bans) -> Vec<&'e Edge> {
        let mut open: Vec<&Edge> = edges
            .iter()
            .filter(|e| e.tunnel.is_some() && !e.disabled())
            .filter(|e| !bans.banned(&e.url, e.official_cluster.as_deref()))
            .collect();
        open.sort_by_cached_key(|e| (e.url.clone(), format!("{e:?}")));
        open
    }

    /// Whether any edge at the current URL, or the URL itself, is banned.
    fn current_banned(&self, edges: &[Edge], bans: &Bans) -> bool {
        self.current.is_some_and(|current| {
            let mut matching = edges.iter().filter(|e| e.url == *current);
            match matching.next() {
                None => bans.banned(current, None),
                Some(first) => std::iter::once(first)
                    .chain(matching)
                    .any(|e| bans.banned(&e.url, e.official_cluster.as_deref())),
            }
        })
    }

    /// A held box stays on its edge, answering or not.
    fn keep_hold(&self, held: &EdgePath, open: &[&Edge]) -> Chosen {
        let path = open
            .iter()
            .find(|e| e.url == held.url)
            .map_or_else(|| held.clone(), |e| EdgePath::of(e));
        let cluster = self
            .member_of
            .map(str::to_string)
            .or_else(|| path.cluster.clone());
        Chosen {
            path: Some(path),
            cluster,
            left_banned: None,
        }
    }

    /// The box's cluster: the one it is in, else the one in reach with the
    /// most gateways, ties by name.
    fn membership(&self, edges: &[Edge], open: &[&Edge]) -> Option<String> {
        if let Some(cluster) = self.member_of {
            return Some(cluster.to_string());
        }
        ClusterView::gather(edges)
            .into_iter()
            .filter(|c| {
                open.iter()
                    .any(|e| e.tier == Tier::Secondary && e.cluster_key() == c.name)
            })
            .max_by(|a, b| {
                a.gateways
                    .len()
                    .cmp(&b.gateways.len())
                    .then_with(|| b.name.cmp(&a.name))
            })
            .map(|c| c.name)
    }

    /// A gateway of `cluster`: the current one while it answers, else the
    /// first by name. Another cluster's gateway is never taken.
    fn secondary(open: &[&Edge], cluster: &str, current: Option<&str>) -> Option<EdgePath> {
        let mine: Vec<&Edge> = open
            .iter()
            .copied()
            .filter(|e| e.tier == Tier::Secondary && e.cluster_key() == cluster)
            .collect();
        Self::stay(&mine, current).or_else(|| {
            mine.iter()
                .min_by_key(|e| e.member_name())
                .map(|e| EdgePath::of(e))
        })
    }

    /// Straight to an official edge, spread by weight, else the configured
    /// edge, else any tertiary one.
    fn tertiary(&self, open: &[&Edge], current: Option<&str>) -> Option<EdgePath> {
        let tertiary: Vec<&Edge> = open
            .iter()
            .copied()
            .filter(|e| e.tier == Tier::Tertiary)
            .collect();
        let officials: Vec<&Edge> = tertiary.iter().copied().filter(|e| e.official).collect();
        if !officials.is_empty() {
            return Self::stay(&officials, current).or_else(|| {
                officials
                    .iter()
                    .max_by_key(|e| Self::weight(self.seed, &e.url))
                    .map(|e| EdgePath::of(e))
            });
        }
        let configured: Vec<&Edge> = tertiary
            .iter()
            .copied()
            .filter(|e| e.source == Source::Configured)
            .collect();
        let pool = if configured.is_empty() {
            &tertiary
        } else {
            &configured
        };
        Self::stay(pool, current).or_else(|| pool.first().map(|e| EdgePath::of(e)))
    }

    /// The candidate the box is on now, when it is among them.
    fn stay(candidates: &[&Edge], current: Option<&str>) -> Option<EdgePath> {
        candidates
            .iter()
            .find(|e| Some(e.url.as_str()) == current)
            .map(|e| EdgePath::of(e))
    }
}
