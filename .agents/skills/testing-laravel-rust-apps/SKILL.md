---
name: testing-laravel-rust-apps
description: HTTP フィーチャーテスト、サブシステムのフェイク、ジョブ・リスナー・スケジュール処理の直接テストを使って、Laravel for Rust アプリケーションの素直で有用性の高いテストを書く。tests/ 配下のテストを追加・更新するときに使う。
---

# Laravel for Rust アプリケーションのテスト

正確なアサーションメソッドは、`<docs>/testing.md`(`.agents/skills/writing-laravel-rust-apps/scripts/docs-path.sh` で場所を調べる)と、各サブシステムガイド(`queues.md`、`mail.md`、`events.md`、`notifications.md`、`http-client.md`、`filesystem.md`)の `# Testing` セクションを参照する。

## テストの基本方針

- テストするのは自分のアプリケーションであり、フレームワークではない。ルーティング、組み込みのバリデーションルール、ミドルウェアの配線、キューワーカー、`schedule:run` は動くものとみなし、`schedule:run` を手動で呼び出すテストや、フレームワーク内部を検証するテストを書かない。
- まず素直な HTTP フィーチャーテストを書く。`app.get`、`app.post`、`app.put`、`app.patch`、`app.delete` で実際のリクエストを送り、副作用のあるサブシステムをフェイクにし、レスポンス、データベースの状態、ディスパッチされた処理をアサートする。
- ジョブ、リスナー、スケジュール処理は、それぞれ専用のテストファイルで直接テストする。スケジュールタスクは、スケジューラを経由せず、専用のテストファイルから元のジョブや関数を直接呼び出せるように構成する。
- 観測可能な振る舞いを、実際のテスト用データベース(クエリビルダは決してモックしない)とフレームワークのフェイクを使ってテストする。テスト用レコードは、ファクトリの名前付きステートを使ってその場で作る(例: `User::factory().unverified().create()`)。使い捨ての検証スクリプトより、実際のテストを優先する。

### エンドポイントのカバレッジチェックリスト

追加または変更したエンドポイントごとに、該当する境界をカバーする:

- 未認証のリクエスト(web ルートではログインへリダイレクト、API ルートでは `401`)。
- 権限のないリクエスト、またはテナントをまたぐリクエスト(`403`。レコードの存在を他のテナントに知られてはならない場合は `404`)。
- 不正な入力(期待するフィールドのバリデーションエラーをアサートする)。
- 正しい入力による正常系(レスポンス/リダイレクトと、永続化された DB の状態/ディスパッチされた副作用の両方をアサートする)。

## 1. フィーチャーテスト (HTTP)

フィーチャーテストは `tests/` に置き、リソースごとに整理する(例: `tests/posts.rs`、`tests/published_posts.rs`)。`laravel::testing::prelude::*` と `#[laravel::test]` を使う。

各テストには独立した `Application` が与えられ、(`src/testing.rs` に `refresh_database()` があれば)自動的にロールバックされる独立したデータベースも与えられる。

```rust
use app::jobs::ProcessPost;
use app::mail::PostPublished;
use app::models::{Post, User};
use laravel::{mail, queue};
use laravel::testing::prelude::*;

#[laravel::test]
async fn users_can_create_a_post(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let queue = queue::fake();
    let mail = mail::fake();

    app.acting_as(&user)
        .post("/posts")
        .form([
            ("title", "Hello World"),
            ("body", "First post body."),
        ])
        .await
        .assert_redirect();

    app.assert_database_has("posts", json!({
        "user_id": user.id,
        "title": "Hello World",
    }))
    .await;

    queue.assert_pushed_where::<ProcessPost>(|job| job.post.title == "Hello World");
    mail.assert_queued_where::<PostPublished>(|m| m.has_to(&user.email));

    Ok(())
}
```

### リクエストヘルパー

- ルートの URL: `route!(posts::show, &post)?` と `.assert_redirect_to(route!(posts::index)?)`(`laravel::testing::prelude::*` から使え、パス文字列のハードコードを避けられる)。
- Web / Inertia のフォーム: `.form([("key", "value")])`(バリデーションに失敗すると、セッションエラーとともに元のページへリダイレクトされる)。
- JSON API: `.json(json!({ ... }))`(`Accept: application/json` を設定する)。
- 認証: セッション認証には `app.acting_as(&user)`、ベアラートークンには `.token("...")`。
- Inertia のアサーション: `.assert_inertia().component("Posts/Index").has("posts")`(`docs/inertia.md#testing-pages` を参照)。
- データベースのアサーション: `app.assert_database_has`、`assert_database_missing`、`assert_database_count`、`assert_model_exists`、`assert_model_missing`。またはモデルを直接クエリして `assert_eq!` を使う。

