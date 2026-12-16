//! Tokens to a tree, by precedence: OR, AND, comparison, `&`, `+ -`,
//! `* / %`, `^` (right-associative), then the prefix operators.

use crate::expr::{BinaryOp, Expr, UnaryOp};
use crate::lex::{Lexer, Tok};

/// The bounds that keep recursion over a formula off the end of the stack.
#[derive(Clone, Copy)]
enum Limit {
    /// How deep brackets, arguments and prefix operators may nest.
    Depth = 64,
    /// How many operators and calls one formula may hold, which bounds the
    /// height of the tree for evaluating, compiling and dropping it.
    Operations = 256,
}

impl Limit {
    fn get(self) -> usize {
        self as usize
    }
}

/// A recursive-descent parser over one formula's tokens.
pub(crate) struct Parser {
    pub(crate) toks: Vec<Tok>,
    pub(crate) at: usize,
    depth: usize,
    operations: usize,
}

impl Parser {
    /// Reads a formula. A leading `=` is optional.
    pub(crate) fn read(source: &str) -> Result<Expr, String> {
        let source = source.strip_prefix('=').unwrap_or(source).trim();
        if source.is_empty() {
            return Err("empty formula".to_string());
        }
        let mut p = Self {
            toks: Lexer::tokens(source)?,
            at: 0,
            depth: 0,
            operations: 0,
        };
        let expr = p.or_expr()?;
        if p.at != p.toks.len() {
            return Err(format!(
                "unexpected {:?} at character {}",
                p.toks[p.at], p.at
            ));
        }
        Ok(expr)
    }

    /// Parses with `step` one level deeper, refusing past [`Limit::Depth`].
    pub(crate) fn nested<T>(
        &mut self,
        step: impl FnOnce(&mut Self) -> Result<T, String>,
    ) -> Result<T, String> {
        if self.depth >= Limit::Depth.get() {
            return Err("formula is nested too deeply".to_string());
        }
        self.depth += 1;
        let result = step(self);
        self.depth -= 1;
        result
    }

    /// Counts one operation, refusing past [`Limit::Operations`].
    pub(crate) fn node(&mut self) -> Result<(), String> {
        if self.operations >= Limit::Operations.get() {
            return Err("formula has too many operations".to_string());
        }
        self.operations += 1;
        Ok(())
    }

    fn eat_op(&mut self, op: &str) -> bool {
        let found = matches!(self.toks.get(self.at), Some(Tok::Op(o)) if *o == op);
        self.at += usize::from(found);
        found
    }

    fn eat_keyword(&mut self, keyword: &str) -> bool {
        let found = matches!(self.toks.get(self.at), Some(Tok::Ident(s)) if s.eq_ignore_ascii_case(keyword));
        self.at += usize::from(found);
        found
    }

    fn binary(&mut self, op: BinaryOp, left: Expr, right: Expr) -> Result<Expr, String> {
        self.node()?;
        Ok(Expr::Binary(op, Box::new(left), Box::new(right)))
    }

    pub(crate) fn or_expr(&mut self) -> Result<Expr, String> {
        let mut left = self.and_expr()?;
        while self.eat_keyword("OR") {
            let right = self.and_expr()?;
            left = self.binary(BinaryOp::Or, left, right)?;
        }
        Ok(left)
    }

    fn and_expr(&mut self) -> Result<Expr, String> {
        let mut left = self.comparison()?;
        while self.eat_keyword("AND") {
            let right = self.comparison()?;
            left = self.binary(BinaryOp::And, left, right)?;
        }
        Ok(left)
    }

    fn comparison(&mut self) -> Result<Expr, String> {
        let mut left = self.concat()?;
        loop {
            let op = match self.toks.get(self.at) {
                Some(Tok::Op("=")) => BinaryOp::Eq,
                Some(Tok::Op("!=" | "<>")) => BinaryOp::Ne,
                Some(Tok::Op("<")) => BinaryOp::Lt,
                Some(Tok::Op("<=")) => BinaryOp::Le,
                Some(Tok::Op(">")) => BinaryOp::Gt,
                Some(Tok::Op(">=")) => BinaryOp::Ge,
                _ => break,
            };
            self.at += 1;
            let right = self.concat()?;
            left = self.binary(op, left, right)?;
        }
        Ok(left)
    }

    fn concat(&mut self) -> Result<Expr, String> {
        let mut left = self.add()?;
        while self.eat_op("&") {
            let right = self.add()?;
            left = self.binary(BinaryOp::Concat, left, right)?;
        }
        Ok(left)
    }

    fn add(&mut self) -> Result<Expr, String> {
        let mut left = self.mul()?;
        loop {
            let op = if self.eat_op("+") {
                BinaryOp::Add
            } else if self.eat_op("-") {
                BinaryOp::Sub
            } else {
                break;
            };
            let right = self.mul()?;
            left = self.binary(op, left, right)?;
        }
        Ok(left)
    }

    fn mul(&mut self) -> Result<Expr, String> {
        let mut left = self.power()?;
        loop {
            let op = if self.eat_op("*") {
                BinaryOp::Mul
            } else if self.eat_op("/") {
                BinaryOp::Div
            } else if self.eat_op("%") {
                BinaryOp::Mod
            } else {
                break;
            };
            let right = self.power()?;
            left = self.binary(op, left, right)?;
        }
        Ok(left)
    }

    fn power(&mut self) -> Result<Expr, String> {
        let left = self.unary()?;
        if !self.eat_op("^") {
            return Ok(left);
        }
        let right = self.nested(Self::power)?;
        self.binary(BinaryOp::Pow, left, right)
    }

    fn unary(&mut self) -> Result<Expr, String> {
        let op = if self.eat_op("-") {
            UnaryOp::Neg
        } else if self.eat_op("+") {
            UnaryOp::Pos
        } else if self.eat_keyword("NOT") {
            UnaryOp::Not
        } else {
            return self.primary();
        };
        let inner = self.nested(Self::unary)?;
        self.node()?;
        Ok(Expr::Unary(op, Box::new(inner)))
    }
}
