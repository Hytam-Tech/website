# Hytam Tech — "Rust On TOP!"

Website resmi organisasi **Hytam Tech** (`https://github.com/Hytam-Tech`) dengan antarmuka sesi terminal `tmux`, dibangun full-stack menggunakan **Rust** (Leptos 0.8 SSR + WASM hydration + Axum 0.8).

---

## Fitur Utama

- **Navigasi `tmux` Penuh + Progressive Enhancement:**
  - 6 window dengan URL nyata: `0:home` (`/`), `1:members` (`/members`), `2:repos` (`/repos`), `3:about` (`/about`), `4:memes` (`/memes`), dan `5:contribute` (`/contribute` & `/security`).
  - Prefix keyboard `Ctrl+B` (`0-5`, `n`, `p`, `"`, `%`, `z`, `o`, `d`, `?`) serta tombol virtual `[ ^B ]`, `[:]`, `[?]` untuk perangkat sentuh.
  - Tetap dapat diakses penuh melalui SSR tanpa JavaScript.
- **6 Tema Terminal (Zero-FOUC):** `hytam` (default), `tokyo-night`, `gruvbox`, `catppuccin`, `dracula`, dan `solarized` disimpan via cookie SSR.
- **`1:members` (`htop` & `neofetch`):** Daftar 9 Owner dari `data/members.toml`, `grep` filter, `sort -k`, detail profil live `$ gh user view <handle>`, dan peta kontribusi 20 minggu.
- **`2:repos`:** Daftar repository publik `Hytam-Tech` dari GitHub REST API dengan cache `moka` dan fallback otomatis ke `data/repos.toml`.
- **`4:memes`:** Feed meme Indonesia live (`r/WkwkwkLand` + `r/memeindonesia`, cache 15 menit, lightbox zoom, `fortune | cowsay`) dengan fallback ke `data/memes.toml`.
- **Command Palette (`:`) & Easter Eggs:** Autocomplete `Tab`, histori perintah, `:theme`, `:boot`, `:matrix`, `:cowsay`, `:sudo`, dan lainnya.
- **Keamanan & SEO:** Sanitasi Markdown (`ammonia`), allowlist host anti-SSRF, per-request script nonce CSP, rate limiting `tower_governor`, `/healthz`, `/sitemap.xml`, dan `/robots.txt`.

---

## Quickstart Lokal

Prasyarat: Rust toolchain `stable` (Edition 2024, target `wasm32-unknown-unknown`) dan `cargo-leptos` (`0.3.12`).

```sh
cargo leptos watch
```

Buka `http://127.0.0.1:3000`.

Untuk menaikkan kuota GitHub API saat development (dari 60 ke 5.000 req/jam):

```sh
GITHUB_TOKEN=ghp_token_kamu cargo leptos watch
```

---

## Perintah Kualitas & Build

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
| `crates/content` | Loader & validator `data/*.toml` / `data/*.md`, render Markdown + sanitasi `ammonia` |
| `crates/web-app` | Komponen UI Leptos 0.8 SSR & WASM hydration |
| `crates/web-server` | Server Axum 0.8, cache `moka`, GitHub/meme client, CSP & rate limiter |
| `data/` | Data statis & fallback (`members.toml`, `repos.toml`, `memes.toml`, `*.md`) |
| `assets/` | Stylesheet CSS (`main.css`), font, dan media lokal |
| `deploy/` | Konfigurasi `Caddyfile` dan `docker-compose.yml` untuk VPS |

---

## Dokumentasi Lanjutan

- [docs/PRD.md](docs/PRD.md) — Spesifikasi produk & kebutuhan fungsional/non-fungsional
- [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) — Arsitektur sistem & diagram alur
- [docs/DECISIONS.md](docs/DECISIONS.md) — Architecture Decision Records (`ADR-001`..`ADR-012`)
- [docs/DEPLOYMENT.md](docs/DEPLOYMENT.md) — Panduan deploy (Render Free Tier, Fly.io, VPS + Caddy)
- [docs/CONTENT_GUIDE.md](docs/CONTENT_GUIDE.md) — Panduan edit profil member, dokumen, dan meme

---

## Lisensi

Dual-licensed under [MIT](LICENSE-MIT) OR [Apache-2.0](LICENSE-APACHE).
