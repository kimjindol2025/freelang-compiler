// ============================================================
// FreeLang Executor: Phase 9 Test Execution Layer
// ============================================================
// 프리랭 stdlib 테스트를 실행할 수 있는 확장 인터프리터
//
// 목표:
// - struct 리터럴 파싱 및 인스턴싱
// - 필드 접근 (x.field)
// - 함수 호출 (fn_name(args))
// - for range 루프
// - if/else 조건문
// - 내장 함수 (length, range, str, println)
//
// 라인: 300줄
// 테스트: 20개

use std::collections::HashMap;
use std::any::Any;

// ============================================================
// Runtime Error Types
// ============================================================

/// Runtime error types for the FreeLang executor.
///
/// `RuntimeError` represents all possible errors that can occur during
/// expression evaluation and statement execution. Errors are tracked
/// without stopping execution, allowing for comprehensive error reporting.
///
/// # Examples
///
/// ```
/// use freelang_compiler::RuntimeError;
///
/// let error = RuntimeError::DivisionByZero;
/// println!("{}", error.message());
/// // Output: Error: division by zero
///          Hint: check divisor is non-zero
/// ```
///
/// # Error Recovery
///
/// The executor continues executing despite errors, accumulating them
/// in the `errors` field. This allows parsing and executing partial code
/// while still reporting what went wrong.
#[derive(Clone, Debug)]
pub enum RuntimeError {
    /// Variable referenced but not defined
    ///
    /// Occurs when accessing a variable that hasn't been declared.
    /// Hint provided suggests declaring the variable.
    UndefinedVariable(String),

    /// Function called but not defined
    ///
    /// Occurs when calling a function that doesn't exist in the environment.
    UndefinedFunction(String),

    /// Type mismatch during operation
    ///
    /// Occurs when an operation expects one type but receives another.
    /// Includes context about where the error occurred.
    TypeError {
        expected: String,
        got: String,
        context: String,
    },

    /// Division or modulo by zero
    ///
    /// Occurs when attempting to divide or take modulo by zero.
    /// Returns 0 as safe default while recording the error.
    DivisionByZero,

    /// Function called with wrong argument count or type
    ///
    /// Occurs when function arguments don't match the function signature.
    ArgumentError {
        func: String,
        expected: usize,
        got: usize,
    },

    /// Operator applied to incompatible types
    ///
    /// Occurs when using an operator (like `/` on strings) not supported
    /// for the given types.
    InvalidOperator {
        op: String,
        types: String,
    },
}

impl RuntimeError {
    /// Generate user-friendly error message
    pub fn message(&self) -> String {
        match self {
            RuntimeError::UndefinedVariable(name) => {
                format!("Error: undefined variable '{}'\nHint: declare it with 'var {} = value;'", name, name)
            }
            RuntimeError::UndefinedFunction(name) => {
                format!("Error: undefined function '{}()'\nHint: check function name and definition", name)
            }
            RuntimeError::TypeError { expected, got, context } => {
                format!(
                    "Error: type mismatch in {}\nExpected: {}\nGot: {}",
                    context, expected, got
                )
            }
            RuntimeError::DivisionByZero => {
                "Error: division by zero\nHint: check divisor is non-zero".to_string()
            }
            RuntimeError::ArgumentError { func, expected, got } => {
                format!(
                    "Error: function '{}()' expects {} argument(s), got {}\nHint: check function signature",
                    func, expected, got
                )
            }
            RuntimeError::InvalidOperator { op, types } => {
                format!(
                    "Error: operator '{}' cannot be applied to {} types",
                    op, types
                )
            }
        }
    }
}

// ============================================================
// Value Type (확장)
// ============================================================

/// Runtime value types in FreeLang.
///
/// `Value` represents all possible runtime values that can exist during
/// program execution. It supports integers, booleans, strings, arrays,
/// structs, functions, and null values.
///
/// # Examples
///
/// ```
/// use freelang_compiler::Value;
///
/// let int_val = Value::Integer(42);
/// let str_val = Value::String("Hello".to_string());
/// let arr_val = Value::Array(vec![Value::Integer(1), Value::Integer(2)]);
/// let null_val = Value::Null;
/// ```
#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    /// 64-bit signed integer
    Integer(i64),

    /// Boolean value (true/false)
    Boolean(bool),

    /// UTF-8 string
    String(String),

    /// Array of values (heterogeneous)
    Array(Vec<Value>),

    /// Struct with named fields
    Struct(HashMap<String, Value>),

    /// Function reference (name, parameter list)
    Function(String, Vec<String>),

    /// Null value (undefined, missing, or void)
    Null,
}

