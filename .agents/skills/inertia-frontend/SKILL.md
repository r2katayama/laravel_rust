---
name: inertia-frontend
description: Laravel for Rust アプリケーションで、Inertia v3、React、TypeScript、Tailwind を使ったフロントエンドのページとフォームを作る。resources/js/、resources/css/、resources/views/ 配下のファイルを作成・編集するとき、または Inertia レスポンスや共有 props を組み込むときに使う。
---

# Inertia フロントエンド (React + TypeScript + Vite Plus)

Laravel for Rust のサーバー側 Inertia 統合(レンダリング、deferred/live props、フラッシュデータ、エラーページ、SSR、テスト)については、`<docs>/inertia.md`(`.agents/skills/writing-laravel-rust-apps/scripts/docs-path.sh` で調べる)を参照する。クライアント側の Inertia v3 API(`@inertiajs/react`、`<Form>`、`useForm`、永続レイアウト、手動ビジット、スクロール管理)については、Inertia 公式ドキュメント https://inertiajs.com/docs/v3 も参照してよい。ただし、そこに載っているサーバー側のサンプルは Laravel PHP で書かれているので、Rust の API は必ずインストール済みの `<docs>/inertia.md` で確認する。

## 構成

- `resources/js/app.tsx` — Inertia クライアントのエントリポイント。
- `resources/js/pages/` — `inertia::render("Posts/Index", ...)` → `resources/js/pages/Posts/Index.tsx` のように対応するページコンポーネント。
- `resources/js/pages/Error.tsx` — Inertia のカスタムエラーページ。
- `resources/views/app.html` — ルート HTML テンプレート。
- `resources/css/app.css` — Tailwind CSS v4 のエントリポイント。
- `src/http/middleware/handle_inertia_requests.rs` — 共有 props、ルートビュー、エラーページ、アセットのバージョニング。

再利用するコンポーネントは `resources/js/components/` に、レイアウトは `resources/js/layouts/` に、共有する型は `resources/js/types/` に置く。1つのページでしか使わない型は、そのページのファイルに置く。

## バックエンドからフロントエンドへの規約

- ページは `web` ルートから `inertia::render("Resource/Page", props! { ... })` でレンダリングする。Inertia のルートでは `HandleInertiaRequests` を実行しなければならない(`src/app.rs` で `web` ミドルウェアグループに登録されている)。
- ページが必要とする props だけを渡す。機密性のあるカラム(パスワードハッシュやトークンなど)を、シリアライズされる props にそのまま流し込まない。
- 認証済みユーザーの概要やアプリ名のような共有 props には、`HandleInertiaRequests::share` を使う。
- フォーム送信後に一度だけ表示するメッセージは、リダイレクトを返す前に `inertia::flash` を呼ぶ。メッセージは `usePage().flash` から読み取り、表示する前に型を確認する(たとえば `typeof toast === 'string'`)。
- スターターの `props.status` はセッションフラッシュから来る。たとえば、Inertia ミドルウェアが実行される前に `Redirect::with` で設定した通知がそうである。このパターンについては、インストール済みドキュメントの `inertia.md#expired-pages` を参照する。
- `POST`/`PUT`/`PATCH`/`DELETE` のハンドラの後は `redirect!(...)` または `Redirect::to(...)` を返し、Inertia がリダイレクトを正しくたどれるようにする。バリデーションエラーが起きると、エラーがフォームに付いた状態で自動的に元のページへリダイレクトされる。

## React、Inertia v3、Tailwind v4 の規約

- すべてのページコンポーネントの props に、Rust の `props! { ... }` のペイロードと一致する型を明示的に付ける。
- 内部リンクには必ず Inertia の `<Link>` コンポーネントを使い(`<a>` タグは使わない)、ナビゲーションがクライアント側で完結するようにする。
- フォーム送信には `@inertiajs/react` の Inertia の `<Form>` コンポーネントを優先する(CSRF、バリデーションエラー、`processing`、リセットを適切に処理してくれる)。`useForm` はプログラムから制御する必要があるときだけ使い、Inertia を介さずに生の `<form>` 要素を送信しない。
- deferred props をレンダリングするときは、初期の `undefined` 状態を必ずローディング表示かスケルトン表示で扱う。
- Tailwind CSS v4 のテーマトークンは、`resources/css/app.css` で `@import "tailwindcss";` と `@theme` を使って設定する(`tailwind.config.js` は作らない)。非推奨になった v3 のユーティリティは避け(`bg-opacity-*` → `bg-blue-500/50`、`flex-shrink-*` → `shrink-*`、`flex-grow-*` → `grow-*`)、兄弟要素間の余白にはマージンより `gap-*` を優先し、アプリがダークモードに対応しているなら既存の `dark:` バリアントに合わせる。
- SSR が有効な場合は、サーバーとクライアントの初回レンダリングを同一に保つ。タイムスタンプ、ロケール、乱数値は Rust の props から渡すか、ブラウザ専用の状態を `useEffect` の中で初期化する。
- フロントエンドの変更が反映されないときや、Vite の manifest エラーが出たときは、`npm run build` を実行する(または `npm run dev` が動いていることを確認する)。

## 検証コマンド

```sh
npm run types:check   # TypeScript の型チェック (tsc --noEmit)
npm run check         # Vite Plus の lint/フォーマットチェック
npm run build         # フロントエンドの本番ビルド
npm run build:ssr     # クライアント + SSR の本番ビルド
```
