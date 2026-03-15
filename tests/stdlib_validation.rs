// ============================================================
// FreeLang Standard Library Validation Tests
// ============================================================
// Phase 9 Stage 4: Validate all stdlib .fl files can be loaded
// and contain expected function signatures

use std::fs;
use std::path::Path;

// ============================================================
// Test 1: system.fl Structure Validation
// ============================================================

#[test]
fn test_system_fl_structure_validation() {
    let path = "../freelang-stdlib/src/system.fl";

    assert!(Path::new(path).exists(), "system.fl should exist");

    let content = fs::read_to_string(path).expect("Failed to read system.fl");
    assert!(!content.is_empty(), "system.fl should not be empty");

    // Should contain fn run_all_tests() signature
    assert!(content.contains("fn run_all_tests"), "system.fl should contain fn run_all_tests()");

    println!("✓ Test 1: system.fl structure validation ({}B)", content.len());
}

// ============================================================
// Test 2: async.fl Structure Validation
// ============================================================

#[test]
fn test_async_fl_structure_validation() {
    let path = "../freelang-stdlib/src/async.fl";

    assert!(Path::new(path).exists(), "async.fl should exist");

    let content = fs::read_to_string(path).expect("Failed to read async.fl");
    assert!(!content.is_empty(), "async.fl should not be empty");

    // Should contain fn run_all_tests() signature
    assert!(content.contains("fn run_all_tests"), "async.fl should contain fn run_all_tests()");

    println!("✓ Test 2: async.fl structure validation ({}B)", content.len());
}

// ============================================================
// Test 3: collections.fl Structure Validation
// ============================================================

#[test]
fn test_collections_fl_structure_validation() {
    let path = "../freelang-stdlib/src/collections.fl";

    assert!(Path::new(path).exists(), "collections.fl should exist");

    let content = fs::read_to_string(path).expect("Failed to read collections.fl");
    assert!(!content.is_empty(), "collections.fl should not be empty");

    // Should contain fn run_all_tests() signature
    assert!(content.contains("fn run_all_tests"), "collections.fl should contain fn run_all_tests()");

    println!("✓ Test 3: collections.fl structure validation ({}B)", content.len());
}

// ============================================================
// Test 4: build.fl Structure Validation
// ============================================================

#[test]
fn test_build_fl_structure_validation() {
    let path = "../freelang-stdlib/src/build.fl";

    assert!(Path::new(path).exists(), "build.fl should exist");

    let content = fs::read_to_string(path).expect("Failed to read build.fl");
    assert!(!content.is_empty(), "build.fl should not be empty");

    // Should contain fn run_all_tests() signature
    assert!(content.contains("fn run_all_tests"), "build.fl should contain fn run_all_tests()");

    println!("✓ Test 4: build.fl structure validation ({}B)", content.len());
}

// ============================================================
// Test 5: metrics.fl Structure Validation
// ============================================================

#[test]
fn test_metrics_fl_structure_validation() {
    let path = "../freelang-stdlib/src/metrics.fl";

    assert!(Path::new(path).exists(), "metrics.fl should exist");

    let content = fs::read_to_string(path).expect("Failed to read metrics.fl");
    assert!(!content.is_empty(), "metrics.fl should not be empty");

    // Should contain fn run_all_tests() signature
    assert!(content.contains("fn run_all_tests"), "metrics.fl should contain fn run_all_tests()");

    println!("✓ Test 5: metrics.fl structure validation ({}B)", content.len());
}
