---
name: queues-and-workflows
description: Laravel for Rust で、キュージョブ、耐久性のあるワークフロー、イベント、リスナー、スケジュールされたタスク、並行するバックグラウンド処理を構築する。ジョブ、ワークフロー、イベント、リスナー、スケジュールされたタスクを追加するときに使う。
---

# キュー、ワークフロー、イベント、スケジューリング

詳細は、インストール済みフレームワークのドキュメント(場所は `.agents/skills/writing-laravel-rust-apps/scripts/docs-path.sh` で調べる)を参照する: `queues.md`、`workflows.md`、`events.md`、`scheduling.md`、`tasks.md`。

## 適切なプリミティブを選ぶ

- リクエストのスレッドから切り離し、リトライと耐久性を持たせて実行すべき処理(Webhook の送信、アップロードの処理、エクスポートの生成)には、キュージョブ(`src/jobs/`)を使う。
- 数時間から数日にわたる、ステップ間でスリープする、あるいは外部からのコールバック/Webhook を待って一時停止するような、長時間実行される複数ステップの処理には、ワークフロー(`src/workflows/`)を使う。
- 主となるアクションから副作用を切り離すには、イベント(`src/events/`)と `#[listener]` 関数(`src/listeners/`)を使う(例: `OrderPlaced` が領収書メールの送信と監査ログの記録を引き起こす)。
- クラッシュ時の耐久性もリトライも必要としない、プロセス内の軽量な並行処理には、`laravel::task`(`tasks.md`)を使う。

## 重大な落とし穴と規約

- Laravel は `#[job]`、`#[workflow]`、`#[listener]`、`#[command]`、`#[schedule]` をクレート全体から自動的に検出するが、対象は Rust がコンパイルするモジュール**だけ**である。新しいモジュールは必ず `src/lib.rs` で、サブモジュールは `mod.rs` で宣言する。`mod` の行を忘れると、Rust は警告なしにそのファイルを飛ばし、その中のものは何も実行されない。
- ジョブ、ワークフロー、イベントの構造体には、所有された値か ID を持たせる(借用した参照は決して持たせない)。ジョブとワークフローには `Queueable` を、イベントには `Event` を derive する。
- データベースをバックエンドとするキューやワークフローを使う場合は、`laravel::queue::tables!()` または `laravel::workflow::tables!()` を使うマイグレーションを追加する(新規のアプリケーションには、デフォルトではワークフローのテーブルが含まれていない)。
- ワークフローでは、`handle` をリプレイをまたいで決定的に保つ。すべての副作用や非決定的な読み取りを `run.step("name", ...)` の中に包み、中断には `run.sleep(...)` または待機を使う。`tokio::time::sleep` でワーカーのスレッドをブロックしない。
- `src/console/mod.rs` のスケジュールされたコールバックは薄く保つ。ジョブをディスパッチするか、アクション関数を呼び出すようにし、`schedule:run` を実行せずに中身のロジックを直接テストできるようにする。
- テストでは、`let queue = queue::fake();` でフェイクにしない限り、デフォルトですべてのジョブが `sync` コネクションに回されることを覚えておく。

```rust
// src/jobs/process_podcast.rs
use laravel::queue::{Queueable, job};

use crate::models::Podcast;

#[derive(Queueable)]
pub struct ProcessPodcast {
    pub podcast_id: i64,
}

#[job]
impl ProcessPodcast {
    pub async fn handle(self) -> laravel::Result<()> {
        let podcast = Podcast::find_or_fail(self.podcast_id).await?;

        // ポッドキャストを処理する...
        let _ = podcast;

        Ok(())
    }
}
```
