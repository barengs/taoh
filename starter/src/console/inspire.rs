use taoh::console::{Console, command};
use taoh::container::Inject;
use taoh::foundation::Inspiring;

/// Display an inspiring quote...
#[command("inspire")]
async fn inspire(console: &mut Console, inspiring: Inject<Inspiring>) {
    console.line(inspiring.quote());
}
