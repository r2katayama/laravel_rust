# laravel_rust

[Laravel for Rust](https://laravel.com/rust/docs)(ベータ版)を試すための、シンプルな ToDo アプリです。フロントエンドは Inertia.js + React、データベースは MySQL で、開発環境は Docker Compose だけで動きます。

> [!WARNING]
> Laravel for Rust は 1.0 に達するまで、API や設定に破壊的変更が入る可能性があります。このリポジトリは `laravel-rust` 0.1 系で作っています。

## できること

- ToDo を追加する(タイトルは前後の空白を除いて 100 文字まで)
- ToDo を完了にする / 未完了に戻す
- ToDo を削除する
- 一覧は新しい順に並び、残り件数を表示する

## 必要なもの

- Docker と Docker Compose(WSL2 上の Docker で動作を確認しています)

Rust、Node.js、`laravel` CLI はコンテナに入っているので、ホストへのインストールは不要です。

## はじめかた

```shell
cp .env.example .env
docker compose build
docker compose run --rm app npm install
docker compose run --rm app laravel key:generate
docker compose run --rm app laravel migrate
docker compose up -d
```

起動したら <http://localhost:8105/todos> を開きます。

初回は Rust の依存クレートをすべてコンパイルするので、数分かかります。進み具合は `docker compose logs -f app` で確認でき、`Server running at` と表示されればアクセスできます。

## 構成

| コンテナ | 中身 | ホストからの接続先 |
| --- | --- | --- |
| `app` | Rust 1.99 / Node.js 24 / `laravel` CLI | アプリケーション <http://localhost:8105><br>Vite 開発サーバ <http://localhost:5182> |
| `db` | MySQL 8.4 | `localhost:33086` |

`app` コンテナは `laravel dev` を実行し、Web サーバ、キューワーカー、Vite をまとめて起動します。`src/` や `.env` を保存するとサーバが再ビルドされ、`resources/` の変更は Vite がブラウザへ即時反映します。

MySQL にホストから接続するときの情報は次のとおりです(コンテナ内からのホスト名は `db`)。

| 項目 | 値 |
| --- | --- |
| データベース | `laravel` |
| ユーザー | `laravel` |
| パスワード | `secret` |

ポートが他のコンテナと重なる場合は、`compose.yaml` の `ports` を変えてください。アプリケーションのポートを変えたら `.env` の `APP_URL` も、Vite のポートを変えたら `vite.config.ts` の `server.port` も合わせます。

## ディレクトリ

| パス | 内容 |
| --- | --- |
| `src/domain/` | 業務ルール。フレームワークに依存しない純粋な関数 |
| `src/http/handlers/` | リクエストハンドラ(`todos`、`completed_todos`) |
| `src/models/` | モデルとファクトリ |
| `src/routes/web.rs` | ルート定義 |
| `database/migrations/` | マイグレーション |
| `resources/js/pages/` | Inertia の React ページ |
| `tests/` | HTTP の機能テスト |
| `docker/` | `app` の Dockerfile と MySQL の初期化 SQL |

コードの置き場所や書き方の規約は [AGENTS.md](AGENTS.md) にまとめています。

## 開発でよく使うコマンド

コマンドはすべて `app` コンテナの中で実行します。

```shell
# テスト
docker compose exec app cargo test

# Rust の整形と静的検査
docker compose exec app cargo fmt
docker compose exec app cargo clippy --all-targets

# フロントエンドの型チェック、lint と整形
docker compose exec app npm run types:check
docker compose exec app npm run check

# マイグレーションの作成と実行
docker compose exec app laravel make:migration create_xxx_table
docker compose exec app laravel migrate

# ルートの一覧、使えるコマンドの一覧
docker compose exec app laravel route:list
docker compose exec app laravel list
```

テストは `laravel_1`、`laravel_2` … という番号付きのデータベースを自動で作り、テストごとにロールバックします。開発用の `laravel` データベースには影響しません。

## 停止と後片付け

```shell
docker compose down      # 停止する。データとビルドキャッシュは残る
docker compose down -v   # データベースとビルドキャッシュも消す
```

`-v` を付けると、次回の起動で依存クレートのコンパイルとマイグレーションがやり直しになります。

## ライセンス

[MIT ライセンス](LICENSE.md)
