# Pengembangan Lokal & Pengujian Workspace

- [Setup Workspace Lokal](#setup-workspace-lokal)
- [Menginstal `taoh-cli` dari Source Lokal](#menginstal-taoh-cli-dari-source-lokal)
- [Menguji `taoh new` dengan Workspace Lokal (`--taoh-path`)](#menguji-taoh-new)
- [Menjalankan Pemeriksaan & Test Lintas Crate](#menjalankan-pemeriksaan)
- [Mengubah Starter Kit](#mengubah-starter-kit)

<a name="setup-workspace-lokal"></a>
## Setup Workspace Lokal

```bash
git clone https://github.com/barengs/taoh.git
cd taoh
cargo check --workspace --all-targets
```

<a name="menginstal-taoh-cli-dari-source-lokal"></a>
## Menginstal `taoh-cli` dari Source Lokal

```bash
# macOS / Linux
cargo install --root "$HOME/.cargo/taoh" --path crates/taoh-cli --force
export PATH="$HOME/.cargo/taoh/bin:$PATH"
```

```powershell
# Windows (PowerShell)
cargo install --root "$HOME\.cargo	aoh" --path crates	aoh-cli --force
```

<a name="menguji-taoh-new"></a>
## Menguji `taoh new` dengan Workspace Lokal (`--taoh-path`)

Saat mengembangkan fitur baru di `crates/taoh` yang belum di-push ke GitHub, gunakan flag `--taoh-path` agar proyek uji langsung menunjuk ke folder lokal Anda:

```bash
taoh new sandbox-app --db postgres --taoh-path /path/ke/taoh/crates/taoh
taoh new sandbox-mysql --db mysql --taoh-path /path/ke/taoh/crates/taoh
taoh new sandbox-sqlite --db sqlite --taoh-path /path/ke/taoh/crates/taoh
```

Untuk mensimulasikan pengalaman pengguna akhir (tanpa `--taoh-path`), jalankan dari direktori di luar workspace seperti `/tmp`:

```bash
cd /tmp
taoh new demo-user-app
```

Periksa bahwa `demo-user-app/Cargo.toml` menggunakan `git = "https://github.com/barengs/taoh.git"`.

<a name="menjalankan-pemeriksaan"></a>
## Menjalankan Pemeriksaan & Test Lintas Crate

```bash
# 1. Cek seluruh 25 crate termasuk test targets
cargo check --workspace --all-targets

# 2. Verifikasi ketiga driver database
cargo check -p taoh --features database-postgres
cargo check -p taoh --features database-mysql
cargo check -p taoh --features database-sqlite

# 3. Clippy strict pada CLI & starter
cargo clippy -p taoh-cli -p taoh-starter --no-deps --all-targets -- -D warnings

# 4. Unit & integration tests (ganti DATABASE_URL sesuai PostgreSQL lokal Anda)
DATABASE_URL=postgres://postgres@127.0.0.1/taoh cargo test -p taoh-starter -p taoh-core -p taoh-http -p taoh-macros -p taoh-queue-macros -p taoh-vite

# 5. Frontend starter checks
cd starter
npm install
npm run types:check
npm run check
npm run build
```

<a name="mengubah-starter-kit"></a>
## Mengubah Starter Kit

Setiap perubahan di `starter/` otomatis terdeteksi oleh `crates/taoh-cli/build.rs` pada kompilasi berikutnya. Jangan pernah commit `starter/.env`, `starter/node_modules`, atau `starter/public/build` ke repositori.
