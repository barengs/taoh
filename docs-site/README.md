# Taoh Documentation Site (`taoh.github.io`)

Generator situs dokumentasi statis tanpa dependensi eksternal yang langsung membaca seluruh panduan resmi di [`starter/docs/`](../starter/docs/documentation.md) (satu sumber kebenaran) dan menghasilkan HTML siap tayang untuk GitHub Pages (`https://taoh.github.io`).

## Build Lokal

```bash
node docs-site/build.mjs
```

Output tersimpan di `docs-site/dist/` (termasuk `index.html`, seluruh halaman `/<topik>/index.html`, `search-index.json`, `CNAME`, `.nojekyll`, `favicon.ico`, dan `assets/taoh-logo.png`).

## Preview Lokal

```bash
npx serve docs-site/dist
# atau
python3 -m http.server 4173 --directory docs-site/dist
```

## Publikasi ke GitHub Pages (`taoh.github.io`)

Workflow otomatis tersedia di [`.github/workflows/docs.yml`](../.github/workflows/docs.yml):
1. Aktifkan **Settings → Pages → Source: GitHub Actions** pada repositori.
2. Untuk domain organisasi/user **`taoh.github.io`**, pastikan repositori atau custom domain GitHub Pages mengarah ke `taoh.github.io` (file `CNAME` otomatis ditulis oleh `docs-site/build.mjs`).
