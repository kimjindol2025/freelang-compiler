// Phase 10 Stage 2: Load actual AOT Compiler files

fn load_aot_compiler_files() -> Result<String, String> {
    use std::fs;
    use std::path::Path;
    
    let aot_path = "../freelang-aot-compiler/src";
    
    if !Path::new(aot_path).exists() {
        return Err(format!("AOT path not found: {}", aot_path));
    }
    
    let mut combined_code = String::new();
    
    // Load all .fl files in order
    let files = vec![
        "token.fl",
        "ast.fl",
        "lexer.fl",
        "parser.fl",
        "ir.fl",
        "codegen.fl",
        "optimizer.fl",
        "advanced_optimizer.fl",
        "bootstrap_stage1.fl",
        "bootstrap_stage2.fl",
        "testing_framework.fl",
        // ... add all 43 files
    ];
    
    for file in files {
        let path = format!("{}/{}", aot_path, file);
        match fs::read_to_string(&path) {
            Ok(content) => {
                combined_code.push_str(&format!("\n// ===== {} =====\n", file));
                combined_code.push_str(&content);
            }
            Err(e) => {
                eprintln!("Warning: Could not load {}: {}", file, e);
            }
        }
    }
    
    Ok(combined_code)
}
