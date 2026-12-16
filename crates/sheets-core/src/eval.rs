//! A formula evaluated over JSON: one row, and the table for other rows.

use crate::expr::{BinaryOp, Expr, Function, UnaryOp};
use crate::scalar::Scalar;
use serde_json::{Number, Value};
use std::cmp::Ordering;

impl Expr {
    /// The formula's value for `row` (an object), reading other rows of
    /// `rows` (an array of objects with `_row`).
    ///
    /// # Errors
    /// A range outside an aggregate.
    pub fn evaluate(&self, row: &Value, rows: &Value) -> Result<Value, String> {
        Ok(match self {
            Self::Num(n) => Value::number(*n),
            Self::Str(s) => Value::String(s.clone()),
            Self::Bool(b) => Value::Bool(*b),
            Self::Cell { col, row: at } => match at {
                Some(at) => rows.at_row(col, *at),
                None => row.column(col).unwrap_or(Value::Null),
            },
            Self::Range { .. } => {
                return Err("a range needs SUM, AVG, MIN, MAX or COUNT".to_string());
            }
            Self::Unary(op, e) => {
                let v = e.evaluate(row, rows)?;
                match op {
                    UnaryOp::Neg => {
                        Value::Number(Number::from_f64(-v.num()).unwrap_or_else(|| Number::from(0)))
                    }
                    UnaryOp::Pos => v,
                    UnaryOp::Not => Value::Bool(!v.truth()),
                }
            }
            Self::Binary(BinaryOp::And, a, b) => {
                Value::Bool(a.evaluate(row, rows)?.truth() && b.evaluate(row, rows)?.truth())
            }
            Self::Binary(BinaryOp::Or, a, b) => {
                Value::Bool(a.evaluate(row, rows)?.truth() || b.evaluate(row, rows)?.truth())
            }
            Self::Binary(op, a, b) => {
                Self::binary(*op, &a.evaluate(row, rows)?, &b.evaluate(row, rows)?)
            }
            Self::Call(f, args) => Self::call(*f, args, row, rows)?,
        })
    }

    fn binary(op: BinaryOp, x: &Value, y: &Value) -> Value {
        let (a, b) = (x.num(), y.num());
        let ord = match (x, y) {
            (Value::String(a), Value::String(b)) => a.partial_cmp(b),
            _ => a.partial_cmp(&b),
        };
        match op {
            BinaryOp::Add => Value::number(a + b),
            BinaryOp::Sub => Value::number(a - b),
            BinaryOp::Mul => Value::number(a * b),
            BinaryOp::Div => Value::number(a / b),
            BinaryOp::Mod => Value::number(a % b),
            BinaryOp::Pow => Value::number(a.powf(b)),
            BinaryOp::Concat => Value::String(format!("{}{}", x.text(), y.text())),
            BinaryOp::Eq => Value::Bool(x.same(y)),
            BinaryOp::Ne => Value::Bool(!x.same(y)),
            BinaryOp::Lt => Value::Bool(ord == Some(Ordering::Less)),
            BinaryOp::Le => Value::Bool(matches!(ord, Some(Ordering::Less | Ordering::Equal))),
            BinaryOp::Gt => Value::Bool(ord == Some(Ordering::Greater)),
            BinaryOp::Ge => Value::Bool(matches!(ord, Some(Ordering::Greater | Ordering::Equal))),
            BinaryOp::And => Value::Bool(x.truth() && y.truth()),
            BinaryOp::Or => Value::Bool(x.truth() || y.truth()),
        }
    }

    fn call(f: Function, args: &[Expr], row: &Value, rows: &Value) -> Result<Value, String> {
        if let (Function::If, [condition, then, otherwise]) = (f, args) {
            return if condition.evaluate(row, rows)?.truth() {
                then.evaluate(row, rows)
            } else {
                otherwise.evaluate(row, rows)
            };
        }
        if let [range @ Self::Range { .. }] = args
            && f.is_aggregate()
        {
            return range.range_eval(rows, f);
        }
        let vals = args
            .iter()
            .map(|a| a.evaluate(row, rows))
            .collect::<Result<Vec<_>, _>>()?;
        let first = vals.first().unwrap_or(&Value::Null);
        let second = vals.get(1).unwrap_or(&Value::Null);
        Ok(match f {
            Function::Sum | Function::Avg | Function::Min | Function::Max | Function::Count => {
                let numbers = vals.iter().map(Scalar::num).collect::<Vec<_>>();
                Value::number(match f {
                    Function::Sum => numbers.iter().sum(),
                    Function::Avg => numbers.iter().sum::<f64>() / Self::count(&numbers),
                    Function::Min => numbers.iter().copied().fold(f64::INFINITY, f64::min),
                    Function::Max => numbers.iter().copied().fold(f64::NEG_INFINITY, f64::max),
                    _ => Self::count(&numbers),
                })
            }
            Function::Abs => Value::number(first.num().abs()),
            Function::Round => {
                let scale = 10f64.powi(second.digits());
                Value::number((first.num() * scale).round() / scale)
            }
            Function::Power => Value::number(first.num().powf(second.num())),
            Function::Len => Value::Number(Number::from(first.text().chars().count())),
            Function::Upper => Value::String(first.text().to_uppercase()),
            Function::Lower => Value::String(first.text().to_lowercase()),
            Function::Coalesce | Function::If => vals
                .into_iter()
                .find(|v| !matches!(v, Value::Null))
                .unwrap_or(Value::Null),
        })
    }

    /// How many numbers there are, as a float, counted exactly to 2^53.
    pub(crate) fn count(numbers: &[f64]) -> f64 {
        numbers.iter().fold(0.0, |n, _| n + 1.0)
    }
}
