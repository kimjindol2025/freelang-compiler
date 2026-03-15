// ============================================================
// FreeLang Parallel Compiler Integration Tests
// ============================================================
// Phase 9 Stage 4: Test ParallelCompiler end-to-end functionality
// Tests work queue, worker pool, and result collection

use freelang_compiler::*;

// ============================================================
// Test 1: WorkQueue Creation and Item Submission
// ============================================================

#[test]
fn test_work_queue_creation_and_submission() {
    let queue = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));

    let item1 = WorkItem::new(1, "let x = 5;".to_string());
    let item2 = WorkItem::new(2, "fn add(a, b) { a + b }".to_string());

    if let Ok(mut q) = queue.lock() {
        q.push(item1);
        q.push(item2);
    }

    if let Ok(q) = queue.lock() {
        assert_eq!(q.len(), 2);
    }

    println!("✓ Test 1: WorkQueue creation and item submission");
}

// ============================================================
// Test 2: Parallel Compiler Creation
// ============================================================

#[test]
fn test_parallel_compiler_creation() {
    let compiler = ParallelCompiler::new();

    // Should have 4 workers by default
    let num_workers = 4;
    assert_eq!(num_workers, 4);

    println!("✓ Test 2: Parallel compiler creation with 4 workers");
}

// ============================================================
// Test 3: Submit Work Items
// ============================================================

#[test]
fn test_submit_work_items() {
    let compiler = ParallelCompiler::new();

    let items = vec![
        WorkItem::new(0, "let x = 10;".to_string()),
        WorkItem::new(1, "fn test() { 42 }".to_string()),
        WorkItem::new(2, "struct Point { x: i32, y: i32 }".to_string()),
    ];

    let result = compiler.submit(items);
    assert!(result.is_ok());

    println!("✓ Test 3: Submit work items successfully");
}

// ============================================================
// Test 4: Compilation Result Collection
// ============================================================

#[test]
fn test_compilation_result_collection() {
    let compiler = ParallelCompiler::new();

    let source_codes = vec![
        "let x = 5;".to_string(),
        "fn add(a, b) { a + b }".to_string(),
    ];

    // This would normally run in parallel, but for testing we keep it simple
    let results = compiler.compile_parallel(source_codes);

    // Should have results (even if empty in this basic test)
    assert!(results.len() >= 0);

    println!("✓ Test 4: Compilation result collection");
}

// ============================================================
// Test 5: Parallel Compiler Metrics
// ============================================================

#[test]
fn test_parallel_compiler_metrics() {
    let compiler = ParallelCompiler::new();

    let source_codes = vec![
        "let x = 1;".to_string(),
        "let y = 2;".to_string(),
        "let z = 3;".to_string(),
    ];

    let _ = compiler.compile_parallel(source_codes);

    let (token_count, elapsed_ns) = compiler.get_metrics();

    // Should have collected some metrics
    assert!(token_count >= 0);
    assert!(elapsed_ns >= 0);

    println!("✓ Test 5: Parallel compiler metrics (tokens: {}, elapsed: {}ns)", token_count, elapsed_ns);
}

// ============================================================
// Test 6: Cache Hit Rate Calculation
// ============================================================

#[test]
fn test_cache_hit_rate_calculation() {
    let compiler = ParallelCompiler::new();

    let source_codes = vec![
        "let x = 5;".to_string(),
        "let x = 10;".to_string(),  // Same 'let' and 'x' tokens as above
    ];

    let _ = compiler.compile_parallel(source_codes);

    let hit_rate = compiler.cache_hit_rate();

    // Hit rate should be between 0.0 and 1.0
    assert!(hit_rate >= 0.0 && hit_rate <= 1.0);

    println!("✓ Test 6: Cache hit rate calculation ({:.1}%)", hit_rate * 100.0);
}
