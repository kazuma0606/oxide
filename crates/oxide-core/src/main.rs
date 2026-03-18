//main.rs
// メインアプリケーション - Webサーバー起動
// 2025/7/8

use oxide_core::infrastructure::config::app_config::AppConfig;
use oxide_core::infrastructure::web::run::run;

fn load_dotenv() {
    if let Ok(path) = std::env::var("DOTENV_PATH") {
        let _ = dotenvy::from_path(path);
        return;
    }
    if let Ok(cwd) = std::env::current_dir() {
        let env_path = cwd.join(".env");
        let _ = dotenvy::from_path(env_path);
    } else {
        let _ = dotenvy::from_path(".env");
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    load_dotenv();

    println!("🚀 Oxide - クリーンアーキテクチャ + CQRS + DIコンテナのWebサーバーを起動します");
    println!("📋 実装内容:");
    println!("  - ドメイン層: エンティティ、バリューオブジェクト、リポジトリインターフェース");
    println!("  - アプリケーション層: ユースケース、DTO、コマンド/クエリ分離");
    println!("  - インフラストラクチャ層: SQLite実装、DIコンテナ、CQRS、Webサーバー");
    println!("  - プレゼンテーション層: コントローラー、ルーター、DTO");
    println!("  - gRPCサーバー: Protocol Buffers + Prost + Axum");
    println!("  - Discord通知: リアルタイム監視・アラート");

    // アプリケーション設定を読み込み
    let _app_config = AppConfig::from_env();

    // HTTP + gRPC統合サーバーを起動
    run().await?;

    Ok(())
}
