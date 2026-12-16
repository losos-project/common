# losos-sheets-core

The formula language of LosOS Sheets, written once and compiled twice:
natively into the spreadsheet service and to WebAssembly for a page that
evaluates formulas itself. Being a crate of its own keeps the wasm build
small: it has no SQLite or HTTP dependency.

## Contract

Strings in, JSON out, through `Formula`. Inputs are optional, so a cell
someone typed by hand cannot inject a statement:

- `Formula::to_sql(source, table)` returns one SQL expression over a sheet's
  generated table name. Identifiers are validated and quoted, strings are
  escaped, numbers must be finite, and only the functions below exist. It is
  used to check a formula before it is stored and to show its SQL.
- `Formula::evaluate(source, row, table)` evaluates the same expression
  against a JSON row and a JSON array of rows, returning a JSON value as
  text. A browser uses it for the value shown while an edit goes to the
  machine; the service uses it when it draws the grid.
- `Formula::tree_json(source)` is the parse tree for the editor.
- `Formula::parse(source)` is the tree itself (`Expr`), with
  `Expr::to_sql`, `Expr::evaluate` and `Expr::tree` for a caller that keeps
  it.
- With the `wasm` feature, the first three are exported as static methods of
  the JavaScript class `Formula`: `Formula.toSql`, `Formula.evaluate` and
  `Formula.parseFormula` (see `src/wasm.rs`). wasm-bindgen is pinned to
  0.2.127, the version of nixpkgs' wasm-bindgen-cli, which refuses a module
  built against any other.

## Grammar

`=Qty*2`, `=SUM(Subtotal2:Subtotal9)`, `=IF(Qty>10;"many";"few")`,
`=ROUND(Avg*100)/100`. Operators: `+ - * / % ^ &`, `= <> < <= > >=`, `AND`,
`OR` and unary `-`, `+`, `NOT`. Functions: `SUM`, `AVG`/`AVERAGE`, `MIN`,
`MAX`, `COUNT`, `ABS`, `ROUND`, `POWER`, `LEN`/`LENGTH`, `UPPER`, `LOWER`,
`COALESCE` and `IF`. A range is only legal as an aggregate's argument. Cell
references (`B2`) read that row of the same sheet; a bare name (`Qty`) reads
the current row; both the human field name and the generated column letter
are available to the evaluator.
Formulas nest at most 64 levels and have at most 256 operations; larger
formulas are rejected.

A formula is not a statement. There is no way to write SQL, JavaScript, a
file path or a network call through it. The wasm build has no DOM, no
network and no filesystem.

## Build and test

```sh
cargo test -p losos-sheets-core
cargo clippy -p losos-sheets-core --all-targets -- -D warnings
cargo clippy -p losos-sheets-core --features wasm --target wasm32-unknown-unknown -- -D warnings
```

`nix flake check` runs all three. The browser package is the crate built
with `--features wasm` for `wasm32-unknown-unknown` and run through
`wasm-bindgen --target web`; the workspace's release profile does not set
`opt-level = "z"`, so a caller that wants the smallest module sets
`CARGO_PROFILE_RELEASE_OPT_LEVEL=z` for that build.
