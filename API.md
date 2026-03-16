# FreeLang Executor API Documentation

Complete reference for the FreeLang executor API.

## Table of Contents

1. [Core Types](#core-types)
2. [Executor](#executor)
3. [Values](#values)
4. [Expressions](#expressions)
5. [Statements](#statements)
6. [Errors](#errors)
7. [Built-in Functions](#built-in-functions)

---

## Core Types

### Executor

The main interface for executing FreeLang code.

```rust
pub struct Executor {
    pub errors: Vec<RuntimeError>,
}
```

#### Methods

##### `new() -> Self`
Create a new executor with empty environment.

**Example**:
```rust
let mut executor = Executor::new();
```

##### `eval_expr(&mut self, expr: &Expr) -> Value`
Evaluate an expression and return its value.

**Arguments**:
- `expr`: The expression to evaluate

**Returns**: The computed value, or `Null` on error

**Example**:
```rust
let result = executor.eval_expr(&Expr::Literal(Value::Integer(42)));
assert_eq!(result, Value::Integer(42));
```

##### `exec_stmt(&mut self, stmt: &Stmt)`
Execute a statement in the current environment.

**Arguments**:
- `stmt`: The statement to execute

**Example**:
```rust
executor.exec_stmt(&Stmt::VarDecl {
    name: "x".to_string(),
    value: Expr::Literal(Value::Integer(5)),
});
```

##### `has_errors(&self) -> bool`
Check if any errors occurred during execution.

**Example**:
```rust
if executor.has_errors() {
    executor.print_errors();
}
```

##### `get_errors(&self) -> &[RuntimeError]`
Get all recorded errors.

**Returns**: Slice of all errors in order of occurrence

**Example**:
```rust
for error in executor.get_errors() {
    eprintln!("{}", error.message());
}
```

##### `clear_errors(&mut self)`
Clear all recorded errors.

**Example**:
```rust
executor.clear_errors();
```

##### `print_errors(&self)`
Print formatted error report to stderr.

**Example**:
```rust
executor.print_errors();
// Output to stderr:
// === 2 Runtime Error(s) ===
// [Error 1] Error: division by zero
//           Hint: check divisor is non-zero
```

---

## Values

### Value Enum

Represents runtime values in FreeLang.

```rust
pub enum Value {
    Integer(i64),
    Boolean(bool),
    String(String),
    Array(Vec<Value>),
    Struct(HashMap<String, Value>),
    Function(String, Vec<String>),
    Null,
}
```

#### Variants

##### `Integer(i64)`
64-bit signed integer.

**Example**:
```rust
Value::Integer(42)
Value::Integer(-100)
```

##### `Boolean(bool)`
Boolean value.

**Example**:
```rust
Value::Boolean(true)
Value::Boolean(false)
```

##### `String(String)`
UTF-8 string.

**Example**:
```rust
Value::String("Hello".to_string())
Value::String("".to_string())
```

##### `Array(Vec<Value>)`
Heterogeneous array of values.

**Example**:
```rust
Value::Array(vec![
    Value::Integer(1),
    Value::String("two".to_string()),
    Value::Boolean(true),
])
```

##### `Struct(HashMap<String, Value>)`
Named field structure.

**Example**:
```rust
let mut fields = HashMap::new();
fields.insert("name".to_string(), Value::String("Alice".to_string()));
fields.insert("age".to_string(), Value::Integer(30));
Value::Struct(fields)
```

##### `Function(String, Vec<String>)`
Function reference with name and parameters.

**Example**:
```rust
Value::Function(
    "add".to_string(),
    vec!["x".to_string(), "y".to_string()],
)
```

##### `Null`
Null/undefined value.

**Example**:
```rust
Value::Null
```

#### Methods

##### `to_string(&self) -> String`
Convert value to string representation.

**Example**:
```rust
assert_eq!(Value::Integer(42).to_string(), "42");
assert_eq!(Value::Boolean(true).to_string(), "true");
```

##### `is_truthy(&self) -> bool`
Check if value is truthy (true in boolean context).

**Truthiness Rules**:
- `Boolean(false)` → false
- `Null` → false
- `Integer(0)` → false
- All others → true

**Example**:
```rust
assert!(!Value::Null.is_truthy());
assert!(Value::Integer(1).is_truthy());
```

---

## Expressions

### Expr Enum

Represents expressions that compute values.

```rust
pub enum Expr {
    Literal(Value),
    Variable(String),
    BinOp { left: Box<Expr>, op: String, right: Box<Expr> },
    FieldAccess { object: Box<Expr>, field: String },
    FunctionCall { name: String, args: Vec<Expr> },
    ArrayAppend { array: Box<Expr>, item: Box<Expr> },
    StructConstruct { name: String, fields: HashMap<String, Expr> },
}
```

#### Variants

##### `Literal(Value)`
Constant value.

**Example**:
```rust
Expr::Literal(Value::Integer(42))
Expr::Literal(Value::String("hello".to_string()))
```

##### `Variable(String)`
Variable lookup.

**Example**:
```rust
Expr::Variable("x".to_string())
```

##### `BinOp`
Binary operation.

**Fields**:
- `left`: Left operand
- `op`: Operator ("+", "-", "*", "/", "%", "==", "!=", "<", ">", "<=", ">=")
- `right`: Right operand

**Supported Operators**:
- Arithmetic: `+` `-` `*` `/` `%`
- Comparison: `==` `!=` `<` `>` `<=` `>=`

**Example**:
```rust
Expr::BinOp {
    left: Box::new(Expr::Literal(Value::Integer(5))),
    op: "+".to_string(),
    right: Box::new(Expr::Literal(Value::Integer(3))),
}
```

##### `FieldAccess`
Access struct field.

**Fields**:
- `object`: The struct value
- `field`: Field name

**Example**:
```rust
Expr::FieldAccess {
    object: Box::new(Expr::Variable("person".to_string())),
    field: "name".to_string(),
}
```

##### `FunctionCall`
Call a function.

**Fields**:
- `name`: Function name
- `args`: Arguments

**Example**:
```rust
Expr::FunctionCall {
    name: "length".to_string(),
    args: vec![Expr::Variable("arr".to_string())],
}
```

##### `ArrayAppend`
Append item to array.

**Fields**:
- `array`: The array
- `item`: Item to append

**Example**:
```rust
Expr::ArrayAppend {
    array: Box::new(Expr::Variable("arr".to_string())),
    item: Box::new(Expr::Literal(Value::Integer(42))),
}
```

##### `StructConstruct`
Create a struct.

**Fields**:
- `name`: Struct type name
- `fields`: Field expressions

**Example**:
```rust
let mut fields = HashMap::new();
fields.insert("x".to_string(), Expr::Literal(Value::Integer(1)));
fields.insert("y".to_string(), Expr::Literal(Value::Integer(2)));

Expr::StructConstruct {
    name: "Point".to_string(),
    fields,
}
```

---

## Statements

### Stmt Enum

Represents statements that perform actions.

```rust
pub enum Stmt {
    VarDecl { name: String, value: Expr },
    Assign { name: String, value: Expr },
    ForLoop { var: String, start: i64, end: i64, body: Vec<Stmt> },
    If { condition: Expr, then_body: Vec<Stmt>, else_body: Option<Vec<Stmt>> },
    Return(Option<Expr>),
    Expr(Expr),
}
```

#### Variants

##### `VarDecl`
Declare a variable.

**Fields**:
- `name`: Variable name
- `value`: Initial value expression

**Example**:
```rust
Stmt::VarDecl {
    name: "x".to_string(),
    value: Expr::Literal(Value::Integer(5)),
}
```

##### `Assign`
Assign to a variable.

**Fields**:
- `name`: Variable name
- `value`: New value expression

**Example**:
```rust
Stmt::Assign {
    name: "x".to_string(),
    value: Expr::BinOp {
        left: Box::new(Expr::Variable("x".to_string())),
        op: "+".to_string(),
        right: Box::new(Expr::Literal(Value::Integer(1))),
    },
}
```

##### `ForLoop`
Iterate from start to end.

**Fields**:
- `var`: Loop variable name
- `start`: Start value (inclusive)
- `end`: End value (exclusive)
- `body`: Statements to repeat

**Example**:
```rust
Stmt::ForLoop {
    var: "i".to_string(),
    start: 0,
    end: 10,
    body: vec![
        // Statements inside loop
    ],
}
```

##### `If`
Conditional execution.

**Fields**:
- `condition`: Boolean expression
- `then_body`: Statements if true
- `else_body`: Optional statements if false

**Example**:
```rust
Stmt::If {
    condition: Expr::BinOp {
        left: Box::new(Expr::Variable("x".to_string())),
        op: ">".to_string(),
        right: Box::new(Expr::Literal(Value::Integer(5))),
    },
    then_body: vec![/* ... */],
    else_body: Some(vec![/* ... */]),
}
```

##### `Return`
Return from function.

**Fields**:
- Optional return value expression

**Example**:
```rust
Stmt::Return(Some(Expr::Literal(Value::Integer(42))))
Stmt::Return(None)  // Return null
```

##### `Expr`
Expression statement.

**Example**:
```rust
Stmt::Expr(Expr::FunctionCall {
    name: "println".to_string(),
    args: vec![Expr::Literal(Value::String("Hello".to_string()))],
})
```

---

## Errors

### RuntimeError Enum

Represents all possible runtime errors.

```rust
pub enum RuntimeError {
    UndefinedVariable(String),
    UndefinedFunction(String),
    TypeError { expected: String, got: String, context: String },
    DivisionByZero,
    ArgumentError { func: String, expected: usize, got: usize },
    InvalidOperator { op: String, types: String },
}
```

#### Variants

##### `UndefinedVariable(String)`
Variable not defined.

**Example**:
```rust
RuntimeError::UndefinedVariable("x".to_string())
```

##### `UndefinedFunction(String)`
Function not defined.

**Example**:
```rust
RuntimeError::UndefinedFunction("unknown_fn".to_string())
```

##### `TypeError`
Type mismatch.

**Fields**:
- `expected`: Expected type description
- `got`: Actual type description
- `context`: Where error occurred

**Example**:
```rust
RuntimeError::TypeError {
    expected: "integer".to_string(),
    got: "string".to_string(),
    context: "binary operation".to_string(),
}
```

##### `DivisionByZero`
Division or modulo by zero.

**Example**:
```rust
RuntimeError::DivisionByZero
```

##### `ArgumentError`
Wrong argument count or type.

**Fields**:
- `func`: Function name
- `expected`: Expected argument count
- `got`: Actual argument count

**Example**:
```rust
RuntimeError::ArgumentError {
    func: "length".to_string(),
    expected: 1,
    got: 2,
}
```

##### `InvalidOperator`
Operator not valid for types.

**Fields**:
- `op`: Operator
- `types`: Type description

**Example**:
```rust
RuntimeError::InvalidOperator {
    op: "/".to_string(),
    types: "strings".to_string(),
}
```

#### Methods

##### `message(&self) -> String`
Generate user-friendly error message.

**Example**:
```rust
let error = RuntimeError::DivisionByZero;
println!("{}", error.message());
// Output: Error: division by zero
//         Hint: check divisor is non-zero
```

---

## Built-in Functions

### println

Print values to stdout.

**Signature**: `println(...args: any)`

**Returns**: `Null`

**Example**:
```rust
executor.eval_expr(&Expr::FunctionCall {
    name: "println".to_string(),
    args: vec![
        Expr::Literal(Value::String("Hello".to_string())),
        Expr::Literal(Value::Integer(42)),
    ],
});
```

### length

Get length of array or string.

**Signature**: `length(value: array|string) -> integer`

**Returns**: `Integer` (length)

**Example**:
```rust
executor.eval_expr(&Expr::FunctionCall {
    name: "length".to_string(),
    args: vec![Expr::Literal(Value::Array(vec![...]))],
});
// Returns: Value::Integer(...)
```

### range

Create array of integers.

**Signature**: `range(start: integer, end: integer) -> array`

**Returns**: `Array` containing [start, start+1, ..., end-1]

**Example**:
```rust
executor.eval_expr(&Expr::FunctionCall {
    name: "range".to_string(),
    args: vec![
        Expr::Literal(Value::Integer(0)),
        Expr::Literal(Value::Integer(5)),
    ],
});
// Returns: Value::Array([0, 1, 2, 3, 4])
```

### str

Convert value to string.

**Signature**: `str(value: any) -> string`

**Returns**: `String` representation of value

**Example**:
```rust
executor.eval_expr(&Expr::FunctionCall {
    name: "str".to_string(),
    args: vec![Expr::Literal(Value::Integer(42))],
});
// Returns: Value::String("42")
```

---

## Complete Example

Here's a complete example using the API:

```rust
use freelang_compiler::{Executor, Expr, Stmt, Value};

fn main() {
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

    // Print result
    executor.eval_expr(&Expr::FunctionCall {
        name: "println".to_string(),
        args: vec![Expr::Literal(sum)],
    });

    // Check for errors
    if executor.has_errors() {
        executor.print_errors();
    } else {
        println!("Execution successful!");
    }
}
```

Output:
```
30
Execution successful!
```

---

## Notes

- All method signatures use `&mut self` for evaluation methods to allow error tracking
- Values are cloned for simplicity (optimize if needed)
- Environment uses HashMap for O(1) variable lookup
- Errors are accumulated, not thrown exceptions
- All numeric values are i64 (no floating point in base executor)
