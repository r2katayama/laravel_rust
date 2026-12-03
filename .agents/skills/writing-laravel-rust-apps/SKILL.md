---
name: writing-laravel-rust-apps
description: インストール済みフレームワークの Markdown ドキュメント、リソース指向のハンドラ、Laravel for Rust らしいパターンを使って、Laravel for Rust のアプリケーションコードを構築・リファクタリングする。機能、ルート、ハンドラ、モデル、マイグレーション、バリデーション、ジョブ、メール、イベント、スケジューリングなど、バックエンドのアプリケーションコードを追加するときに使う。
---

# Laravel for Rust アプリケーションの書き方

## 1. インストール済みフレームワークのドキュメントを参照する

`laravel-rust` クレートには、このアプリケーションが依存しているバージョンそのものの Markdown ドキュメント一式が同梱されている。フレームワークの API を使う前や変更する前に、必ず該当するガイドを確認する。Laravel PHP や他の Rust フレームワークから推測しない。

このプロジェクトのドキュメントディレクトリの場所を調べる:

```sh
.agents/skills/writing-laravel-rust-apps/scripts/docs-path.sh
```

目次全体は `<docs>/documentation.md` から確認する。必要なガイドを直接開いてもよい:

| トピック | ガイド |
| --- | --- |
| アプリの構成、設定、prelude | `structure.md`, `configuration.md`, `prelude.md` |
| ルーティング、ハンドラ、ミドルウェア、リクエスト、レスポンス | `routing.md`, `handlers.md`, `middleware.md`, `requests.md`, `responses.md`, `urls.md` |
| バリデーションとエラー | `validation.md`, `errors.md` |
| モデル、リレーション、ファクトリ、クエリ、マイグレーション | `models.md`, `model-relationships.md`, `factories.md`, `queries.md`, `migrations.md`, `pagination.md` |
| 認証、認可、メール確認、パスワード | `authentication.md`, `authorization.md`, `verification.md`, `passwords.md` |
| キュー、イベント、メール、通知、スケジューリング、ワークフロー | `queues.md`, `events.md`, `mail.md`, `notifications.md`, `scheduling.md`, `workflows.md` |
| キャッシュ、セッション、ストレージ、HTTP クライアント、レート制限 | `cache.md`, `session.md`, `filesystem.md`, `http-client.md`, `rate-limiting.md` |
| Inertia、ビュー、head メタデータ | `inertia.md`, `views.md`, `head.md` |
| 時刻、文字列、コンソールコマンド | `time.md`, `strings.md`, `console.md` |
| テスト | `testing.md` |

## 2. コードの考え方とファイル構成

明快さと開発者の使いやすさを重んじる Laravel の姿勢に沿って、Rust らしいコードを書く:

- コードを書く前に、隣接するファイル(近くのハンドラ、モデル、テスト)を確認し、アプリケーションで確立されたパターンに従う。同じことをする別のやり方を持ち込まない。
- 型にはドメインの名詞、操作には動詞、述語には `is_`、`has_`、`can_`、`should_` を使って名前を付ける(`Post::published()`、`send_welcome_email`、`is_expired`)。汎用的な名前や省略した名前(`process`、`handle_data`、`mgr`)は使わない。モジュールやレシーバから文脈がすでに伝わる場合は、関数名を短く保つ。
- 高レベルの操作を先に置き、そこから呼ばれる非公開のヘルパーをその後に続ける。ファイルをアルファベット順ではなく上から下へ読めるようにするためである。コードはそれを所有するドメインに置き、何でも入れる `helpers`、`common`、`utils` モジュールは作らない。
- ヘルパー関数やメソッドを切り出すのは、その名前が呼び出し側を分かりやすくする場合、意味のあるポリシーや判断を分離する場合、実際の重複をなくす場合、明確な境界を示す場合である。行数制限を満たすために機械的に切り出さない。順序のある手順は、分割すると順序関係が見えなくなったり、中間状態の束を受け渡すことになったりするなら、まとめたままにする。呼び出し側がより明快な説明になるのか、単に短くなるだけなのかを自問する。
- 憶測に基づく抽象化よりも、モデルへの直接のクエリ、具象型、見通しのよい制御フローを優先する。早期リターンのガードと `?` で主経路を平坦に保つ。密な式よりも読みやすいなら、明示的な `match`/`if` の分岐を残す。リポジトリトレイトやマネージャのラッパは、差し迫った現実の必要がない限り作らない。
- 論理的な段階(準備、ガード、主処理、最後の return)を区切るために、段落のように1行の空行を使う。密接に関連する行はまとめておき、ブロックのすぐ内側には空行を入れない。
- コメントは控えめに使う。ほとんど書かない。明快な名前と小さな関数にコードを説明させ、ブロックが何をしているかを語るコメントは決して書かない。自明でない *why*(外部 API の癖や微妙な不変条件など)のために、まれに `//` の実装コメントが本当に必要な場合は、`...` で終わる簡潔な1行にする。
- 新しいフォルダやファイルの作成には規律を持つ。モジュールを分割するのは、別々の責務を抱えているときであり、行数を超えたときではない。Rust では1ファイルに1つの型という制約がないことも覚えておく:
  - モデル、そのモデル固有の enum、認可ポリシー、ファクトリは、同じモデルのファイル(例: `src/models/post.rs`)にまとめ、上からモデル、ポリシー、ファクトリの順に並べる。
  - 関連するイベントはドメインごとに1つのファイルにまとめる。アプリにイベントやリスナーが数個しかないなら、1つの `events` ファイルや `listeners` ファイルにまとめておいてまったく問題ない。ドメイン別のファイルに分割するのは、ファイルが実際に大きくなったときだけにする。
  - スケルトンのディレクトリ構造を守り、ドメインごとに整理する。頼まれていないドキュメントファイルは作らない。

