//! Every design rule over one file's syntax tree. Test code is left out: a
//! test may say what it expects.

use proc_macro2::{Span, TokenStream, TokenTree};
use syn::Token;
use syn::punctuated::Punctuated;
use syn::visit::{self, Visit};

use super::calls::Called;
use super::literal::Literal;
use super::look::Look;
use super::rule::{Breach, DesignRule};
use super::settings::Settings;
use crate::attrs::Attributes;

/// Walks one parsed file and notes every rule it breaks.
pub(crate) struct SourceCheck<'a> {
    settings: &'a Settings,
    breaches: Vec<Breach>,
}

impl<'a> SourceCheck<'a> {
    pub(crate) fn check(file: &syn::File, settings: &'a Settings) -> Vec<Breach> {
        let mut check = SourceCheck {
            settings,
            breaches: Vec::new(),
        };
        check.visit_file(file);
        check.breaches
    }

    fn note(&mut self, rule: DesignRule, span: Span, what: impl Into<String>) {
        let line = span.start().line;
        self.breaches.push(Breach::new(rule, line, what));
    }

    fn string(&mut self, text: &str, span: Span) {
        if let Some(rule) = Literal::new(text).breaks() {
            self.note(rule, span, format!("{text:?}"));
        }
        if let Some((name, instead)) = self.settings.named_in(text) {
            let what = format!("{text:?} names {name:?}: {instead}");
            self.note(DesignRule::HardcodedName, span, what);
        }
    }

    /// The strings in a macro's input that is not a list of expressions.
    fn tokens(&mut self, tokens: TokenStream) {
        for token in tokens {
            match token {
                TokenTree::Group(group) => self.tokens(group.stream()),
                TokenTree::Literal(literal) => {
                    if let syn::Lit::Str(text) = syn::Lit::new(literal) {
                        self.string(&text.value(), text.span());
                    }
                }
                TokenTree::Ident(_) | TokenTree::Punct(_) => {}
            }
        }
    }
}

impl<'ast> Visit<'ast> for SourceCheck<'_> {
    /// Docs hold addresses and paths, and attributes name other things.
    fn visit_attribute(&mut self, _: &'ast syn::Attribute) {}

    fn visit_item_mod(&mut self, node: &'ast syn::ItemMod) {
        if !Attributes::new(&node.attrs).needs_test() {
            visit::visit_item_mod(self, node);
        }
    }

    fn visit_item_impl(&mut self, node: &'ast syn::ItemImpl) {
        if !Attributes::new(&node.attrs).needs_test() {
            visit::visit_item_impl(self, node);
        }
    }

    fn visit_item_fn(&mut self, node: &'ast syn::ItemFn) {
        let attrs = Attributes::new(&node.attrs);
        if !attrs.needs_test() && !attrs.is_test_function() {
            visit::visit_item_fn(self, node);
        }
    }

    fn visit_lit_str(&mut self, node: &'ast syn::LitStr) {
        self.string(&node.value(), node.span());
    }

    fn visit_macro(&mut self, node: &'ast syn::Macro) {
        let list = Punctuated::<syn::Expr, Token![,]>::parse_terminated;
        match node.parse_body_with(list) {
            Ok(exprs) => {
                for expr in &exprs {
                    self.visit_expr(expr);
                }
            }
            Err(_) => self.tokens(node.tokens.clone()),
        }
    }

    fn visit_expr_method_call(&mut self, node: &'ast syn::ExprMethodCall) {
        for rule in Look::method(node) {
            let what = format!("`.{}(..)`", node.method);
            self.note(rule, node.method.span(), what);
        }
        visit::visit_expr_method_call(self, node);
    }

    fn visit_expr_call(&mut self, node: &'ast syn::ExprCall) {
        if let Some(rule) = Look::call(node) {
            let what = format!("`{}(..)` with a value written out", Called::new(&node.func));
            self.note(rule, node.paren_token.span.open(), what);
        }
        visit::visit_expr_call(self, node);
    }

    fn visit_member(&mut self, node: &'ast syn::Member) {
        if let syn::Member::Named(name) = node
            && Look::is_gray_field(node)
        {
            self.note(DesignRule::GrayText, name.span(), format!("`{name}`"));
        }
    }

    fn visit_path(&mut self, node: &'ast syn::Path) {
        if let Some(rule) = Look::path(node)
            && let Some(last) = node.segments.last()
        {
            let what = format!("`{}`", last.ident);
            self.note(rule, last.ident.span(), what);
        }
        visit::visit_path(self, node);
    }
}
