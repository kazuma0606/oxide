# Oxide

Rust 版 Laravel 風フレームワーク。Clean Architecture と CQRS パターンをベースにした Web API フレームワークです。

[![Rust](https://img.shields.io/badge/rust-stable-blue?logo=rust)](https://www.rust-lang.org/)

## 特徴

- **Clean Architecture** - Domain / Application / Infrastructure / Presentation の層分離
- **CQRS** - コマンド・クエリ分離による責務の明確化
- **DI コンテナ** - 依存性注入によるテスタビリティ
- **SQLite** - rusqlite による永続化（インメモリ対応）
- **Axum** - 軽量な Web フレームワーク
- **CLI** - プロジェクト生成・コード生成コマンド（Rust 版 artisan）

## プロジェクト構成

```
oxide/
├── Cargo.toml              # ワークスペース定義
├── crates/
│   ├── oxide-core/         # フレームワークコア（Web API, DI, Repository）
│   └── oxide-cli/          # CLI ツール（oxide new, oxide make）
├── idea/                   # 設計方針
└── v1.0/                   # 開発計画・タスク
```

## 必要環境

- Rust 1.70+ (stable)
- Cargo

## クイックスタート

### 開発用（リポジトリから）

```bash
# クローン
git clone https://github.com/kazuma0606/oxide.git
cd oxide

# ビルド
cargo build

# テスト
cargo test -p oxide-core

# Web サーバー起動（oxide-core）
cargo run -p oxide-core
# → http://localhost:3000 で API が起動
```

### 新規プロジェクト作成

```bash
# oxide リポジトリルートで実行
cargo run -p oxide-cli -- new myapp
cd myapp
cargo run
```

> **注意**: `oxide new` で生成されるプロジェクトは `oxide-core` を `path = "../crates/oxide-core"` で参照します。oxide リポジトリ内で実行してください。

### 環境変数

プロジェクトルートに `.env` を作成してください。`.env.example` をコピーして使用できます。

```env
# 必須（JWT 認証）
JWT_SECRET=your-secret-key-change-in-production

# テスト用
TEST_MODE=1

# Discord 通知（オプション、discord feature 有効時）
DISCORD_WEBHOOK_URL=
DISCORD_SERVER_NAME=oxide-dev
DISCORD_ENABLED=false
```

## CLI コマンド

### oxide new

新規プロジェクトを作成します。

```bash
cargo run -p oxide-cli -- new <app_name>
```

### oxide make

コードを生成します。`<type>:<name>` 形式で指定します。

```bash
# コントローラー
cargo run -p oxide-cli -- make controller:post

# エンティティ
cargo run -p oxide-cli -- make entity:post

# リポジトリ（トレイト + SQLite 実装）
cargo run -p oxide-cli -- make repository:post

# ユースケース
cargo run -p oxide-cli -- make usecase:create_post

# マイグレーション
cargo run -p oxide-cli -- make migration:create_posts

# リソース一括生成（entity, repository, usecase, controller, migration）
cargo run -p oxide-cli -- make resource:post
```

> **実行場所**: `oxide make` は `oxide-core` のソース構造にファイルを生成します。`crates/oxide-core/` ディレクトリで実行するか、カレントディレクトリに同様の構造があることを確認してください。

### テンプレートオプション

```bash
cargo run -p oxide-cli -- make controller:post --template basic
```

## API エンドポイント

| メソッド | パス | 説明 |
|----------|------|------|
| GET | /health | ヘルスチェック |
| GET | /api/health | API ヘルスチェック |
| POST | /api/auth/login | ログイン |
| POST | /api/users | ユーザー作成（認証必須） |
| GET | /api/users/:id | ユーザー取得 |
| PUT | /api/users/:id | ユーザー更新（認証必須） |
| DELETE | /api/users/:id | ユーザー削除（認証必須） |

## テスト

```bash
# 全テスト実行
cargo test -p oxide-core

# 特定テストのみ
cargo test -p oxide-core test_user_creation_success
```

## Features

| Feature | 説明 | デフォルト |
|---------|------|------------|
| `default` | 基本機能 | 有効 |
| `fortune` | おみくじ API | 無効 |
| `discord` | Discord 通知 | 無効 |
| `grpc` | gRPC サーバー | 無効 |
| `testmode` | テスト用 JWT | 無効 |

```bash
# Fortune 有効でビルド
cargo build -p oxide-core --features fortune
```

## アーキテクチャ

```
┌─────────────────────────────────────────────────────────────┐
│  Presentation (Controller, Router, DTO)                     │
└─────────────────────────────────────────────────────────────┘
                              ↓
┌─────────────────────────────────────────────────────────────┐
│  Application (UseCase, DTO)                                  │
└─────────────────────────────────────────────────────────────┘
                              ↓
┌─────────────────────────────────────────────────────────────┐
│  Domain (Entity, ValueObject, Repository Interface)          │
└─────────────────────────────────────────────────────────────┘
                              ↑
┌─────────────────────────────────────────────────────────────┐
│  Infrastructure (SQLite, DI, Web Server)                     │
└─────────────────────────────────────────────────────────────┘
```

## ライセンス

MIT
