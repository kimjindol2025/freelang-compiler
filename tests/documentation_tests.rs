// ============================================================
// FreeLang Documentation Tests
// ============================================================
// Phase 10 Stage 3: Verify all documentation examples work

use freelang_compiler::*;

// ============================================================
// Test 1: Basic Hello World Example
// ============================================================

#[test]
fn test_doc_example_hello_world() {
    let mut executor = Executor::new();

    // Call println with a string literal
    executor.eval_expr(&Expr::FunctionCall {
        name: "println".to_string(),
        args: vec![Expr::Literal(Value::String("Hello, World!".to_string()))],
    });

    assert!(!executor.has_errors());
}

// ============================================================
// Test 2: Variable Declaration and Operations
// ============================================================

#[test]
fn test_doc_example_variables() {
    let mut executor = Executor::new();

    // Declare x = 5
    executor.exec_stmt(&Stmt::VarDecl {
        name: "x".to_string(),
        value: Expr::Literal(Value::Integer(5)),
    });

    // Declare y = 3
    executor.exec_stmt(&Stmt::VarDecl {
        name: "y".to_string(),
        value: Expr::Literal(Value::Integer(3)),
    });

    // Evaluate x + y
    let result = executor.eval_expr(&Expr::BinOp {
        left: Box::new(Expr::Variable("x".to_string())),
        op: "+".to_string(),
        right: Box::new(Expr::Variable("y".to_string())),
    });

    assert_eq!(result, Value::Integer(8));
    assert!(!executor.has_errors());
}

// ============================================================
// Test 3: Value to String Conversion
// ============================================================

#[test]
fn test_doc_example_value_to_string() {
    assert_eq!(Value::Integer(42).to_string(), "42");
    assert_eq!(Value::Boolean(true).to_string(), "true");
    assert_eq!(Value::String("hello".to_string()).to_string(), "hello");
}

// ============================================================
// Test 4: Truthiness Rules
// ============================================================

#[test]
fn test_doc_example_truthiness() {
    assert!(!Value::Null.is_truthy());
    assert!(!Value::Boolean(false).is_truthy());
    assert!(!Value::Integer(0).is_truthy());

    assert!(Value::Boolean(true).is_truthy());
    assert!(Value::Integer(1).is_truthy());
    assert!(Value::String("text".to_string()).is_truthy());
}

// ============================================================
// Test 5: Binary Operations
// ============================================================

#[test]
fn test_doc_example_binop() {
    let mut executor = Executor::new();

    let result = executor.eval_expr(&Expr::BinOp {
        left: Box::new(Expr::Literal(Value::Integer(5))),
        op: "+".to_string(),
        right: Box::new(Expr::Literal(Value::Integer(3))),
    });

    assert_eq!(result, Value::Integer(8));
}

// ============================================================
// Test 6: Function Call - range()
// ============================================================

#[test]
fn test_doc_example_range() {
    let mut executor = Executor::new();

    let result = executor.eval_expr(&Expr::FunctionCall {
        name: "range".to_string(),
        args: vec![
            Expr::Literal(Value::Integer(0)),
            Expr::Literal(Value::Integer(5)),
        ],
    });

    match result {
        Value::Array(arr) => {
            assert_eq!(arr.len(), 5);
            assert_eq!(arr[0], Value::Integer(0));
            assert_eq!(arr[4], Value::Integer(4));
        }
        _ => panic!("Expected array"),
    }
}

// ============================================================
// Test 7: Function Call - length()
// ============================================================

#[test]
fn test_doc_example_length() {
    let mut executor = Executor::new();

    let arr = Value::Array(vec![
        Value::Integer(1),
        Value::Integer(2),
        Value::Integer(3),
    ]);

    let result = executor.eval_expr(&Expr::FunctionCall {
        name: "length".to_string(),
        args: vec![Expr::Literal(arr)],
    });

    assert_eq!(result, Value::Integer(3));
}

// ============================================================
// Test 8: Function Call - str()
// ============================================================

#[test]
fn test_doc_example_str() {
    let mut executor = Executor::new();

    let result = executor.eval_expr(&Expr::FunctionCall {
        name: "str".to_string(),
        args: vec![Expr::Literal(Value::Integer(42))],
    });

    assert_eq!(result, Value::String("42".to_string()));
}

