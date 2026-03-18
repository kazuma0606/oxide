//! Oxide CLI - Rust版 Laravel 風フレームワークのコマンドラインツール

use clap::{Parser, Subcommand};
use oxide_cli::commands::{make, new};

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
        /// テンプレート（basic, restful, crud）
        #[arg(short, long)]
        template: Option<String>,
    },
}

fn main() {
    let cli = Cli::parse();

    let result = match &cli.command {
        Some(Commands::New { name }) => new::run(name),
        Some(Commands::Make { spec, template }) => {
            make::run(spec, template.as_deref())
        }
        None => {
            println!("Oxide CLI - Use --help for usage");
            return;
        }
    };

    if let Err(e) = result {
        eprintln!("Error: {}", e);
        std::process::exit(1);
    }
}
