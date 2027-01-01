//! Whether an expression is a number written in the code.

/// Questions about one expression.
pub(crate) struct Number;

impl Number {
    /// The value of a number literal, with its sign and parentheses.
    fn literal(expr: &syn::Expr) -> Option<f64> {
        match expr {
            syn::Expr::Lit(lit) => match &lit.lit {
                syn::Lit::Int(int) => {
                    let value = int.base10_parse::<u32>().ok()?;
                    Some(f64::from(value))
                }
                syn::Lit::Float(float) => float.base10_parse().ok(),
                _ => None,
            },
            syn::Expr::Paren(inner) => Self::literal(&inner.expr),
            syn::Expr::Unary(inner) => Self::literal(&inner.expr),
            _ => None,
        }
    }

    /// Whether `expr` is a number over `most` written out, or chooses between
    /// numbers written out, as `if phone { 8.0 } else { 12.0 }` does.
    pub(crate) fn is_over(most: f64, expr: &syn::Expr) -> bool {
        match expr {
            syn::Expr::If(choice) => {
                Self::ends_over(most, &choice.then_branch)
                    || choice
                        .else_branch
                        .as_ref()
                        .is_some_and(|(_, other)| Self::is_over(most, other))
            }
            syn::Expr::Match(choice) => {
                choice.arms.iter().any(|arm| Self::is_over(most, &arm.body))
            }
            syn::Expr::Block(block) => Self::ends_over(most, &block.block),
            _ => Self::literal(expr).is_some_and(|value| value > most),
        }
    }

    fn ends_over(most: f64, block: &syn::Block) -> bool {
        matches!(block.stmts.last(), Some(syn::Stmt::Expr(last, None)) if Self::is_over(most, last))
    }

    /// Whether `expr` is a number, whatever its value.
    pub(crate) fn is_written(expr: &syn::Expr) -> bool {
        Self::literal(expr).is_some()
    }
}
