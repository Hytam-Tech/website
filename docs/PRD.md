# Product Requirements Document (PRD) — Website Hytam Tech

**Organisasi:** Hytam Tech (`github.com/Hytam-Tech`)  
**Tagline:** `"Rust On TOP!"`  
**Status:** Draft Fase 0 (Menunggu konfirmasi sebelum Fase 1)  
**Bahasa UI Default:** Bahasa Indonesia santai + istilah teknis English (siap EN opsional)

---

## 1. Latar Belakang

Hytam Tech adalah organisasi GitHub (`github.com/Hytam-Tech`) berisi 9 developer Rust dengan role Owner (membership private) dan kultur santai, humoris, self-roast, dan penuh meme coding Indonesia (avatar org: meme `"WHEN YAH JAGO NGODING"`). Saat ini repositori publik yang aktif adalah `.github` (berisi `profile/README.md`, `CONTRIBUTING.md`, `SECURITY.md`) dan `website`.

Website resmi Hytam Tech dirancang bukan sebagai landing page korporat generik, melainkan **sesi `tmux` terminal Linux interaktif yang ditulis full Rust**. Pengunjung seolah sedang `ssh` ke markas Hytam Tech (`hytam-hq`): bisa pindah window (`0:home`, `1:members`, `2:repos`, `3:about`, `4:memes`, `5:contribute`), split pane, buka command palette `:`, lihat daftar member bak `htop`, membaca repo dari GitHub API, sekaligus tertawa melihat log meme developer lokal—tetap cepat, aksesibel, ramah SEO, dan bisa dipakai dengan mouse maupun tanpa JavaScript penuh.

---

## 2. Goals & Non-Goals

### Goals
1. Menghadirkan identitas resmi Hytam Tech yang autentik, full Rust (SSR + WASM hydration), ringan, dan berkarakter `tmux`.
2. Menampilkan seluruh 9 member secara akurat dari `data/members.toml` (karena membership org private) dengan format interaktif ala `htop` + detail `cat profile.txt` / `neofetch`.
3. Menampilkan repositori publik `Hytam-Tech` secara dinamis dari GitHub REST API dengan server-side cache, rate-limit protection, dan fallback lokal `data/repos.toml`.
4. Mengambil dan merender `CONTRIBUTING.md` serta `SECURITY.md` dari `Hytam-Tech/.github` secara aman (sanitasi XSS + fallback lokal).
5. Menjaga UX tetap inklusif: navigasi mouse/tap, URL nyata per halaman, `prefers-reduced-motion`, WCAG AA, dan fallback SSR jika WASM/JS gagal atau dimatikan.
6. Memudahkan penambahan konten (member, meme, repo fallback) cukup lewat edit file TOML/Markdown tanpa mengubah kode Rust.

### Non-Goals
1. **Bukan real SSH / remote shell execution** — tidak ada PTY, WebSocket ke shell OS, atau eksekusi command server sungguhan.
2. **Tidak ada database di MVP** — seluruh data kurasi disimpan di file statis `data/*.toml` dan `data/*.md`.
3. **Tidak ada sistem login / auth / admin dashboard** di MVP.
4. **Tidak ada hotlink gambar meme berhak cipta** — aset meme hanya teks/ASCII atau file lokal milik sendiri di `assets/memes/`.
5. **Tidak mengejar animasi berat/3D/WebGL** yang mengorbankan LCP atau ukuran bundle WASM.

---

## 3. Persona

| Persona | Profil Singkat | Kebutuhan Utama |
|---|---|---|
| **1. Pengunjung Umum (Dev Indonesia)** | Developer muda yang datang dari GitHub/sosmed, suka humor ngoding & terminal | Eksplorasi cepat tanpa bingung, hiburan meme/command palette, tahu siapa di balik Hytam Tech |
| **2. Calon Kontributor** | Engineer Rust yang mau ikut PR atau lapor bug/kerentanan | Akses jelas ke daftar repo, `CONTRIBUTING.md`, `SECURITY.md`, dan link GitHub Issues/Security Advisory |
| **3. Recruiter / Technical Partner** | Pencari talenta atau kolaborator proyek Rust | Bukti kualitas engineering (SSR Rust, aksesibilitas, kejelasan profil member, tech stack, link GitHub) |
| **4. Member Internal Hytam Tech (9 Owners)** | Salah satu dari 9 owner yang ingin update bio, status joke, atau nambah meme | Edit `data/members.toml` / `data/memes.toml` dalam < 2 menit tanpa sentuh kode Rust |

