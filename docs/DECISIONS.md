# Architecture Decision Records (`docs/DECISIONS.md`)

Catatan singkat keputusan arsitektur (format ADR) untuk proyek website **Hytam Tech**.

---

## ADR-001: Pilihan Stack Frontend — Leptos 0.8 + Axum 0.8 (SSR + Hydration)
- **Status:** Accepted
- **Konteks:** Website harus tampil sebagai sesi `tmux` interaktif (split pane tree, prefix `Ctrl+B`, command palette autocomplete/history), ditulis full Rust, namun tetap SSR, SEO-friendly, dan berfungsi tanpa JS penuh.
- **Keputusan:** Gunakan **Leptos `0.8.23`** + **`leptos_axum 0.8.10`** + **`axum 0.8.9`** melalui `cargo-leptos 0.3.12`.
- **Alternatif yang Ditolak:**
  - *Axum + Askama + HTMX*: Bundle JS kecil, tetapi tree split pane & command palette offline/client keymap akan memaksa menulis cukup banyak JS vanilla.
  - *Dioxus Fullstack*: Ekosistem `cargo-leptos` + `leptos_axum` lebih matang untuk pola Axum middleware & SSR route konvensional.
- **Konsekuensi:** Perlu `wasm32-unknown-unknown` + `cargo-leptos`, serta disiplin menjaga ukuran WASM tetap kecil (`opt-level = "z"`, hindari crate berat di `web-app`).

---

## ADR-002: Rust Edition 2024 & Toolchain Pinning
- **Status:** Accepted
- **Konteks:** Toolchain lokal sudah `rustc 1.100.0` dan `leptos 0.8.23` mensyaratkan MSRV `1.88.0+`. Edition `2024` sudah stabil sejak Rust `1.85.0`.
- **Keputusan:** Gunakan `edition = "2024"` di seluruh workspace dan sediakan `rust-toolchain.toml` (`channel = "stable"`, `targets = ["wasm32-unknown-unknown"]`).
- **Konsekuensi:** Kontributor/CI otomatis mendapatkan target WASM yang konsisten.

---

## ADR-003: Pin `tower-http` ke `0.6.11` (Bukan `0.7.1`)
- **Status:** Accepted
- **Konteks:** Di crates.io versi terbaru `tower-http` adalah `0.7.1`, namun `leptos_axum 0.8.10` secara eksplisit bergantung pada `tower-http ^0.6`.
- **Keputusan:** Pin `tower-http = "0.6.11"` agar seluruh middleware Axum dan `leptos_axum` berbagi satu versi crate tanpa konflik tipe atau duplikasi tree di `Cargo.lock`.
- **Konsekuensi:** Upgrade ke `0.7.x` ditunda sampai `leptos_axum` merilis dukungan resmi.

---

## ADR-004: Gunakan `jiff 1.0.3` Sebagai Pengganti `chrono`
- **Status:** Accepted
- **Konteks:** Hasil verifikasi crates.io & RustSec menunjukkan `chrono` berstatus unmaintained/soft-deprecated, sementara proyek butuh parsing timestamp GitHub ISO-8601 dan formatting tanggal/jam ringan.
- **Keputusan:** Gunakan **`jiff 1.0.3`** di server/domain. Untuk jam live di client WASM tetap gunakan API ringan browser agar WASM tidak membengkak oleh data timezone.
- **Konsekuensi:** Aman dari temuan `cargo audit` dan lebih modern.

---

## ADR-005: Konfigurasi Environment via `std::env` (`AppConfig::from_env()`)
- **Status:** Accepted
- **Konteks:** Config aplikasi hanya berupa ~6 variabel environment (`HYTAM_HOST`, `HYTAM_PORT`, `HYTAM_DATA_DIR`, `GITHUB_TOKEN`, `HYTAM_REPO_CACHE_TTL_SECS`, `HYTAM_BASE_URL`).
- **Keputusan:** Implementasikan `AppConfig::from_env()` langsung dengan `std::env` alih-alih menambah crate `config` atau `envy`.
- **Konsekuensi:** Dependency tree lebih ramping, compile lebih cepat, dan zero boilerplate (selaras prinsip Ponytail).

---

## ADR-006: Static TOML/Markdown Tanpa Database + `moka` Cache
- **Status:** Accepted
- **Konteks:** Data member (9 Owner dengan membership private) dan meme dikelola langsung di repo oleh member. Data repo & `.github` docs datang dari GitHub API.
- **Keputusan:** Tidak menggunakan SQLite/Postgres di MVP; pakai `data/*.toml` + `data/*.md` dan `moka 0.12.16` untuk cache in-memory GitHub API (TTL 15m/60m) plus fallback lokal.
- **Konsekuensi:** Deploy cukup 1 binary + folder `data/` & `site/`, zero migrasi DB, PR review langsung terlihat di GitHub.

---

