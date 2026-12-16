//! Matching a request path against a manifest's route patterns.

/// A route pattern: literal segments and whole-segment `{name}`s.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Pattern<'a>(pub &'a str);

impl Pattern<'_> {
    /// The `{name}` segments of `path`, decoded, when it matches; `None`
    /// when it does not, or a segment is not UTF-8.
    #[must_use]
    pub fn matches(&self, path: &str) -> Option<Vec<(String, String)>> {
        let mut pat = self.0.split('/');
        let mut got = path.split('/');
        let mut params = Vec::new();
        loop {
            match (pat.next(), got.next()) {
                (None, None) => return Some(params),
                (Some(p), Some(g)) => {
                    if let Some(name) = p.strip_prefix('{').and_then(|s| s.strip_suffix('}')) {
                        if g.is_empty() {
                            return None;
                        }
                        params.push((name.to_string(), Pattern::decode_segment(g)?));
                    } else if p != g {
                        return None;
                    }
                }
                _ => return None,
            }
        }
    }

    /// How many segments are literal: the more, the better the match.
    #[must_use]
    pub fn literal_segments(&self) -> usize {
        self.0.split('/').filter(|s| !s.starts_with('{')).count()
    }

    /// Percent-decode one path segment; `None` for one that is not UTF-8.
    fn decode_segment(seg: &str) -> Option<String> {
        let bytes = seg.as_bytes();
        let mut out = Vec::with_capacity(bytes.len());
        let mut i = 0;
        while i < bytes.len() {
            if bytes[i] == b'%'
                && i + 2 < bytes.len()
                && let Some(b) = std::str::from_utf8(&bytes[i + 1..i + 3])
                    .ok()
                    .and_then(|h| u8::from_str_radix(h, 16).ok())
            {
                out.push(b);
                i += 3;
                continue;
            }
            out.push(bytes[i]);
            i += 1;
        }
        String::from_utf8(out).ok()
    }
}