---

## 4. User Stories & Acceptance Criteria

### Persona 1: Pengunjung Umum
- **US-01:** Sebagai pengunjung baru, saya ingin melihat boot sequence bertema Rust yang lucu tapi bisa langsung di-skip agar tidak membuang waktu.
  - *AC:* Boot overlay tampil maksimal ~2.5 detik di kunjungan pertama sesi; menekan `Esc`, `Enter`, atau tombol `[SKIP]` langsung menutup overlay; jika `prefers-reduced-motion: reduce` aktif, boot sequence dilewati otomatis.
- **US-02:** Sebagai penggemar terminal, saya ingin memakai shortcut `Ctrl+B` ala `tmux` dan command palette `:` (`help`, `neofetch`, `fortune`, `rm -rf /`) agar terasa seperti di Linux sungguhan.
  - *AC:* `Ctrl+B` diikuti `0-5`, `n`, `p`, `%`, `"`, `o`, `z`, `d`, `c`, `:`, `?` berfungsi sesuai spesifikasi; di command palette, `Tab` melakukan autocomplete dan panah atas/bawah menelusuri history.

### Persona 2: Calon Kontributor
- **US-03:** Sebagai calon kontributor, saya ingin membuka `/contribute` dan `/security` untuk membaca panduan PR dan pelaporan vulnerability tanpa harus mencari repo `.github`.
  - *AC:* Konten `CONTRIBUTING.md` dan `SECURITY.md` ter-render sebagai HTML bersih (disanitasi), memiliki link langsung ke `github.com/Hytam-Tech` issues & private vulnerability reporting, dan tetap terbaca meski GitHub raw API sedang limit/down (via fallback lokal).
- **US-04:** Sebagai calon kontributor, saya ingin melihat daftar repo publik organisasi beserta bahasa pemrograman, star, dan update terakhirnya.
  - *AC:* `/repos` menampilkan `.github`, `website`, dan repo publik lain secara real-time (cached TTL), atau fallback dari `data/repos.toml` dengan indikator status cache/offline yang jelas.

### Persona 3: Recruiter / Technical Partner
- **US-05:** Sebagai recruiter, saya ingin melihat profil ke-9 member, stack teknis mereka, dan link GitHub langsung menggunakan klik mouse di browser HP maupun desktop.
  - *AC:* Semua window dapat diakses dengan klik tab di status bar bawah atau URL langsung (`/members`, `/members/luciaans`); di layar mobile (`< 768px`) layout otomatis menyusut menjadi single-pane yang nyaman dibaca.

### Persona 4: Member Internal
- **US-06:** Sebagai member Hytam Tech, saya ingin menambah meme baru atau mengubah `status_joke` profil saya hanya dengan mengedit file TOML.
  - *AC:* Perubahan pada `data/members.toml` atau `data/memes.toml` otomatis terbaca server (dan divalidasi unit test schema) tanpa mengubah kode di `crates/`.

---

## 5. Functional Requirements (`FR-xx`)

### `FR-01`: Landing Boot Sequence
- Menampilkan log palsu bergaya `systemd`/`dmesg` yang humoris (contoh: `[  OK  ] Started Borrow Checker.`, `[FAILED] Motivasi ngoding (retrying...)`, `[  OK  ] Reached target Rust On TOP!.`) + ASCII art `"HYTAM"` + tagline `"Rust On TOP!"`.
- Dapat di-skip kapan saja dengan tombol `Skip`, tombol `Esc`, atau `Enter`.
- Status "sudah boot" disimpan di `sessionStorage` (tidak mengganggu navigasi antar URL) dan dilewati otomatis bila `prefers-reduced-motion: reduce`.

