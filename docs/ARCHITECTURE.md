# Arsitektur Sistem — Website Hytam Tech (`docs/ARCHITECTURE.md`)

Dokumen ini mendefinisikan arsitektur teknis full-Rust untuk website **Hytam Tech** (`github.com/Hytam-Tech`), pemisahan crate di Cargo workspace, state machine `tmux`, command parser, strategi caching & fallback, keamanan, dan versi dependency terverifikasi.

---

## 1. Ringkasan Arsitektur & Prinsip Desain

1. **Full-Rust Isomorphic SSR + Hydration:** Backend memakai **Axum 0.8** dan frontend memakai **Leptos 0.8** (`leptos_axum`), dikompilasi melalui `cargo-leptos`. Semua route utama dirender di server (SSR) agar instan tampil, ramah SEO, dan tetap bisa digunakan tanpa JS penuh, lalu ter-hydrate ke WASM untuk interaktivitas `tmux` (`Ctrl+B`, split pane, command palette).
2. **Pure Core Logic, Thin UI/IO:** Seluruh model domain, state machine `tmux`, dan parser command hidup di crate `domain` tanpa dependency ke Axum, Tokio, maupun Leptos, sehingga 100% deterministik dan mudah dites unit.
3. **Zero-Database MVP + Resilient External Fetch:** Konten statis dikurasi via TOML/Markdown di `data/`. Data dinamis GitHub (repositori & dokumen `.github`) di-cache dengan `moka` (TTL) dan selalu memiliki fallback lokal jika API rate-limited atau offline.
4. **Minimum Viable Complexity (Ponytail Principle):** Hanya memakai crate yang benar-benar diperlukan; menghindari framework CSS eksternal, menghindari database, dan menjaga bundle WASM sekecil mungkin.

---

## 2. Diagram Arsitektur (Mermaid)

### 2.1 Context Diagram

```mermaid
flowchart TB
    Visitor["Pengunjung / Developer (Browser Desktop & Mobile)"]
    Crawler["Search Engine / Bot (SEO Crawler)"]
    WebApp["Hytam Tech Web Server (Axum + Leptos SSR/WASM)"]
    LocalData["Static Content Store (data/*.toml, data/*.md, assets/)"]
    GitHubAPI["GitHub REST & Raw API (api.github.com, raw.githubusercontent.com)"]
    GitHubAvatar["GitHub Avatar CDN (github.com/*.png, avatars.githubusercontent.com)"]

    Visitor -->|"HTTPS GET / SSR + WASM Hydration"| WebApp
    Crawler -->|"HTTPS GET /sitemap.xml, /robots.txt, SSR HTML"| WebApp
    WebApp -->|"Startup / Reload read"| LocalData
    WebApp -->|"Cached HTTPS GET + Optional GITHUB_TOKEN"| GitHubAPI
    Visitor -->|"Direct img src + ASCII/SVG onerror fallback"| GitHubAvatar
```

### 2.2 Component Diagram

```mermaid
flowchart LR
    subgraph Workspace["Cargo Workspace"]
        Domain["crates/domain (Pure Models, Tmux Engine, Command Parser)"]
        Content["crates/content (TOML/MD Loader, pulldown-cmark + ammonia)"]
        WebApp["crates/web-app (Leptos 0.8 SSR/WASM UI, Router, Tmux View)"]
        WebServer["crates/web-server (Axum 0.8, moka Cache, reqwest, Rate Limit, CSP)"]
    end

    DataDir["data/ (members.toml, memes.toml, repos.toml, *.md)"]
    AssetsDir["assets/ (fonts woff2, memes, css)"]

    Content --> Domain
    WebApp --> Domain
    WebServer --> Domain
    WebServer --> Content
    WebServer --> WebApp
    Content -->|"reads & validates"| DataDir
    WebServer -->|"serves compressed"| AssetsDir
```

### 2.3 Request Flow SSR + Hydration

