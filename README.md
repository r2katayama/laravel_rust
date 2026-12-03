# Laravel for Rust ToDo アプリ

[Laravel for Rust](https://laravel.com/rust/docs)(ベータ版)と Inertia.js + React で作った、シンプルな ToDo アプリです。開発環境は Docker Compose で動かします(WSL2 で確認)。

## 機能

- ToDo の一覧(新しい順)
- ToDo の追加(タイトルは前後の空白を除いて 100 文字以内)
- ToDo の完了 / 未完了に戻す
- ToDo の削除

## 構成

| コンテナ | 内容 | ホストからの接続先 |
| --- | --- | --- |
| `app` | Rust 1.99、Node.js 24、`laravel` CLI。`laravel dev` でサーバ、キューワーカー、Vite を起動する | アプリケーション http://localhost:8105 / Vite http://localhost:5182 |
| `db` | MySQL 8.4 | `localhost:33086`(データベース `laravel`、ユーザー `laravel`、パスワード `secret`) |

## セットアップ

```shell
cp .env.example .env
docker compose build
docker compose run --rm app npm install
docker compose run --rm app laravel key:generate
docker compose run --rm app laravel migrate
docker compose up -d
```

初回は Rust の依存クレートをすべてコンパイルするため、数分かかります。起動したら http://localhost:8105/todos を開きます。

## よく使うコマンド

```shell
docker compose logs -f app                 # サーバ、キューワーカー、Vite のログ
docker compose exec app cargo test         # テスト
docker compose exec app cargo fmt          # Rust の整形
docker compose exec app cargo clippy --all-targets
docker compose exec app npm run types:check
docker compose exec app npm run check      # フロントエンドの lint と整形
docker compose exec app laravel route:list
docker compose down                        # 停止(データは名前付きボリュームに残る)
```

コードの置き場所や規約は [AGENTS.md](AGENTS.md) を参照してください。

## ライセンス

Laravel for Rust は [MIT ライセンス](https://opensource.org/licenses/MIT)のもとで公開されているオープンソースソフトウェアです。
