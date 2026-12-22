# Berkontribusi pada Taoh Framework

Terima kasih telah tertarik berkontribusi pada pengembangan **Taoh Framework**!

Dokumentasi di repositori ini dibagi dengan tegas menjadi dua kategori:

- **Dokumentasi Pengguna** ([`starter/docs/`](starter/docs/documentation.md)) — panduan bagi pengembang aplikasi yang menggunakan Taoh; seluruh folder ini otomatis ikut ke proyek hasil `taoh new`.
- **Dokumentasi Kontributor** ([`docs/contributing/`](docs/contributing/README.md)) — panduan arsitektur internal 25 crate, pengujian framework, dan proses rilis multi-platform.

## Alur Singkat Kontribusi

1. Fork dan clone repositori `https://github.com/barengs/taoh.git`.
2. Buat branch fitur dari `main` (`git checkout -b feat/nama-fitur`).
3. Ikuti panduan setup di [`docs/contributing/local-development.md`](docs/contributing/local-development.md).
4. Pastikan seluruh pemeriksaan lulus sebelum membuka Pull Request:
   ```bash
   cargo check --workspace --all-targets
   cargo clippy -p taoh-cli -p taoh-starter --no-deps --all-targets -- -D warnings
   cargo check -p taoh --features database-mysql
   cargo check -p taoh --features database-sqlite
   DATABASE_URL=postgres://postgres@127.0.0.1/taoh cargo test -p taoh-starter
   cd starter && npm run types:check && npm run check && npm run build
   ```
5. Buka Pull Request dengan deskripsi jelas mengenai perubahan, dampak API, dan hasil verifikasi.

## Bacaan Kontributor

- [Indeks Dokumentasi Kontributor](docs/contributing/README.md)
- [Arsitektur Workspace & Embedded Starter](docs/contributing/workspace-architecture.md)
- [Pengembangan Lokal & Pengujian Lintas Database](docs/contributing/local-development.md)
- [Panduan Rilis & Distribusi Multi-Platform](docs/contributing/releasing.md)
