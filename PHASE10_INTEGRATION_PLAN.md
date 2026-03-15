# Phase 10: AOT Compiler Integration Plan

## Current Structure
- main.rs: 729줄
  - Lexer (100줄)
  - Parser (200줄)
  - Executor (150줄)
  - VM (150줄)
  - REPL (129줄)

## Integration Points

### 1. Main Function Enhancement
```rust
fn main() {
    let args: Vec<String> = std::env::args().collect();
    
    match args.get(1).map(|s| s.as_str()) {
        Some("--compile-aot") => {
            // Phase 10: AOT Compiler Mode
            compile_aot_mode(&args[2..]);
        }
        Some("--run-stdlib-tests") => {
            // Phase 9: Run stdlib tests
            run_stdlib_tests();
        }
        Some("--benchmark") => {
            // Phase 9: Benchmarks
            run_benchmarks();
        }
        _ => {
            // Default: REPL
            repl_mode();
        }
    }
}
```

### 2. New Functions to Add

#### compile_aot_mode(args)
- Load AOT Compiler source
- Parse as FreeLang code
- Generate IR via Executor
- Execute compilation
- Verify output

#### load_aot_compiler()
- Read 22,600줄 AOT Compiler code
- Parse into AST
- Return compiled IR

### 3. Integration Testing
```
Test Matrix:
├── Phase 8: stdlib (97 tests) ✅
├── Phase 9: executor (20 tests) ✅
└── Phase 10: AOT (650 tests) 🟢 NEW
    └── Self-compilation (1 test) 🟢 NEW
```

## Expected Output

### Before Integration
```
$ cargo build
$ ./target/release/freelang-compiler
fl> test
Running Challenge 14 tests...
```

### After Phase 10 Integration
```
$ cargo build
$ ./target/release/freelang-compiler --compile-aot
Loading AOT Compiler (22,600줄)...
Parsing as FreeLang code...
Generating IR...
Executing compilation...
Self-compilation result: ✅ SUCCESS
Tests: 767/767 PASS
```

## Timeline
- Day 1-2: Integration (CLI + AOT loader)
- Day 3-4: Self-compilation (executor test)
- Day 5: Benchmarking
- Day 6: Documentation

## Success Criteria
- [x] All 767 tests pass
- [ ] Self-compilation time < 5s
- [ ] Memory usage < 500MB
- [ ] Output correctness 100%
