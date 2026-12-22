# Console, Queues, Scheduler & Events

- [Console commands](#console-commands)
- [Task scheduling](#task-scheduling)
- [Queues and background jobs](#queues-and-background-jobs)
- [Events and listeners](#events-and-listeners)
- [Caching](#caching)
- [File storage](#file-storage)
- [Broadcasting](#broadcasting)
- [Next steps](#next-steps)

<a name="console-commands"></a>
## Console commands

Buat command baru di `src/console/` menggunakan atribut `#[command("nama")]`:

```rust
use taoh::console::{Console, command};

/// Sinkronisasi data laporan harian.
#[command("reports:sync")]
async fn sync_reports(console: &mut Console) -> taoh::Result<()> {
    console.info("Memulai sinkronisasi...");
    console.success("Selesai.");
    Ok(())
}
```

Jalankan lewat CLI:

```shell
taoh reports:sync
```

<a name="task-scheduling"></a>
## Task scheduling

Daftarkan jadwal berkala di `src/console/mod.rs`:

```rust
use taoh::schedule::{self, Schedule};

#[schedule::tasks]
fn schedule(schedule: &mut Schedule) {
    schedule.command("inspire").hourly();
    schedule.command("reports:sync").daily_at("02:00");
}
```

Jalankan `taoh schedule:run` setiap menit melalui cron server.

<a name="queues-and-background-jobs"></a>
## Queues and background jobs

Pindahkan proses lambat (pengiriman email, ekspor laporan, panggilan API eksternal) ke queued job di `src/jobs/`:

```rust
use serde::{Deserialize, Serialize};
use taoh::queue::job;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExportInvoices {
    pub month: String,
}

#[job]
impl ExportInvoices {
    pub async fn handle(self) -> taoh::Result<()> {
        tracing::info!(month = %self.month, "Generating invoice export");
        Ok(())
    }
}
```

Dispatch dari handler:

```rust
ExportInvoices { month: "2026-12".into() }.dispatch().await?;
```

Proses antrean dengan worker:

```shell
taoh queue:work
```

<a name="events-and-listeners"></a>
## Events and listeners

```rust
// src/events/mod.rs
use taoh::event::Event;

#[derive(Event)]
pub struct UserEnrolled {
    pub user_id: u64,
}

// src/listeners/mod.rs
use taoh::event::{Event, listener};

use crate::events::UserEnrolled;

#[listener]
pub async fn notify_enrollment(event: Event<UserEnrolled>) {
    tracing::info!(user_id = event.user_id, "User enrolled");
}
```

<a name="caching"></a>
## Caching

Simpan dan baca data sementara dengan TTL menggunakan `taoh::cache` dan durasi yang mudah dibaca (`5.minutes()`, `1.hour()`):

```rust
use taoh::cache;
use taoh::time::ToSpan;

let stats = cache::remember("dashboard:stats", 5.minutes(), async || {
    compute_dashboard_stats().await
})
.await?;
```

<a name="file-storage"></a>
## File storage

Gunakan `taoh::storage` untuk menyimpan dan membaca file dari disk `local` (`storage/app/`) atau S3 (aktifkan feature `s3` di `Cargo.toml`):

```rust
use taoh::storage;

storage::put("exports/summary.csv", csv_bytes).await?;
```

<a name="broadcasting"></a>
## Broadcasting

Daftarkan aturan otorisasi private channel di `src/routes/channels.rs`:

```rust
use taoh::broadcast::Channels;

pub fn routes(channel: &mut Channels) {
    channel.private("notifications.{user_id}", async || true);
}
```

<a name="next-steps"></a>
## Next steps

- [Plugin Development](plugins.md)
- [Testing](testing.md)