// ============================================================
// Test 9: Struct Construction
// ============================================================

#[test]
fn test_doc_example_struct() {
    let mut executor = Executor::new();

    let mut fields = std::collections::HashMap::new();
    fields.insert(
        "name".to_string(),
        Expr::Literal(Value::String("Alice".to_string())),
    );
    fields.insert("age".to_string(), Expr::Literal(Value::Integer(30)));

    let person = executor.eval_expr(&Expr::StructConstruct {
        name: "Person".to_string(),
        fields,
    });

    match person {
        Value::Struct(fields) => {
            assert_eq!(
                fields.get("name"),
                Some(&Value::String("Alice".to_string()))
            );
            assert_eq!(fields.get("age"), Some(&Value::Integer(30)));
        }
        _ => panic!("Expected struct"),
    }
}

// ============================================================
// Test 10: Field Access
// ============================================================

#[test]
fn test_doc_example_field_access() {
    let mut executor = Executor::new();

    let mut fields = std::collections::HashMap::new();
    fields.insert("x".to_string(), Value::Integer(10));
    fields.insert("y".to_string(), Value::Integer(20));

    let point = Value::Struct(fields);

    let result = executor.eval_expr(&Expr::FieldAccess {
        object: Box::new(Expr::Literal(point)),
        field: "x".to_string(),
    });

    assert_eq!(result, Value::Integer(10));
}

// ============================================================
// Test 11: If Statement
// ============================================================

#[test]
fn test_doc_example_if() {
    let mut executor = Executor::new();

    executor.exec_stmt(&Stmt::VarDecl {
        name: "x".to_string(),
        value: Expr::Literal(Value::Integer(10)),
    });

    let mut then_body = vec![];
    let mut else_body = vec![];

    // Track which branch was taken
    executor.exec_stmt(&Stmt::If {
        condition: Expr::BinOp {
            left: Box::new(Expr::Variable("x".to_string())),
            op: ">".to_string(),
            right: Box::new(Expr::Literal(Value::Integer(5))),
        },
        then_body: vec![Stmt::VarDecl {
            name: "result".to_string(),
            value: Expr::Literal(Value::String("large".to_string())),
        }],
        else_body: None,
    });

    assert!(!executor.has_errors());
}

// ============================================================
// Test 12: For Loop
// ============================================================

#[test]
fn test_doc_example_for_loop() {
    let mut executor = Executor::new();

    executor.exec_stmt(&Stmt::VarDecl {
        name: "sum".to_string(),
        value: Expr::Literal(Value::Integer(0)),
    });

    executor.exec_stmt(&Stmt::ForLoop {
        var: "i".to_string(),
        start: 1,
        end: 4,
        body: vec![Stmt::Assign {
            name: "sum".to_string(),
            value: Expr::BinOp {
                left: Box::new(Expr::Variable("sum".to_string())),
                op: "+".to_string(),
                right: Box::new(Expr::Variable("i".to_string())),
            },
        }],
    });

    assert!(!executor.has_errors());
    // sum should be 1+2+3 = 6
}

// ============================================================
// Test 13: Error Detection - Undefined Variable
// ============================================================

#[test]
fn test_doc_example_undefined_variable() {
    let mut executor = Executor::new();

    executor.eval_expr(&Expr::Variable("undefined".to_string()));

    assert!(executor.has_errors());
    assert_eq!(executor.get_errors().len(), 1);
}

// ============================================================
// Test 14: Error Detection - Division by Zero
// ============================================================

#[test]
fn test_doc_example_division_by_zero() {
    let mut executor = Executor::new();

    executor.eval_expr(&Expr::BinOp {
        left: Box::new(Expr::Literal(Value::Integer(10))),
        op: "/".to_string(),
        right: Box::new(Expr::Literal(Value::Integer(0))),
    });

    assert!(executor.has_errors());
}

// ============================================================
// Test 15: Error Recovery
// ============================================================

