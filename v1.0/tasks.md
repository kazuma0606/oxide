# Oxide v1.0 タスク一覧

`v1.0/issues.md` の推奨事項を最優先とし、`v1.0/plan.md` に基づく開発タスクを整理。  
各タスク完了時に `[ ]` を `[x]` に変更して確認する。

**スコープ外**: gRPC（エラー・ワーニングのため本タスクでは対象外）

---

## Phase 0: ディレクトリ構成の変更とリネーム（最優先で実施）

後から行うと参照パスの修正が増えるため、最初に実施する。

### 0.1 ワークスペース構成の作成

- [x] **0.1.1** ルートに `Cargo.toml` を作成し workspace を定義
  - `members = ["crates/oxide-core", "crates/oxide-cli"]` 等

- [x] **0.1.2** `crates/` ディレクトリを作成

### 0.2 rusted-ca の oxide-core への移行・リネーム

- [x] **0.2.1** `core/rusted-ca` を `crates/oxide-core` に移動
  - ディレクトリを `oxide/crates/oxide-core` にコピーまたは移動

- [x] **0.2.2** パッケージ名を `rusted-ca` から `oxide-core` に変更
  - `crates/oxide-core/Cargo.toml` の `name = "oxide-core"`
  - `main.rs` やテスト内の `rusted_ca` → `oxide_core` に一括置換

- [x] **0.2.3** ルートの `main.rs` を `crates/oxide-core` に含めるか、`oxide-cli` から起動するか方針を決めて配置

### 0.3 oxide-cli の新規作成

- [x] **0.3.1** `crates/oxide-cli` を新規作成
  - `clap` を依存に追加
  - 最小限の `main.rs` と `src/lib.rs` を用意
  - `oxide-core` を依存に追加（必要な場合）

### 0.4 Repository ファイルのリネーム

- [x] **0.4.1** Repository ファイル名を実装に合わせて修正
  - `in_memory_user_command_repository.rs` → `sqlite_user_command_repository.rs` にリネーム
  - `in_memory_user_query_repository.rs` → `sqlite_user_query_repository.rs` にリネーム
  - `lib.rs` および参照箇所（DIContainer 等）の mod パスを更新

### 0.5 Phase 0 完了確認

- [x] **0.5.1** `cargo build` が workspace ルートで成功することを確認
- [x] **0.5.2** 既存の `cargo test` が通ることを確認（存在する場合）

---

## Phase 1: issues.md 推奨事項の実装

### 1.1 依存関係の修正

- [x] **1.1.1** Shared → Infrastructure の逆依存を解消
  - `DiscordConfig` を Shared に移動するか、トレイトで抽象化
  - CORS 設定（`cors_settings`）を Shared に移動
  - `shared/notification/discord_notification.rs` の修正
  - `shared/middleware/discord_middleware.rs` の修正
  - `shared/middleware/cors_middleware.rs` の修正

- [x] **1.1.2** Domain → Shared の依存を解消
  - `DomainError` と `DomainResult` を `domain/error.rs` に新規作成・移動
  - `domain/entity/user.rs` の import を `domain::error` に変更
  - `domain/value_object/*.rs`（email, password, user_name, phone, birth_date）の import を変更
  - `shared/error/domain_error.rs` を削除するか、`domain::error` を re-export に変更

- [x] **1.1.3** Domain の外部クレート依存を解消
  - `UuidGenerator` 実装を `infrastructure` に移動（例: `infrastructure/utils/uuid_generator.rs`）
  - `IdGeneratorInterface` トレイトは `domain/service/id_generator.rs` に残す
  - `DIContainer` の `create_id_generator` で新しい実装を参照するよう修正

### 1.2 設定の修正

- [x] **1.2.1** main.rs の .env パスを相対パス化
  - 絶対パスを削除し、`std::env::current_dir()` を基準に `./.env` を使用
  - または環境変数 `DOTENV_PATH` で指定可能にする

### 1.3 空モジュールの削除・整理

- [x] **1.3.1** application 層の空モジュールを削除
  - `application/commands/` モジュール全体を削除（create_user_command, delete_user_command, update_user_command）
  - `application/queries/` モジュール全体を削除（list_users_query, search_users_query）
  - `application/decorators/metrics_decorator.rs` を削除
  - `lib.rs` から該当 mod 宣言を削除

- [x] **1.3.2** infrastructure 層の空モジュールを削除
  - `infrastructure/cqrs/` モジュール全体を削除（command_store, query_store, synchronizer）
  - `infrastructure/cache/` モジュール全体を削除（lru_cache, cache_metrics）
  - `infrastructure/repository/monitored_repository.rs` を削除
  - `lib.rs` から該当 mod 宣言を削除

- [x] **1.3.3** shared 層の空モジュールを削除
  - `shared/metrics/` モジュール全体を削除（collector, analyzer, types）
  - `shared/middleware/metrics_middleware.rs` を削除
  - `lib.rs` から該当 mod 宣言を削除

- [x] **1.3.4** presentation 層の空モジュールを削除
  - `presentation/controller/metrics_controller.rs` を削除
  - `presentation/router/metrics_router.rs` を削除
  - `lib.rs` から該当 mod 宣言を削除

- [x] **1.3.5** state モジュールの整理
  - `state/app_state.rs` が空の場合、削除するか `#[allow(dead_code)]` + TODO で明示
  - 使用していなければ `state` モジュール全体を削除

### 1.4 アプリ固有機能の分離（gRPC はスコープ外）