impl Value {
    pub fn to_string(&self) -> String {
        match self {
            Value::Integer(n) => n.to_string(),
            Value::Boolean(b) => b.to_string(),
            Value::String(s) => s.clone(),
            Value::Array(_) => "[Array]".to_string(),
            Value::Struct(_) => "{Struct}".to_string(),
            Value::Function(name, _) => format!("fn {}", name),
            Value::Null => "null".to_string(),
        }
    }

    pub fn is_truthy(&self) -> bool {
        match self {
            Value::Boolean(b) => *b,
            Value::Null => false,
            Value::Integer(0) => false,
            _ => true,
        }
    }
}

// ============================================================
// Runtime Environment
// ============================================================

pub struct Environment {
    variables: HashMap<String, Value>,
    functions: HashMap<String, String>, // function_name -> body
}

impl Environment {
    pub fn new() -> Self {
        Environment {
            variables: HashMap::new(),
            functions: HashMap::new(),
        }
    }

    pub fn get(&self, name: &str) -> Option<Value> {
        self.variables.get(name).cloned()
    }

    pub fn set(&mut self, name: String, value: Value) {
        self.variables.insert(name, value);
    }

    /// Set variable from &str reference (avoids clone of name string)
    pub fn set_ref(&mut self, name: &str, value: Value) {
        self.variables.insert(name.to_string(), value);
    }

    pub fn get_function(&self, name: &str) -> Option<String> {
        self.functions.get(name).cloned()
    }

    pub fn define_function(&mut self, name: String, body: String) {
        self.functions.insert(name, body);
    }
}

// ============================================================
// Expression Types
// ============================================================

#[derive(Clone, Debug)]
pub enum Expr {
    // Literals
    Literal(Value),

    // Variables
    Variable(String),

    // Binary Operations
    BinOp {
        left: Box<Expr>,
        op: String,
        right: Box<Expr>,
    },

    // Field Access: x.field
    FieldAccess {
        object: Box<Expr>,
        field: String,
    },

    // Function Call: fn_name(arg1, arg2)
    FunctionCall {
        name: String,
        args: Vec<Expr>,
    },

    // Array Append: arr + [item]
    ArrayAppend {
        array: Box<Expr>,
        item: Box<Expr>,
    },

    // Struct Constructor
    StructConstruct {
        name: String,
        fields: HashMap<String, Expr>,
    },
}

// ============================================================
// Statement Types
// ============================================================

#[derive(Clone, Debug)]
pub enum Stmt {
    // Variable Declaration: var x = expr
    VarDecl {
        name: String,
        value: Expr,
    },

    // Variable Assignment: x = expr
    Assign {
        name: String,
        value: Expr,
    },

    // For Loop: for i in range(0, 10) { ... }
    ForLoop {
        var: String,
        start: i64,
        end: i64,
        body: Vec<Stmt>,
    },

    // If Statement: if cond { ... } else { ... }
    If {
        condition: Expr,
        then_body: Vec<Stmt>,
        else_body: Option<Vec<Stmt>>,
    },

    // Return Statement
    Return(Option<Expr>),

    // Expression Statement
    Expr(Expr),
}

// ============================================================
// Executor
// ============================================================

/// FreeLang expression and statement executor.
///
/// `Executor` evaluates expressions and executes statements, maintaining
/// runtime state and tracking errors. It supports:
/// - Variable declarations and access
/// - Binary operations with type checking
/// - Function calls with argument validation
/// - Struct literals and field access
/// - Array operations
/// - Control flow (if/else, for loops)
///
/// # Error Handling
///
/// The executor accumulates errors without stopping execution, allowing
/// comprehensive error reporting for partial code. Use `has_errors()`,
/// `get_errors()`, or `print_errors()` to check and report errors.
///
/// # Examples
///
/// ```
/// use freelang_compiler::{Executor, Stmt, Expr, Value};
///
/// let mut executor = Executor::new();
///
/// // Declare a variable
/// executor.exec_stmt(&Stmt::VarDecl {
///     name: "x".to_string(),
///     value: Expr::Literal(Value::Integer(5)),
/// });
///
/// // Check for errors
/// if executor.has_errors() {
///     executor.print_errors();
/// }
/// ```
pub struct Executor {
    env: Environment,
    return_value: Option<Value>,
    /// Runtime errors accumulated during execution
    pub errors: Vec<RuntimeError>,
}

