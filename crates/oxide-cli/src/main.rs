//! Oxide CLI - Rust版 Laravel 風フレームワークのコマンドラインツール

use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "oxide")]
#[command(about = "Oxide framework CLI", long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Option<Commands>,
}

#[derive(Subcommand)]
enum Commands {
    /// 新規プロジェクトを作成
    New {
        /// プロジェクト名
        name: String,
    },
    /// コードを生成（make:controller, make:entity 等）
    Make {
        /// 生成タイプ（controller, entity, usecase, repository, migration, resource）
        #[arg(value_name = "type:name")]
        spec: String,
    },
}

fn main() {
    let cli = Cli::parse();

    match &cli.command {
        Some(Commands::New { name }) => {
            println!("Creating new project: {}", name);
            // TODO: 実装
        }
        Some(Commands::Make { spec }) => {
            println!("Generating: {}", spec);
            // TODO: 実装
        }
        None => {
            println!("Oxide CLI - Use --help for usage");
        }
    }
}
