# Deployment

- [Introduction](#introduction)
- [Building for production](#building-for-production)
- [Server files and layout](#server-files-and-layout)
- [Environment and security checklist](#environment-and-security-checklist)
- [Running migrations and workers](#running-migrations-and-workers)
- [Health checks and reverse proxy](#health-checks-and-reverse-proxy)

<a name="introduction"></a>
## Introduction

Aplikasi Taoh dikompilasi menjadi satu binary native Rust beserta bundel statis frontend hasil Vite Plus sehingga sangat hemat memori, cepat saat startup, dan mudah di-deploy ke VPS, container Docker, maupun Kubernetes.

<a name="building-for-production"></a>
## Building for production

Jalankan satu perintah berikut untuk mem-build frontend dan backend release:

```shell
taoh build
```

Hasil build:
- **Frontend**: `public/build/` (CSS/JS ter-minify, hashed, dan `public/build/manifest.json`)
- **Backend**: `target/release/<nama-paket>`

<a name="server-files-and-layout"></a>
## Server files and layout

Sertakan struktur berikut pada `APP_BASE_PATH` di server produksi:

```text
/srv/my-app/
├── my-app               # Binary release Rust
├── public/              # Termasuk public/build/ dan manifest.json
├── resources/views/     # Template app.html & template email
└── storage/             # Direktori writable untuk log & file lokal
```

<a name="environment-and-security-checklist"></a>
## Environment and security checklist

> [!WARNING]
> Pastikan seluruh poin keamanan berikut terpenuhi sebelum membuka trafik publik.

- Set `APP_ENV=production` dan **`APP_DEBUG=false`**.
- Pastikan `APP_KEY` unik dan dibuat dengan `taoh key:generate`.
- Set `APP_URL=https://domain-anda.com` agar trusted hosts, cookie `Secure`, dan signed URLs bekerja benar.
- Gunakan koneksi database dengan kredensial khusus produksi dan koneksi TLS bila lintas jaringan.
- Aktifkan `SESSION_DRIVER=redis` atau `database` serta `CACHE_STORE=redis` untuk deployment multi-instance.

<a name="running-migrations-and-workers"></a>
## Running migrations and workers

Jalankan migrasi pada tahap rilis sebelum mengarahkan trafik ke versi baru:

```shell
./my-app migrate --force
```

Jalankan proses terpisah (mis. via systemd atau container worker) untuk background queue dan scheduler:

```shell
# Worker antrean (long-running)
./my-app queue:work

# Scheduler (via cron setiap menit)
* * * * * cd /srv/my-app && ./my-app schedule:run >> /dev/null 2>&1
```

<a name="health-checks-and-reverse-proxy"></a>
## Health checks and reverse proxy

Arahkan healthcheck Nginx, Caddy, Traefik, atau load balancer cloud ke:

```text
GET /up
```

Endpoint ini mengembalikan `200 OK` begitu aplikasi siap melayani request dan `503 Service Unavailable` bila proses boot gagal.
