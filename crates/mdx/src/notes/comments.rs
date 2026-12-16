//! `%%comments%%` taken out before a note is parsed.

/// The comment remover.
pub(super) enum Comments {}

impl Comments {
    /// Takes %%comments%% out, inline or over several lines, outside fenced
    /// code. A removed line stays as an empty one and a comment inside a
    /// line becomes spaces of its length, so positions keep their place.
    pub(super) fn strip(text: &str) -> String {
        if !text.contains("%%") {
            return text.to_owned();
        }
        let mut out = String::with_capacity(text.len());
        let mut fence: Option<(u8, usize)> = None;
        let mut open = false;
        for (i, line) in text.split('\n').enumerate() {
            if i > 0 {
                out.push('\n');
            }
            if !open {
                if let Some(f) = Self::fence_of(line) {
                    match fence {
                        None => fence = Some(f),
                        Some((c, n)) if f.0 == c && Self::is_close(line, c, n) => fence = None,
                        Some(_) => {}
                    }
                    out.push_str(line);
                    continue;
                }
                if fence.is_some() {
                    out.push_str(line);
                    continue;
                }
            }
            open = Self::line(&mut out, line, open);
        }
        out
    }

    /// One line outside code, its comments blanked; says whether a
    /// comment is still open at its end.
    fn line(out: &mut String, line: &str, mut open: bool) -> bool {
        let mut rest = line;
        loop {
            match rest.find("%%") {
                None => {
                    if open {
                        Self::blank(out, rest);
                    } else {
                        out.push_str(rest);
                    }
                    return open;
                }
                Some(at) => {
                    if open {
                        Self::blank(out, &rest[..at + 2]);
                    } else {
                        out.push_str(&rest[..at]);
                        Self::blank(out, "%%");
                    }
                    open = !open;
                    rest = &rest[at + 2..];
                }
            }
        }
    }

    /// Spaces for each character, keeping a carriage return.
    fn blank(out: &mut String, text: &str) {
        for c in text.chars() {
            out.push(if c == '\r' { '\r' } else { ' ' });
        }
    }

    /// A fence's character and length when the line opens or closes one.
    fn fence_of(line: &str) -> Option<(u8, usize)> {
        let indent = line.len() - line.trim_start_matches(' ').len();
        if indent > 3 {
            return None;
        }
        let rest = &line[indent..];
        let c = *rest.as_bytes().first()?;
        if c != b'`' && c != b'~' {
            return None;
        }
        let n = rest.bytes().take_while(|&b| b == c).count();
        (n >= 3).then_some((c, n))
    }

    fn is_close(line: &str, c: u8, n: usize) -> bool {
        let t = line.trim();
        t.len() >= n && t.bytes().all(|b| b == c)
    }
}