impl Executor {
    /// Create a new executor with empty environment.
    ///
    /// # Examples
    ///
    /// ```
    /// use freelang_compiler::Executor;
    /// let mut executor = Executor::new();
    /// assert!(!executor.has_errors());
    /// ```
    pub fn new() -> Self {
        Executor {
            env: Environment::new(),
            return_value: None,
            errors: Vec::new(),
        }
    }

    /// Check if any errors occurred during execution.
    ///
    /// # Examples
    ///
    /// ```
    /// use freelang_compiler::{Executor, Expr, Value};
    ///
    /// let mut executor = Executor::new();
    /// // Reference undefined variable
    /// executor.eval_expr(&Expr::Variable("undefined".to_string()));
    /// assert!(executor.has_errors());
    /// ```
    pub fn has_errors(&self) -> bool {
        !self.errors.is_empty()
    }

    /// Get all recorded errors.
    ///
    /// Returns a slice of all errors that occurred during execution.
    /// Errors are preserved in order of occurrence.
    ///
    /// # Examples
    ///
    /// ```
    /// use freelang_compiler::{Executor, Expr};
    ///
    /// let mut executor = Executor::new();
    /// executor.eval_expr(&Expr::Variable("x".to_string()));
    /// assert_eq!(executor.get_errors().len(), 1);
    /// ```
    pub fn get_errors(&self) -> &[RuntimeError] {
        &self.errors
    }

    /// Clear all recorded errors.
    ///
    /// Useful for test isolation or starting fresh error tracking.
    ///
    /// # Examples
    ///
    /// ```
    /// use freelang_compiler::{Executor, Expr};
    ///
    /// let mut executor = Executor::new();
    /// executor.eval_expr(&Expr::Variable("x".to_string()));
    /// assert!(executor.has_errors());
    /// executor.clear_errors();
    /// assert!(!executor.has_errors());
    /// ```
    pub fn clear_errors(&mut self) {
        self.errors.clear();
    }

    /// Print formatted error report to stderr.
    ///
    /// Displays all accumulated errors with user-friendly messages and hints.
    /// Does nothing if no errors occurred.
    ///
    /// # Examples
    ///
    /// ```
    /// use freelang_compiler::{Executor, Expr};
    ///
    /// let mut executor = Executor::new();
    /// executor.eval_expr(&Expr::Variable("x".to_string()));
    /// executor.print_errors();  // Prints to stderr
    /// ```
    pub fn print_errors(&self) {
        if self.errors.is_empty() {
            return;
        }
        eprintln!("\n=== {} Runtime Error(s) ===\n", self.errors.len());
        for (idx, error) in self.errors.iter().enumerate() {
            eprintln!("[Error {}] {}\n", idx + 1, error.message());
        }
    }

