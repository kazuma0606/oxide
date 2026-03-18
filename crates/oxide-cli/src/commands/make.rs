//! oxide make:<type> <name> - コード生成

use crate::commands::templates;
use std::fs;
use std::path::Path;

/// make コマンドの種類
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MakeType {
    Controller,
    Entity,
    Repository,
    Usecase,
    Migration,
    Resource,
}

impl MakeType {
    pub fn from_str(s: &str) -> Option<Self> {
        match s.to_lowercase().as_str() {
            "controller" | "ctrl" => Some(MakeType::Controller),
            "entity" | "model" => Some(MakeType::Entity),
            "repository" | "repo" => Some(MakeType::Repository),
            "usecase" | "usecases" => Some(MakeType::Usecase),
            "migration" | "migrate" => Some(MakeType::Migration),
            "resource" | "res" => Some(MakeType::Resource),
            _ => None,
        }
    }
}

/// make コマンドを実行
/// spec は "controller:post" や "entity:comment" 形式
pub fn run(spec: &str, template: Option<&str>) -> Result<(), String> {
    let parts: Vec<&str> = spec.splitn(2, ':').collect();
    if parts.len() != 2 {
        return Err(format!(
            "Invalid spec '{}'. Use format: <type>:<name> (e.g. controller:post)",
            spec
        ));
    }

    let make_type = MakeType::from_str(parts[0])
        .ok_or_else(|| format!("Unknown type '{}'. Use: controller, entity, repository, usecase, migration, resource", parts[0]))?;

    let name = parts[1];
    if name.is_empty() {
        return Err("Name cannot be empty".to_string());
    }

    let template_type = template.unwrap_or("basic");

    match make_type {
        MakeType::Controller => make_controller(name, template_type),
        MakeType::Entity => make_entity(name),
        MakeType::Repository => make_repository(name),
        MakeType::Usecase => make_usecase(name),
        MakeType::Migration => make_migration(name),
        MakeType::Resource => make_resource(name),
    }
}

fn to_pascal_case(s: &str) -> String {
    s.split('_')
        .map(|part| {
            let mut c = part.chars();
            match c.next() {
                None => String::new(),
                Some(f) => f.to_uppercase().collect::<String>() + c.as_str(),
            }
        })
        .collect()
}

fn make_controller(name: &str, _template: &str) -> Result<(), String> {
    let pascal = to_pascal_case(name);
    let content = templates::controller(name, &pascal);
    let path = Path::new("src/presentation/controller").join(format!("{}_controller.rs", name));
    write_file(&path, &content)?;
    println!("✓ Created {}", path.display());
    Ok(())
}

fn make_entity(name: &str) -> Result<(), String> {
    let pascal = to_pascal_case(name);
    let content = templates::entity(name, &pascal);
    let path = Path::new("src/domain/entity").join(format!("{}.rs", name));
    write_file(&path, &content)?;
    println!("✓ Created {}", path.display());
    Ok(())
}

fn make_repository(name: &str) -> Result<(), String> {
    let pascal = to_pascal_case(name);
    let (trait_content, impl_content) = templates::repository(name, &pascal);
    let trait_path = Path::new("src/domain/repository").join(format!("{}_command_repository.rs", name));
    let impl_path = Path::new("src/infrastructure/repository").join(format!("sqlite_{}_command_repository.rs", name));
    write_file(&trait_path, &trait_content)?;
    write_file(&impl_path, &impl_content)?;
    println!("✓ Created {}", trait_path.display());
    println!("✓ Created {}", impl_path.display());
    Ok(())
}

fn make_usecase(name: &str) -> Result<(), String> {
    let pascal = to_pascal_case(name);
    let content = templates::usecase(name, &pascal);
    let path = Path::new("src/application/usecases").join(format!("{}_usecase.rs", name));
    write_file(&path, &content)?;
    println!("✓ Created {}", path.display());
    Ok(())
}

fn make_migration(name: &str) -> Result<(), String> {
    let timestamp = chrono::Utc::now().format("%Y%m%d%H%M%S");
    let content = templates::migration(name);
    let path = Path::new("migrations").join(format!("{}_{}.sql", timestamp, name));
    write_file(&path, &content)?;
    println!("✓ Created {}", path.display());
    Ok(())
}

fn make_resource(name: &str) -> Result<(), String> {
    make_entity(name)?;
    make_repository(name)?;
    make_usecase(name)?;
    make_controller(name, "basic")?;
    // リソース名に対応するテーブル作成マイグレーションも生成
    let migration_name = format!("create_{}s", name);
    make_migration(&migration_name)?;
    println!("✓ Created resource '{}' (entity, repository, usecase, controller, migration)", name);
    Ok(())
}

fn write_file(path: &Path, content: &str) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("Failed to create directory: {}", e))?;
    }
    fs::write(path, content).map_err(|e| format!("Failed to write {}: {}", path.display(), e))?;
    Ok(())
}
