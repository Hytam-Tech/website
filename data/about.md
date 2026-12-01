# Hytam Tech — Rust On TOP!

**Siap menghitamkan codebase dan server dengan 100% Rust.** Repositori kami hidup di [github.com/Hytam-Tech](https://github.com/Hytam-Tech).

## Kenapa Rust?

- **Memory safety tanpa garbage collector** — biar yang stress cukup developer-nya saat compile, bukan server jam 3 pagi.
- **Tooling rapi** — `cargo fmt`, `cargo clippy`, dan `cargo test` bikin code review jauh lebih santai.
- **Full-stack dalam satu bahasa** — bahkan website ini dirender via Axum + Leptos SSR/WASM tanpa framework JS.

## Prinsip Engineering

- **Zero `.unwrap()` di jalur kritis** — kalau panic, tanggung sendiri di grup Ngawi.
- **Tersiksa di compile-time, nyenyak di runtime** — borrow checker adalah sahabat (walau sering debat).
- **Mecut AI sampai kena token limit** — prompt panjang, context window jebol, tapi hasil tetap di-review pakai `cargo clippy -D warnings`.
- **Minimalis & cepat** — tanpa dependency gemuk, tanpa database kalau file TOML saja sudah cukup.
- **Open-source dari lahir** — rapi, terukur, dan bisa diaudit siapa saja.

## Sejarah Singkat

> Konon berawal dari 9 developer yang bilangnya *"males belajar ngoding"*, tapi jam 2 pagi masih buka `tmux`, debat soal lifetime `'a`, dan ngopi di markas Ngawi. Ritual harian kami sederhana: mecut AI sampai keluar *"rate limit exceeded"*, lalu lanjut berantem sama borrow checker. Alih-alih bikin startup ribet, mereka sepakat mendirikan **Hytam Tech** dengan satu doktrin sakral: **"Siap menghitamkan repo!"** dan **"Rust On TOP!"**.