- [x] **1.4.1** Fortune（おみくじ）をオプション化
  - `presentation/controller/fortune_controller.rs` を feature `fortune` でガード
  - `presentation/router/fortune_router.rs` を同様に feature 化
  - `app_router` の `create_fortune_routes` 呼び出しを feature で条件分岐
  - `Cargo.toml` に `[features] fortune = []` を追加

- [x] **1.4.2** Discord 通知をオプション化
  - `shared/notification/` を feature `discord` でガード
  - `shared/middleware/discord_middleware.rs` を feature 化
  - `app_router` の Discord 関連を feature で条件分岐
  - `Cargo.toml` に `[features] discord = ["reqwest"]` を追加

### 1.5 その他のリファクタ

- [x] **1.5.1** lib.rs の重複コメントを整理
  - 末尾の重複した `pub use` コメントアウトを削除
  - 必要な re-export があれば整理して有効化

- [ ] **1.5.2** 未使用依存関係の確認（任意）
  - `cargo udeps` で未使用クレートを確認
  - 削除可能なものは feature 化または削除

### 1.6 単体テスト・結合テストの追加

- [x] **1.6.1** Domain 層の単体テストを追加
  - `domain/value_object/` の各 ValueObject（Email, Password, UserName, Phone, BirthDate, UserId）に `#[cfg(test)]` モジュールを追加
  - バリデーション成功・失敗のパターンを網羅
  - `domain/entity/user.rs` の User 生成・ビジネスルールのテストを追加

- [ ] **1.6.2** Application 層の単体テストを追加
  - `application/usecases/` の各 UseCase にテストを追加（モック Repository を使用）
  - CreateUserUseCase, GetUserUseCase, UpdateUserUseCase, DeleteUserUseCase のテスト
  - LoginUseCase のテスト
  - DTO 変換のテスト

- [x] **1.6.3** 既存の結合テストを整理・拡張
  - `tests/user_validation_test.rs` を Phase 1 のリファクタ（DomainError 移動等）に合わせて更新
  - `tests/user_integration_test.rs` を Repository リネーム等に合わせて更新
  - `tests/auth_integration_test.rs` の動作確認
  - `tests/logs_integration_test.rs` の動作確認

- [x] **1.6.4** API エンドポイントの結合テストを追加
  - `tests/api_integration_test.rs` を新規作成
  - `POST /api/users`（ユーザー作成）のテスト
  - `GET /api/users/:id`（ユーザー取得）のテスト
  - `PUT /api/users/:id`（ユーザー更新）のテスト
  - `DELETE /api/users/:id`（ユーザー削除）のテスト
  - `POST /api/auth/login` のテスト
  - Axum の `axum::test` または `tower::ServiceExt` を使用

- [x] **1.6.5** テストの実行環境を整備
  - `cargo test` で全テストが通ることを確認
  - 必要に応じて `testmode` feature を活用（JWT など）
  - CI で `cargo test` を実行する前提のドキュメントを README に追記（任意）

### 1.7 Phase 1 完了確認

- [x] **1.7.1** `cargo build` が成功することを確認
- [x] **1.7.2** `cargo test` で全テストが通ることを確認

---

## Phase 2: plan.md に基づく CLI コマンドの実装

### 2.1 CLI コマンドの実装

- [x] **2.1.1** `oxide new <app_name>` を実装
  - oxide-core ベースのプロジェクト雛形をコピーして生成
  - プロジェクト名などを置換

- [x] **2.1.2** `oxide make:controller <name>` を実装
  - 既存の `user_controller` を雛形にしたテンプレートを作成
  - `{{name}}` 等のプレースホルダを置換してファイル生成

- [x] **2.1.3** テンプレートの整理
  - `oxide-cli/templates/` ディレクトリを用意
  - `--template basic|restful|crud` オプションの骨組みを用意（最低限 basic のみでも可）

- [x] **2.1.4** `oxide make:entity <name>` を実装
  - Entity + ValueObject の雛形を生成

- [x] **2.1.5** `oxide make:repository <name>` を実装
  - Repository トレイト + SQLite 実装の雛形を生成

- [x] **2.1.6** `oxide make:usecase <name>` を実装
  - UseCase の雛形を生成

- [x] **2.1.7** `oxide make:migration <name>` を実装（任意・後回し可）
  - SQL マイグレーションファイルの生成

- [x] **2.1.8** `oxide make:resource <name>` を実装（任意・後回し可）
  - 上記をまとめて一括生成

### 2.2 Phase 2 完了確認

- [x] **2.2.1** `oxide new myapp` でプロジェクトが生成されることを確認
- [x] **2.2.2** `oxide make:controller post` 等でファイルが生成されることを確認

---

## Phase 3: 将来の拡張（低優先）

- [ ] **3.1** DIContainer の拡張性向上
  - ジェネリックな `build_controller<T>()` や登録ベースの DI を検討

- [ ] **3.2** HTTP Adapter の抽象化（idea.md）
  - `HttpServer` トレイトを定義し、Axum / Actix / Poem を差し替え可能にする

- [ ] **3.3** DB を SQLx へ移行（idea.md）
  - rusqlite から SQLx へ移行し、生 SQL + 型安全を維持

---

## 進捗サマリ

| Phase | 完了タスク数 | 総タスク数 |
|-------|-------------|-----------|
| Phase 0（構成・リネーム） | 9 | 9 |
| Phase 1 | 19 | 20 |
| Phase 2 | 10 | 10 |
| Phase 3 | 0 | 3 |
