---
name: auth-and-authorization
description: Laravel for Rust で、認証、ログインフロー、セッション/リクエストガード、ポリシー、権限チェックを実装する。ログイン、ユーザー登録、ログアウト、保護されたルート、ポリシー、メール確認、パスワードリセット、ソーシャルログインに取り組むときに使う。
---

# 認証と認可

詳細は、インストール済みフレームワークのドキュメント(場所は `.agents/skills/writing-laravel-rust-apps/scripts/docs-path.sh` で調べる)を参照する: `authentication.md`、`authorization.md`、`passwords.md`、`verification.md`、`social-login.md`。

## 認証

- ユーザーモデルは `Authenticatable` を derive する(`src/app.rs` で `auth.session::<model::Users<User>>()` によってセッションガードに配線されている)。
- `PasswordHash` も `RememberToken` も `Serialize` を実装していないので、`User` 上では必ず両方に `#[serde(skip)]` を付ける。これにより、秘密の値が Inertia の props や JSON レスポンスに漏れるのを防ぐ。
- 認証の中核となるページのハンドラには、アプリが使うページに限って `#[laravel::auth::page(...)]` を付ける(例: `#[laravel::auth::page(login)]`)。ゲストのリダイレクト、パスワードリセット、メール確認のリンクが正しいルートに解決されるようにするためである。
- サインイン中のユーザーは、ハンドラで `Authenticated(user): Authenticated<User>` を使って取り出す(ゲストを許可する場合は `Option<Authenticated<User>>` / `Auth<User>`)。ルートグループは認証ミドルウェアで保護する。ハンドラの中でセッションチェックを自前で書かない。
- 1つの `User` 型に対してセッションガードを1つ登録する。ロール(admin など)は、ガードを追加するのではなく、`User` 上で表現してポリシーでチェックする。
- ログイン、パスワードリセット、メール確認のエンドポイントにはレート制限をかける。

## 認可とポリシー

- 認証は認可ではなく、バリデーションも認可ではない。保護されたアクションでは、必ず権限を明示的にチェックする。テナント間の分離のために、レコードが存在するかどうかを明かすべきでない場合は、`403` より `404` を選ぶ。
- ポリシーは、ユニット構造体に対する `impl PostPolicy` ブロックに `#[policy]` を付けて定義し、`src/models/post.rs` のモデルのすぐ隣に置く(上からモデル、ポリシー、ファクトリの順に並べ、`src/models/mod.rs` から再エクスポートする)。
- `#[policy]` ブロック内の関数は、すべてアビリティとして扱われる。非公開のヘルパー関数は、`#[policy]` を付けない別の `impl PostPolicy` ブロックに置く。
- 通常のチェックには `bool` を返し、独自の拒否メッセージが必要なときは `Access`(`Access::allow()` / `Access::deny("...")`)を返す。
- アビリティは `user.authorize(PostPolicy::update, &post).await?` でチェックする(ポリシーのメソッドを直接渡すので、名前と型がコンパイル時に検証される)。または、`ValidatesRequest::authorize` を使って `#[laravel::input]` 構造体の上で直接認可する。

```rust
// src/models/post.rs(Post と PostFactory と並べて置く)
use laravel::auth::policy;

use crate::models::{Post, User};

pub struct PostPolicy;

#[policy]
impl PostPolicy {
    pub fn update(user: &User, post: &Post) -> bool {
        user.id == post.user_id
    }

    pub fn delete(user: &User, post: &Post) -> bool {
        user.id == post.user_id
    }
}
```