### `FR-02`: Layout Tmux & Status Bar Autentik
- Border menggunakan karakter box-drawing (`─│┌┐└┘`) atau styling crisp terminal border dengan highlight berbeda pada pane aktif.
- Status bar bawah menampilkan: nama session `[hytam]`, daftar window bernomor (`0:home`, `1:members`, `2:repos`, `3:about`, `4:memes`, `5:contribute`), indikator prefix aktif (`^B` menyala), hostname fiktif `hytam-hq`, jam real-time (terupdate di client, fallback UTC/WIB di SSR), dan indikator `rust 🦀`.
- Prompt terminal bergaya `guest@hytam:~$` atau `<selected_member>@hytam:~$` saat sedang membuka detail member.

### `FR-03`: Prefix Key `Ctrl+B` & Keybindings
- Mendukung urutan prefix `Ctrl+B` (atau tombol virtual `[ ^B ]` di status bar untuk mobile/browser yang bentrok shortcut) diikuti:
  - `0`–`5`: pindah ke window bernomor
  - `n` / `p`: window berikutnya / sebelumnya
  - `%`: split pane aktif secara vertikal
  - `"`: split pane aktif secara horizontal
  - `o`: pindah fokus antar pane
  - `z`: toggle zoom pane aktif (fullscreen dalam area workspace)
  - `d`: detach session (animasi `[detached (from session hytam)]` + tombol `tmux attach -t hytam`)
  - `c`: new window easter egg (`6:ngopi` / scratchpad sementara)
  - `:`: buka command palette prompt
  - `?`: buka modal/pane bantuan daftar keybinding

### `FR-04`: Progressive Enhancement & Real URL Routing
- Setiap window memiliki URL SSR nyata dan link `<a href>`:
  - `/` -> `0:home`
  - `/members` (dan `/members/:github`) -> `1:members`
  - `/repos` -> `2:repos`
  - `/about` -> `3:about`
  - `/memes` -> `4:memes`
  - `/contribute` -> `5:contribute`
  - `/security` -> sub-view / section Security Policy (dapat diakses langsung via URL dan dari window `5:contribute`)
- Tanpa JavaScript/WASM aktif, seluruh konten halaman, navigasi window, detail member, dan filter/sort query params dasar tetap berfungsi via SSR HTTP GET.

### `FR-05`: Window MEMBERS (`/members`)
- Sumber data statis dari `data/members.toml` (karena membership org private) berisi tepat 9 Owner:
  1. `Adibayuluthfiansyah` — Adibayu Luthfiansyah Setyawan
  2. `aw4e` — awe
  3. `aydinsak` — aydin shidqi
  4. `dasbasic` — orangmalesbelajarngoding
  5. `Dawnistrator` — Dawn
  6. `Faarrel` — Faarrel
  7. `luciaans` — Lucians K.
  8. `NoviHe` — Novi Herlambang
  9. `ScaredChallenger` — Chandra Adi
- Field `data/members.toml`: `display_name`, `github`, `role`, `bio_one_liner_meme` (ditandai `TODO(edit-me)` untuk placeholder awal), `stack[]`, `status_joke` (`TODO(edit-me)`), `links{}` (`github`, opsional `website`/`x`/`linkedin`).
- Tampilan utama: tabel proses ala `htop` / `ps aux` dengan kolom `PID`, `USER`, `CPU%` (angka humoris), `MEM%`, `COMMAND` (stack/bio singkat).
- Fitur interaktif: filter ala `grep` (input teks + query param `?q=`), sort ala `sort -k` (PID, USER, CPU%, MEM%), pilih baris dengan klik atau `Enter` untuk membuka pane detail `cat profile.txt`.
- Pane detail menampilkan: avatar dari `https://github.com/<username>.png?size=128` dengan fallback inisial ASCII jika gambar gagal load, `stack`, `status_joke`, link GitHub/sosmed, serta tombol toggle mode **`neofetch`** per member.

