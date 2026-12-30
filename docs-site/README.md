# Taoh Documentation Site (`barengs.github.io/taoh`)

Generator situs dokumentasi statis tanpa dependensi eksternal yang langsung membaca seluruh panduan resmi di [`starter/docs/`](../starter/docs/documentation.md) (satu sumber kebenaran) dan menghasilkan HTML siap tayang untuk GitHub Pages (`https://barengs.github.io/taoh`).

## Build Lokal

```bash
node docs-site/build.mjs
```

Output tersimpan di `docs-site/dist/` (termasuk `index.html`, seluruh halaman `/<topik>/index.html`, `search-index.json`, `.nojekyll`, `favicon.ico`, dan `assets/taoh-logo.png`).

Secara default `build.mjs` memakai:
- `TAOH_DOCS_URL=https://barengs.github.io/taoh`
- `TAOH_DOCS_BASE=/taoh` (diturunkan otomatis dari path `TAOH_DOCS_URL`, atau gunakan `TAOH_DOCS_BASE=""` untuk preview dari root `/`)
- `TAOH_DOCS_CNAME` (opsional, kosong secara default; file `CNAME` hanya ditulis jika env ini diisi untuk custom domain)

## Preview Lokal

```bash
TAOH_DOCS_BASE="" node docs-site/build.mjs
npx serve docs-site/dist
# atau
python3 -m http.server 4173 --directory docs-site/dist
```

## Publikasi ke GitHub Pages (`barengs.github.io/taoh`)

Workflow otomatis tersedia di [`.github/workflows/docs.yml`](../.github/workflows/docs.yml):
1. Aktifkan **Settings → Pages → Source: GitHub Actions** pada repositori `barengs/taoh`.
2. Workflow otomatis meneruskan `base_url` dan `base_path` dari `actions/configure-pages` ke `docs-site/build.mjs`.
3. Jika suatu saat memakai custom domain, set env `TAOH_DOCS_CNAME` agar file `CNAME` otomatis ditulis.