```mermaid
sequenceDiagram
    actor U as User Browser
    participant Ax as Axum Router + Middleware
    participant Cache as moka In-Memory Cache
    participant GH as GitHub API / Raw
    participant App as Leptos SSR Renderer
    participant Wasm as WASM Hydrate Client

    U->>Ax: GET /members (Cookie: hytam_theme=tokyo-night)
    Ax->>Ax: Rate Limit (tower_governor) + Trace Span
    Ax->>Cache: Lookup repos / docs if route needs external data
    alt Cache Hit
        Cache-->>Ax: Cached payload
    else Cache Miss or Stale
        Ax->>GH: HTTPS GET (5s timeout, allowlisted host)
        alt GitHub 200 OK
            GH-->>Ax: JSON / Markdown
            Ax->>Cache: Store with TTL (15m / 60m)
        else Timeout / 403 Rate Limit
            Ax-->>Ax: Fallback ke data/*.toml atau data/*.md
        end
    end
    Ax->>App: Render SSR HTML + Theme CSS Class + Initial Props
    App-->>U: 200 OK HTML + Security Headers (CSP, nosniff, DENY)
    U->>Wasm: Fetch /pkg/hytam_web.js + .wasm
    Wasm->>Wasm: hydrate_body(App) & attach Ctrl+B / Palette listeners
```

### 2.4 Data Flow GitHub API + Cache + Fallback

```mermaid
flowchart TD
    Req["Request Repos / Contributing / Security"] --> CheckFresh{"Fresh di moka cache?"}
    CheckFresh -->|"Ya"| ReturnFresh["Return Cached Data (status: live/cached)"]
    CheckFresh -->|"Tidak"| FetchGH["reqwest GET GitHub API / Raw (timeout 5s)"]
    FetchGH --> CheckResp{"Status 200 & RateLimit OK?"}
    CheckResp -->|"Ya"| ParseData["Parse JSON / Sanitize MD via ammonia"]
    ParseData --> StoreCache["Simpan ke moka (fresh + last_good backup)"]
    StoreCache --> ReturnFresh
    CheckResp -->|"Tidak (403/429/5xx/Timeout)"| CheckStale{"Ada last_good stale cache?"}
    CheckStale -->|"Ya"| ReturnStale["Return Stale Data (badge: cached-stale)"]
    CheckStale -->|"Tidak"| LoadLocal["Load data/repos.toml atau data/*.md"]
    LoadLocal --> ReturnFallback["Return Local Fallback (badge: offline-fallback)"]
```

### 2.5 State Machine Tmux (`Session > Window > Pane > Focus`)

```mermaid
stateDiagram-v2
    [*] --> BootSequence: "First visit & motion allowed"
    [*] --> AttachedNormal: "Skip / reduced-motion / repeat visit"
    BootSequence --> AttachedNormal: "Esc / Enter / Skip / Timer done"

    state AttachedNormal {
        [*] --> NormalInput
        NormalInput --> PrefixArmed: "Ctrl+B atau klik [^B]"
        PrefixArmed --> NormalInput: "0-5 / n / p / % / double-quote / o / z / c / Esc / tombol lain"
        PrefixArmed --> CommandPalette: "Tekan :"
        PrefixArmed --> HelpOverlay: "Tekan ?"
        NormalInput --> CommandPalette: "Tekan : (di luar input teks)"
        NormalInput --> HelpOverlay: "Tekan ? (di luar input teks)"
        CommandPalette --> NormalInput: "Esc / exit / selesai navigasi"
        HelpOverlay --> NormalInput: "Esc / ? / klik tutup"
    }

    AttachedNormal --> Detached: "Ctrl+B lalu d"
    Detached --> AttachedNormal: "Klik / Enter tmux attach -t hytam"
```

### 2.6 Alur Command Palette (`:`)

```mermaid
flowchart LR
    Open["Input ':' -> Mode CommandPalette"] --> Type["User mengetik command"]
    Type -->|"Tab"| Auto["autocomplete(buffer) -> lengkapi command / window / theme"]
    Type -->|"Panah Atas/Bawah"| Hist["Navigasi command history"]
    Type -->|"Enter"| Tokenize["tokenize(input) -> quote-aware tokens"]
    Tokenize --> Parse["parse_command(tokens) -> enum Command"]
    Parse -->|"Unknown"| ErrOut["Tampil pesan: command not found + saran help"]
    Parse -->|"Valid"| Exec["execute_command(cmd, state) -> Output + Vec CommandEffect"]
    Exec -->|"Navigate"| Route["Router navigate ke /window"]
    Exec -->|"SetTheme"| Theme["Update theme state + cookie + localStorage"]
    Exec -->|"ToggleMatrix"| Matrix["Toggle matrix rain (jika reduced-motion off)"]
    Exec -->|"TextOutput"| Print["Render output di console pane (cowsay, fortune, sudo, rm -rf /)"]
```

