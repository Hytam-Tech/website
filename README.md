<div align="center">

<img src="assets/memes/hytam-logo.png" alt="Hytam Tech Logo" width="76" />

# Hytam Tech — *"Rust On TOP!"*

**Website resmi organisasi [Hytam Tech](https://github.com/Hytam-Tech) bertema sesi terminal `tmux` Linux — dibangun full-stack menggunakan Rust (Leptos 0.8 SSR + WASM Hydration + Axum 0.8).**

[![Live Site](https://img.shields.io/badge/Live-hytamtech.web.id-e11d48?style=for-the-badge&logo=vercel&logoColor=white)](https://hytamtech.web.id)
[![CI](https://img.shields.io/github/actions/workflow/status/Hytam-Tech/website/ci.yml?branch=main&label=CI&style=for-the-badge&logo=githubactions&logoColor=white)](https://github.com/Hytam-Tech/website/actions/workflows/ci.yml)
[![Docker Publish](https://img.shields.io/github/actions/workflow/status/Hytam-Tech/website/docker.yml?branch=main&label=Docker&style=for-the-badge&logo=docker&logoColor=white)](https://github.com/Hytam-Tech/website/actions/workflows/docker.yml)
[![Rust](https://img.shields.io/badge/Rust-Edition%202024-000000?style=for-the-badge&logo=rust&logoColor=white)](https://www.rust-lang.org/)
[![Leptos](https://img.shields.io/badge/Leptos-0.8%20SSR%2BWASM-ef4444?style=for-the-badge)](https://leptos.dev/)
[![License](https://img.shields.io/badge/License-MIT%20%2F%20Apache--2.0-111827?style=for-the-badge)](LICENSE-MIT)

[Preview](#preview) • [Fitur](#fitur-utama) • [Shortcut](#navigasi--shortcut-tmux) • [Tech Stack](#tech-stack) • [Quickstart](#quickstart-lokal) • [Workspace](#struktur-workspace) • [Deployment](#deployment)

<br />

<a id="preview"></a>
<img src="assets/memes/og-preview.jpg" alt="Hytam Tech tmux terminal website preview" width="100%" />

</div>

---

## Fitur Utama

- **Antarmuka `tmux` Interaktif + Progressive Enhancement**
  - 6 window dengan URL nyata: `0:home` (`/`), `1:members` (`/members`), `2:repos` (`/repos`), `3:about` (`/about`), `4:gallery` (`/gallery`), dan `5:contribute` (`/contribute` & `/security`).
  - Mendukung prefix keyboard `Ctrl+B` sekaligus tombol virtual `[ ^B ]`, `[:]`, `[?]` untuk perangkat sentuh.
  - Tetap dapat diakses penuh melalui SSR meskipun JavaScript dimatikan.
- **6 Tema Terminal (Zero-FOUC)**
  - `hytam` (pitch-black + crimson default), `tokyo-night`, `gruvbox`, `catppuccin`, `dracula`, dan `solarized` yang disimpan via cookie SSR.
- **`1:members` (`htop` & `neofetch`)**
  - Daftar 9 Owner dari `data/members.toml`, `grep` filter, `sort -k` (`PID`, `USER`, `CPU%`, `MEM%`), mode `neofetch`, detail profil live `$ gh user view <handle>`, dan peta kontribusi 20 minggu.
- **`2:repos`**
  - Daftar repository publik `Hytam-Tech` dari GitHub REST API dengan cache `moka` dan fallback otomatis ke `data/repos.toml`.
- **`4:gallery`**
  - Galeri 20 foto self-hosted (`data/memes.toml`) dengan filter kategori (`all`, `admin`, `coding`, `reaction`, `rust`, `squad`) dan lightbox zoom.
- **Command Palette (`:`) & Easter Eggs**
  - Autocomplete `Tab`, histori perintah, `:theme`, `:neofetch`, `:boot`, `:matrix`, `:cowsay`, `:sudo`, `:q!`, dan lainnya.
- **Keamanan & SEO**
  - Sanitasi Markdown (`ammonia`), allowlist host anti-SSRF, per-request script nonce CSP, rate limiting `tower_governor`, `/healthz`, `/sitemap.xml`, `/robots.txt`, serta Open Graph + Twitter Card.

---

## Navigasi & Shortcut `tmux`

| Prefix / Tombol | Fungsi | Perintah `:` | Fungsi |
| --- | --- | --- | --- |
| `Ctrl+B` lalu `0`–`5` | Pindah window | `:theme <nama>` | Ganti tema (`hytam`, `tokyo-night`, dll.) |
| `Ctrl+B` lalu `n` / `p` | Window berikutnya / sebelumnya | `:open <window>` | Buka window (`home`, `members`, `repos`, ...) |
| `Ctrl+B` lalu `"` / `%` | Split pane horizontal / vertikal | `:neofetch` | Toggle tampilan `neofetch` |
| `Ctrl+B` lalu `o` / `z` | Pindah pane / zoom pane | `:boot` / `:matrix` | Putar animasi boot / matrix rain |
| `Ctrl+B` lalu `d` / `?` | Detach session / buka bantuan | `:cowsay <teks>` | Tampilkan ASCII cowsay |
| `:` (atau klik `[:]`) | Buka Command Palette | `:sudo` / `:q!` | Easter eggs terminal |

---

## Tech Stack

| Layer | Teknologi |
| --- | --- |
| **Language** | Rust (Stable, Edition `2024`, MSRV `1.88+`) |
| **UI & SSR/WASM** | Leptos `0.8` (`ssr` & `hydrate`), `leptos_router`, `leptos_meta`, `cargo-leptos` |
| **Backend & Middleware** | Axum `0.8`, Tokio, Tower, `tower-http`, `tower_governor` |
| **HTTP, Cache & Content** | `reqwest` (`rustls`), `moka`, `serde`, `toml`, `pulldown-cmark`, `ammonia`, `jiff` |
| **Styling** | Pure CSS Variables + self-hosted monospace `.woff2` (tanpa Tailwind/JS framework) |
| **Hosting & Container** | Vercel Rust Services ([hytamtech.web.id](https://hytamtech.web.id)) & Docker (`ghcr.io/hytam-tech/website`) |

---

## Quickstart Lokal

### Prasyarat

- Rust toolchain `stable` (MSRV `1.88+`, target `wasm32-unknown-unknown`)
- [`cargo-leptos`](https://github.com/leptos-rs/cargo-leptos) (`0.3.12`)

```sh
rustup target add wasm32-unknown-unknown
cargo install --locked cargo-leptos --version 0.3.12
```

### Jalankan Dev Server

```sh
cargo leptos watch
```

Buka `http://127.0.0.1:3000`.

Untuk menaikkan kuota GitHub API saat development (dari 60 ke 5.000 req/jam):

```sh
GITHUB_TOKEN=ghp_token_kamu cargo leptos watch
```

### Gate Kualitas & Build

```sh
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test --workspace --lib
cargo test -p web-server --test http_smoke -- --test-threads=1
cargo check -p web-app --target wasm32-unknown-unknown --features hydrate --no-default-features
cargo leptos build --release
```

---

## Struktur Workspace

| Crate / Folder | Peran |
| --- | --- |
| `crates/domain` | Pure Rust: model data, state machine `tmux`, parser & executor command palette |
| `crates/content` | Loader & validator `data/*.toml` / `data/*.md` (disk + `load_embedded()`), sanitasi `ammonia` |
| `crates/web-app` | Komponen UI Leptos 0.8 SSR & WASM hydration |
| `crates/web-server` | Server Axum 0.8, cache `moka`, GitHub client, CSP & rate limiter, serta embedded fallback + `vercel-pkg/` |
| `data/` | Data statis & fallback (`members.toml`, `repos.toml`, `memes.toml`, `about.md`, `contributing.md`, `security.md`) |
| `assets/` | Stylesheet CSS (`main.css`), font `.woff2`, logo, banner OG, dan media galeri |
| `deploy/` | Konfigurasi `Caddyfile` dan `docker-compose.yml` untuk self-hosted VPS |

---

## Deployment

- **Vercel (Live Production):** Berjalan di **[https://hytamtech.web.id](https://hytamtech.web.id)** via preset Rust Services (`crates/web-server`) dengan fallback aset & WASM tertanam di binary. *(Catatan: jika ada perubahan di `crates/web-app`, rebuild `cargo leptos build --release` lalu perbarui `crates/web-server/vercel-pkg/`).*
- **Docker / GHCR:** Image multi-stage `cargo-chef` otomatis di-publish ke `ghcr.io/hytam-tech/website:latest` pada setiap push ke `main` (siap untuk Render, Fly.io, atau VPS + Caddy).

Panduan lengkap tersedia di [docs/DEPLOYMENT.md](docs/DEPLOYMENT.md).

---

## Dokumentasi & Lisensi

- [docs/PRD.md](docs/PRD.md) — Spesifikasi produk & kebutuhan fungsional/non-fungsional
- [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) — Arsitektur sistem & diagram alur
- [docs/DECISIONS.md](docs/DECISIONS.md) — Architecture Decision Records (`ADR-001`..`ADR-012`)
- [docs/DEPLOYMENT.md](docs/DEPLOYMENT.md) — Panduan deploy (Vercel, Render, Fly.io, VPS + Caddy)
- [docs/CONTENT_GUIDE.md](docs/CONTENT_GUIDE.md) — Panduan edit profil member, dokumen, dan galeri

Dual-licensed under [MIT](LICENSE-MIT) OR [Apache-2.0](LICENSE-APACHE).
