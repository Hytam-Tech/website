# GEMINI.md — Panduan Proyek Website Hytam Tech

Aturan dan konteks permanen untuk seluruh sesi engineering di repo `Hytam-Tech/website` ("Rust On TOP!").

---

## 1. Ringkasan Proyek
- **Organisasi:** Hytam Tech (`https://github.com/Hytam-Tech`) — 9 Owner (membership private -> statis di `data/members.toml`), repo publik `.github` & `website`.
- **Konsep:** Website resmi bertema sesi `tmux` terminal Linux, full Rust (SSR + WASM hydration), humor coding Indonesia yang santai & self-roast (non-SARA, tanpa hotlink berhak cipta).
- **Dokumen Utama:** `docs/PRD.md`, `docs/ARCHITECTURE.md`, `docs/DECISIONS.md`, `docs/TOOLING.md`.

---

## 2. Tech Stack & Pinned Versions
- **Rust:** Stable (`1.100.x`, MSRV `1.88.0+`), **Edition `2024`**.
- **UI & SSR:** `leptos = "0.8.23"`, `leptos_axum = "0.8.10"`, `leptos_router = "0.8.17"`, `leptos_meta = "0.8.7"`, `cargo-leptos = "0.3.12"`.
- **Backend:** `axum = "0.8.9"`, `tokio = "1.54.1"`, `tower = "0.5.3"`, `tower-http = "0.6.11"` (*wajib `0.6.x` agar cocok dengan `leptos_axum`*), `tower_governor = "0.8.0"`.
- **HTTP, Cache, Content:** `reqwest = "0.13.5"` (`rustls`), `moka = "0.12.16"`, `serde = "1.0.229"`, `toml = "1.2.3"`, `pulldown-cmark = "0.13.6"`, `ammonia = "4.2.5"`, `jiff = "1.0.3"` (*jangan pakai `chrono`*).
- **Observability & Error:** `tracing = "0.1.44"`, `tracing-subscriber = "0.3.23"`, `thiserror = "2.0.21"`, `anyhow = "1.0.105"`.
- **Styling:** Pure CSS dengan CSS variables (`tokyo-night`, `gruvbox`, `catppuccin`, `dracula`, `solarized`), self-hosted monospace `.woff2`. Tanpa Tailwind/framework JS.

---

## 3. Struktur Workspace Target
- `crates/domain` — Pure Rust: model data, `tmux` state machine/reducer, command parser/autocomplete. **Dilarang** bergantung pada Axum/Tokio/Leptos.
- `crates/content` — Loader & validator `data/*.toml` dan `data/*.md`, render Markdown + sanitasi `ammonia`.
- `crates/web-app` — Leptos 0.8 SSR/WASM UI (`ssr` & `hydrate` features). Pastikan crate server-only tidak bocor ke target `wasm32`.
- `crates/web-server` — Axum server binary, `moka` cache, GitHub REST/Raw client, security headers, rate limiting, `/healthz`, `/sitemap.xml`, `/robots.txt`.
- `data/` — `members.toml`, `memes.toml`, `repos.toml`, `about.md`, `contributing.md`, `security.md`.
- `assets/` — fonts, memes lokal, stylesheet.

---

## 4. Perintah Wajib & Gate Kualitas
Jalankan setiap selesai satu fase sebelum commit:
```sh
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test
```
Untuk dev & release build full-stack:
```sh
cargo leptos watch
cargo leptos build --release
```

---

## 5. Konvensi Bahasa & Kode
1. **Kode, identifier, dan komentar kode:** Bahasa Inggris yang bersih dan ringkas.
2. **Dokumentasi & UI copy:** Bahasa Indonesia santai + istilah teknis English.
3. **Placeholder copy:** Tandai setiap copy sementara dengan `TODO(edit-me)` agar mudah dicari dan diedit pemilik repo.
4. **Git commits:** Conventional Commits (`feat:`, `fix:`, `docs:`, `refactor:`, `test:`, `chore:`, `ci:`). Commit kecil di setiap fase; buat checkpoint sebelum refactor besar.
5. **Minimalisme (Ponytail):** Jangan tambah dependency, abstraksi, atau database yang tidak diminta. Utamakan stdlib dan helper lokal yang sederhana.

---

## 6. Guardrails Keamanan & Arsitektur
- **Sanitasi Markdown:** Semua output dari `pulldown-cmark` wajib melewati `ammonia::clean()`.
- **Anti-SSRF:** `reqwest` hanya boleh memanggil URL allowlisted di `api.github.com` dan `raw.githubusercontent.com` untuk org `Hytam-Tech`.
- **CSP & Headers:** Jaga CSP tetap ketat tanpa `unsafe-inline` script; pakai `tower-http` untuk security headers (`X-Frame-Options: DENY`, `nosniff`, dll).
- **Progressive Enhancement:** Setiap window punya URL nyata (`/`, `/members`, `/repos`, `/about`, `/memes`, `/contribute`, `/security`) dan tetap berfungsi via SSR tanpa JS penuh.
- **Aksesibilitas:** Hormati `prefers-reduced-motion`, sediakan tombol virtual `[ ^B ]` dan `[:]` selain shortcut keyboard `Ctrl+B`/`:`.

---

## 7. Peta Fase & Definition of Done
- **Fase 0:** Riset, inventaris tooling, `PRD.md`, `ARCHITECTURE.md`, `DECISIONS.md`, `GEMINI.md` *(selesai setelah konfirmasi user)*.
- **Fase 1:** Workspace scaffold, CI, lint, `/healthz`, static serving, tema dasar.
- **Fase 2:** Tmux engine + status bar + routing URL.
- **Fase 3:** Window `members` (`data/members.toml` 9 Owner, `htop`, filter/sort, detail pane, avatar fallback, `neofetch`).
- **Fase 4:** GitHub REST client + `moka` cache + fallback `data/repos.toml` + window `repos`.
- **Fase 5:** Command palette (`:` + Tab + history), easter eggs, theme switcher, boot sequence.
- **Fase 6:** Window `memes`, `about`, `contribute`/`security`.
- **Fase 7:** Aksesibilitas (WCAG AA), SEO, performa/WASM tuning, security hardening, test coverage.
- **Fase 8:** Multi-stage `Dockerfile` (`cargo-chef`), deploy config (`Caddy`/Fly.io), `DEPLOYMENT.md`, `CONTENT_GUIDE.md`, `README.md`.

**Definition of Done:** `fmt`, `clippy -D warnings`, `test`, release build, & Docker run hijau; semua FR/NFR MVP di `docs/PRD.md` terpenuhi; Lighthouse Desktop >= 90; semua 9 member tampil dari TOML.
