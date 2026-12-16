//! Strings in, JSON text out: the contract both callers share.

use crate::expr::Expr;
use crate::parse::Parser;
use serde_json::Value;

/// The formula engine's entry points, each taking the formula as typed.
pub struct Formula;

impl Formula {
    /// Reads a formula. A leading `=` is optional.
    ///
    /// # Errors
    /// The reason the formula is not one, as text for the person who typed it.
    pub fn parse(source: &str) -> Result<Expr, String> {
        Parser::read(source)
    }

    /// A SQL expression over `table`: only numbers, quoted strings and checked
    /// identifiers come from the text, never a statement, comment or `;`.
    ///
    /// # Errors
    /// A formula that does not parse, or a table name that is not safe.
    pub fn to_sql(source: &str, table: &str) -> Result<String, String> {
        Self::parse(source)?.to_sql(table)
    }

    /// Evaluates a formula with one row (a JSON object) and the sheet's other
    /// rows (a JSON array); the result is a JSON value as text.
    ///
    /// # Errors
    /// A formula that does not parse or evaluate, or inputs of the wrong shape.
    pub fn evaluate(source: &str, row: &str, table: &str) -> Result<String, String> {
        let expr = Self::parse(source)?;
        let row: Value = serde_json::from_str(row).map_err(|e| format!("bad row: {e}"))?;
        let rows: Value = serde_json::from_str(table).map_err(|e| format!("bad table: {e}"))?;
        if !row.is_object() || !rows.is_array() {
            return Err("row must be an object and table an array".to_string());
        }
        let value = expr.evaluate(&row, &rows)?;
        serde_json::to_string(&value).map_err(|e| e.to_string())
    }

    /// The parsed tree as JSON, for the editor's formula hints and tests.
    ///
    /// # Errors
    /// A formula that does not parse.
    pub fn tree_json(source: &str) -> Result<String, String> {
        serde_json::to_string(&Self::parse(source)?.tree()).map_err(|e| e.to_string())
    }
}
