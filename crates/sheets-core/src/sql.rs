//! A formula as one `SQLite` / `libSQL` expression over the sheet's table.

use crate::expr::{Expr, Function, UnaryOp};

/// The pieces of SQL text that come from a formula, each checked or quoted.
struct Sql;

impl Sql {
    fn ident(name: &str) -> Result<String, String> {
        if !name
            .chars()
            .next()
            .is_some_and(|c| c.is_ascii_alphabetic() || c == '_')
            || !name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
        {
            return Err(format!("unsafe identifier {name}"));
        }
        Ok(format!("\"{name}\""))
    }

    fn literal(s: &str) -> String {
        format!("'{}'", s.replace('\'', "''"))
    }

    fn number(n: f64) -> Result<String, String> {
        if !n.is_finite() {
            return Err("numbers must be finite".to_string());
        }
        Ok(n.to_string())
    }
}

impl Expr {
    /// This formula as a SQL expression over `table`, a generated table name.
    ///
    /// # Errors
    /// A table or column name that is not safe, or a range outside an aggregate.
    pub fn to_sql(&self, table: &str) -> Result<String, String> {
        self.sql(&Sql::ident(table)?, None)
    }

    fn sql(&self, table: &str, aggregate: Option<Function>) -> Result<String, String> {
        Ok(match self {
            Self::Num(n) => Sql::number(*n)?,
            Self::Str(s) => Sql::literal(s),
            Self::Bool(b) => if *b { "1" } else { "0" }.to_string(),
            Self::Cell { col, row: None } => Sql::ident(col)?,
            Self::Cell {
                col,
                row: Some(row),
            } => format!(
                "(SELECT {} FROM {} WHERE \"_row\" = {} LIMIT 1)",
                Sql::ident(col)?,
                table,
                row
            ),
            Self::Range { .. } => {
                let f = aggregate
                    .ok_or_else(|| "a range needs SUM, AVG, MIN, MAX or COUNT".to_string())?;
                if !f.is_aggregate() {
                    return Err("a range needs an aggregate function".to_string());
                }
                self.range_sql(table, f)?
            }
            Self::Unary(op, e) => {
                let inner = e.sql(table, None)?;
                match op {
                    UnaryOp::Neg => format!("(-{inner})"),
                    UnaryOp::Pos => inner,
                    UnaryOp::Not => format!("(NOT {inner})"),
                }
            }
            Self::Binary(op, a, b) => {
                let left = a.sql(table, None)?;
                let right = b.sql(table, None)?;
                match op.sql() {
                    Some(symbol) => format!("({left} {symbol} {right})"),
                    None => format!("POWER({left}, {right})"),
                }
            }
            Self::Call(f, args) => Self::call_sql(*f, args, table)?,
        })
    }

    fn call_sql(f: Function, args: &[Expr], table: &str) -> Result<String, String> {
        if f == Function::If {
            let [condition, then, otherwise] = args else {
                return Err("IF takes three arguments".to_string());
            };
            return Ok(format!(
                "CASE WHEN {} THEN {} ELSE {} END",
                condition.sql(table, None)?,
                then.sql(table, None)?,
                otherwise.sql(table, None)?
            ));
        }
        // An aggregate over a whole range is one SQL statement, not a
        // subquery of a subquery.
        if let [range @ Self::Range { .. }] = args
            && f.is_aggregate()
        {
            return range.range_sql(table, f);
        }
        let parts = args
            .iter()
            .map(|a| a.sql(table, None))
            .collect::<Result<Vec<_>, _>>()?;
        Ok(format!("{}({})", f.name(), parts.join(", ")))
    }

    fn range_sql(&self, table: &str, f: Function) -> Result<String, String> {
        let Self::Range { col, from, to } = self else {
            return Err("not a range".to_string());
        };
        Ok(format!(
            "(SELECT {}({}) FROM {} WHERE \"_row\" BETWEEN {} AND {})",
            f.name(),
            Sql::ident(col)?,
            table,
            from,
            to
        ))
    }
}
