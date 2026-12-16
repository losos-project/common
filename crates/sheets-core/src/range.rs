//! An aggregate over a range of one column, `SUM(A2:A9)`.

use crate::expr::{Expr, Function};
use crate::scalar::Scalar;
use serde_json::Value;

impl Expr {
    /// The aggregate `f` over this range's non-empty cells in `rows`.
    pub(crate) fn range_eval(&self, rows: &Value, f: Function) -> Result<Value, String> {
        let Self::Range { col, from, to } = self else {
            return Err("not a range".to_string());
        };
        let (from, to) = (*from as u64, *to as u64);
        let numbers = rows
            .as_array()
            .into_iter()
            .flatten()
            .filter(|r| {
                r.get("_row")
                    .and_then(Value::as_u64)
                    .is_some_and(|n| n >= from && n <= to)
            })
            .filter_map(|r| r.column(col))
            .filter(|v| !matches!(v, Value::Null))
            .map(|v| v.num())
            .collect::<Vec<_>>();
        let empty = numbers.is_empty();
        let result = match f {
            // An empty f64 sum is -0.0; adding 0.0 makes it a plain zero.
            Function::Sum => Some(0.0 + numbers.iter().sum::<f64>()),
            Function::Avg if !empty => Some(numbers.iter().sum::<f64>() / Self::count(&numbers)),
            Function::Min if !empty => Some(numbers.iter().copied().fold(f64::INFINITY, f64::min)),
            Function::Max if !empty => {
                Some(numbers.iter().copied().fold(f64::NEG_INFINITY, f64::max))
            }
            Function::Avg | Function::Min | Function::Max => None,
            Function::Count => Some(Self::count(&numbers)),
            _ => return Err("a range needs SUM, AVG, MIN, MAX or COUNT".to_string()),
        };
        Ok(result.map_or(Value::Null, Value::number))
    }
}