### 何をどこに置くか

| 対象 | 場所 |
| --- | --- |
| ルートとレートリミッタ | `src/routes/`(`web.rs`、`api.rs`、`channels.rs`)。グローバルなレートリミッタは `src/app.rs` |
| リソースハンドラ | `src/http/handlers/` |
| 再利用可能な HTTP ミドルウェア | `src/http/middleware/` |
| カスタムバリデーションルール | 1回しか使わないならハンドラのファイルにインラインで書く。再利用するなら `src/rules.rs` または `src/rules/` |
| モデル、ファクトリ、ポリシー | `src/models/`(各モデルのファクトリ、enum、ポリシーはモデルのファイルに置く) |
| 再利用可能なドメインアクション | `src/actions/`(増えてきたらドメインごとにまとめる。例: `src/actions/billing/`) |
| キュージョブとジョブミドルウェア | `src/jobs/` |
| ワークフロー | `src/workflows/` |
| Mailable | `src/mail/` |
| 通知 | `src/notifications.rs`(多い場合は `src/notifications/`) |
| イベントとリスナー | `src/events/` と `src/listeners/` |
| フィーチャーフラグ | `src/features.rs` |
| コンソールコマンドとスケジュール | `src/console/`(スケジュールは `src/console/mod.rs`) |
| コンテナのサービスと API クライアント | `src/services/` |
| 共有の値オブジェクト、enum、カスタムエラー、カスタムドライバ | `src/support/`(必要に応じてドメインごとに整理する。例: `src/support/billing/`) |

## 3. リソース指向の薄いハンドラ

`src/http/handlers/` はリソースごとに構成し、各モジュールを標準的な CRUD アクションに絞る(ルートを個別に登録する場合も、グループで登録する場合も同じ):

- `index` — リソースの一覧を表示する
- `create` — 作成フォームを表示する
- `store` — バリデーションしてリソースを作成する
- `show` — 単一のリソースを表示する
- `edit` — 編集フォームを表示する
- `update` — バリデーションしてリソースを更新する
- `destroy` — リソースを削除する

### 独自の動詞ではなくサブリソースを切り出す

操作がこの7つのアクションに収まらないときは、既存のハンドラモジュールに `publish`、`archive`、`resend` のような独自の動詞を足さず、新しいリソースモジュールを作る:

- 投稿の公開 → `src/http/handlers/published_posts.rs`(`store`、`destroy`)
- プロジェクトのアーカイブ → `src/http/handlers/project_archives.rs`(`store`、`destroy`)
- 招待の再送 → `src/http/handlers/invitation_resends.rs`(`store`)
- 請求書のエクスポート → `src/http/handlers/invoice_exports.rs`(`store`、`show`)

こうすることで、どのハンドラモジュールも小さく、予測しやすく、たどりやすいまま保てる。

### ハンドラを薄く保つ

ハンドラは、HTTP のやり取りの短い要約のように読めるべきである:

1. ハンドラの引数で型付きの入力を受け取る: ルートモデルバインディング(`post: Post`)、バリデーション済みのボディ入力(`#[laravel::input]` を付けた `Valid(input): Valid<NewPost>`。ボディのみ。または `request.parse()`)、クエリパラメータ(`#[laravel::query]` を付けた `Query(filters): Query<PostFilters>`。クエリ文字列のみ。または `request.query()`)、認証済みユーザー(`Authenticated(user): Authenticated<User>`)、コンテナのサービス(`Inject(billing): Inject<Billing>`)。
2. ポリシー/ゲート、または入力構造体の `#[validate(...)]` ルールで認可する。
3. アクションを実行する。モデル操作(`create!`、`update!`、`delete`)、的を絞ったドメイン関数/サービス、またはジョブ/イベント/メールのディスパッチである。
4. レスポンスを返す。`inertia::render(...)`、`redirect!(...)`、JSON のいずれかである。

