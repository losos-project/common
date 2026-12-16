//! How a formula reads a JSON value: as a number, a truth, text, or a cell.

use serde_json::{Number, Value};
use std::cmp::Ordering;

/// A JSON value read the way spreadsheet operators read a cell.
pub(crate) trait Scalar {
    /// The value as a number; text that is no number and `null` are 0.
    fn num(&self) -> f64;
    /// The value as a condition.
    fn truth(&self) -> bool;
    /// The value as text; `null` is empty.
    fn text(&self) -> String;
    /// `=` between two cells: numbers, text and booleans compare as numbers
    /// unless both are text or both are booleans.
    fn same(&self, other: &Value) -> bool;
    /// The value as a count of decimal places, the way `as i32` reads a
    /// float: toward zero, saturating, and 0 for not-a-number.
    fn digits(&self) -> i32;
    /// A finite number as JSON, anything else as `null`.
    fn number(n: f64) -> Value;
    /// A column of a row object, by name, falling back to any letter case.
    fn column(&self, col: &str) -> Option<Value>;
    /// A column of the row whose `_row` is `row`, in a table array.
    fn at_row(&self, col: &str, row: usize) -> Value;
}

impl Scalar for Value {
    fn num(&self) -> f64 {
        match self {
            Self::Number(n) => n.as_f64().unwrap_or(0.0),
            Self::String(s) => s.parse().unwrap_or(0.0),
            Self::Bool(true) => 1.0,
            _ => 0.0,
        }
    }

    fn truth(&self) -> bool {
        match self {
            Self::Bool(b) => *b,
            Self::Number(n) => n.as_f64().is_some_and(|n| n != 0.0),
            Self::String(s) => !s.is_empty() && s != "0" && !s.eq_ignore_ascii_case("false"),
            _ => false,
        }
    }

    fn text(&self) -> String {
        match self {
            Self::String(s) => s.clone(),
            Self::Number(n) => n.to_string(),
            Self::Bool(b) => b.to_string(),
            _ => String::new(),
        }
    }

    fn same(&self, other: &Value) -> bool {
        match (self, other) {
            (Self::Null, Self::Null) => true,
            (Self::String(s), Self::String(t)) => s == t,
            (Self::Bool(x), Self::Bool(y)) => x == y,
            (
                Self::Number(_) | Self::String(_) | Self::Bool(_),
                Self::Number(_) | Self::String(_) | Self::Bool(_),
            ) => self.num().partial_cmp(&other.num()) == Some(Ordering::Equal),
            _ => false,
        }
    }

    fn digits(&self) -> i32 {
        let n = self.num();
        if n.is_nan() {
            return 0;
        }
        let whole = n.trunc().clamp(f64::from(i32::MIN), f64::from(i32::MAX));
        // A whole float in i32's range prints as its digits alone.
        whole.to_string().parse().unwrap_or(0)
    }

    fn number(n: f64) -> Value {
        Number::from_f64(n).map_or(Self::Null, Self::Number)
    }

    fn column(&self, col: &str) -> Option<Value> {
        self.get(col)
            .or_else(|| {
                self.as_object().and_then(|o| {
                    o.iter()
                        .find(|(k, _)| k.eq_ignore_ascii_case(col))
                        .map(|(_, v)| v)
                })
            })
            .cloned()
    }

    fn at_row(&self, col: &str, row: usize) -> Value {
        self.as_array()
            .and_then(|a| {
                a.iter().find(|r| {
                    r.get("_row")
                        .and_then(Value::as_u64)
                        .is_some_and(|n| n == row as u64)
                })
            })
            .and_then(|r| r.column(col))
            .unwrap_or(Value::Null)
    }
}
