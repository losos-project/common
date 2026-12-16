//! Equations as `MathML`, written here so a page draws them with no script:
//! browsers lay `MathML` Core out themselves. math-core turns the `TeX` into
//! `MathML` and keeps the `TeX` beside it as an annotation, which Pandoc reads
//! back on export. Its output still passes the allowlist (`sanitize/`).

use crate::limit::Limit;
use math_core::{LatexToMathML, MathCoreConfig, MathDisplay};
use std::sync::OnceLock;

/// `TeX` to `MathML`, bounded by [`Limit::Tex`] and [`Limit::TexNesting`].
pub struct Equation;

impl Equation {
    fn converter() -> Option<&'static LatexToMathML> {
        static C: OnceLock<Option<LatexToMathML>> = OnceLock::new();
        C.get_or_init(|| {
            let config = MathCoreConfig {
                annotation: true,
                // An unknown command is drawn as itself, marked, rather than
                // losing the whole equation.
                ignore_unknown_commands: true,
                id_prefix: "mdx-eq-".into(),
                ..Default::default()
            };
            LatexToMathML::new(config, Vec::new()).ok()
        })
        .as_ref()
    }

    /// How deep `tex` nests: braces, `\left`, `\begin`, and commands that
    /// take the next token as an argument without braces (`\sqrt\sqrt x`).
    #[must_use]
    pub fn nesting(tex: &str) -> usize {
        let (mut depth, mut deepest, mut run) = (0usize, 0usize, 0usize);
        let mut chars = tex.chars().peekable();
        while let Some(c) = chars.next() {
            match c {
                '{' => depth += 1,
                '}' => depth = depth.saturating_sub(1),
                '\\' => {
                    let mut name = String::new();
                    while let Some(&n) = chars.peek() {
                        if !n.is_ascii_alphabetic() {
                            break;
                        }
                        name.push(n);
                        chars.next();
                    }
                    // A run of commands with nothing between them nests.
                    run = match name.as_str() {
                        "left" | "begin" => {
                            depth += 1;
                            0
                        }
                        "right" | "end" => {
                            depth = depth.saturating_sub(1);
                            0
                        }
                        "" => {
                            chars.next();
                            0
                        }
                        _ => run + 1,
                    };
                    deepest = deepest.max(depth + run);
                    continue;
                }
                _ => {}
            }
            if !c.is_whitespace() {
                run = 0;
            }
            deepest = deepest.max(depth);
        }
        deepest
    }

    /// `tex` as a `<math>` element.
    ///
    /// # Errors
    /// Why it cannot be one: too long, too deep, or `TeX` math-core cannot read.
    pub fn mathml(tex: &str, block: bool) -> Result<String, String> {
        if tex.len() > Limit::Tex.get() {
            return Err(format!("longer than {} bytes", Limit::Tex.get()));
        }
        if Self::nesting(tex) > Limit::TexNesting.get() {
            return Err(format!(
                "nested deeper than {} levels",
                Limit::TexNesting.get()
            ));
        }
        let display = if block {
            MathDisplay::Block
        } else {
            MathDisplay::Inline
        };
        Self::converter()
            .ok_or_else(|| "no converter".to_string())?
            .convert_with_local_state(tex, display)
            .map(|r| r.mathml)
            .map_err(|e| e.to_string())
    }
}
