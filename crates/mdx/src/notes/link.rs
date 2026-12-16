//! `Note#Heading|shown`: a wikilink or embed's text, read into its parts.

use crate::render::Html;

/// `Note#Heading|shown` in parts. A pipe escaped for a table (`\|`)
/// counts as the pipe.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LinkParts {
    /// The note or file, empty for a place in this note.
    pub target: String,
    /// The heading or `^block`, `#` between parts read as a space.
    pub sub: String,
    /// What it shows instead, after the pipe.
    pub alias: Option<String>,
}

impl LinkParts {
    /// The text between `[[` and `]]`, in parts.
    #[must_use]
    pub fn parse(inner: &str) -> LinkParts {
        let text = inner.replace("\\|", "|");
        let (head, alias) = match text.split_once('|') {
            Some((h, a)) => (h, Some(a.trim().to_owned()).filter(|a| !a.is_empty())),
            None => (text.as_str(), None),
        };
        let (target, sub) = match head.split_once('#') {
            Some((t, s)) => (t, s.replace('#', " ")),
            None => (head, String::new()),
        };
        LinkParts {
            target: target.trim().to_owned(),
            sub: sub.split_whitespace().collect::<Vec<_>>().join(" "),
            alias,
        }
    }

    /// The text a link shows.
    #[must_use]
    pub fn shown(&self) -> String {
        if let Some(a) = &self.alias {
            return a.clone();
        }
        let sub = self.sub.trim_start_matches('^');
        if self.target.is_empty() {
            sub.to_owned()
        } else if self.sub.is_empty() {
            self.target.clone()
        } else {
            format!("{} > {sub}", self.target)
        }
    }

    /// The id a `#part` of a note lands on: a block's `^id` as it is, a
    /// heading by the writer's own slug.
    pub(super) fn anchor(&self) -> String {
        if self.sub.starts_with('^') {
            self.sub.clone()
        } else {
            Html::slug(&self.sub)
        }
    }

    /// The target's extension, lower case.
    pub(super) fn ext(&self) -> String {
        self.target
            .rsplit_once('.')
            .map(|(_, e)| e.to_ascii_lowercase())
            .unwrap_or_default()
    }

    /// `300` or `300x200`, an embed's size after the pipe.
    pub(super) fn size(&self) -> Option<(String, Option<String>)> {
        let alias = self.alias.as_deref()?;
        let (w, h) = match alias.split_once('x') {
            Some((w, h)) => (w, Some(h)),
            None => (alias, None),
        };
        let digits =
            |s: &str| !s.is_empty() && s.len() <= 5 && s.bytes().all(|b| b.is_ascii_digit());
        if !digits(w) || h.is_some_and(|h| !digits(h)) {
            return None;
        }
        Some((w.to_owned(), h.map(str::to_owned)))
    }
}

/// What an embedded file is, by its extension.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Media {
    Image,
    Audio,
    Video,
    Pdf,
}

impl Media {
    pub(super) fn of(ext: &str) -> Option<Media> {
        match ext {
            "png" | "jpg" | "jpeg" | "gif" | "webp" | "avif" | "bmp" | "svg" => Some(Media::Image),
            "mp3" | "wav" | "m4a" | "ogg" | "flac" | "3gp" | "webm" => Some(Media::Audio),
            "mp4" | "mov" | "mkv" | "ogv" => Some(Media::Video),
            "pdf" => Some(Media::Pdf),
            _ => None,
        }
    }
}
