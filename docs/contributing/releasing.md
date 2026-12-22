# Panduan Rilis & Distribusi Multi-Platform

- [Arsitektur Rilis GitHub Actions](#arsitektur-rilis)
- [Langkah Merilis Versi Baru](#langkah-merilis)
- [Kanal Distribusi Tambahan](#kanal-distribusi-tambahan)
- [Opsi Self-Hosted / Private Registry](#opsi-self-hosted)

<a name="arsitektur-rilis"></a>
## Arsitektur Rilis GitHub Actions

Workflow [`.github/workflows/release.yml`](../../.github/workflows/release.yml) otomatis berjalan pada setiap tag `v*.*.*` untuk membangun binary mandiri `taoh` pada 5 target OS/arsitektur sekaligus:

| Target | Runner | Arsip |
|---|---|---|
| `aarch64-apple-darwin` (macOS Apple Silicon) | `macos-15` (1 job gabungan) | `taoh-aarch64-apple-darwin.tar.gz` |
| `x86_64-apple-darwin` (macOS Intel) | `macos-15` (1 job gabungan) | `taoh-x86_64-apple-darwin.tar.gz` |
| `x86_64-unknown-linux-gnu` (Linux x86_64) | `ubuntu-latest` | `taoh-x86_64-unknown-linux-gnu.tar.gz` |
| `aarch64-unknown-linux-gnu` (Linux ARM64) | `ubuntu-latest` (`gcc-aarch64-linux-gnu`) | `taoh-aarch64-unknown-linux-gnu.tar.gz` |
| `x86_64-pc-windows-msvc` (Windows x86_64) | `windows-latest` | `taoh-x86_64-pc-windows-msvc.zip` |

Job `publish` menghasilkan `SHA256SUMS.txt` dan menerbitkan seluruh arsip ke **GitHub Releases** (`https://github.com/barengs/taoh/releases`). Skrip [`scripts/install.sh`](../../scripts/install.sh) dan [`scripts/install.ps1`](../../scripts/install.ps1) otomatis menarik arsip dari rilis terbaru dan memasangnya ke `~/.cargo/taoh/bin`.

<a name="langkah-merilis"></a>
## Langkah Merilis Versi Baru

1. Pastikan versi pada `crates/taoh-cli/Cargo.toml` sudah dinaikkan sesuai SemVer (mis. `0.2.1`).
2. Jalankan seluruh checklist pengujian di [`local-development.md`](local-development.md).
3. Commit dan push ke `main`:
   ```bash
   git add -A
   git commit -m "Release v0.2.1"
   git push origin main
   ```
4. Buat dan push tag rilis:
   ```bash
   git tag -a v0.2.1 -m "Taoh Framework v0.2.1"
   git push origin v0.2.1
   ```
5. Pantau build di `https://github.com/barengs/taoh/actions` dan pastikan seluruh 5 target + `Publish GitHub Release` berstatus hijau.

<a name="kanal-distribusi-tambahan"></a>
## Kanal Distribusi Tambahan

| Kanal | Target OS | Instalasi Pengguna |
|---|---|---|
| **GitHub Releases** *(utama)* | Windows, macOS, Linux | `install.sh` / `install.ps1` |
| **crates.io** | Semua OS | `cargo install --root ~/.cargo/taoh taoh-cli` |
| **Homebrew Tap** | macOS & Linux | `brew install barengs/tap/taoh` |
| **Scoop / Winget** | Windows | `scoop install taoh` / `winget install Barengs.Taoh` |

<a name="opsi-self-hosted"></a>
## Opsi Self-Hosted / Private Registry

Untuk kebutuhan internal perusahaan:
- Hosting arsip di **GitLab/Gitea Releases** atau **Cloudflare R2 / S3 / MinIO**, lalu arahkan `TAOH_REPO` atau URL download di `install.sh` / `install.ps1`.
- Gunakan private Cargo registry (**Kellnr**, **Cloudsmith**, atau **Artifactory**) untuk distribusi internal crate `taoh-*`.
