// ============================================================
// FreeLang Error Handling & Validation Tests
// ============================================================
// Phase 10 Stage 2: Verify error detection and reporting

use freelang_compiler::*;

// ============================================================
// Test 1: Division by Zero Detection
// ============================================================

#[test]
fn test_division_by_zero() {
    let mut executor = Executor::new();

    // 10 / 0 should record error
    let expr = Expr::BinOp {
        left: Box::new(Expr::Literal(Value::Integer(10))),
        op: "/".to_string(),
        right: Box::new(Expr::Literal(Value::Integer(0))),
    };

    let result = executor.eval_expr(&expr);

    // Should return safe default (0)
    assert_eq!(result, Value::Integer(0));

    // Should record error
    assert!(executor.has_errors());
    assert_eq!(executor.get_errors().len(), 1);

    println!("✓ Test 1: Division by zero detected");
}

// ============================================================
// Test 2: Modulo by Zero Detection
// ============================================================

#[test]
fn test_modulo_by_zero() {
    let mut executor = Executor::new();

    let expr = Expr::BinOp {
        left: Box::new(Expr::Literal(Value::Integer(10))),
        op: "%".to_string(),
        right: Box::new(Expr::Literal(Value::Integer(0))),
    };

    let result = executor.eval_expr(&expr);

    // Should return safe default
    assert_eq!(result, Value::Integer(0));

    // Should record error
    assert!(executor.has_errors());
    println!("✓ Test 2: Modulo by zero detected");
}

// ============================================================
// Test 3: Undefined Variable Detection
// ============================================================

#[test]
fn test_undefined_variable() {
    let mut executor = Executor::new();

    let expr = Expr::Variable("undefined_var".to_string());
    let result = executor.eval_expr(&expr);

    // Should return null
    assert_eq!(result, Value::Null);

    // Should record error
    assert!(executor.has_errors());
    assert_eq!(executor.get_errors().len(), 1);

    println!("✓ Test 3: Undefined variable detected");
}

// ============================================================
// Test 4: Undefined Function Detection
// ============================================================

#[test]
fn test_undefined_function() {
    let mut executor = Executor::new();

    let expr = Expr::FunctionCall {
        name: "unknown_function".to_string(),
        args: vec![],
    };

    let result = executor.eval_expr(&expr);

    // Should return null
    assert_eq!(result, Value::Null);

    // Should record error
    assert!(executor.has_errors());
    println!("✓ Test 4: Undefined function detected");
}

// ============================================================
// Test 5: Type Error - Field Access on Non-Struct
// ============================================================

#[test]
fn test_field_access_non_struct() {
    let mut executor = Executor::new();

    // Try to access field on integer
    let expr = Expr::FieldAccess {
        object: Box::new(Expr::Literal(Value::Integer(42))),
        field: "field".to_string(),
    };

    let result = executor.eval_expr(&expr);

    // Should return null
    assert_eq!(result, Value::Null);

    // Should record error
    assert!(executor.has_errors());
    println!("✓ Test 5: Field access on non-struct detected");
}

// ============================================================
// Test 6: Type Error - Missing Struct Field
// ============================================================

#[test]
fn test_missing_struct_field() {
    let mut executor = Executor::new();

    // Create struct without 'age' field
    let mut fields = std::collections::HashMap::new();
    fields.insert("name".to_string(), Expr::Literal(Value::String("Alice".to_string())));

    let struct_expr = Expr::StructConstruct {
        name: "Person".to_string(),
        fields,
    };

    let struct_val = executor.eval_expr(&struct_expr);

    // Try to access missing field
    let mut access_expr = std::collections::HashMap::new();
    access_expr.insert("age".to_string(), Expr::Literal(Value::Integer(30)));

    let result = executor.eval_expr(&Expr::FieldAccess {
        object: Box::new(Expr::Literal(struct_val)),
        field: "age".to_string(),
    });

    // Should record error for missing field
    assert!(executor.has_errors());
    println!("✓ Test 6: Missing struct field detected");
}

// ============================================================
// Test 7: Type Error - Array Append on Non-Array
// ============================================================

#[test]
fn test_append_to_non_array() {
    let mut executor = Executor::new();

    // Try to append to integer
    let expr = Expr::ArrayAppend {
        array: Box::new(Expr::Literal(Value::Integer(10))),
        item: Box::new(Expr::Literal(Value::Integer(20))),
    };

    let result = executor.eval_expr(&expr);

    // Should return null
    assert_eq!(result, Value::Null);

    // Should record error
    assert!(executor.has_errors());
    println!("✓ Test 7: Array append on non-array detected");
}

// ============================================================
// Test 8: Function Argument Count Error - Too Few
// ============================================================