---

## 3. Struktur Cargo Workspace

```text
website/
├── Cargo.toml                  # Workspace root + pinned dependencies
├── Cargo.lock
├── rust-toolchain.toml         # Channel stable + target wasm32-unknown-unknown
├── justfile                    # Task runner: dev, check, test, build, docker
├── Dockerfile                  # Multi-stage cargo-chef + cargo-leptos + distroless/alpine
├── .editorconfig
├── .gitignore
├── GEMINI.md
├── README.md
├── LICENSE
├── .github/
│   └── workflows/
│       └── ci.yml              # fmt, clippy, test, cargo-leptos build, audit/deny
├── crates/
│   ├── domain/                 # Pure Rust: models, tmux state machine, command AST/parser
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── lib.rs
│   │       ├── model.rs        # Member, Repo, Meme, ThemeId, WindowId, DataSourceStatus
│   │       ├── tmux.rs         # TmuxState, LayoutNode, Action, reduce(), keymap
│   │       └── command.rs      # Tokenizer, Command enum, parse_command(), autocomplete()
│   ├── content/                # Loader & validator TOML/Markdown (server/build only)
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── lib.rs
│   │       ├── loader.rs       # Load & validate members.toml, memes.toml, repos.toml, *.md
│   │       └── markdown.rs     # pulldown-cmark -> ammonia sanitizer
│   ├── web-app/                # Leptos 0.8 isomorphic UI (ssr + hydrate)
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── lib.rs          # hydrate() entry point
│   │       ├── app.rs          # <Router>, meta tags, theme class wrapper
│   │       ├── state.rs        # Reactive signals bridging domain::TmuxState
│   │       ├── server_fns.rs   # #[server] fns (get_repos, get_doc, random_meme)
│   │       ├── components/
│   │       │   ├── tmux_shell.rs
│   │       │   ├── status_bar.rs
│   │       │   ├── pane_tree.rs
│   │       │   ├── command_palette.rs
│   │       │   ├── boot_overlay.rs
│   │       │   └── help_modal.rs
│   │       └── pages/
│   │           ├── home.rs
│   │           ├── members.rs
│   │           ├── repos.rs
│   │           ├── about.rs
│   │           ├── memes.rs
│   │           └── contribute.rs
│   └── web-server/             # Axum 0.8 host binary
│       ├── Cargo.toml
│       └── src/
│           ├── main.rs         # Tracing init, AppConfig, graceful shutdown
│           ├── config.rs       # AppConfig::from_env()
│           ├── error.rs        # ServerError (thiserror) -> IntoResponse
│           ├── github.rs       # Reqwest GitHub REST & Raw client + rate-limit handler
│           ├── cache.rs        # Moka cache wrapper + stale/local fallback
│           ├── security.rs     # CSP, security headers middleware, rate limiter
│           └── routes.rs       # Leptos SSR handler, /healthz, /sitemap.xml, /robots.txt
├── data/
│   ├── members.toml            # 9 Owner statis (editable tanpa recompile)
│   ├── memes.toml              # Koleksi meme & kategori
│   ├── repos.toml              # Fallback lokal daftar repo org
│   ├── about.md                # Konten halaman about / README fallback
│   ├── contributing.md         # Fallback lokal CONTRIBUTING.md
│   └── security.md             # Fallback lokal SECURITY.md
├── assets/
│   ├── fonts/                  # JetBrains Mono woff2 subset (self-hosted)
│   ├── memes/                  # Aset gambar meme lokal buatan sendiri/placeholder
│   ├── style/
│   │   └── main.css            # Pure CSS + CSS variables 5 tema + responsive + CRT
│   └── robots.txt
└── docs/
    ├── TOOLING.md
    ├── PRD.md
    ├── ARCHITECTURE.md
    ├── DECISIONS.md
    ├── DEPLOYMENT.md           # Fase 8
    └── CONTENT_GUIDE.md        # Fase 8
```

