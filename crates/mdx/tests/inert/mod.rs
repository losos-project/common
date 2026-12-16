//! What every hostile test asks of an output: inert HTML.

mod allowed;

use allowed::Allowed;
use losos_mdx::Rendered;

/// A tag in the output: its name and its attributes, values unescaped.
struct Tag {
    name: String,
    attrs: Vec<(String, String)>,
}

/// The output's tags. render.rs and ammonia write every attribute as
/// `name="value"` with `"` escaped, so this is enough to read them back.
fn tags(html: &str) -> Vec<Tag> {
    let mut out = Vec::new();
    for chunk in html.split('<').skip(1) {
        if chunk.starts_with('/') {
            continue;
        }
        let inside = chunk.split('>').next().unwrap_or("");
        let name: String = inside
            .chars()
            .take_while(char::is_ascii_alphanumeric)
            .collect();
        let mut attrs = Vec::new();
        let mut rest = &inside[name.len()..];
        loop {
            rest = rest.trim_start();
            if rest.is_empty() {
                break;
            }
            let key: String = rest
                .chars()
                .take_while(|c| !c.is_whitespace() && *c != '=')
                .collect();
            rest = &rest[key.len()..];
            let mut value = String::new();
            if let Some(r) = rest.strip_prefix("=\"") {
                let end = r.find('"').expect("a closed attribute");
                value = r[..end]
                    .replace("&quot;", "\"")
                    .replace("&lt;", "<")
                    .replace("&gt;", ">")
                    .replace("&amp;", "&");
                rest = &r[end + 1..];
            }
            if key.is_empty() {
                break;
            }
            attrs.push((key.to_ascii_lowercase(), value));
        }
        out.push(Tag {
            name: name.to_ascii_lowercase(),
            attrs,
        });
    }
    out
}

/// The things no output may hold, whatever went in.
pub(crate) fn assert_inert(r: &Rendered, source: &str) {
    for tag in tags(&r.html) {
        assert!(
            Allowed::tags().contains(&tag.name.as_str()),
            "<{}> survived in {source:?}: {}",
            tag.name,
            r.html
        );
        for (key, value) in &tag.attrs {
            assert!(
                !key.starts_with("on")
                    && !["style", "srcset", "formaction", "background"].contains(&key.as_str())
                    && !key.contains(':'),
                "{key} survived in {source:?}: {}",
                r.html
            );
            if ["href", "src", "data-src"].contains(&key.as_str()) {
                let squashed: String = value
                    .chars()
                    .filter(|c| !c.is_whitespace() && !c.is_control())
                    .collect::<String>()
                    .to_ascii_lowercase();
                for scheme in ["javascript:", "vbscript:", "data:"] {
                    assert!(
                        !squashed.starts_with(scheme),
                        "{key}={value} survived in {source:?}"
                    );
                }
            }
            if key == "class" {
                for token in value.split_whitespace() {
                    assert!(
                        [
                            "callout",
                            "contains-task-list",
                            "footnote",
                            "language-",
                            "math-",
                            "mdx-",
                            "menclose-",
                            "page-break",
                            "task-",
                            "losos-",
                            "is-"
                        ]
                        .iter()
                        .any(|p| token.starts_with(p)),
                        "class {token} survived in {source:?}"
                    );
                }
            }
        }
    }
}