### `FR-06`: Window REPOS (`/repos`)
- Mengambil daftar repo publik dari GitHub REST API (`https://api.github.com/orgs/Hytam-Tech/repos?sort=updated&per_page=50`).
- Tampil dalam gaya `git log --oneline` / `tree` dengan informasi: nama repo, deskripsi, bahasa utama, jumlah star (`★`), waktu update terakhir, dan link ke GitHub.
- Menggunakan server-side cache (`moka`) dengan TTL (default 15 menit), opsional header `Authorization: Bearer <GITHUB_TOKEN>` dari env, menghormati rate limit (`X-RateLimit-Remaining`), dan fallback otomatis ke `data/repos.toml` bila GitHub API gagal/timeout/rate-limited.

### `FR-07`: Window ABOUT (`/about`)
- Menampilkan visi/misi Hytam Tech, sejarah singkat (placeholder `TODO(edit-me)`), alasan memilih Rust (`"Rust On TOP!"`), avatar/badge org, serta tampilan `cat README.md` dari `data/about.md` / `Hytam-Tech/.github`.

### `FR-08`: Window MEMES (`/memes`)
- Galeri/stream meme ala terminal log (`tail -f /var/log/meme.log`).
- Sumber data: `data/memes.toml` + aset lokal buatan sendiri/placeholder di `assets/memes/` (dilarang hotlink gambar berhak cipta).
- Kategori minimum: `borrow-checker`, `jago-ngoding`, `males-ngoding`, `compile-error`, `works-on-my-machine`, `jomok-coding` (humor receh/self-roast Indonesia yang aman, non-SARA, dan sopan).
- Filter kategori dan tombol **"Random Meme"** (`fortune | cowsay` ASCII box).

### `FR-09`: Window CONTRIBUTE & SECURITY (`/contribute`, `/security`)
- Fetch raw `CONTRIBUTING.md` dan `SECURITY.md` dari `https://raw.githubusercontent.com/Hytam-Tech/.github/main/...` (di-cache TTL 60 menit) dengan fallback lokal di `data/contributing.md` dan `data/security.md`.
- Markdown dirender ke HTML di server (`pulldown-cmark`) dan disanitasi ketat (`ammonia`) sebelum dikirim ke client.
- Menyediakan tombol/link cepat ke halaman buat Issue baru di repo `website` dan tautan ke GitHub Private Vulnerability Reporting.

### `FR-10`: Command Palette (`:`)
- Terbuka dengan menekan `:` (saat tidak fokus di input lain) atau klik ikon `[:cmd]` di status bar.
- Command yang wajib didukung:
  - `help`: daftar seluruh command
  - `ls`: daftar window & file virtual
  - `cd <window>`: navigasi ke window (`home`, `members`, `repos`, `about`, `memes`, `contribute`, `security`, atau nomor `0-5`)
  - `cat <file>`: tampilkan isi virtual file (`README.md`, `CONTRIBUTING.md`, `SECURITY.md`, `profile.txt`)
  - `whoami`: info pengunjung & session fiktif lucu
  - `neofetch`: ringkasan info sistem Hytam Tech (`OS: HytamOS Rust Edition`, `Shell: tmux-rs`, dll)
  - `fortune`: quote/meme acak dari `data/memes.toml`
  - `cowsay <teks>`: ASCII Ferris/cow dengan balon teks
  - `sudo <apapun>`: respons lucu ala `This incident will be reported to Hytam Owners`
  - `rm -rf /`: easter egg aman (simulasi lucu lalu pulih, tanpa merusak state permanen)
  - `theme <name>`: ganti tema (`tokyo-night`, `gruvbox`, `catppuccin`, `dracula`, `solarized`)
  - `matrix`: toggle efek rain karakter `0/1/🦀` (dimatikan jika `prefers-reduced-motion`)
  - `clear`: bersihkan output console command palette
  - `exit`: tutup command palette / detach ringan
- Mendukung `Tab` untuk autocomplete nama command & argumen, serta panah `↑`/`↓` untuk command history.

### `FR-11`: Theme Engine & Visual Customization
- 5 tema bawaan berbasis CSS Variables:
  1. `tokyo-night` (default)
  2. `gruvbox`
  3. `catppuccin`
  4. `dracula`
  5. `solarized`