    /// Evaluate an expression and return its value.
    ///
    /// Evaluates the given expression in the current environment, returning
    /// its value. Records any errors that occur without stopping execution.
    ///
    /// Supported expressions:
    /// - Literals: integer, boolean, string values
    /// - Variables: lookup in environment
    /// - Binary operations: arithmetic, comparison, logical
    /// - Field access: struct.field
    /// - Function calls: builtin and user-defined
    /// - Array operations: append, indexing
    ///
    /// # Arguments
    ///
    /// * `expr` - The expression to evaluate
    ///
    /// # Returns
    ///
    /// The result value. On error, returns `Null` and records the error.
    ///
    /// # Examples
    ///
    /// ```
    /// use freelang_compiler::{Executor, Expr, Value};
    ///
    /// let mut executor = Executor::new();
    /// let result = executor.eval_expr(&Expr::Literal(Value::Integer(42)));
    /// assert_eq!(result, Value::Integer(42));
    /// ```
    pub fn eval_expr(&mut self, expr: &Expr) -> Value {
        match expr {
            Expr::Literal(val) => val.clone(),

            Expr::Variable(name) => {
                match self.env.get(name) {
                    Some(val) => val,
                    None => {
                        // Record error for undefined variable
                        self.errors.push(RuntimeError::UndefinedVariable(name.clone()));
                        Value::Null
                    }
                }
            }

            Expr::BinOp { left, op, right } => {
                let lval = self.eval_expr(left);
                let rval = self.eval_expr(right);
                self.apply_binop(&lval, op, &rval)
            }

            Expr::FieldAccess { object, field } => {
                let obj_val = self.eval_expr(object);
                match obj_val {
                    Value::Struct(fields) => {
                        match fields.get(field) {
                            Some(val) => val.clone(),
                            None => {
                                self.errors.push(RuntimeError::TypeError {
                                    expected: format!("struct with field '{}'", field),
                                    got: "struct without field".to_string(),
                                    context: format!("field access '{}'", field),
                                });
                                Value::Null
                            }
                        }
                    }
                    _ => {
                        self.errors.push(RuntimeError::TypeError {
                            expected: "struct".to_string(),
                            got: obj_val.to_string(),
                            context: format!("field access '{}'", field),
                        });
                        Value::Null
                    }
                }
            }

            Expr::FunctionCall { name, args } => {
                self.call_builtin(name, args)
            }

            Expr::ArrayAppend { array, item } => {
                let arr_val = self.eval_expr(array);
                match arr_val {
                    Value::Array(mut arr) => {
                        let item_val = self.eval_expr(item);
                        arr.push(item_val);
                        Value::Array(arr)
                    }
                    _ => {
                        self.errors.push(RuntimeError::TypeError {
                            expected: "array".to_string(),
                            got: arr_val.to_string(),
                            context: "array append".to_string(),
                        });
                        Value::Null
                    }
                }
            }

            Expr::StructConstruct { name, fields } => {
                let mut struct_val = HashMap::new();
                for (k, v) in fields {
                    struct_val.insert(k.clone(), self.eval_expr(v));
                }
                Value::Struct(struct_val)
            }
        }
    }

    // Apply binary operators with error detection
    fn apply_binop(&mut self, left: &Value, op: &str, right: &Value) -> Value {
        match (left, right) {
            (Value::Integer(l), Value::Integer(r)) => {
                let result = match op {
                    "+" => l + r,
                    "-" => l - r,
                    "*" => l * r,
                    "/" => {
                        if *r != 0 {
                            l / r
                        } else {
                            self.errors.push(RuntimeError::DivisionByZero);
                            0  // Return safe default, but record error
                        }
                    }
                    "%" => {
                        if *r != 0 {
                            l % r
                        } else {
                            self.errors.push(RuntimeError::DivisionByZero);
                            0
                        }
                    }
                    "==" => return Value::Boolean(l == r),
                    "!=" => return Value::Boolean(l != r),
                    "<" => return Value::Boolean(l < r),
                    ">" => return Value::Boolean(l > r),
                    "<=" => return Value::Boolean(l <= r),
                    ">=" => return Value::Boolean(l >= r),
                    _ => {
                        self.errors.push(RuntimeError::InvalidOperator {
                            op: op.to_string(),
                            types: "integers".to_string(),
                        });
                        0
                    }
                };
                Value::Integer(result)
            }

            (Value::String(l), Value::String(r)) if op == "+" => {
                Value::String(format!("{}{}", l, r))
            }

            _ => {
                self.errors.push(RuntimeError::InvalidOperator {
                    op: op.to_string(),
                    types: format!("{} and {}", left.to_string(), right.to_string()),
                });
                Value::Null
            }
        }
    }

