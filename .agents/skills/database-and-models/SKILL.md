---
name: database-and-models
description: Laravel for Rust でモデル、リレーション、型付きクエリ、マイグレーション、スキーマ変更、ファクトリを作る。src/models/ 配下のモデルの作成・変更、database/migrations/ 配下のマイグレーションの作成、データベースへのクエリ、ファクトリの定義を行うときに使う。
---

# データベース、モデル、マイグレーション

API の詳細は、インストール済みのフレームワークドキュメント(場所は `.agents/skills/writing-laravel-rust-apps/scripts/docs-path.sh` で調べる)を参照する: `models.md`、`model-relationships.md`、`migrations.md`、`schema.md`、`queries.md`、`pagination.md`、`factories.md`、`database.md`。

## モデルとリレーション

- モデルの構造体には `#[model]` を付ける。このマクロは `Clone`、`Debug`、`Serialize` を自動的に derive するので、自分で重ねて derive しない。
- データベース側にデフォルト値があるカラムには `#[default]` を付ける。こうすると `create!` でそのカラムを省略でき、データベースが割り当てた値が返される。NULL 許容カラムは `Option<T>` で包む。
- 各モデル、そのモデル固有の enum、認可ポリシー、ファクトリは、同じ `src/models/<model>.rs` ファイルにまとめ、上からモデル、ポリシー、ファクトリの順に並べ、`src/models/mod.rs` から再エクスポートする。
- 絞り込みと並べ替えには、型付きのモデルカラムを使い(`Post::votes.gt(100) & Post::published_at.is_not_null()`、`Post::published_at.desc()`)、カラム名と型がコンパイル時にチェックされるようにする。
- レコードの書き込みには `create!` と `update!` を使う。リクエストデータには `#[laravel::input(fills = Post)]` の fill 構造体を使い、信頼できないフィールドが決してマスアサインされないようにする。
- Laravel for Rust では、リレーション(`#[belongs_to]`、`#[has_many]`、`#[has_one]`、`#[belongs_to_many]`)が遅延ロードされることはない。必要なものを `.with(...)` で Eager Load するか(例: `.with((Post::user, Post::comments))`)、`post.comments()` で明示的にクエリする。
- 件数を数えるためだけにリレーション全体をロードせず `with_count` を使う。大きなデータセットは全件をメモリに載せずチャンクで処理する。ページネーションには決定的な `order_by` を組み合わせる(順序が重要なら `Post::id.desc()` のような一意のタイブレーカーを加える)。
- 信頼できない入力を生の SQL に埋め込まない。パラメータはバインドし、ユーザーが選ぶソートカラムは許可リストで制限する。

```rust
// src/models/post.rs
use laravel::model::{BelongsTo, HasMany, model};
use laravel::time::Timestamp;

use crate::models::{Comment, User};

#[model]
pub struct Post {
    pub id: i64,
    pub user_id: i64,
    pub title: String,
    #[default]
    pub votes: i64,
    pub published_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,
    #[has_many]
    pub comments: HasMany<Comment>,
}
```

## マイグレーションとスキーマ

- マイグレーションは `laravel make:migration create_posts_table`(または `cargo run -- make:migration ...`)で生成する。マイグレーションは `database/migrations/` に置かれる Rust ファイルで、`build.rs` を通してバイナリにコンパイルされる。
- マイグレーションは前進のみで、`down` 関数もロールバックコマンドもない。共有環境や本番環境で実行済みのマイグレーションは編集もリネームもせず、新しい前進マイグレーションを書く。デプロイ前のローカル開発中であれば、未リリースのマイグレーションを編集して `laravel migrate:fresh` で作り直してよい。
- デフォルトでは `&mut AnyTransaction<'_>` を受け取り、Laravel がマイグレーションをトランザクションの中で実行するようにする。`&AnyConnection` を受け取るのは、文をトランザクションの中で実行できない場合(PostgreSQL のインデックスの並行ビルドや、バッチに分けたバックフィルなど)だけにする。
- MySQL と MariaDB では DDL 文が暗黙的にコミットされる。MySQL を対象にする場合は、テーブル変更ごとにマイグレーションファイルを分ける。
- フレームワークが管理するテーブルは、スキーマを手書きせず、組み込みのマクロを使う: `laravel::cache::tables!()`、`laravel::feature::table!()`、`laravel::queue::tables!()`、`laravel::session::table!()`、`laravel::workflow::tables!()`。

```rust
// database/migrations/2026_10_27_143000_create_posts_table.rs
use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("posts", |table| {
            table.id();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.string("title");
            table.timestamp("published_at").nullable();
            table.timestamps();

            table.index(["user_id", "published_at"]);
        })
        .await
}
```
