//! The operands: numbers, text, brackets, calls, cell references and ranges.

use crate::expr::{Expr, Function};
use crate::lex::Tok;
use crate::parse::Parser;

impl Parser {
    pub(crate) fn primary(&mut self) -> Result<Expr, String> {
        match self.toks.get(self.at).cloned() {
            Some(Tok::Num(n)) => {
                self.at += 1;
                let value = n.parse::<f64>().map_err(|_| format!("bad number {n}"))?;
                if !value.is_finite() {
                    return Err("numbers must be finite".to_string());
                }
                Ok(Expr::Num(value))
            }
            Some(Tok::Str(s)) => {
                self.at += 1;
                Ok(Expr::Str(s))
            }
            Some(Tok::Open) => {
                self.at += 1;
                let e = self.nested(Self::or_expr)?;
                self.close()?;
                Ok(e)
            }
            Some(Tok::Ident(name)) => self.named(&name),
            _ => Err("expected a value".to_string()),
        }
    }

    fn close(&mut self) -> Result<(), String> {
        if !matches!(self.toks.get(self.at), Some(Tok::Close)) {
            return Err("missing )".to_string());
        }
        self.at += 1;
        Ok(())
    }

    fn named(&mut self, name: &str) -> Result<Expr, String> {
        if name.eq_ignore_ascii_case("AND") || name.eq_ignore_ascii_case("OR") {
            return Err(format!("unexpected {name}"));
        }
        self.at += 1;
        if matches!(self.toks.get(self.at), Some(Tok::Open)) {
            self.at += 1;
            self.call(name)
        } else if name.eq_ignore_ascii_case("TRUE") {
            Ok(Expr::Bool(true))
        } else if name.eq_ignore_ascii_case("FALSE") {
            Ok(Expr::Bool(false))
        } else {
            self.reference(name)
        }
    }

    fn call(&mut self, name: &str) -> Result<Expr, String> {
        let mut args = Vec::new();
        if !matches!(self.toks.get(self.at), Some(Tok::Close)) {
            loop {
                args.push(self.nested(Self::or_expr)?);
                if !matches!(self.toks.get(self.at), Some(Tok::Comma)) {
                    break;
                }
                self.at += 1;
            }
        }
        self.close()?;
        let f = Function::parse(name).ok_or_else(|| format!("unknown function {name}"))?;
        let (min, max) = f.arity();
        if args.len() < min || args.len() > max {
            return Err(format!("{name} takes {min} to {max} arguments"));
        }
        self.node()?;
        Ok(Expr::Call(f, args))
    }

    fn reference(&mut self, name: &str) -> Result<Expr, String> {
        let (col, row) = Self::split_ref(name)?;
        if !matches!(self.toks.get(self.at), Some(Tok::Colon)) {
            return Ok(Expr::Cell { col, row });
        }
        self.at += 1;
        let Some(Tok::Ident(end)) = self.toks.get(self.at).cloned() else {
            return Err("missing range end".to_string());
        };
        self.at += 1;
        let (end_col, end_row) = Self::split_ref(&end)?;
        let (Some(from), Some(to)) = (row, end_row) else {
            return Err("a range needs two cell references, like A2:A9".to_string());
        };
        if end_col != col || to < from {
            return Err("a range must run down one column".to_string());
        }
        Ok(Expr::Range { col, from, to })
    }

    /// `B7` is a reference to column B in row 7; `price` is the same column
    /// in the current row. Bare names stay usable because a sheet's fields
    /// have names people chose, not only spreadsheet letters.
    fn split_ref(name: &str) -> Result<(String, Option<usize>), String> {
        if !name
            .chars()
            .next()
            .is_some_and(|c| c.is_ascii_alphabetic() || c == '_')
            || !name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
        {
            return Err(format!("bad name {name}"));
        }
        let digits = name.trim_start_matches(|c: char| c.is_ascii_alphabetic() || c == '_');
        if digits.is_empty() {
            return Ok((name.to_string(), None));
        }
        if !digits.chars().all(|c| c.is_ascii_digit()) {
            return Err(format!("bad cell reference {name}"));
        }
        let row = digits
            .parse::<usize>()
            .map_err(|_| "row too large".to_string())?;
        let col = &name[..name.len() - digits.len()];
        if row == 0 {
            return Err("rows start at 1".to_string());
        }
        Ok((col.to_string(), Some(row)))
    }
}
