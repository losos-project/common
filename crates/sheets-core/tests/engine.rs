use losos_sheets_core::{Expr, Formula};

#[test]
fn parses_arithmetic_references_and_ranges() {
    assert_eq!(
        Formula::parse("=B2*1.5+SUM(A2:A9)").unwrap(),
        Expr::Binary(
            losos_sheets_core::BinaryOp::Add,
            Box::new(Expr::Binary(
                losos_sheets_core::BinaryOp::Mul,
                Box::new(Expr::Cell {
                    col: "B".into(),
                    row: Some(2)
                }),
                Box::new(Expr::Num(1.5))
            )),
            Box::new(Expr::Call(
                losos_sheets_core::Function::Sum,
                vec![Expr::Range {
                    col: "A".into(),
                    from: 2,
                    to: 9
                }]
            ))
        )
    );
}

#[test]
fn sql_is_a_single_expression_with_no_user_statements() {
    let sql = Formula::to_sql("=price*qty+IF(A2>10;\"high\";\"low\")", "s_42").unwrap();
    assert!(sql.contains("\"price\""));
    assert!(sql.contains("CASE WHEN"));
    assert!(!sql.contains(';'));
    // A quoted string may hold a semicolon, but it stays inside the literal.
    assert!(
        Formula::to_sql("=\"drop; table\"", "s_42")
            .unwrap()
            .contains("'drop; table'")
    );
    assert!(Formula::to_sql("=1; DROP TABLE s_42", "s_42").is_err());
    assert!(Formula::to_sql("=EVIL(1)", "s_42").is_err());
    assert!(Formula::to_sql("=\"c\"\"\"", "s_42").is_err());
    assert!(Formula::to_sql("=price", "s_1;--").is_err());
    assert!(
        Formula::to_sql("=SUM(A1:A3)", "s_42")
            .unwrap()
            .contains("BETWEEN 1 AND 3")
    );
}

#[test]
fn evaluates_the_same_formula_as_the_service() {
    let row = r#"{"price": 3, "qty": 4, "A": 2}"#;
    let table = r#"[{"_row": 1, "A": 1}, {"_row": 2, "A": 2}, {"_row": 3, "A": 5}]"#;
    let value = |source: &str| -> f64 {
        Formula::evaluate(source, row, table)
            .unwrap()
            .parse()
            .unwrap()
    };
    assert!((value("=price*qty") - 12.0).abs() < f64::EPSILON);
    assert!((value("=SUM(A1:A3)") - 8.0).abs() < f64::EPSILON);
    assert!((value("=A3") - 5.0).abs() < f64::EPSILON);
    assert_eq!(
        Formula::evaluate("=UPPER(\"done\")&\"!\"", row, table).unwrap(),
        "\"DONE!\""
    );
    assert_eq!(
        Formula::evaluate("=IF(price>2;\"yes\";\"no\")", row, table).unwrap(),
        "\"yes\""
    );
    assert!(
        Formula::evaluate("=1/0", row, table).unwrap() == "null"
            || Formula::evaluate("=1/0", row, table).unwrap() == "Infinity"
    );
}