- Pilihan tema dan toggle efek CRT/scanline tipis disimpan di cookie (dibaca saat SSR agar bebas FOUC) dan disinkronkan dengan `localStorage`.

### `FR-12`: Siap i18n & Penandaan Placeholder
- Copy utama menggunakan Bahasa Indonesia santai + istilah teknis English, dengan struktur dictionary teks agar mudah ditambah terjemahan EN di v1.
- Seluruh copy placeholder (sejarah org, bio member, status joke, meme contoh) diberi komentar/marker `TODO(edit-me)` agar mudah di-grep sebelum launch.

---

## 6. Non-Functional Requirements (`NFR-xx`)

| ID | Kategori | Requirement Terukur |
|---|---|---|
| `NFR-01` | **Performa** | LCP < 2.0 detik (simulasi 4G), WASM bundle terkompresi (gzip/br) diusahakan < 250 KB, font monospace (JetBrains Mono / Fira Code) self-hosted format `.woff2` dengan `font-display: swap` |
| `NFR-02` | **Aksesibilitas** | Kontras warna semua 5 tema memenuhi WCAG 2.2 AA (>= 4.5:1 teks normal); navigasi keyboard 100% (`Tab`, `Enter`, `Esc`, panah); `prefers-reduced-motion` mematikan animasi boot/matrix/scanline; semantic HTML + `aria-label` + `aria-live="polite"` |
| `NFR-03` | **SEO** | SSR penuh pada semua route utama, dynamic `<title>`, `<meta description>`, OpenGraph/Twitter meta tags, `/sitemap.xml`, dan `/robots.txt` |
| `NFR-04` | **Keamanan** | Strict Content-Security-Policy (tanpa `unsafe-inline` script), `X-Content-Type-Options: nosniff`, `X-Frame-Options: DENY`, `Referrer-Policy`, `Permissions-Policy`, rate limiting API/route via `tower_governor`, sanitasi HTML Markdown via `ammonia`, allowlist host untuk fetch eksternal (anti-SSRF) |
| `NFR-05` | **Responsif** | Di viewport `< 768px`, multi-pane menyusut menjadi 1 pane aktif, window bar bisa di-scroll horizontal, tersedia tombol virtual `^B` dan `[:]` |
| `NFR-06` | **Observability** | Structured logging via `tracing` + `tracing-subscriber` (env `RUST_LOG`), endpoint `GET /healthz` mengembalikan JSON status server + status cache |
| `NFR-07` | **Kualitas Kode & Maintainability** | Lolos `cargo fmt --all -- --check`, `cargo clippy --all-targets -- -D warnings`, dan `cargo test` di setiap PR/fase; konten member & meme murni dari file TOML |
| `NFR-08` | **Kepatuhan Konten** | Humor self-roast aman, bebas SARA, bebas serangan personal kasar, dan bebas pelanggaran hak cipta gambar |

---

## 7. Metrik Sukses (MVP Release Gate)

- **Technical Gate:** `cargo fmt --check`, `cargo clippy -- -D warnings`, `cargo test` 100% pass; Docker build & run lokal sukses.
- **Lighthouse Desktop Score:** Performance >= 90, Accessibility >= 90, Best Practices >= 90, SEO >= 90.
- **Content Completeness:** Seluruh 9 member tampil akurat; fallback repo & docs bekerja saat koneksi internet dimatikan.
- **Authoring Ergonomics:** Penambahan 1 member atau 1 meme baru cukup edit 1 blok di `data/members.toml` / `data/memes.toml` tanpa menyentuh Rust code.

---

## 8. Risiko & Mitigasi