## ADR-007: Persistensi Tema via Cookie + CSS Variables + `localStorage`
- **Status:** Accepted
- **Konteks:** Jika tema hanya disimpan di `localStorage`, SSR tidak tahu tema pilihan user sehingga terjadi flash warna (FOUC) sebelum WASM hydrate.
- **Keputusan:** Simpan pilihan tema (`tokyo-night`, `gruvbox`, `catppuccin`, `dracula`, `solarized`) di cookie `hytam_theme` (dibaca Axum/Leptos saat SSR untuk menyematkan class tema di `<html>`) sekaligus disinkronkan ke `localStorage`.
- **Konsekuensi:** Zero-FOUC saat refresh/navigasi SSR, tetap ringan tanpa JS.

---

## ADR-008: Avatar Member Direct GitHub URL + Fallback Inisial ASCII/SVG
- **Status:** Accepted
- **Konteks:** Avatar member berada di `https://github.com/<username>.png`. Mem-proxy gambar lewat server Axum menambah beban bandwidth, kompleksitas cache disk, dan permukaan risiko SSRF.
- **Keputusan:** Render `<img src="https://github.com/<username>.png?size=128" loading="lazy" ...>` langsung dengan allowlist `img-src` di CSP, plus fallback otomatis ke avatar inisial ASCII/monogram bila gagal dimuat.
- **Konsekuensi:** Server tetap stateless dan cepat; perlu izin `https://github.com` dan `https://avatars.githubusercontent.com` di CSP `img-src`.

---

## ADR-009: Lisensi Proyek — Dual `MIT OR Apache-2.0`
- **Status:** Accepted
- **Konteks:** Belum ada file `LICENSE` di repo. Ekosistem Rust standar (termasuk `crates.io` dan `cargo-deny`) umumnya memakai dual-license `MIT OR Apache-2.0` (atau `MIT` saja untuk website org).
- **Keputusan:** Mengusulkan **Dual `MIT OR Apache-2.0`**, dan menanyakan preferensi final ke user saat review Fase 0 sebelum membuat file `LICENSE` di Fase 1.
- **Konsekuensi:** Kompatibel penuh dengan seluruh ekosistem Rust.

---

## ADR-010: Mitigasi Konflik Shortcut Browser (`Ctrl+B`)
- **Status:** Accepted
- **Konteks:** Pada beberapa browser (seperti Firefox/Edge tertentu atau mobile tanpa keyboard fisik), `Ctrl+B` bisa memicu bookmark sidebar atau tidak tersedia di layar sentuh.
- **Keputusan:** Tangkap `Ctrl+B` dengan `preventDefault()` saat fokus tidak di input form, **dan** sediakan tombol klik/tap `[ ^B ]` serta `[:]` di status bar bawah agar fitur prefix `tmux` tetap 100% bisa diakses lewat mouse/touch/screen reader.
- **Konsekuensi:** Tidak ada fungsi `tmux` yang terkunci hanya di keyboard desktop.

---

## ADR-011: Perilaku Engine Tmux di Fase 2
- **Status:** Accepted
- **Konteks:** `docs/ARCHITECTURE.md` menggambar prefix timeout 1500 ms, `reduce` yang mengembalikan `Vec<UiEffect>`, dan window `6:ngopi` untuk `Ctrl+B c`. Saat implementasi ketiganya disederhanakan.
- **Keputusan:**
  1. **Tanpa timeout prefix.** Tmux asli juga menunggu tanpa batas; `Esc` atau tombol tak dikenal membatalkan. Menghindari timer di WASM dan state yang berubah sendiri.
  2. **`reduce` mengembalikan `Option<Effect>`** (`Navigate` atau `Notice`), karena tiap action menghasilkan paling banyak satu efek.
  3. **`Ctrl+B c` hanya menampilkan notice** (easter egg). Window tetap 6 dan fixed, sehingga setiap window selalu punya URL SSR nyata.
  4. **URL adalah sumber kebenaran window aktif.** Link klik dan tombol back masuk lewat `Action::SyncRoute`; `Ctrl+B 0-5/n/p` memanggil `navigate`.
  5. **Split selalu 50/50 dan maksimal 6 pane per window** (`MAX_PANES`); resize ditunda sampai diminta.
  6. **Tombol `Shift`/`Control`/`Alt`/`Meta` diabaikan saat prefix aktif**, kalau tidak `Ctrl+B %` akan batal begitu `Shift` ditekan.
  7. **Hint prefix berupa tombol klik** agar split/zoom/detach bisa dipakai di layar sentuh tanpa keyboard.
- **Konsekuensi:** Layout pane hanya hidup di memori client dan reset saat reload. Mengubah layout me-remount halaman di pane utama (state lokal halaman, misalnya filter Fase 3, ikut hilang).

---

## ADR-012: Tema Default Hitam Pekat (`hytam`)
- **Status:** Accepted
- **Konteks:** User meminta tampilan default yang hitam pekat (`dark hitam`), sementara PRD sebelumnya menetapkan `tokyo-night` sebagai default.
- **Keputusan:** Tambah varian `ThemeId::Hytam` (`theme-hytam`, `#050507` / `#0a0a0d`) sebagai default baru, dan tetap pertahankan ke-5 tema klasik (`tokyo-night`, `gruvbox`, `catppuccin`, `dracula`, `solarized`) untuk theme switcher di Fase 5.
- **Konsekuensi:** Kontras tetap memenuhi WCAG AA; `ThemeId::ALL` kini berisi 6 tema.