---

## 4. Desain Modul Tmux UI (`crates/domain/src/tmux.rs`)

Logika layout dan state `tmux` dipisah penuh dari DOM/Leptos agar bisa di-unit-test secara sinkron.

### 4.1 Model State
- `WindowId`: enum `Home (0)`, `Members (1)`, `Repos (2)`, `About (3)`, `Memes (4)`, `Contribute (5)`, `Scratchpad (6, easter egg Ctrl+B c)`.
- `PaneId(u16)`: ID unik per pane di dalam window.
- `PaneView`: konten yang dirender dalam pane (`WindowMain(WindowId)`, `MemberDetail(String)`, `CommandOutput`, `Scratchpad`).
- `LayoutNode`: binary tree rekursif untuk split pane:
  - `Leaf(PaneId)`
  - `Split { dir: SplitDir /* Horizontal | Vertical */, ratio: f32, first: Box<LayoutNode>, second: Box<LayoutNode> }`
- `WindowState`: menyimpan `id`, `title`, `root: LayoutNode`, `focused_pane: PaneId`, `zoomed: bool`.
- `InputMode`: `Normal`, `PrefixArmed`, `CommandPalette`, `HelpOverlay`, `Detached`.
- `TmuxState`: menyimpan `session_name: "hytam"`, `windows: Vec<WindowState>`, `active_window: usize`, `mode: InputMode`, `theme: ThemeId`, `crt_enabled: bool`, `boot_dismissed: bool`, `matrix_enabled: bool`.

### 4.2 Pure Reducer & Keymap
- Fungsi inti: `pub fn reduce(&mut self, action: Action) -> Option<Effect>` pada `TmuxState` (lihat `ADR-011` untuk alasan perbedaan dari rancangan awal `Vec<UiEffect>`, prefix tanpa timeout, dan window fixed).
- Contoh `TmuxAction`: `TriggerPrefix`, `SelectWindow(usize)`, `NextWindow`, `PrevWindow`, `SplitPane(SplitDir)`, `FocusNextPane`, `ToggleZoom`, `Detach`, `Reattach`, `NewScratchWindow`, `OpenPalette`, `ToggleHelp`, `CloseOverlay`, `DismissBoot`, `SetTheme(ThemeId)`.
- `UiEffect`: `NavigateRoute(&'static str)`, `PersistTheme(ThemeId)`, `FocusPaletteInput`, `None`.
- Di `web-app`, `window_event_listener(ev::keydown, ...)` memetakan `KeyboardEvent` -> `TmuxAction` **hanya** jika fokus tidak berada pada elemen `<input>`/`<textarea>`/`<select>` (kecuali `Esc` atau `Ctrl+B`), dan mengabaikan event bila `ctrlKey+shift` atau modifier OS lain aktif.
- Di layar mobile (`< 768px`) atau mode tanpa JS: CSS menyembunyikan split pane sekunder dan hanya merender pane aktif + scrollable window bar berisi `<a href>` standar.

---

## 5. Desain Command Parser (`crates/domain/src/command.rs`)

### 5.1 Pipeline Parsing
1. **Tokenizer:** Memecah string input dengan dukungan kutip tunggal/ganda (`cowsay "Rust On TOP!"` -> `["cowsay", "Rust On TOP!"]`).
2. **AST (`enum Command`):**
   ```rust
   pub enum Command {
       Help,
       Ls,
       Cd { target: String },
       Cat { file: String },
       Whoami,
       Neofetch,
       Fortune,
       Cowsay { text: String },
       Sudo { args: Vec<String> },
       RmRfRoot,
       Theme { name: Option<String> },
       Matrix,
       Clear,
       Exit,
   }
   ```
3. **Validator & Autocomplete:**
   - `parse_command(input: &str) -> Result<Command, ParseError>`
   - `autocomplete(prefix: &str, valid_themes: &[&str], valid_windows: &[&str]) -> Vec<String>` — melengkapi nama command maupun argumen (`cd mem` -> `cd members`, `theme gru` -> `theme gruvbox`).
4. **Eksekusi Aman:** `sudo` dan `rm -rf /` adalah varian AST eksplisit yang hanya mengembalikan teks humor statis/efek visual aman—tidak pernah memanggil OS process atau menghapus state permanen.