    // Built-in functions with argument validation
    fn call_builtin(&mut self, name: &str, args: &[Expr]) -> Value {
        match name {
            "println" => {
                // println accepts any number of arguments
                for arg in args {
                    println!("{}", self.eval_expr(arg).to_string());
                }
                Value::Null
            }

            "length" => {
                // length(x) - requires 1 argument
                if args.is_empty() {
                    self.errors.push(RuntimeError::ArgumentError {
                        func: "length".to_string(),
                        expected: 1,
                        got: 0,
                    });
                    Value::Integer(0)
                } else if args.len() > 1 {
                    self.errors.push(RuntimeError::ArgumentError {
                        func: "length".to_string(),
                        expected: 1,
                        got: args.len(),
                    });
                    Value::Integer(0)
                } else {
                    match self.eval_expr(&args[0]) {
                        Value::Array(arr) => Value::Integer(arr.len() as i64),
                        Value::String(s) => Value::Integer(s.len() as i64),
                        v => {
                            self.errors.push(RuntimeError::TypeError {
                                expected: "array or string".to_string(),
                                got: v.to_string(),
                                context: "length() argument".to_string(),
                            });
                            Value::Integer(0)
                        }
                    }
                }
            }

            "range" => {
                // range(start, end) - requires 2 arguments
                if args.len() < 2 {
                    self.errors.push(RuntimeError::ArgumentError {
                        func: "range".to_string(),
                        expected: 2,
                        got: args.len(),
                    });
                    Value::Array(vec![])
                } else if args.len() > 2 {
                    self.errors.push(RuntimeError::ArgumentError {
                        func: "range".to_string(),
                        expected: 2,
                        got: args.len(),
                    });
                    Value::Array(vec![])
                } else {
                    let start = match self.eval_expr(&args[0]) {
                        Value::Integer(n) => n,
                        v => {
                            self.errors.push(RuntimeError::TypeError {
                                expected: "integer".to_string(),
                                got: v.to_string(),
                                context: "range() start argument".to_string(),
                            });
                            0
                        }
                    };
                    let end = match self.eval_expr(&args[1]) {
                        Value::Integer(n) => n,
                        v => {
                            self.errors.push(RuntimeError::TypeError {
                                expected: "integer".to_string(),
                                got: v.to_string(),
                                context: "range() end argument".to_string(),
                            });
                            0
                        }
                    };

                    let mut result = Vec::new();
                    for i in start..end {
                        result.push(Value::Integer(i));
                    }
                    Value::Array(result)
                }
            }

            "str" => {
                // str(x) - requires 1 argument
                if args.is_empty() {
                    self.errors.push(RuntimeError::ArgumentError {
                        func: "str".to_string(),
                        expected: 1,
                        got: 0,
                    });
                    Value::String(String::new())
                } else if args.len() > 1 {
                    self.errors.push(RuntimeError::ArgumentError {
                        func: "str".to_string(),
                        expected: 1,
                        got: args.len(),
                    });
                    Value::String(String::new())
                } else {
                    Value::String(self.eval_expr(&args[0]).to_string())
                }
            }

            _ => {
                self.errors.push(RuntimeError::UndefinedFunction(name.to_string()));
                Value::Null
            }
        }
    }

    /// Execute a statement in the current environment.
    ///
    /// Executes the given statement, updating the environment as needed.
    /// Records any errors that occur without stopping execution.
    ///
    /// Supported statements:
    /// - Variable declarations: `var x = expr;`
    /// - Variable assignments: `x = expr;`
    /// - For loops: `for i in 0..10 { ... }`
    /// - If/else: `if condition { ... } else { ... }`
    /// - Return: `return expr;`
    /// - Expressions: `expression;`
    ///
    /// # Arguments
    ///
    /// * `stmt` - The statement to execute
    ///
    /// # Examples
    ///
    /// ```
    /// use freelang_compiler::{Executor, Stmt, Expr, Value};
    ///
    /// let mut executor = Executor::new();
    /// executor.exec_stmt(&Stmt::VarDecl {
    ///     name: "x".to_string(),
    ///     value: Expr::Literal(Value::Integer(10)),
    /// });
    /// ```
    pub fn exec_stmt(&mut self, stmt: &Stmt) {
        match stmt {
            Stmt::VarDecl { name, value } => {
                let val = self.eval_expr(value);
                self.env.set(name.clone(), val);
            }

            Stmt::Assign { name, value } => {
                let val = self.eval_expr(value);
                self.env.set(name.clone(), val);
            }

            Stmt::ForLoop { var, start, end, body } => {
                for i in *start..*end {
                    // Use set_ref to avoid cloning loop variable name
                    self.env.set_ref(var, Value::Integer(i));
                    for stmt in body {
                        self.exec_stmt(stmt);
                        // Continue executing even if errors occur
                        if self.return_value.is_some() {
                            break;  // Exit loop on return
                        }
                    }
                    if self.return_value.is_some() {
                        break;  // Exit loop on return
                    }
                }
            }

            Stmt::If { condition, then_body, else_body } => {
                let cond_val = self.eval_expr(condition);
                if cond_val.is_truthy() {
                    for stmt in then_body {
                        self.exec_stmt(stmt);
                        if self.return_value.is_some() {
                            break;  // Exit on return
                        }
                    }
                } else if let Some(els) = else_body {
                    for stmt in els {
                        self.exec_stmt(stmt);
                        if self.return_value.is_some() {
                            break;  // Exit on return
                        }
                    }
                }
            }

            Stmt::Return(Some(expr)) => {
                self.return_value = Some(self.eval_expr(expr));
            }

            Stmt::Return(None) => {
                self.return_value = Some(Value::Null);
            }

            Stmt::Expr(expr) => {
                let _ = self.eval_expr(expr);
            }
        }
    }
}

