//! The parsed tree as JSON, for the editor's formula hints and tests.

use crate::expr::Expr;
use serde_json::{Value, json};

impl Expr {
    /// The tree as a JSON value: `kind` and the fields of each node.
    #[must_use]
    pub fn tree(&self) -> Value {
        match self {
            Self::Num(n) => json!({ "kind": "number", "value": n }),
            Self::Str(s) => json!({ "kind": "text", "value": s }),
            Self::Bool(b) => json!({ "kind": "bool", "value": b }),
            Self::Cell { col, row } => json!({ "kind": "cell", "column": col, "row": row }),
            Self::Range { col, from, to } => {
                json!({ "kind": "range", "column": col, "from": from, "to": to })
            }
            Self::Unary(op, e) => {
                json!({ "kind": "unary", "op": format!("{op:?}"), "expr": e.tree() })
            }
            Self::Binary(op, a, b) => json!({
                "kind": "binary", "op": format!("{op:?}"), "left": a.tree(), "right": b.tree(),
            }),
            Self::Call(f, args) => json!({
                "kind": "call", "function": f.name(),
                "args": args.iter().map(Self::tree).collect::<Vec<_>>(),
            }),
        }
    }
}
