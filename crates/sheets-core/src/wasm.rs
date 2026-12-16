//! The browser's half of the formula engine: [`Formula`]'s contract,
//! exported as the class `Formula` with the static methods `toSql`,
//! `evaluate` and `parseFormula`. Nothing here touches the network or the DOM.

use wasm_bindgen::prelude::*;

/// The formula engine as JavaScript sees it.
#[wasm_bindgen(js_name = Formula)]
pub struct Exports;

#[wasm_bindgen(js_class = Formula)]
impl Exports {
    /// The SQL expression the box would run for this formula over `table`,
    /// for the query view's preview and for the formula inspector.
    ///
    /// # Errors
    /// What [`crate::Formula::to_sql`] refuses.
    #[wasm_bindgen(js_name = toSql)]
    pub fn to_sql(source: &str, table: &str) -> Result<String, JsError> {
        crate::Formula::to_sql(source, table).map_err(|e| JsError::new(&e))
    }

    /// A formula's value over one row and the rest of the sheet, shown while
    /// a cell edit goes to the box.
    ///
    /// # Errors
    /// What [`crate::Formula::evaluate`] refuses.
    pub fn evaluate(source: &str, row: &str, table: &str) -> Result<String, JsError> {
        crate::Formula::evaluate(source, row, table).map_err(|e| JsError::new(&e))
    }

    /// The parsed tree as JSON, so the editor can warn about a function or
    /// reference it cannot use before sending anything to the box.
    ///
    /// # Errors
    /// What [`crate::Formula::tree_json`] refuses.
    #[wasm_bindgen(js_name = parseFormula)]
    pub fn parse_formula(source: &str) -> Result<String, JsError> {
        crate::Formula::tree_json(source).map_err(|e| JsError::new(&e))
    }
}