## 2. データベース、ファクトリ、シーダー

- `src/testing.rs` の `refresh_database()` は常に有効にしておく。すべてのテストは、独立したデータベースのコピー上で、ロールバックされるトランザクションの中で実行される。そのため、テーブルを手動でクリーンアップするコードを書いたり、テストの中でテーブルを作ったりしない(スキーマの変更はマイグレーションで定義する)。
- アサーションに `1` のような自動採番 ID をハードコードしない。トランザクションをロールバックしてもデータベースのシーケンスはリセットされないので、必ず作成したモデルの実際の `id` を参照する。
- テストごとのレコードは、モデルファクトリと名前付きステートを使ってその場で作り(例: `User::factory().unverified().create().await?`、`Post::factory().for_(Post::user, &user).count(3).create().await?`)、各テストが依存するデータをはっきり読み取れるようにする。各モデルのファクトリは、モデルと同じファイルに置く。
- `app.seed(seeders::posts).await` は、テストがより大きなフィクスチャのグラフを必要とするときだけ使う。ほぼすべてのテストが共通の基礎参照データを必要とするときは、`src/testing.rs` で `seed_once(crate::seeders::roles)` を使う。

## 3. サブシステムのフェイク

フェイクのハンドルは必ず名前の付いた変数に束縛する。`let _ = mail::fake();` とは決して書かない。ガードが即座にドロップされ、フェイクが無効になる。

| サブシステム | フェイク |
| --- | --- |
| キュー | `let queue = queue::fake();` |
| メール | `let mail = mail::fake();` |
| 通知 | `let notifications = notification::fake();` |
| イベント | `let events = event::fake();` |
| HTTP クライアント | `let http = client::fake();` |
| ファイルストレージ | `let disk = storage::fake("public");` |
| ブロードキャスト | `let broadcast = broadcast::fake();` |
| フィーチャーフラグ | `let features = feature::fake();` |
| プロセス | `let process = process::fake();` |

SMS や Slack のような個々の配信チャネルを別々にフェイクにするより、通知全体をフェイクにする(`notification::fake()`)ことを優先する。コンテナにバインドされたアプリケーション独自のサービスには、リクエストを送る前に `app.swap(MyService::fake())` または `app.swap_as(...)` を使う。

## 4. ジョブ、リスナー、スケジュール処理の直接テスト

ジョブ、リスナー、スケジュールタスクのテストは、対象を絞った専用のテストファイルに置く(例: `tests/jobs/process_post.rs` または `tests/process_post_job.rs`)。

### ジョブ

`app.job(...)` でジョブの試行を1回だけ直接実行し、その結果と副作用をアサートする:

```rust
use app::jobs::ProcessPost;
use app::models::Post;
use laravel::mail;
use laravel::testing::prelude::*;

#[laravel::test]
async fn processing_a_post_marks_it_ready(app: Application) -> laravel::Result<()> {
    let post = Post::factory().create().await?;
    let mail = mail::fake();

    app.job(ProcessPost { post: post.clone() })
        .await
        .assert_succeeded();

    let post = Post::find_or_fail(post.id).await?;
    assert!(post.processed_at.is_some());
    mail.assert_nothing_sent();

    Ok(())
}
```

ジョブの結果に使えるアサーション: `assert_succeeded`、`assert_released`、`assert_released_after`、`assert_deleted`、`assert_failed`、`assert_failed_with::<E>()`。リトライ回数に依存する振る舞いをテストするときは `.attempt(n)` を使う。

### スケジュールタスクとドメインアクション

テストで `schedule:run` を呼び出さない。代わりに、スケジュールからはジョブをディスパッチするか、プレーンな async 関数/サービスを呼ぶようにしておき、そのジョブ(`app.job(...)`)や関数を、`_app: Application` を取る `#[laravel::test]` の中で直接呼び出す(`app.travel(...)` や `app.resolve::<T>()` も使う場合は `app: Application`)。

### 時刻に依存する振る舞い

スリープせず、`app.travel(25.hours())`、`app.travel_to(...)`、`app.freeze_time()`、`app.freeze_second()` を使う。

## テストの実行

```sh
cargo test
cargo test users_can_create_a_post
```
