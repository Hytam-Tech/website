# Inventarisasi Tooling & Environment (`docs/TOOLING.md`)

Dokumen ini mencatat seluruh tool, plugin, subagent, skill, dan binary lokal yang tersedia pada sesi Gemini CLI untuk proyek website **Hytam Tech** (`github.com/Hytam-Tech`), beserta rencana penggunaannya di tiap fase.

---

## 1. Gemini CLI Built-in Tools

| Kategori | Tool | Fungsi di Proyek |
|---|---|---|
| File I/O | `read_file`, `write_file`, `edit_file` | Baca/tulis/patch dokumentasi, TOML, Rust code, config CI/Docker |
| Shell & Task | `run_command`, `manage_task` | Jalankan `cargo`, `gh`, `git`, `node`/`npx`, audit crates.io, cek output |
| Web Research | `search_web` | Verifikasi versi crate terbaru, best practice Leptos/Axum/a11y/tmux UI |
| Planning & Flow | `update_steps`, `enter_plan_mode`, `ask_question`, `schedule` | Checklist progres fase, handoff planning, klarifikasi, timer |
| Delegation | `invoke_subagent`, `define_subagent`, `manage_subagents`, `send_message`, `run_workflow` | Riset paralel, review terpisah, atau orkestrasi multi-file |

---

## 2. Plugins, Extensions, & MCP Servers

Audit direktori konfigurasi user (`~/.gemini/`):

| Jenis | Status | Detail |
|---|---|---|
| Plugins aktif | Terpasang (2) | `caveman` (kompresi gaya chat), `ponytail` (mode `full`: solusi minimal, tanpa overbuilding, cek wajib + catatan risiko) |
| Extensions | Kosong | `~/.gemini/extensions` belum memiliki extension terpasang |
| MCP Servers | Kosong | Belum ada `mcpServers` terkonfigurasi di `~/.gemini/settings.json` |

> **Catatan:** Karena tidak ada MCP GitHub server terpasang, interaksi dengan API GitHub di fase riset menggunakan `gh` CLI (`gh api`) dan `Invoke-RestMethod` untuk query `crates.io`.

---

## 3. Subagents & Skills Relevan

### Subagents Tersedia
- `research`: Read-only explorer untuk survei codebase/dokumen skala besar tanpa memenuhi context utama.
- `self`: Subagent dengan kapabilitas penuh untuk task terpisah.
- `image-generator`: Tersedia bila perlu aset gambar/meme orisinal bebas hak cipta di Fase 6.

### Peta Skill Terpasang yang Relevan
| Fase | Skill yang Dipakai / Dirujuk | Tujuan |
|---|---|---|
| Fase 0–1 | `systems-programming-rust-project`, `ponytail` | Struktur workspace Rust, Cargo, toolchain, tanpa bloat |
| Fase 2–5 | `rust-async-patterns`, `frontend-security-coder` | Async client, security boundary di frontend/WASM |
| Fase 6–7 | `wcag-audit-patterns`, `surgical-patch`, `verify-and-stop` | Audit WCAG 2.2 AA, perbaikan sempit, pembuktian gate |
| Fase 8 | `deployment-pipeline-design`, `git-pr-workflows-git-workflow` | CI/CD GitHub Actions, Docker multi-stage, release checklist |
| Debugging | `investigate-first`, `debugger` | Root-cause analysis sebelum edit jika ada bug/hydration mismatch |

---

## 4. Audit Toolchain & CLI Lokal (Workstation Windows)

Hasil pengecekan langsung di `C:\Users\HYPE AMD\Documents\website` (2026-11-30):

| Tool | Status | Versi / Catatan | Aksi yang Diperlukan |
|---|---|---|---|
| `rustc` / `cargo` | Terpasang | `1.100.0` (target `x86_64-pc-windows-msvc`) | Siap untuk Edition 2024 |
| `wasm32-unknown-unknown` | **Belum terpasang** | Wajib untuk compile crate `web-app` ke WASM | Jalankan `rustup target add wasm32-unknown-unknown` sebelum Fase 1 |
| `cargo-leptos` | **Belum terpasang** | Versi terbaru crates.io: `0.3.12` | Jalankan `cargo install --locked cargo-leptos` sebelum Fase 1 |
| `git` | Terpasang | Remote `origin` -> `https://github.com/Hytam-Tech/website.git` (`main`) | Siap |
| `gh` (GitHub CLI) | Terpasang | `2.103.3` (terautentikasi, akses `orgs/Hytam-Tech`) | Siap untuk cek repo/issue |
| `node` / `npx` | Terpasang | `node v24.22.1`, `npx 11.12.1` | Siap untuk Playwright E2E / Lighthouse opsional di Fase 7 |
| `just` | **Belum terpasang** | Opsional tapi direkomendasikan di PRD (`justfile`) | `cargo install just` atau `winget install Casey.Just` (CI tetap pakai `cargo` langsung) |
| `docker` | **Belum terpasang** | Diperlukan untuk uji container lokal di Fase 8 | Install Docker Desktop / build image di GitHub Actions |
| `cargo-audit` / `cargo-deny` | **Belum terpasang** | Terbaru: `0.23.0` / `0.22.2` | Opsional lokal, wajib jalan di GitHub Actions CI |

---

## 5. Strategi Checkpointing, Git, & Custom Commands

1. **Git Checkpointing per Fase:**
   - Setiap fase ditutup dengan commit kecil berformat Conventional Commits (`docs:`, `chore:`, `feat:`, `fix:`, `test:`, `ci:`).
   - Sebelum refactor besar atau transisi antar-fase berisiko, buat lightweight tag checkpoint (contoh: `git tag checkpoint/phase-0`) atau commit terpisah agar mudah `git revert` / `git reset`.
2. **Gate Wajib per Fase (mulai Fase 1):**
   - `cargo fmt --all -- --check`
   - `cargo clippy --all-targets -- -D warnings`
   - `cargo test`
3. **Custom Commands Proyek (Opsional — Fase 1/6):**
   - Dapat ditambahkan di `.gemini/commands/` (jika CLI mendukung project commands) untuk mempercepat workflow berulang:
     - `/add-member`: validasi & tambah entri baru ke `data/members.toml`
     - `/add-meme`: validasi & tambah entri baru ke `data/memes.toml`
     - `/check`: jalankan rangkaian `fmt`, `clippy`, `test`, dan validasi TOML.