#[test]
fn test_function_too_few_args() {
    let mut executor = Executor::new();

    // range() requires 2 args, provide 0
    let expr = Expr::FunctionCall {
        name: "range".to_string(),
        args: vec![],
    };

    let result = executor.eval_expr(&expr);

    // Should return empty array
    assert_eq!(result, Value::Array(vec![]));

    // Should record error
    assert!(executor.has_errors());
    println!("✓ Test 8: Function with too few arguments detected");
}

// ============================================================
// Test 9: Function Argument Count Error - Too Many
// ============================================================

#[test]
fn test_function_too_many_args() {
    let mut executor = Executor::new();

    // length() requires 1 arg, provide 2
    let expr = Expr::FunctionCall {
        name: "length".to_string(),
        args: vec![
            Expr::Literal(Value::Array(vec![])),
            Expr::Literal(Value::Integer(1)),
        ],
    };

    let result = executor.eval_expr(&expr);

    // Should return 0
    assert_eq!(result, Value::Integer(0));

    // Should record error
    assert!(executor.has_errors());
    println!("✓ Test 9: Function with too many arguments detected");
}

// ============================================================
// Test 10: Function Argument Type Error
// ============================================================

#[test]
fn test_function_arg_type_error() {
    let mut executor = Executor::new();

    // range() expects integers, provide strings
    let expr = Expr::FunctionCall {
        name: "range".to_string(),
        args: vec![
            Expr::Literal(Value::String("start".to_string())),
            Expr::Literal(Value::String("end".to_string())),
        ],
    };

    let result = executor.eval_expr(&expr);

    // Should still return array (with safe defaults)
    match result {
        Value::Array(_) => {}
        _ => panic!("Expected array result"),
    }

    // Should record errors for type mismatches
    assert!(executor.has_errors());
    println!("✓ Test 10: Function argument type error detected");
}

// ============================================================
// Test 11: Invalid Operator for Types
// ============================================================

#[test]
fn test_invalid_operator_for_types() {
    let mut executor = Executor::new();

    // Try to divide strings
    let expr = Expr::BinOp {
        left: Box::new(Expr::Literal(Value::String("hello".to_string()))),
        op: "/".to_string(),
        right: Box::new(Expr::Literal(Value::String("world".to_string()))),
    };

    let result = executor.eval_expr(&expr);

    // Should return null
    assert_eq!(result, Value::Null);

    // Should record error
    assert!(executor.has_errors());
    println!("✓ Test 11: Invalid operator for types detected");
}

// ============================================================
// Test 12: Multiple Errors Accumulation
// ============================================================

#[test]
fn test_multiple_errors() {
    let mut executor = Executor::new();

    // Execute statements with multiple errors
    executor.exec_stmt(&Stmt::VarDecl {
        name: "x".to_string(),
        value: Expr::BinOp {
            left: Box::new(Expr::Literal(Value::Integer(10))),
            op: "/".to_string(),
            right: Box::new(Expr::Literal(Value::Integer(0))),  // Error 1: divide by zero
        },
    });

    executor.exec_stmt(&Stmt::VarDecl {
        name: "y".to_string(),
        value: Expr::Variable("undefined".to_string()),  // Error 2: undefined variable
    });

    executor.exec_stmt(&Stmt::VarDecl {
        name: "z".to_string(),
        value: Expr::FunctionCall {
            name: "unknown".to_string(),  // Error 3: undefined function
            args: vec![],
        },
    });

    // Should have recorded 3 errors
    assert!(executor.has_errors());
    assert_eq!(executor.get_errors().len(), 3);

    println!("✓ Test 12: Multiple errors accumulated");
}

// ============================================================
// Test 13: Error Clear Functionality
// ============================================================

#[test]
fn test_error_clear() {
    let mut executor = Executor::new();

    // Generate an error
    let expr = Expr::BinOp {
        left: Box::new(Expr::Literal(Value::Integer(1))),
        op: "/".to_string(),
        right: Box::new(Expr::Literal(Value::Integer(0))),
    };

    executor.eval_expr(&expr);
    assert!(executor.has_errors());

    // Clear errors
    executor.clear_errors();
    assert!(!executor.has_errors());

    println!("✓ Test 13: Error clear works correctly");
}

// ============================================================
// Test 14: Execution Continues Despite Errors
// ============================================================