再利用可能な複数ステップのドメイン操作は `src/actions/` 配下の単一目的のアクションに移す(必要に応じてドメインごとにまとめる。例: `src/actions/billing/`)。外部 API の呼び出しや遅い副作用は、ハンドラ本体を膨らませずにジョブ(`src/jobs/`)やサービス(`src/services/`)に移す。

```rust
use laravel::inertia::{self, Page, props};
use laravel::model::create;
use laravel::prelude::*;

use crate::models::Post;

#[laravel::input(fills = Post)]
#[validate(authenticated)]
pub struct NewPost {
    #[validate(required, max_length(255))]
    pub title: String,
    #[validate(required)]
    pub body: String,
}

pub async fn index() -> laravel::Result<Page> {
    let posts = Post::latest().get().await?;

    Ok(inertia::render("Posts/Index", props! { posts }))
}

pub async fn show(post: Post) -> Page {
    inertia::render("Posts/Show", props! { post })
}

pub async fn store(Valid(input): Valid<NewPost>) -> laravel::Result<Redirect> {
    let post = create!(Post { ..input }).await?;

    Ok(redirect!(show, &post))
}
```

### アクション関数

複数ステップのドメイン操作が、ハンドラ、ジョブ、コマンドをまたいで再利用される場合、またはハンドラを読みにくくする場合は、`src/actions/` 配下(または `src/actions/billing/` のようなドメインのサブモジュール)にプレーンな async 関数として切り出す。空の構造体で包まずに直接の関数として書き、ドメインごとにまとめるときは繰り返しになる名詞を落として、呼び出し箇所がすっきり読めるようにする(例: `actions::posts::publish_post(post)` ではなく `actions::posts::publish(post)`):

```rust
// src/actions/publish_post.rs
use laravel::model::update;
use laravel::prelude::*;

use crate::events::PostPublished;
use crate::models::Post;

pub async fn publish_post(mut post: Post) -> laravel::Result<Post> {
    update!(post { published_at: laravel::now() }).await?;

    PostPublished { post_id: post.id }.dispatch().await?;

    Ok(post)
}
```

あとは、ハンドラ、ジョブ、コマンドからすっきりと呼び出す:

```rust
pub async fn store(post: Post) -> laravel::Result<Redirect> {
    let post = actions::publish_post(post).await?;

    Ok(redirect!(posts::show, &post))
}
```

## 4. スケジュールされた処理とバックグラウンドジョブの整理

スケジュールされたタスクのコールバックは薄く保つ。スケジューラからは、ジョブ、またはプレーンな async 関数/サービスのメソッドを指すようにし、スケジューラを経由せずに中身のロジックを直接呼び出してテストできるようにする。

## 5. クエリ、セキュリティ、フレームワークの流儀

- 一覧を表示するときはリレーションを Eager Load する。数えるためだけにリレーション全体を読み込まず、リレーションのカウント(`with_count`)を使う。大きなデータセットはチャンクに分けて処理する。ページネーションには必ず決定的な `ORDER BY` を組み合わせる(必要なら `id` のような一意のタイブレーカーも含める)。
- 認証は認可ではなく、バリデーションも認可ではない。保護されたアクションは、ポリシーまたはゲートで明示的に認可する(テナント間の分離のために、レコードが存在するかどうかを明かすべきでない場合は、`403` より `404` を選ぶ)。信頼できない入力を生の SQL に埋め込まない(必ずパラメータをバインドし、ユーザーが選ぶソート列は許可リストで制限する)。環境変数は、ハンドラのあちこちで読まずに、`src/config/` を通して読む。
- `Valid<T>` はリクエストボディを消費するので、ハンドラの最後の引数に置く(`Request` も必要なときは `ValidRequest<T>` を使う)。リクエストからバリデーションするすべての `#[laravel::input]` 構造体には、`#[validate(anyone)]`、`#[validate(authenticated)]`、または `authorize` フックを宣言する。
- ハンドラとルートでは `use laravel::prelude::*;` を優先する。何が含まれているかは `docs/prelude.md` で確認する。
- 現在時刻は必ず `laravel::now()` で読む(`SystemTime::now()` や `ZonedDateTime::now()` は使わない)。テストが `app.travel(...)` で時刻を制御できるようにするためである。
- 時間の長さは、`5.minutes()`、`30.seconds()`、`24.hours()` のような読みやすいヘルパーで渡す。
- フレームワークのオプション機能(`database-postgres`、`database-sqlite`、`database-mysql`、`redis`、`sqs`、`s3`、`ses`、`opentelemetry`)は、`Cargo.toml` の `laravel-rust` に対する Cargo feature である。オプションのドライバを使う前に `Cargo.toml` を確認する。
- `Cargo.toml` の `[lib] name = "app"` は変えずに残す。テストはアプリケーションの型を `app::*` から import する。
- ルート、ミドルウェア、認証ガード、マイグレーション、スケジュールされたタスク、プロバイダは `src/app.rs` で登録する。
