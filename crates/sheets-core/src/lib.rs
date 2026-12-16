//! The formula grammar of `LosOS` Sheets.
//!
//! A formula is a small expression language, not arbitrary SQL or JavaScript.
//! It is parsed once here and used two ways: [`Expr::to_sql`] turns it into a
//! `SQLite` / `libSQL` expression over the sheet's real table, and
//! [`Expr::evaluate`] runs the same tree over a row of values (natively, or in
//! WebAssembly in a page). Only the functions and operators listed in
//! [`Function`] exist, so an imported spreadsheet cannot turn a cell into a
//! statement.
//!
//! Cell references are `A1`, `B2`: the column names the sheet gives its
//! fields and the row's `_row`. A reference to the current row becomes a
//! plain column; one to another row becomes a read-only scalar subquery.
//! A range `A2:A9` is only legal as the argument of an aggregate.
//!
//! [`Formula`] is the strings-in, JSON-out contract the service and the
//! browser share.

mod eval;
mod expr;
mod formula;
mod lex;
mod parse;
mod primary;
mod range;
mod scalar;
mod sql;
mod tree;
#[cfg(feature = "wasm")]
mod wasm;

pub use expr::{BinaryOp, Expr, Function, UnaryOp};
pub use formula::Formula;