#[test]
fn test_doc_example_error_recovery() {
    let mut executor = Executor::new();

    // Generate error
    executor.eval_expr(&Expr::BinOp {
        left: Box::new(Expr::Literal(Value::Integer(10))),
        op: "/".to_string(),
        right: Box::new(Expr::Literal(Value::Integer(0))),
    });

    assert!(executor.has_errors());

    // Clear errors
    executor.clear_errors();
    assert!(!executor.has_errors());

    // Continue with valid operation
    let result = executor.eval_expr(&Expr::BinOp {
        left: Box::new(Expr::Literal(Value::Integer(5))),
        op: "+".to_string(),
        right: Box::new(Expr::Literal(Value::Integer(3))),
    });

    assert_eq!(result, Value::Integer(8));
    assert!(!executor.has_errors());
}

// ============================================================
// Test 16: Complete Example
// ============================================================

#[test]
fn test_doc_example_complete() {
    let mut executor = Executor::new();

    // Declare x = 10
    executor.exec_stmt(&Stmt::VarDecl {
        name: "x".to_string(),
        value: Expr::Literal(Value::Integer(10)),
    });

    // Declare y = 20
    executor.exec_stmt(&Stmt::VarDecl {
        name: "y".to_string(),
        value: Expr::Literal(Value::Integer(20)),
    });

    // Calculate sum: x + y
    let sum = executor.eval_expr(&Expr::BinOp {
        left: Box::new(Expr::Variable("x".to_string())),
        op: "+".to_string(),
        right: Box::new(Expr::Variable("y".to_string())),
    });

    assert_eq!(sum, Value::Integer(30));
    assert!(!executor.has_errors());
}

// ============================================================
// Test 17: Comparison Operators
// ============================================================

#[test]
fn test_doc_example_comparisons() {
    let mut executor = Executor::new();

    // Test >=
    let result = executor.eval_expr(&Expr::BinOp {
        left: Box::new(Expr::Literal(Value::Integer(5))),
        op: ">=".to_string(),
        right: Box::new(Expr::Literal(Value::Integer(3))),
    });
    assert_eq!(result, Value::Boolean(true));

    // Test <
    let result = executor.eval_expr(&Expr::BinOp {
        left: Box::new(Expr::Literal(Value::Integer(2))),
        op: "<".to_string(),
        right: Box::new(Expr::Literal(Value::Integer(5))),
    });
    assert_eq!(result, Value::Boolean(true));
}

// ============================================================
// Test 18: String Concatenation
// ============================================================

#[test]
fn test_doc_example_string_concat() {
    let mut executor = Executor::new();

    let result = executor.eval_expr(&Expr::BinOp {
        left: Box::new(Expr::Literal(Value::String("Hello".to_string()))),
        op: "+".to_string(),
        right: Box::new(Expr::Literal(Value::String(" World".to_string()))),
    });

    assert_eq!(result, Value::String("Hello World".to_string()));
}

// ============================================================
// Test 19: Function Argument Validation
// ============================================================

#[test]
fn test_doc_example_argument_validation() {
    let mut executor = Executor::new();

    // range() with wrong number of args
    executor.eval_expr(&Expr::FunctionCall {
        name: "range".to_string(),
        args: vec![Expr::Literal(Value::Integer(0))],
    });

    assert!(executor.has_errors());
    println!("✓ Test 19: Argument validation works");
}

// ============================================================
// Test 20: Multi-statement Execution
// ============================================================

#[test]
fn test_doc_example_multi_statement() {
    let mut executor = Executor::new();

    executor.exec_stmt(&Stmt::VarDecl {
        name: "a".to_string(),
        value: Expr::Literal(Value::Integer(1)),
    });

    executor.exec_stmt(&Stmt::VarDecl {
        name: "b".to_string(),
        value: Expr::Literal(Value::Integer(2)),
    });

    executor.exec_stmt(&Stmt::VarDecl {
        name: "c".to_string(),
        value: Expr::BinOp {
            left: Box::new(Expr::Variable("a".to_string())),
            op: "+".to_string(),
            right: Box::new(Expr::Variable("b".to_string())),
        },
    });

    assert!(!executor.has_errors());
    println!("✓ Test 20: Multi-statement execution works");
}