---

## 6. Caching, Rate Limit GitHub, Error Handling, Config, & Graceful Shutdown

### 6.1 Strategi Caching & Data GitHub
- `AppState` di `web-server` menyimpan dua cache `moka::future::Cache`:
  1. **Repo Cache:** Key `"org_repos"`, TTL **15 menit** (900 detik) + backup `Arc<RwLock<Option<Vec<Repo>>>>` untuk stale fallback.
  2. **Markdown Doc Cache:** Key `DocKind::Contributing | DocKind::Security`, TTL **60 menit** (3600 detik) + backup stale + fallback file lokal (`data/contributing.md`, `data/security.md`).
- **GitHub REST API Client (`reqwest 0.13.5` dengan `rustls`):**
  - Header wajib: `User-Agent: hytam-tech-website/0.1`, `Accept: application/vnd.github+json`.
  - Jika env `GITHUB_TOKEN` tersedia, kirim `Authorization: Bearer <token>` (menaikkan kuota dari 60 -> 5000 req/jam).
  - Timeout request: **5 detik** (`connect_timeout` 2s).
  - Cek header `X-RateLimit-Remaining`: jika `0` atau status `403`/`429`/`5xx`, langsung fallback ke stale cache -> fallback lokal tanpa panic atau blocking.
  - **Anti-SSRF:** URL target di-hardcode/validasi ke host allowlist (`api.github.com` dan `raw.githubusercontent.com`) untuk path di bawah `Hytam-Tech` saja; tidak pernah menerima URL bebas dari query user.

### 6.2 Error Handling & Config
- **Errors:** `crates/domain` dan `crates/content` memakai `thiserror 2.0` untuk typed error; `crates/web-server` memetakan `ServerError` ke HTTP status yang aman (tanpa bocor stacktrace ke user), dan `main.rs` memakai `anyhow 1.0` untuk bootstrap.
- **Config (`AppConfig::from_env()`):** Dibaca via `std::env` saat startup (tanpa crate `config`/`envy` tambahan):
  - `HYTAM_HOST` (default `0.0.0.0`)
  - `HYTAM_PORT` (default `3000`)
  - `HYTAM_DATA_DIR` (default `data`)
  - `GITHUB_TOKEN` (opsional)
  - `HYTAM_REPO_CACHE_TTL_SECS` (default `900`)
  - `HYTAM_BASE_URL` (default `https://hytam.tech` untuk canonical/sitemap)
  - `RUST_LOG` (default `web_server=info,tower_http=info`)

### 6.3 Graceful Shutdown
- Axum `axum::serve(listener, app).with_graceful_shutdown(shutdown_signal())` mendengarkan `tokio::signal::ctrl_c()` dan (pada Unix/Linux container) `SIGTERM`, sehingga request in-flight selesai bersih saat container restart/deploy.

---

## 7. Keamanan & Threat Model Ringkas

| Ancaman | Vektor | Mitigasi |
|---|---|---|
| **Stored/Reflected XSS via Markdown** | `CONTRIBUTING.md` / `SECURITY.md` atau `about.md` disisipi `<script>` / `onerror=` | Parse dengan `pulldown-cmark` lalu sanitasi ketat dengan `ammonia::clean()` di server sebelum HTML dirender |
| **SSRF (Server-Side Request Forgery)** | Endpoint mem-fetch URL eksternal dari input user | Tidak ada endpoint proxy URL bebas; client `reqwest` hanya mengakses konstanta URL org `Hytam-Tech` di `api.github.com` & `raw.githubusercontent.com` |
| **Abuse / Scraping / DoS Ringan** | Request burst ke `/repos`, `/contribute`, atau server functions | Rate limiting per-IP menggunakan `tower_governor` + cache `moka` mencegah request eksternal berulang |
| **Script Injection & Clickjacking** | Inline script liar atau embed iframe pihak ketiga | Security headers via `tower-http::set_header`: `X-Frame-Options: DENY`, `X-Content-Type-Options: nosniff`, `Referrer-Policy: strict-origin-when-cross-origin`, `Permissions-Policy` ketat |
| **Content Security Policy (CSP)** | Mengizinkan WASM Leptos tetap aman | `default-src 'self'; script-src 'self' 'wasm-unsafe-eval'; style-src 'self'; img-src 'self' https://github.com https://avatars.githubusercontent.com data:; font-src 'self'; connect-src 'self'; object-src 'none'; base-uri 'self'; frame-ancestors 'none'` *(Catatan: jika Leptos `HydrationScripts` menyisipkan inline bootstrap kecil, gunakan `nonce` per-request atau verifikasi di Fase 1/7 agar tanpa `unsafe-inline`)* |
| **Supply Chain Dependency** | Crate rentan atau lisensi tidak sesuai | `cargo audit` & `cargo deny` dijalankan otomatis di GitHub Actions CI |

