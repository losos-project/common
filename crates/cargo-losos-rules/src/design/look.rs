//! What one call says about the look: gray text, a colour or a font written
//! out, a page that scrolls without a bar, a frame of its own, a tick box
//! or a check mark.

use syn::visit::{self, Visit};

use super::calls::Called;
use super::numbers::Number;
use super::rule::DesignRule;
use super::sizes::Sizes;

/// Reads calls of GPUI's and the theme's functions.
pub(crate) struct Look;

impl Look {
    /// The rules a method call breaks.
    pub(crate) fn method(node: &syn::ExprMethodCall) -> Vec<DesignRule> {
        let name = node.method.to_string();
        let mut broken = Vec::new();
        match name.as_str() {
            "dim" if node.args.is_empty() => broken.push(DesignRule::GrayText),
            "text_color" if node.args.iter().any(FindFaint::in_expr) => {
                broken.push(DesignRule::GrayText);
            }
            "font_family" if node.args.iter().any(Self::is_text) => {
                broken.push(DesignRule::FixedFont);
            }
            "overflow_scroll" | "overflow_x_scroll" | "overflow_y_scroll" => {
                broken.push(DesignRule::BareScroll);
            }
            "border" | "border_1" | "border_2" | "border_3" | "border_4" => {
                broken.push(DesignRule::OwnFrame);
            }
            shadow if shadow == "shadow" || shadow.starts_with("shadow_") => {
                broken.push(DesignRule::OwnFrame);
            }
            _ => {}
        }
        if Sizes::new(&name).are_fixed(&node.args) {
            broken.push(DesignRule::FixedSize);
        }
        broken
    }

    /// The rule a function call breaks.
    pub(crate) fn call(node: &syn::ExprCall) -> Option<DesignRule> {
        let called = Called::new(&node.func);
        let colors = ["rgb", "rgba", "hsla", "hsl", "rgb8", "rgba8"];
        let plain = ["black", "white", "red", "green", "blue", "yellow"];
        let mixed = called.is(&colors) && node.args.first().is_some_and(Number::is_written);
        let named = node.args.is_empty() && plain.iter().any(|name| called.is_of("gpui", name));
        if mixed || named {
            Some(DesignRule::FixedColor)
        } else if called.is(&["font"]) && node.args.first().is_some_and(Self::is_text) {
            Some(DesignRule::FixedFont)
        } else {
            None
        }
    }

    /// The rule that naming `path` breaks: the theme's gray, a tick box or a
    /// check mark.
    pub(crate) fn path(path: &syn::Path) -> Option<DesignRule> {
        let called = Called::of(path);
        if called.is(&["muted_foreground"])
            || called.is_of("typography", "muted")
            || called.is_of("Color", "Muted")
        {
            Some(DesignRule::GrayText)
        } else if called.is_of("Role", "CheckBox")
            || called.is_of("IconName", "Check")
            || path
                .segments
                .iter()
                .any(|segment| segment.ident == "Checkbox")
        {
            Some(DesignRule::TickBox)
        } else {
            None
        }
    }

    /// Whether a field holds the theme's gray.
    pub(crate) fn is_gray_field(member: &syn::Member) -> bool {
        matches!(member, syn::Member::Named(name) if name == "muted_foreground" || name == "text_muted")
    }

    fn is_text(expr: &syn::Expr) -> bool {
        match expr {
            syn::Expr::Lit(lit) => matches!(lit.lit, syn::Lit::Str(_)),
            syn::Expr::MethodCall(call) => Self::is_text(&call.receiver),
            _ => false,
        }
    }
}

/// Looks for a colour made to fade: `.opacity(0.6)`, `.alpha(0.6)`.
struct FindFaint(bool);

impl FindFaint {
    fn in_expr(expr: &syn::Expr) -> bool {
        let mut find = FindFaint(false);
        find.visit_expr(expr);
        find.0
    }
}

impl<'ast> Visit<'ast> for FindFaint {
    fn visit_expr_method_call(&mut self, node: &'ast syn::ExprMethodCall) {
        self.0 |= ["opacity", "alpha"].iter().any(|name| node.method == name);
        visit::visit_expr_method_call(self, node);
    }
}