#[test]
fn test_execution_continues_after_error() {
    let mut executor = Executor::new();

    // Variable declaration that will error
    executor.exec_stmt(&Stmt::VarDecl {
        name: "result".to_string(),
        value: Expr::BinOp {
            left: Box::new(Expr::Literal(Value::Integer(5))),
            op: "/".to_string(),
            right: Box::new(Expr::Literal(Value::Integer(0))),
        },
    });

    // Should still have variable (with error value)
    assert!(executor.has_errors());

    // Another statement should execute
    executor.exec_stmt(&Stmt::VarDecl {
        name: "next".to_string(),
        value: Expr::Literal(Value::Integer(42)),
    });

    // Should have recorded the division by zero error
    let errors = executor.get_errors();
    assert!(errors.len() >= 1);

    println!("✓ Test 14: Execution continues after error");
}

// ============================================================
// Test 15: Error Message Quality
// ============================================================

#[test]
fn test_error_message_quality() {
    let mut executor = Executor::new();

    // Generate different error types
    executor.eval_expr(&Expr::Variable("x".to_string()));  // Undefined variable

    let errors = executor.get_errors();
    assert!(errors.len() > 0);

    // Check that error message is helpful
    let msg = errors[0].message();
    assert!(msg.contains("undefined"));
    assert!(msg.contains("x"));
    assert!(msg.contains("Hint"));  // Should have helpful hint

    println!("✓ Test 15: Error messages are helpful");
    println!("  Sample message: {}", msg);
}

// ============================================================
// Test 16: Length Function Type Validation
// ============================================================

#[test]
fn test_length_type_validation() {
    let mut executor = Executor::new();

    // length(42) - expects array or string
    let expr = Expr::FunctionCall {
        name: "length".to_string(),
        args: vec![Expr::Literal(Value::Integer(42))],
    };

    let result = executor.eval_expr(&expr);

    // Should return 0 for invalid type
    assert_eq!(result, Value::Integer(0));

    // Should record type error
    assert!(executor.has_errors());
    println!("✓ Test 16: Length function type validation works");
}

// ============================================================
// Test 17: Error Report Formatting
// ============================================================

#[test]
fn test_error_report_formatting() {
    let mut executor = Executor::new();

    // Create multiple errors
    executor.eval_expr(&Expr::BinOp {
        left: Box::new(Expr::Literal(Value::Integer(1))),
        op: "/".to_string(),
        right: Box::new(Expr::Literal(Value::Integer(0))),
    });

    executor.eval_expr(&Expr::Variable("undefined".to_string()));

    // print_errors should not panic and should format nicely
    // (In actual use, this would print to stderr)
    executor.print_errors();

    assert_eq!(executor.get_errors().len(), 2);
    println!("✓ Test 17: Error report formatting works");
}

// ============================================================
// Test 18: No False Positives on Valid Code
// ============================================================

#[test]
fn test_no_errors_on_valid_code() {
    let mut executor = Executor::new();

    // Valid expression: 5 + 3
    executor.exec_stmt(&Stmt::VarDecl {
        name: "x".to_string(),
        value: Expr::BinOp {
            left: Box::new(Expr::Literal(Value::Integer(5))),
            op: "+".to_string(),
            right: Box::new(Expr::Literal(Value::Integer(3))),
        },
    });

    // Valid function call: range(0, 5)
    executor.exec_stmt(&Stmt::VarDecl {
        name: "arr".to_string(),
        value: Expr::FunctionCall {
            name: "range".to_string(),
            args: vec![
                Expr::Literal(Value::Integer(0)),
                Expr::Literal(Value::Integer(5)),
            ],
        },
    });

    // Should have no errors
    assert!(!executor.has_errors());
    println!("✓ Test 18: No false positives on valid code");
}

// ============================================================
// Test 19: Invalid Operator Detection for Numbers
// ============================================================

#[test]
fn test_invalid_operator_numbers() {
    let mut executor = Executor::new();

    // Use an invalid operator like '&' on integers
    let expr = Expr::BinOp {
        left: Box::new(Expr::Literal(Value::Integer(5))),
        op: "&".to_string(),
        right: Box::new(Expr::Literal(Value::Integer(3))),
    };

    let result = executor.eval_expr(&expr);

    // Should return null and record error
    assert_eq!(result, Value::Null);
    assert!(executor.has_errors());

    println!("✓ Test 19: Invalid operator for numbers detected");
}

// ============================================================
// Test 20: Nested Error Context
// ============================================================

#[test]
fn test_nested_error_context() {
    let mut executor = Executor::new();

    // Nested expression: str(undefined_var)
    let expr = Expr::FunctionCall {
        name: "str".to_string(),
        args: vec![Expr::Variable("undefined".to_string())],
    };

    executor.eval_expr(&expr);

    // Should record error for undefined variable
    // (called within str function context)
    assert!(executor.has_errors());

    println!("✓ Test 20: Nested error context tracked");
}
