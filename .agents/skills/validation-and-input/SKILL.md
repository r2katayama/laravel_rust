---
name: validation-and-input
description: Laravel for Rust でリクエストボディ、クエリ文字列、フォーム、アップロード、カスタムルールをバリデーションする。入力用やクエリ用の構造体の定義、リクエストのバリデーション、PATCH 更新の処理、カスタムバリデーションルールの作成を行うときに使う。
---

# バリデーションと型付きリクエスト入力

ルールの全一覧、ネスト/リストのバリデーション、カスタムメッセージ、カスタムルールの API は、`<docs>/validation.md` と `<docs>/requests.md`(場所は `.agents/skills/writing-laravel-rust-apps/scripts/docs-path.sh` で調べる)を参照する。

## 基本ルールと落とし穴

- Axum の `Form<T>`、`Json<T>`、`Query<T>` エクストラクタは決して使わない。これらは Laravel のエラー処理を飛ばし、プレーンテキストで応答する。ボディには必ず Laravel の `Valid<T>`(`#[laravel::input]`)を、クエリ文字列には `Query<T>`(`#[laravel::query]`)を使う。
- ボディ入力とクエリ文字列は厳密に分離されている。`Valid<T>` と `request.parse()` はリクエストボディだけを読み、`Query<T>` と `request.query()` はクエリ文字列だけを読む。
- `Valid<T>` はリクエストボディを消費するので、ハンドラの最後の引数でなければならない。ハンドラがバリデーション済みの入力と `Request` の両方を必要とする場合は、両方を取る代わりに `ValidRequest<T>` を最後の引数として取る。
- リクエストからバリデーションするすべての `#[laravel::input]` 構造体は、`#[validate(anyone)]`、`#[validate(authenticated)]`、または `ValidatesRequest::authorize` フックによって、誰が送信してよいかを宣言しなければならない。省略するとコンパイルが通らない。
- `#[validate(...)]` では、ルールの引数を丸括弧で書く(例: `max_length(255)`、`min_value(1)`、`unique(Post::title)`、`exists(Post::id)`)。`string` や `integer` のような型ルールは不要である。Rust のフィールドの型がそれを強制する。
- フォームがモデルに書き込む場合は `fills = Model` を付ける(`#[laravel::input(fills = Post)]`)。こうすると `create!(Post { ..form })` は宣言されたフィールドだけを埋め、余分に送信されたフィールドを無視する。
- NULL 許容フィールドには `Option<T>` を使う(空のテキスト入力は、デフォルトのミドルウェアによってトリムされ `null` に変換される)。`PATCH` や部分更新のフォームで、フィールドの欠落が「現在の値を維持する」を、`null` が「クリアする」を意味する場合は `Sometimes<T>` を使う。
- 金額や正確な小数値には `laravel::numeric::Decimal` を使う(`f64` は決して使わない)。
- フィルタ/検索用の構造体には `#[laravel::query]` を付け、`Query<T>` で取り出す。フォールバックを持つフィールド(`Option<T>`、`#[default]`、`#[default = value]`)は寛容で、不正なクエリパラメータや空のクエリパラメータは、ページを失敗させずにフォールバックの値に落ち着く。
- 一度しか使わないカスタムルールは、それを使うハンドラのファイルに置く。再利用する `ValidationRule` の実装は `src/rules.rs` または `src/rules/` に置く。

```rust
use laravel::model::create;
use laravel::prelude::*;

use crate::models::Post;

#[laravel::input(fills = Post)]
#[validate(authenticated)]
pub struct StorePost {
    #[validate(required, max_length(255), unique(Post::title))]
    pub title: String,
    #[validate(required)]
    pub body: String,
}

#[laravel::query]
pub struct PostFilters {
    pub search: Option<String>,
    #[default = 1]
    #[validate(min_value(1))]
    pub page: u32,
}

pub async fn store(Valid(form): Valid<StorePost>) -> laravel::Result<Redirect> {
    let post = create!(Post { ..form }).await?;

    Ok(redirect!(show, &post))
}
```
