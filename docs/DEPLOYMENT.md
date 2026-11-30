# Panduan Deployment — Hytam Tech Website

Website ini berjalan sebagai binary server Rust (`Axum` + `Leptos SSR` + WASM hydration) yang dikemas dalam multi-stage [Dockerfile](../Dockerfile).

---

## 1. Perbandingan Opsi Hosting

| Platform | Biaya | Auto-Deploy `git push` | Custom Domain + SSL | Catatan |
| --- | --- | --- | --- | --- |
| **Render.com (Free Tier + GHCR)** | Gratis (tanpa kartu kredit) | Ya (via `.github/workflows/docker.yml`) | Ya (gratis) | Tidur setelah 15 menit idle (cold start ~30 detik) |
| **Fly.io** | Pay-as-you-go (butuh kartu) | Ya (`flyctl deploy`) | Ya (gratis) | Region `sin` (Singapura), latensi rendah ke Indonesia |
| **VPS + Docker + Caddy** | Mulai ~$4/bulan | Ya (CI/CD atau `docker compose pull`) | Ya (Caddy auto-TLS) | Tanpa cold start, full control |
| **Vercel** | — | — | — | **Tidak kompatibel** (tidak mendukung server Rust/Docker long-running) |

---

## 2. Deploy Gratis di Render.com (Rekomendasi)

Build Rust langsung di container gratis Render (512 MB RAM) sering kehabisan memori. Gunakan alur gratis via **GitHub Actions + GitHub Container Registry (`ghcr.io`)**:

1. Push branch `main` ke GitHub agar workflow [docker.yml](../.github/workflows/docker.yml) membangun dan mempublikasikan image `ghcr.io/<owner>/website:latest`.
2. Di GitHub Packages, pastikan visibilitas package `website` diset ke **Public** agar Render bisa melakukan pull tanpa kredensial tambahan.
3. Di dashboard Render: **New + -> Web Service -> Existing Image**, masukkan `ghcr.io/<owner>/website:latest`, lalu pilih plan **Free**.
4. Set **Health Check Path** ke `/healthz` dan tambahkan environment variables:
   - `HYTAM_HOST=0.0.0.0`
   - `HYTAM_BASE_URL=https://<subdomain-kamu>.onrender.com` (atau custom domain kamu)
   - `GITHUB_TOKEN=<pat-public-read-only>` *(sangat disarankan agar kuota GitHub API naik dari 60 ke 5.000 req/jam)*
5. *(Auto-update tiap `git push`)* Salin **Deploy Hook URL** dari Settings Render -> simpan sebagai GitHub Repository Secret bernama `RENDER_DEPLOY_HOOK_URL`. Setiap push ke `main`, GitHub Actions akan build image baru lalu otomatis memicu redeploy di Render.
6. *(Custom Domain)* Buka tab **Settings -> Custom Domains** di Render, masukkan domain kamu, lalu arahkan DNS `CNAME` / `A` sesuai instruksi Render. SSL/HTTPS diterbitkan otomatis.

Jika ingin memakai Render Blueprint langsung (untuk instance dengan RAM lebih besar), tersedia [render.yaml](../render.yaml).

---

## 3. Deploy di VPS + Docker + Caddy

Cocok untuk server Linux (Ubuntu/Debian) tanpa cold start:

1. Pastikan DNS domain `A` record sudah mengarah ke IP publik VPS.
2. Edit domain di [deploy/Caddyfile](../deploy/Caddyfile) (ganti placeholder `TODO(edit-me)`).
3. Jalankan di VPS:
   ```sh
   export HYTAM_BASE_URL="https://domain-kamu.tld"
   export GITHUB_TOKEN="ghp_opsional_untuk_rate_limit"
   docker compose -f deploy/docker-compose.yml up -d --build
   ```
4. Cek health endpoint:
   ```sh
   curl -fsS https://domain-kamu.tld/healthz
   ```

---

## 4. Deploy di Fly.io

Konfigurasi siap pakai tersedia di [fly.toml](../fly.toml) (region `sin`):

```sh
fly launch --no-deploy
fly secrets set GITHUB_TOKEN="ghp_opsional"
fly deploy
```

---

## 5. Daftar Environment Variables

| Variabel | Default | Keterangan |
| --- | --- | --- |
| `HYTAM_HOST` | `0.0.0.0` | Alamat bind server |
| `HYTAM_PORT` / `PORT` | `3000` | Port HTTP (`HYTAM_PORT` diprioritaskan, fallback ke `PORT`) |
| `HYTAM_BASE_URL` | `https://hytam.tech` | Base URL untuk `sitemap.xml`, `robots.txt`, dan OpenGraph |
| `HYTAM_DATA_DIR` | `data` | Direktori file konten TOML & Markdown |
| `HYTAM_ASSETS_DIR` | `assets` | Direktori CSS, font, dan media lokal |
| `HYTAM_REPO_CACHE_TTL_SECS` | `900` | TTL cache `moka` untuk daftar repo organisasi (detik) |
| `HYTAM_RATE_LIMIT_BURST` | `60` | Burst limit per IP untuk `tower_governor` |
| `GITHUB_TOKEN` | *(kosong)* | GitHub PAT read-only untuk menaikkan limit API ke 5.000 req/jam |

---

## 6. Checklist Pra-Rilis

- [ ] Semua placeholder `TODO(edit-me)` di `data/`, `render.yaml`, `fly.toml`, dan `deploy/Caddyfile` sudah diperbarui.
- [ ] `cargo fmt --all -- --check` lulus.
- [ ] `cargo clippy --all-targets -- -D warnings` lulus.
- [ ] `cargo test --workspace --lib` dan `cargo test -p web-server --test http_smoke -- --test-threads=1` lulus.
- [ ] `GITHUB_TOKEN` sudah dipasang di environment production.
- [ ] `/healthz`, `/sitemap.xml`, `/robots.txt`, dan seluruh window (`0:home` s.d. `5:contribute`) merespons `200 OK`.
