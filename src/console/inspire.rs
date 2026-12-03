use laravel::console::{Console, command};
use laravel::container::Inject;
use laravel::foundation::Inspiring;

/// 心に響く名言を表示する...
#[command("inspire")]
async fn inspire(console: &mut Console, inspiring: Inject<Inspiring>) {
    console.line(inspiring.quote());
}
