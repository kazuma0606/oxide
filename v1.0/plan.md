# Oxide フレームワーク v1.0 開発計画

ディレクトリ構成と `idea.md`、`rusted-ca` の内容を踏まえた方向性の整理です。

---

## 現状の整理

### 1. ディレクトリ構成

```
oxide/
├── idea/
│   └── idea.md          ← 設計方針がまとまっている
└── core/
    └── rusted-ca/       ← Clean Architecture の実装済みコア
```

### 2. rusted-ca の役割

`rusted-ca` はすでに Clean Architecture の骨格が揃っています。

| 層 | 内容 |
|---|---|
| **Domain** | Entity, ValueObject, Repository トレイト, DomainService |
| **Application** | UseCase, DTO, Command/Query（CQRS） |
| **Infrastructure** | DI コンテナ, Repository 実装（SQLite）, Web（Axum）, gRPC |
| **Presentation** | Controller, Router, DTO |
| **Shared** | Error, Metrics, Middleware, Utils |

---

## 方向性の提案

### Phase 1: ワークスペースと Oxide CLI の土台

1. **Cargo workspace の導入**

   ```
   oxide/
   ├── Cargo.toml          ← workspace root
   ├── idea/
   ├── crates/
   │   ├── oxide-cli/      ← 新規: CLI ツール
   │   └── oxide-core/     ← rusted-ca をリネーム or ラップ
   └── core/
       └── rusted-ca/      ← 当面はそのまま、後で統合
   ```

2. **CLI の最小構成**

   - `clap` でサブコマンドを定義
   - 最初は `oxide new <app_name>` と `oxide make:controller <name>` を実装
   - `oxide make:template user` は、`make:controller user --template basic` のような形にすると、`idea.md` の「テンプレート選択制」と整合します

### Phase 2: コード生成の実装

`idea.md` のコマンド例に沿って、段階的に実装する案です。

| 優先度 | コマンド | 役割 |
|--------|----------|------|
| 高 | `oxide new myapp` | プロジェクト雛形生成 |
| 高 | `oxide make:controller user` | Controller + Router の雛形 |
| 高 | `oxide make:entity user` | Entity + ValueObject の雛形 |
| 中 | `oxide make:usecase create_user` | UseCase の雛形 |
| 中 | `oxide make:repository user` | Repository トレイト + 実装の雛形 |
| 中 | `oxide make:migration create_users` | SQL マイグレーション |
| 低 | `oxide make:resource user` | 上記をまとめて一括生成 |

テンプレートは `oxide-cli/templates/` に置き、`--template basic|restful|crud` で切り替える形にすると拡張しやすいです。

### Phase 3: アーキテクチャの抽象化（idea.md に沿って）

- **HTTP Adapter**: `HttpServer` トレイトを定義し、Axum / Actix / Poem を差し替え可能にする
- **DB**: rusqlite から SQLx へ移行し、生 SQL + 型安全を維持
- **DI**: 現状の `DIContainer` を、CLI で生成したコードからも組み立てやすい形に整理

---

## 最初の一歩としておすすめの順番

1. **oxide-cli の最小実装**
   - `oxide new myapp` で `rusted-ca` ベースのプロジェクトをコピー
   - `oxide make:controller user` で既存の `user_controller` を雛形にしたファイルを生成

2. **テンプレートの整理**
   - `user_controller` をテンプレート化し、`{{name}}` などを置換する仕組みを用意

3. **段階的なコマンド追加**
   - `make:entity` → `make:repository` → `make:usecase` の順で拡張

---

## 補足・注意点

- **Cargo.toml**: `rusted-ca` の `edition = "2024"` は、現状の Rust では `edition = "2021"` が一般的です。2024 が意図的でなければ修正した方が安全です。
- **パス**: `main.rs` 内の `.env` パスがハードコードされているので、`std::env::current_dir()` などで相対パスにすることをおすすめします。

---

## 次のステップ候補

1. **oxide-cli の最小構成**（`oxide new` と `oxide make:controller` の骨組み）
2. **ワークスペース構成の具体案**（`Cargo.toml` とディレクトリ構成）
3. **テンプレートの設計**（`oxide make:template user` の仕様とファイル配置）
