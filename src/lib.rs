// FreeLang Compiler - Parallel Architecture Library

pub mod shared_memory;
pub mod parallel_compiler;
pub mod executor;
pub mod benchmarks;

pub use shared_memory::{Token, TokenCache, SharedState, Variable, Function, WorkItem};
pub use parallel_compiler::{ParallelCompiler, CompileResult};
pub use executor::{Executor, Environment, Value, Expr, Stmt, RuntimeError};
pub use benchmarks::{BenchmarkResult, run_all_benchmarks};
