//! oxide new <app_name> - 新規プロジェクト作成

use std::fs;

/// 新規プロジェクトを作成する
pub fn run(app_name: &str) -> Result<(), String> {
    let target_dir = std::env::current_dir()
        .map_err(|e| format!("Failed to get current directory: {}", e))?
        .join(app_name);

    if target_dir.exists() {
        return Err(format!(
            "Error: Directory '{}' already exists. Choose a different name.",
            app_name
        ));
    }

    fs::create_dir_all(&target_dir).map_err(|e| format!("Failed to create directory: {}", e))?;
    fs::create_dir_all(target_dir.join("src"))
        .map_err(|e| format!("Failed to create src directory: {}", e))?;

    // Cargo.toml - oxide-core へのパスは相対パス（oxide リポジトリ内で実行する想定）
    let cargo_toml = include_str!("../templates/new/Cargo.toml")
        .replace("{{app_name}}", app_name);
    fs::write(target_dir.join("Cargo.toml"), cargo_toml)
        .map_err(|e| format!("Failed to write Cargo.toml: {}", e))?;

    // src/main.rs
    let main_rs = include_str!("../templates/new/main.rs");
    fs::write(target_dir.join("src/main.rs"), main_rs)
        .map_err(|e| format!("Failed to write main.rs: {}", e))?;

    // .env.example
    let env_example = include_str!("../templates/new/env.example");
    fs::write(target_dir.join(".env.example"), env_example)
        .map_err(|e| format!("Failed to write .env.example: {}", e))?;

    // .gitignore
    let gitignore = include_str!("../templates/new/gitignore");
    fs::write(target_dir.join(".gitignore"), gitignore)
        .map_err(|e| format!("Failed to write .gitignore: {}", e))?;

    println!("✓ Created project '{}'", app_name);
    println!("  cd {} && cargo run", app_name);

    Ok(())
}
