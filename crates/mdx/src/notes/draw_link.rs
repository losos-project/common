//! Wikilinks and embeds as HTML, through the caller's resolver.

use super::draw::Draw;
use super::link::{LinkParts, Media};
use crate::render::Writer;

impl Draw {
    pub(super) fn wikilink(w: &mut Writer<'_>, link: &LinkParts) {
        let text = link.shown();
        if link.target.is_empty() {
            // [[#Heading]]: a place in this note.
            let href = format!("#{}", link.anchor());
            w.raw(&format!(
                "<a class=\"wikilink is-internal\"{}>",
                Self::attrs(&[("href", &href), ("data-sub", &link.sub)])
            ));
            w.text(&text);
            w.raw("</a>");
            return;
        }
        w.link_found(&link.target, false);
        let resolver = w.resolver();
        let open = match resolver.note(&link.target) {
            Some(path) => {
                let href = resolver.href(&path, &link.sub);
                format!(
                    "<a class=\"wikilink\"{}>",
                    Self::attrs(&[
                        ("href", &href),
                        ("data-note-path", &path),
                        ("data-sub", &link.sub)
                    ])
                )
            }
            None => match resolver.file(&link.target) {
                Some(file) => format!(
                    "<a class=\"wikilink is-file\"{}>",
                    Self::attrs(&[("href", &file)])
                ),
                None => format!(
                    "<a class=\"wikilink is-unresolved\"{}>",
                    Self::attrs(&[("href", "#"), ("data-note-target", &link.target)])
                ),
            },
        };
        w.raw(&open);
        w.text(&text);
        w.raw("</a>");
    }

    pub(super) fn embed(w: &mut Writer<'_>, link: &LinkParts) {
        w.link_found(&link.target, true);
        let resolver = w.resolver();
        if let Some(media) = Media::of(&link.ext())
            && let Some(file) = resolver.file(&link.target)
        {
            Self::media(w, link, media, &file);
            return;
        }
        if let Some(path) = resolver.note(&link.target) {
            // Filled in by the page, which has the other note's text.
            w.raw(&format!(
                "<span class=\"note-embed\"{}></span>",
                Self::attrs(&[("data-embed-path", &path), ("data-sub", &link.sub)])
            ));
        } else {
            w.raw(&format!(
                "<span class=\"embed-missing\"{}>",
                Self::attrs(&[("data-note-target", &link.target)])
            ));
            w.text(&link.target);
            w.raw("</span>");
        }
    }

    fn media(w: &mut Writer<'_>, link: &LinkParts, media: Media, file: &str) {
        match media {
            Media::Image => {
                let sized = link.size();
                let alt = match (&sized, &link.alias) {
                    (None, Some(a)) => a.clone(),
                    _ => link.target.clone(),
                };
                let (width, height) = sized.unwrap_or_default();
                let mut pairs = vec![("src", file), ("alt", alt.as_str())];
                if !width.is_empty() {
                    pairs.push(("data-width", width.as_str()));
                }
                if let Some(h) = &height {
                    pairs.push(("data-height", h.as_str()));
                }
                w.raw(&format!(
                    "<img class=\"embed-image\"{}>",
                    Self::attrs(&pairs)
                ));
            }
            Media::Pdf => {
                w.raw(&format!(
                    "<a class=\"wikilink is-file\"{}>",
                    Self::attrs(&[("href", file)])
                ));
                w.text(link.alias.as_deref().unwrap_or(&link.target));
                w.raw("</a>");
            }
            Media::Audio | Media::Video => {
                let kind = if media == Media::Audio {
                    "audio"
                } else {
                    "video"
                };
                w.raw(&format!(
                    "<span class=\"embed-media\"{}>",
                    Self::attrs(&[("data-kind", kind), ("data-src", file)])
                ));
                w.text(&link.target);
                w.raw("</span>");
            }
        }
    }
}
