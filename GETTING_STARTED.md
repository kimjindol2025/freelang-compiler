# FreeLang Executor - Getting Started Guide

Welcome to FreeLang! This guide will help you understand and use the FreeLang executor.

## Table of Contents

1. [Installation](#installation)
2. [Your First Program](#your-first-program)
3. [Basic Concepts](#basic-concepts)
4. [Error Handling](#error-handling)
5. [Advanced Usage](#advanced-usage)
6. [Troubleshooting](#troubleshooting)

---

## Installation

Add FreeLang to your `Cargo.toml`:

```toml
[dependencies]
freelang-compiler = "0.1.0"
```

Then import in your code:

```rust
use freelang_compiler::{Executor, Expr, Stmt, Value};
```

---

## Your First Program

Here's the simplest FreeLang program:

```rust
use freelang_compiler::{Executor, Expr, Value};

fn main() {
    let mut executor = Executor::new();

    // Print "Hello, World!"
    executor.eval_expr(&Expr::FunctionCall {
        name: "println".to_string(),
        args: vec![Expr::Literal(Value::String("Hello, World!".to_string()))],
    });
}
```

Run the example:

```bash
cargo run --example basic_usage
```

---

## Basic Concepts

### 1. The Executor

The `Executor` is your main interface for running FreeLang code:

```rust
let mut executor = Executor::new();
```

It maintains:
- **Environment**: Variable and function definitions
- **Errors**: All errors that occur during execution
- **Return values**: Value from return statements

### 2. Values

FreeLang supports these value types:

```rust
Value::Integer(42)                  // 64-bit signed integer
Value::Boolean(true)                // true/false
Value::String("hello".to_string())  // UTF-8 strings
Value::Array(vec![...])             // Arrays of values
Value::Struct(HashMap::new())       // Named field structures
Value::Null                         // Undefined/void value
```

### 3. Expressions

Expressions compute values:

```rust
// Literal value
Expr::Literal(Value::Integer(42))

// Variable lookup
Expr::Variable("x".to_string())

// Arithmetic: 5 + 3
Expr::BinOp {
    left: Box::new(Expr::Literal(Value::Integer(5))),
    op: "+".to_string(),
    right: Box::new(Expr::Literal(Value::Integer(3))),
}

// Function call: length([1,2,3])
Expr::FunctionCall {
    name: "length".to_string(),
    args: vec![Expr::Literal(Value::Array(vec![...]))],
}
```

### 4. Statements

Statements perform actions:

```rust
// Declare variable: var x = 5;
Stmt::VarDecl {
    name: "x".to_string(),
    value: Expr::Literal(Value::Integer(5)),
}

// Assign: x = 10;
Stmt::Assign {
    name: "x".to_string(),
    value: Expr::Literal(Value::Integer(10)),
}

// For loop: for i in 0..3 { ... }
Stmt::ForLoop {
    var: "i".to_string(),
    start: 0,
    end: 3,
    body: vec![...],
}

// If/else: if x > 5 { ... } else { ... }
Stmt::If {
    condition: Expr::BinOp { ... },
    then_body: vec![...],
    else_body: Some(vec![...]),
}
```

---

## Error Handling

FreeLang tracks errors without stopping execution, allowing you to:

1. **Check for errors**:

```rust
if executor.has_errors() {
    println!("Errors occurred!");
}
```

2. **Get error details**:

```rust
for error in executor.get_errors() {
    println!("{}", error.message());
}
```

3. **Print formatted report**:

```rust
executor.print_errors();
```

### Common Errors

| Error | Cause | Solution |
|-------|-------|----------|
| `UndefinedVariable(name)` | Variable not declared | Declare with `var name = value;` |
| `UndefinedFunction(name)` | Function not found | Check function name |
| `DivisionByZero` | Dividing by zero | Check divisor is non-zero |
| `TypeError {...}` | Type mismatch | Check operation is valid for types |
| `ArgumentError {...}` | Wrong argument count | Check function signature |

### Example: Error Recovery

```rust
let mut executor = Executor::new();

// This causes an error (division by zero)
executor.eval_expr(&Expr::BinOp {
    left: Box::new(Expr::Literal(Value::Integer(10))),
    op: "/".to_string(),
    right: Box::new(Expr::Literal(Value::Integer(0))),
});

// But we can continue and check later
if executor.has_errors() {
    eprintln!("Error: {}", executor.get_errors()[0].message());
}

// Clear errors for next operation
executor.clear_errors();
```

---

## Advanced Usage

### 1. Variables and State

```rust
// Declare and modify variables
executor.exec_stmt(&Stmt::VarDecl {
    name: "count".to_string(),
    value: Expr::Literal(Value::Integer(0)),
});

executor.exec_stmt(&Stmt::Assign {
    name: "count".to_string(),
    value: Expr::BinOp {
        left: Box::new(Expr::Variable("count".to_string())),
        op: "+".to_string(),
        right: Box::new(Expr::Literal(Value::Integer(1))),
    },
});
```

### 2. Built-in Functions

FreeLang provides these built-in functions:

#### `println(...)`
Print values to stdout.

```rust
executor.eval_expr(&Expr::FunctionCall {
    name: "println".to_string(),
    args: vec![Expr::Literal(Value::String("Hello".to_string()))],
});
```

#### `length(array_or_string)`
Get length of array or string.

```rust
let result = executor.eval_expr(&Expr::FunctionCall {
    name: "length".to_string(),
    args: vec![Expr::Literal(Value::Array(vec![...]))],
});
// Returns: Value::Integer(length)
```

#### `range(start, end)`
Create array [start, start+1, ..., end-1].

```rust
let result = executor.eval_expr(&Expr::FunctionCall {
    name: "range".to_string(),
    args: vec![
        Expr::Literal(Value::Integer(0)),
        Expr::Literal(Value::Integer(5)),
    ],
});
// Returns: Value::Array([0, 1, 2, 3, 4])
```

#### `str(value)`
Convert value to string representation.

```rust
let result = executor.eval_expr(&Expr::FunctionCall {
    name: "str".to_string(),
    args: vec![Expr::Literal(Value::Integer(42))],
});
// Returns: Value::String("42")
```

### 3. Structs

Create and access structured data:

```rust
// Create struct
let mut fields = std::collections::HashMap::new();
fields.insert("name".to_string(),
              Expr::Literal(Value::String("Alice".to_string())));
fields.insert("age".to_string(),
              Expr::Literal(Value::Integer(30)));

let person = executor.eval_expr(&Expr::StructConstruct {
    name: "Person".to_string(),
    fields,
});

// Access field
let name = executor.eval_expr(&Expr::FieldAccess {
    object: Box::new(Expr::Literal(person)),
    field: "name".to_string(),
});
```

### 4. Control Flow

#### Conditional Execution

```rust
executor.exec_stmt(&Stmt::If {
    condition: Expr::BinOp {
        left: Box::new(Expr::Variable("x".to_string())),
        op: ">".to_string(),
        right: Box::new(Expr::Literal(Value::Integer(10))),
    },
    then_body: vec![
        Stmt::Expr(Expr::FunctionCall {
            name: "println".to_string(),
            args: vec![Expr::Literal(Value::String("x is large".to_string()))],
        })
    ],
    else_body: None,
});
```

#### Loops

```rust
executor.exec_stmt(&Stmt::ForLoop {
    var: "i".to_string(),
    start: 0,
    end: 10,
    body: vec![
        Stmt::Expr(Expr::FunctionCall {
            name: "println".to_string(),
            args: vec![Expr::Variable("i".to_string())],
        })
    ],
});
```

---

## Troubleshooting

### Problem: "undefined variable" error

**Cause**: You're using a variable that hasn't been declared.

**Solution**: Declare the variable first:

```rust
executor.exec_stmt(&Stmt::VarDecl {
    name: "x".to_string(),
    value: Expr::Literal(Value::Integer(5)),
});
```

### Problem: "type mismatch" error

**Cause**: You're using an operation on incompatible types.

**Solution**: Check what types your expression produces:

```rust
// Wrong: trying to access field on integer
Expr::FieldAccess {
    object: Box::new(Expr::Literal(Value::Integer(5))),
    field: "name".to_string(),
}

// Correct: access field on struct
Expr::FieldAccess {
    object: Box::new(Expr::Literal(Value::Struct(fields))),
    field: "name".to_string(),
}
```

### Problem: "division by zero" error

**Cause**: You divided by zero.

**Solution**: Add a check:

```rust
// Check denominator before dividing
if divisor != 0 {
    // Perform division
}
```

### Problem: Function returns Null

**Cause**: Error occurred during execution.

**Solution**: Check for errors:

```rust
let result = executor.eval_expr(&expr);
if executor.has_errors() {
    executor.print_errors();
} else {
    println!("Result: {}", result.to_string());
}
```

---

## Best Practices

1. **Always check for errors**:
   ```rust
   executor.eval_expr(&expr);
   if executor.has_errors() {
       executor.print_errors();
   }
   ```

2. **Clear errors between unrelated operations**:
   ```rust
   executor.clear_errors();
   ```

3. **Use meaningful variable names**:
   ```rust
   // Good
   name: "total_count".to_string()

   // Avoid
   name: "x".to_string()
   ```

4. **Validate function arguments**:
   ```rust
   // range() requires 2 arguments
   // Check your args vec has length 2
   ```

5. **Test error cases**:
   ```rust
   // Also test error paths, not just success cases
   let result = executor.eval_expr(&Expr::BinOp {
       left: Box::new(Expr::Literal(Value::Integer(1))),
       op: "/".to_string(),
       right: Box::new(Expr::Literal(Value::Integer(0))),
   });
   assert!(executor.has_errors());
   ```

---

## Next Steps

- Read the [API Documentation](./API.md)
- Check out more [Examples](./examples/)
- Join the [Community](https://github.com/kim/freelang)
- Report issues or suggest improvements

Happy coding with FreeLang! 🚀