| Risiko | Dampak | Mitigasi |
|---|---|---|
| Ukuran WASM Leptos membengkak | LCP melambat di jaringan lambat | SSR HTML langsung tampil instan (`NFR-01`); pakai `opt-level = "z"`, `lto = true`, `wasm-opt`, kompresi Brotli/Gzip via `tower-http`, hindari crate berat di `web-app` |
| GitHub REST API terkena rate limit (60 req/jam unauth) | Window Repos / Contribute gagal load | Cache `moka` server-side (15m/60m), dukung `GITHUB_TOKEN` opsional, fallback otomatis ke `data/repos.toml` & `data/*.md` |
| Shortcut `Ctrl+B` bentrok dengan browser/screen reader | User tidak bisa buka prefix tmux | Tangkap `Ctrl+B` hanya saat fokus di workspace + sediakan tombol UI `[ ^B ]` di status bar dan command palette `[:]` |
| Hydration mismatch antara SSR dan WASM client | Error runtime / UI flicker | Tema dibaca dari cookie saat SSR, jam live di-update di `on_mount`, state tmux awal deterministik dari URL |
| XSS dari Markdown `CONTRIBUTING.md` / `SECURITY.md` | Eksekusi script berbahaya di browser | Render di server lalu wajib sanitasi lewat `ammonia::clean` + proteksi CSP ketat |
| Ketidakcocokan versi `leptos_axum` vs `tower-http` | Gagal compile / duplicate crate | Pin `tower-http` ke `0.6.11` sesuai constraint `leptos_axum 0.8.10` (`tower-http ^0.6`) |

---

## 9. Roadmap Fase

| Fase | Ruang Lingkup | Status |
|---|---|---|
| **Fase 0 (Saat ini)** | Inventarisasi tooling, riset versi crate, `PRD.md`, `ARCHITECTURE.md`, `DECISIONS.md`, `GEMINI.md` | In Progress |
| **Fase 1** | Scaffold Cargo workspace (`domain`, `content`, `web-app`, `web-server`), CI, lint, `/healthz`, static assets, CSS tema dasar | Pending |
| **Fase 2** | Tmux engine murni (`Session`, `Window`, `Pane`, split tree, keymap `Ctrl+B`) + status bar + SSR routing URL | Pending |
| **Fase 3** | Window `members` (`data/members.toml`, `htop` table, `grep` filter, `sort -k`, detail `cat profile.txt`, avatar + fallback, mode `neofetch`) | Pending |
| **Fase 4** | GitHub REST client + `moka` cache + fallback `data/repos.toml` + window `repos` | Pending |
| **Fase 5** | Command palette (`:` + Tab autocomplete + history), easter eggs (`sudo`, `rm -rf /`, `matrix`, `cowsay`), theme switcher, boot sequence | Pending |
| **Fase 6** | Window `memes`, `about`, `contribute`/`security` (Markdown fetch + cache + `ammonia` sanitization) | Pending |
| **Fase 7** | Audit WCAG AA, SEO (`sitemap.xml`, `robots.txt`, meta/OG), performa/WASM tuning, security hardening (`tower_governor`, CSP), test coverage | Pending |
| **Fase 8** | Multi-stage `Dockerfile` (`cargo-chef`), config deploy (`Caddy`/Fly.io), `DEPLOYMENT.md`, `CONTENT_GUIDE.md`, `README.md`, release checklist | Pending |
| **v1 (Post-MVP)** | Toggle bahasa `ID`/`EN` penuh, custom command palette plugins, dynamic OG image generator untuk share link member | Backlog |
| **v2 (Future)** | Multi-user ephemeral presence counter ("3 devs currently SSH'd in"), mini interactive Rust playground link | Backlog |

---

## 10. Open Questions (Untuk Konfirmasi User)

1. **Lisensi Repositori:** Diusulkan **Dual `MIT OR Apache-2.0`** (standar ekosistem Rust) atau **`MIT` saja**?
2. **Target Deploy Prioritas:** Apakah deploy produksi nanti lebih condong ke **VPS + Docker + Caddy** atau **Fly.io** (keduanya akan dibuatkan config dasar + perbandingan di `docs/DEPLOYMENT.md`)?
3. **Domain Produksi:** Apakah sudah ada domain khusus (untuk `sitemap.xml`, OG URL, dan `Caddyfile`), atau sementara memakai placeholder `hytam.tech` / `TODO(edit-me)`?