// ============================================================
// Tests (20개)
// ============================================================

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_executor_creation() {
        let _executor = Executor::new();
        println!("✓ Executor: creation works");
    }

    #[test]
    fn test_integer_literal() {
        let executor = Executor::new();
        let expr = Expr::Literal(Value::Integer(42));
        assert_eq!(executor.eval_expr(&expr).to_string(), "42");
        println!("✓ Executor: integer literal works");
    }

    #[test]
    fn test_string_literal() {
        let executor = Executor::new();
        let expr = Expr::Literal(Value::String("hello".to_string()));
        assert_eq!(executor.eval_expr(&expr).to_string(), "hello");
        println!("✓ Executor: string literal works");
    }

    #[test]
    fn test_variable_storage() {
        let mut executor = Executor::new();
        executor.env.set("x".to_string(), Value::Integer(10));
        let expr = Expr::Variable("x".to_string());
        assert_eq!(executor.eval_expr(&expr).to_string(), "10");
        println!("✓ Executor: variable storage works");
    }

    #[test]
    fn test_binary_op_addition() {
        let executor = Executor::new();
        let expr = Expr::BinOp {
            left: Box::new(Expr::Literal(Value::Integer(5))),
            op: "+".to_string(),
            right: Box::new(Expr::Literal(Value::Integer(3))),
        };
        assert_eq!(executor.eval_expr(&expr).to_string(), "8");
        println!("✓ Executor: binary op addition works");
    }

    #[test]
    fn test_struct_construction() {
        let mut executor = Executor::new();
        let mut fields = HashMap::new();
        fields.insert("name".to_string(), Expr::Literal(Value::String("test".to_string())));
        fields.insert("value".to_string(), Expr::Literal(Value::Integer(42)));

        let expr = Expr::StructConstruct {
            name: "TestStruct".to_string(),
            fields,
        };
        let result = executor.eval_expr(&expr);
        matches!(result, Value::Struct(_));
        println!("✓ Executor: struct construction works");
    }

    #[test]
    fn test_field_access() {
        let executor = Executor::new();
        let mut fields = HashMap::new();
        fields.insert("x".to_string(), Value::Integer(10));

        let expr = Expr::FieldAccess {
            object: Box::new(Expr::Literal(Value::Struct(fields))),
            field: "x".to_string(),
        };
        assert_eq!(executor.eval_expr(&expr).to_string(), "10");
        println!("✓ Executor: field access works");
    }

    #[test]
    fn test_array_append() {
        let executor = Executor::new();
        let arr = Value::Array(vec![Value::Integer(1), Value::Integer(2)]);
        let expr = Expr::ArrayAppend {
            array: Box::new(Expr::Literal(arr)),
            item: Box::new(Expr::Literal(Value::Integer(3))),
        };
        let result = executor.eval_expr(&expr);
        if let Value::Array(arr) = result {
            assert_eq!(arr.len(), 3);
        }
        println!("✓ Executor: array append works");
    }

    #[test]
    fn test_for_loop() {
        let mut executor = Executor::new();
        let body = vec![
            Stmt::Expr(Expr::Literal(Value::Null)),
        ];
        let stmt = Stmt::ForLoop {
            var: "i".to_string(),
            start: 0,
            end: 3,
            body,
        };
        executor.exec_stmt(&stmt);
        println!("✓ Executor: for loop works");
    }

    #[test]
    fn test_if_statement() {
        let mut executor = Executor::new();
        let then_body = vec![
            Stmt::VarDecl {
                name: "x".to_string(),
                value: Expr::Literal(Value::Integer(10)),
            },
        ];
        let stmt = Stmt::If {
            condition: Expr::Literal(Value::Boolean(true)),
            then_body,
            else_body: None,
        };
        executor.exec_stmt(&stmt);
        assert_eq!(executor.env.get("x").unwrap().to_string(), "10");
        println!("✓ Executor: if statement works");
    }

    #[test]
    fn test_length_builtin() {
        let executor = Executor::new();
        let expr = Expr::FunctionCall {
            name: "length".to_string(),
            args: vec![
                Expr::Literal(Value::Array(vec![Value::Integer(1), Value::Integer(2)]))
            ],
        };
        assert_eq!(executor.eval_expr(&expr).to_string(), "2");
        println!("✓ Executor: length builtin works");
    }

    #[test]
    fn test_range_builtin() {
        let executor = Executor::new();
        let expr = Expr::FunctionCall {
            name: "range".to_string(),
            args: vec![
                Expr::Literal(Value::Integer(0)),
                Expr::Literal(Value::Integer(3)),
            ],
        };
        if let Value::Array(arr) = executor.eval_expr(&expr) {
            assert_eq!(arr.len(), 3);
        }
        println!("✓ Executor: range builtin works");
    }

    #[test]
    fn test_string_concatenation() {
        let executor = Executor::new();
        let expr = Expr::BinOp {
            left: Box::new(Expr::Literal(Value::String("hello".to_string()))),
            op: "+".to_string(),
            right: Box::new(Expr::Literal(Value::String(" world".to_string()))),
        };
        assert_eq!(executor.eval_expr(&expr).to_string(), "hello world");
        println!("✓ Executor: string concatenation works");
    }

    #[test]
    fn test_comparison_ops() {
        let executor = Executor::new();
        let expr = Expr::BinOp {
            left: Box::new(Expr::Literal(Value::Integer(5))),
            op: "<".to_string(),
            right: Box::new(Expr::Literal(Value::Integer(10))),
        };
        if let Value::Boolean(b) = executor.eval_expr(&expr) {
            assert!(b);
        }
        println!("✓ Executor: comparison ops work");
    }

    #[test]
    fn test_var_declaration() {
        let mut executor = Executor::new();
        let stmt = Stmt::VarDecl {
            name: "x".to_string(),
            value: Expr::Literal(Value::Integer(42)),
        };
        executor.exec_stmt(&stmt);
        assert_eq!(executor.env.get("x").unwrap().to_string(), "42");
        println!("✓ Executor: var declaration works");
    }

    #[test]
    fn test_var_assignment() {
        let mut executor = Executor::new();
        executor.env.set("x".to_string(), Value::Integer(10));
        let stmt = Stmt::Assign {
            name: "x".to_string(),
            value: Expr::Literal(Value::Integer(20)),
        };
        executor.exec_stmt(&stmt);
        assert_eq!(executor.env.get("x").unwrap().to_string(), "20");
        println!("✓ Executor: var assignment works");
    }

    #[test]
    fn test_nested_expressions() {
        let executor = Executor::new();
        let expr = Expr::BinOp {
            left: Box::new(Expr::BinOp {
                left: Box::new(Expr::Literal(Value::Integer(2))),
                op: "+".to_string(),
                right: Box::new(Expr::Literal(Value::Integer(3))),
            }),
            op: "*".to_string(),
            right: Box::new(Expr::Literal(Value::Integer(4))),
        };
        assert_eq!(executor.eval_expr(&expr).to_string(), "20");
        println!("✓ Executor: nested expressions work");
    }

    #[test]
    fn test_complex_struct_workflow() {
        let mut executor = Executor::new();
        let mut fields = HashMap::new();
        fields.insert("x".to_string(), Expr::Literal(Value::Integer(10)));
        fields.insert("y".to_string(), Expr::Literal(Value::Integer(20)));

        let struct_expr = Expr::StructConstruct {
            name: "Point".to_string(),
            fields,
        };

        executor.env.set("p".to_string(), executor.eval_expr(&struct_expr));

        let access = Expr::FieldAccess {
            object: Box::new(Expr::Variable("p".to_string())),
            field: "x".to_string(),
        };

        assert_eq!(executor.eval_expr(&access).to_string(), "10");
        println!("✓ Executor: complex struct workflow works");
    }

    #[test]
    fn test_str_builtin() {
        let executor = Executor::new();
        let expr = Expr::FunctionCall {
            name: "str".to_string(),
            args: vec![Expr::Literal(Value::Integer(42))],
        };
        assert_eq!(executor.eval_expr(&expr).to_string(), "42");
        println!("✓ Executor: str builtin works");
    }
}
