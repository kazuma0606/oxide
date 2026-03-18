# rusted-ca フレームワーク化における問題点

rusted-ca を Oxide フレームワークのコアとして活用するにあたり、洗い出した問題点をまとめます。

---

## 1. 依存関係の違反（Clean Architecture）

### 1.1 Shared → Infrastructure への逆依存

**問題**: Shared 層が Infrastructure 層に依存している。Clean Architecture では内側の層が外側に依存してはいけない。

| ファイル | 依存先 | 内容 |
|----------|--------|------|
| `shared/notification/discord_notification.rs` | `infrastructure::config::app_config::DiscordConfig` | Discord 設定の参照 |
| `shared/middleware/discord_middleware.rs` | `infrastructure::config::app_config::DiscordConfig` | 同上 |
| `shared/middleware/cors_middleware.rs` | `infrastructure::utils::cors_settings` | CORS 設定の参照 |

**推奨**: `DiscordConfig` や CORS 設定を Shared に移動するか、トレイト/インターフェースで抽象化し、Infrastructure が実装を注入する形に変更する。

---

### 1.2 Domain → Shared への依存

**問題**: Domain 層が `shared::error::domain_error` に依存している。

- `domain/entity/user.rs` → `shared::error::domain_error::DomainResult`
- `domain/value_object/*.rs`（email, password, user_name, phone, birth_date）→ `shared::error::domain_error::{DomainError, DomainResult}`

**推奨**: 厳密な Clean Architecture では Domain は他層に依存しない。`DomainError` と `DomainResult` を `domain/error.rs` に移動し、Shared からは Domain を参照する形にする。

---

### 1.3 Domain の外部クレート依存

**問題**: `domain/service/id_generator.rs` の `UuidGenerator` が `uuid` クレートを直接使用している。

```rust
// domain/service/id_generator.rs
impl IdGeneratorInterface for UuidGenerator {
    fn generate(&self) -> String {
        uuid::Uuid::new_v4().to_string()  // 外部クレート依存
    }
}
```

**推奨**: `IdGeneratorInterface` トレイトは Domain に残し、`UuidGenerator` の実装は Infrastructure に移動する。Domain は純粋なインターフェース定義のみを持つ。

---

## 2. 未使用・空実装のモジュール

### 2.1 完全に空のファイル（削除候補）

| パス | 内容 |
|------|------|
| `application/commands/create_user_command.rs` | 空（UseCase と重複） |
| `application/commands/delete_user_command.rs` | 空 |
| `application/commands/update_user_command.rs` | 空 |
| `application/queries/list_users_query.rs` | 空 |
| `application/queries/search_users_query.rs` | 空 |
| `application/decorators/metrics_decorator.rs` | 空 |
| `infrastructure/cqrs/command_store.rs` | 空 |
| `infrastructure/cqrs/query_store.rs` | 空 |
| `infrastructure/cqrs/synchronizer.rs` | 空 |
| `infrastructure/cache/lru_cache.rs` | 空 |
| `infrastructure/cache/cache_metrics.rs` | 空 |
| `infrastructure/repository/monitored_repository.rs` | 空 |
| `shared/metrics/collector.rs` | 空 |
| `shared/metrics/analyzer.rs` | 空 |
| `shared/metrics/types.rs` | 空 |
| `shared/middleware/metrics_middleware.rs` | 空 |
| `presentation/controller/metrics_controller.rs` | 空 |
| `presentation/router/metrics_router.rs` | 空 |
| `state/app_state.rs` | 空 |

**推奨**: フレームワーク化にあたり、使用していないモジュールは削除するか、将来実装する場合は `#[allow(dead_code)]` と TODO コメントで明示する。

---

### 2.2 Commands / Queries と UseCases の重複

**問題**: `application/commands` と `application/queries` が存在するが、実際の処理は `application/usecases` で行われている。CQRS の「Command」「Query」としての責務が曖昧で、Commands は空のまま。

**推奨**: 
- CQRS を本格導入するなら、Command/Query を明確に定義し UseCase をそれに合わせて整理する
- 現状の UseCase 中心の設計を維持するなら、`commands` / `queries` モジュールは削除する

---

## 3. アプリケーション固有の実装（フレームワークから分離すべき）

### 3.1 サンプル・デモ用の機能

| 機能 | パス | 説明 |
|------|------|------|
| Fortune（おみくじ） | `presentation/controller/fortune_controller.rs` | デモ用 API |
| Discord 通知 | `shared/notification/`, `shared/middleware/discord_middleware.rs` | 特定用途の通知 |
| gRPC Hello Service | `infrastructure/grpc/`, `proto/hello.proto` | サンプル gRPC |

**推奨**: フレームワークのコアからは外し、オプション機能（feature flag）やサンプルアプリとして分離する。

---

### 3.2 ハードコードされたパス

**問題**: `main.rs` で `.env` のパスが絶対パスでハードコードされている。

```rust
// main.rs
let dotenv_result = dotenvy::from_path("C:/Users/yoshi/rusted-ca/rusted-ca/.env");
```

**推奨**: `std::env::current_dir()` を基準にした相対パス（例: `./.env`）にするか、環境変数で指定できるようにする。

---

## 4. Cargo.toml の問題

### 4.1 edition = "2024"

**備考**: `edition = "2024"` は Rust 1.85 で安定化されているため、現状の指定で問題なし。

---

### 4.2 未使用の依存関係の可能性

以下のクレートが、空実装のモジュールや未使用機能にのみ紐づいている可能性がある：

| クレート | 用途 | 備考 |
|----------|------|------|
| `prost`, `prost-build` | gRPC | サンプル用。オプション化を検討 |
| `reqwest` | Discord 通知 | 同上 |
| `hyper`, `hyper-util` | gRPC | Axum が内部で使用。直接依存は要確認 |
| `tracing`, `tracing-subscriber` | ログ | 未使用の可能性 |

**推奨**: `cargo check` や `cargo udeps` で未使用依存を確認し、必要に応じて削除または feature 化する。

---

## 5. その他の設計上の懸念

### 5.1 DIContainer のスコープ

**問題**: `DIContainer` が `build_user_controller` のみを提供しており、User 以外の Controller を追加するたびにメソッドを増やす形になっている。

**推奨**: ジェネリックな `build_controller<T>()` や、登録ベースの DI に変更する設計を検討する。

---

### 5.2 Repository の命名

**問題**: `in_memory_user_command_repository.rs` / `in_memory_user_query_repository.rs` という名前だが、実際は SQLite 実装（`SqliteUserCommandRepository` など）になっている。

**推奨**: ファイル名を実装に合わせて `sqlite_user_command_repository.rs` などに変更する。

---

### 5.3 lib.rs の重複コメント

**問題**: `lib.rs` 末尾に重複した `pub use` のコメントアウトが複数回ある。

**推奨**: 不要なコメントを削除し、必要な re-export のみ整理する。

---

## 6. 優先度別整理

| 優先度 | カテゴリ | 対応内容 |
|--------|----------|----------|
| 高 | 依存関係 | Shared → Infrastructure の逆依存を解消 |
| 高 | 依存関係 | Domain → Shared の依存を解消（DomainError を Domain に移動） |
| 高 | 設定 | main.rs の .env パスを相対パス化 |
| 中 | 不要コード | 空のモジュールを削除または整理 |
| 中 | 不要コード | Commands/Queries の役割を整理 |
| 中 | 分離 | Fortune, Discord, gRPC をオプション化 |
| 低 | リファクタ | Repository ファイル名の修正 |
| 低 | リファクタ | DIContainer の拡張性向上 |
| 低 | リファクタ | lib.rs のコメント整理 |
