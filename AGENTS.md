# Laravel for Rust アプリケーション

これは Inertia + React + TypeScript + Tailwind のフロントエンドを備えた、フルスタックの Laravel for Rust アプリケーションである。

## プロジェクト構成

- `src/app.rs` — アプリケーションの設定(`Application::configure()`)。マイグレーション、認証、ルーティング、ミドルウェアを束ねる。
- `src/routes/` — ルート定義(`web.rs`、`api.rs`、`channels.rs`)。
- `src/http/handlers/` — リソースごとに分けたリクエストハンドラ。
- `src/http/middleware/` — アプリケーションのミドルウェア(`HandleInertiaRequests` を含む)。
- `src/models/` — データベースモデルとファクトリ。
- `src/domain/` — 業務ルール(計算・判定・不変条件)を純粋な関数として置く。フレームワークにもアプリケーションの他のモジュールにも依存せず、副作用を持たない。必要なデータと現在時刻は呼び出し側が渡す。想定内の失敗は `Result` の戻り値で表す。ハンドラやアクションがここを呼び、永続化は `src/models/` を直接使う(Repository は作らない)。単体テストは同じファイルの `#[cfg(test)] mod tests` に置く。
- `src/config/` — アプリケーションの設定の構造体。
- `src/console/` — コンソールコマンド。
- `src/events/` と `src/listeners/` — アプリケーションのイベントとリスナー。
- `database/migrations/` — マイグレーション(Rust ファイル)。
- `resources/js/pages/` — Inertia の React ページコンポーネント。
- `tests/` — 機能テストと、コンポーネントを直接呼ぶテスト(`#[laravel::test]`)。

## コマンド

- テストの実行: `cargo test`(名前で絞る場合は `cargo test posts` など)
- アプリケーションコマンドの実行: `laravel <command>`(例: `laravel route:list`、`laravel list`、`laravel migrate`)。`laravel` CLI がない環境では `cargo run -- <command>`
- Rust の静的検査: `cargo clippy --all-targets`
- Rust の整形: `cargo fmt`
- フロントエンドの型チェック: `npm run types:check`
- フロントエンドの lint と整形: `npm run check` / `npm run check:fix`
- フロントエンドのビルド: `npm run build`(SSR の場合は `npm run build:ssr`)

## 規約

- まずインストール済みのフレームワークのドキュメントを確認する。Laravel for Rust の API を、PHP 版の Laravel や他の Rust フレームワークから推測しない。`writing-laravel-rust-apps` スキルを使い、インストールされている `laravel-rust` のバージョンに対応するマークダウンのドキュメントを探して読む。
- 新しいコードを足す前に隣のファイルを確認し、アプリケーションの既存のパターンに合わせる。新しいフォルダはむやみに作らない。ドメインごとに整理し、モデルのファクトリとポリシーはモデルと同じファイルに置く。少数のイベントやリスナーは、型ごとにファイルを分けずにまとめる。
- ハンドラは薄く保ち、リソース単位で標準の CRUD アクション(`index`、`show`、`create`、`store`、`edit`、`update`、`destroy`)を使う。これらの動詞に収まらない操作は、既存のリソースに独自の動詞の関数を足さず、目的を絞ったサブリソースのハンドラモジュールを作る。
- 表現力があり、率直で、Rust らしいコードを書く。間接層を重ねるより、明確なドメインの名前、短くまとまった関数、浅い構造を優先する(先回りした Repository や抽象的なラッパは作らない)。コメントは控えめにし、自明でない「なぜ」だけを書く。コードが何をしているかは説明しない。
- テストは単純に保ち、アプリケーションの振る舞いに集中する。HTTP の機能テスト(`app.get`、`app.post` など)をサブシステムのフェイク(`queue::fake`、`mail::fake` など)と組み合わせて書き、ジョブ、リスナー、スケジュールされたロジックはそれぞれのテストファイルで直接テストする。変更は使い捨てのスクリプトではなく実際のテストで検証し、フレームワーク自体の振る舞いはテストしない。
- マークダウンとソースコード内のコメントは日本語で書く。

## スキル

次の領域を扱うときは、`.agents/skills/` 配下の該当するスキルを読み込む。

- `writing-laravel-rust-apps` — バージョンに対応したフレームワークドキュメントの探し方、アプリケーションの構造、リソースハンドラ、アクション関数、Rust のスタイル。
- `database-and-models` — モデル、型付きクエリ、リレーション、前進のみのマイグレーション、スキーマビルダー、ファクトリ。
- `validation-and-input` — 型付きのリクエストボディ(`Valid<T>`)、クエリ構造体(`Query<T>`)、認可フック、カスタムルール。
- `auth-and-authorization` — セッションとリクエストの認証、認証ページ、`#[policy]` 構造体、権限チェック。
- `queues-and-workflows` — キューに積むジョブ、永続的なワークフロー、イベント、リスナー、スケジュールされたタスク。
- `testing-laravel-rust-apps` — 機能テストの書き方、データベース・ファクトリ・シーダーの準備、サブシステムのフェイク、ジョブやスケジュールされたコードの直接テスト。
- `inertia-frontend` — Inertia v3 + React + TypeScript のページ、フォーム、共有プロパティ、Vite Plus のアセット。

## Docker 環境

Rust、Node.js、`laravel` CLI は `app` コンテナの中にだけ入っている(ホストのツールは使わない)。上のコマンドはすべて Docker Compose 経由で実行する。

- 起動と停止: `docker compose up -d` / `docker compose down`(`app` は `laravel dev` を実行し、サーバ、キューワーカー、Vite を起動する)
- コマンドの実行: `docker compose exec app <command>`(例: `docker compose exec app laravel migrate`、`docker compose exec app cargo test`、`docker compose exec app npm run check`)
- ログ: `docker compose logs -f app`
- URL: アプリケーション `http://localhost:8105`、Vite 開発サーバ `http://localhost:5182`、MySQL 8.4 `localhost:33086`(データベース `laravel`、ユーザー `laravel`、パスワード `secret`。コンテナ内からのホスト名は `db`)
- テストは `laravel_1`、`laravel_2` … という番号付きのデータベースを自動で作って使う。そのための権限は `docker/db/init.sql` で与えている。
- Cargo のレジストリと共有ビルドキャッシュ(`.cargo/config.toml` の `build-dir`)は名前付きボリューム `cargo-registry`、`cargo-build` に置く。`cargo clean` をフラグなしで実行すると共有ビルドキャッシュごと消えるので、このプロジェクトの成果物だけ消すときは `cargo clean --workspace` を使う。
