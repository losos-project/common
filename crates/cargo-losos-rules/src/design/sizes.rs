//! Sizes that stay the same with and without a touchscreen: a number in `px`
//! or `rems`, and GPUI's `gap_2` and `text_sm`, which count in rems.

use syn::visit::{self, Visit};

use super::calls::Called;
use super::numbers::Number;

/// A method of GPUI's `Styled` that sets a size a finger needs room for.
pub(crate) struct Sizes<'a> {
    method: &'a str,
}

impl<'a> Sizes<'a> {
    pub(crate) fn new(method: &'a str) -> Sizes<'a> {
        Sizes { method }
    }

    /// Gaps, padding, margins, heights and letter sizes. Widths, radii,
    /// borders and positions follow the content or the window.
    fn is_sized(name: &str) -> bool {
        matches!(
            name,
            "gap" | "gap_x" | "gap_y" | "p" | "px" | "py" | "pt" | "pb" | "pl" | "pr" | "m" | "mx"
        ) || matches!(
            name,
            "my" | "mt" | "mb" | "ml" | "mr" | "h" | "min_h" | "text_size" | "line_height"
        )
    }

    /// The largest number that is a line and no size: two pixels of height.
    fn hairline(&self) -> f64 {
        if matches!(self.method, "h" | "min_h") {
            2.0
        } else {
            0.0
        }
    }

    /// Whether the method itself is a size in rems: `gap_2`, `h_1p5`,
    /// `text_sm`; not `p_0`, `h_full` or `mx_auto`.
    fn counts_in_rems(&self) -> bool {
        let Some((name, step)) = self.method.rsplit_once('_') else {
            return false;
        };
        let text = name == "text"
            && matches!(
                step,
                "xs" | "sm" | "base" | "lg" | "xl" | "2xl" | "3xl" | "4xl"
            );
        text || (Self::is_sized(name)
            && step != "0"
            && step.starts_with(|first: char| first.is_ascii_digit()))
    }

    /// Whether the call with `args` sets a size that is the same everywhere.
    pub(crate) fn are_fixed<'ast>(&self, args: impl IntoIterator<Item = &'ast syn::Expr>) -> bool {
        if self.counts_in_rems() {
            return true;
        }
        let mut find = FindFixed {
            most: self.hairline(),
            found: false,
        };
        if Self::is_sized(self.method) {
            for arg in args {
                find.visit_expr(arg);
            }
        }
        find.found
    }
}

/// Looks for `px(4.0)` and `rems(0.5)` in an argument.
struct FindFixed {
    most: f64,
    found: bool,
}

impl<'ast> Visit<'ast> for FindFixed {
    fn visit_expr_call(&mut self, node: &'ast syn::ExprCall) {
        let called = Called::new(&node.func);
        let rems = called.is(&["rems", "rems_from_px"]);
        let most = if rems { 0.0 } else { self.most };
        if (rems || called.is(&["px"])) && node.args.iter().any(|arg| Number::is_over(most, arg)) {
            self.found = true;
        }
        visit::visit_expr_call(self, node);
    }
}