---

## 8. Pinned Dependency Matrix (Terverifikasi `crates.io`, 2026-11-30)

| Crate | Versi Pin | Dipakai Di | Catatan Kompatibilitas |
|---|---|---|---|
| `leptos` | `0.8.23` | `web-app`, `web-server` | MSRV `1.88.0+`, fitur `ssr` / `hydrate` terpisah ketat |
| `leptos_axum` | `0.8.10` | `web-server` | Menentukan batas atas `axum ^0.8`, `tower ^0.5`, `tower-http ^0.6` |
| `leptos_router` | `0.8.17` | `web-app` | Routing SSR + client |
| `leptos_meta` | `0.8.7` | `web-app` | Dynamic `<Title>`, `<Meta>`, OG tags |
| `axum` | `0.8.9` | `web-server` | HTTP server & router |
| `tokio` | `1.54.1` | `web-server` | `features = ["rt-multi-thread", "macros", "signal", "net"]` |
| `tower` | `0.5.3` | `web-server` | Service layer |
| `tower-http` | `0.6.11` | `web-server` | **Wajib `0.6.x`** (bukan `0.7.1`) agar cocok dengan `leptos_axum 0.8.10` |
| `tower_governor` | `0.8.0` | `web-server` | Rate limiter dengan fitur `axum` |
| `reqwest` | `0.13.5` | `web-server` | `default-features = false, features = ["json", "rustls", "gzip"]` |
| `moka` | `0.12.16` | `web-server` | `features = ["future"]` in-memory TTL cache |
| `serde` / `serde_json` | `1.0.229` / `1.0.154` | semua crate | `features = ["derive"]` |
| `toml` | `1.2.3` | `content` | Parser `data/*.toml` |
| `pulldown-cmark` | `0.13.6` | `content` | Markdown -> HTML |
| `ammonia` | `4.2.5` | `content` | HTML XSS sanitizer |
| `jiff` | `1.0.3` | `domain`, `web-server` | Pengganti `chrono` (yang berstatus unmaintained) |
| `tracing` / `tracing-subscriber` | `0.1.44` / `0.3.23` | `web-server` | Structured logging |
| `thiserror` / `anyhow` | `2.0.21` / `1.0.105` | `domain`, `content`, `web-server` | Typed errors + binary startup |
| `wasm-bindgen` / `web-sys` | `0.2.130` / `0.3.107` | `web-app` (hydrate) | Browser interop minimal |
| `console_error_panic_hook` | `0.1.7` | `web-app` (hydrate) | Panic log di browser console |
| `insta` | `1.49.0` | dev-dependencies | Snapshot testing render & output command |

---

## 9. Trade-off & Alternatif yang Ditolak

Ringkasan keputusan arsitektur (detail lengkap ada di `docs/DECISIONS.md`):
- **Leptos 0.8 vs Dioxus vs Askama+HTMX:** Dipilih **Leptos 0.8** sesuai preferensi default user dan kebutuhan UX `tmux` interaktif (split tree, keybinding, command palette autocomplete) dalam satu bahasa Rust penuh dengan SSR asli.
- **Direct GitHub Avatar URL vs Server Image Proxy:** Dipilih direct URL `https://github.com/<user>.png?size=128` dengan `onerror` fallback ke inisial ASCII/SVG lokal agar hemat bandwidth server dan nol risiko SSRF proxy gambar.
- **No Database:** File `TOML`/`Markdown` cukup untuk 9 member & kurasi meme/repo fallback, mudah di-PR lewat GitHub tanpa infra DB.
