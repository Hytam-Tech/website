# Panduan Pengisian Konten — Hytam Tech Website

Seluruh konten statis dan fallback tersimpan di folder `data/` serta media di `assets/`. Semua placeholder sementara ditandai dengan `TODO(edit-me)` sehingga mudah dicari:

```sh
git grep "TODO(edit-me)"
```

---

## 1. Profil 9 Owner (`data/members.toml`)

Setiap blok `[[members]]` mewakili satu Owner di `1:members`:

```toml
[[members]]
display_name = "Nama Tampilan"
github = "username-github"
role = "Owner"
bio_one_liner_meme = "Bio singkat satu baris."
stack = ["Rust", "Axum", "Linux"]
status_joke = "Status kocak di panel kanan."
cpu_pct = 75.0
mem_pct = 20.0

[members.links]
github = "https://github.com/username-github"
website = "https://opsional.example"
```

- Avatar ditarik otomatis dari `https://github.com/<github>.png?size=128` dengan fallback inisial ASCII jika gagal dimuat.
- Detail profil `$ gh user view <handle>` di-cache 60 menit dan di-allowlist hanya untuk 9 handle yang terdaftar di `data/members.toml` (anti-SSRF).

---

## 2. Dokumen Markdown (`data/about.md`, `data/contributing.md`, `data/security.md`)

- **`data/about.md`:** Konten untuk window `3:about`.
- **`data/contributing.md` & `data/security.md`:** Dipakai sebagai fallback lokal untuk `/contribute` (`5:contribute`) dan `/security`. Saat online, server otomatis menyinkronkan `CONTRIBUTING.md` dan `SECURITY.md` dari repo publik `Hytam-Tech/.github` branch `main` (cache 60 menit).
- Seluruh hasil render `pulldown-cmark` wajib melewati `ammonia::clean()` sehingga tag HTML berbahaya otomatis disaring.

---

## 3. Meme & Media (`data/memes.toml`, `assets/memes/`)

- **Live feed (`/memes`):** Saat online, halaman `4:memes` otomatis mengambil maksimal 16 meme SFW berbahasa Indonesia dari `r/WkwkwkLand` + `r/memeindonesia` via `meme-api.com` (di-cache 15 menit, bisa diperbarui manual dengan tombol `refresh`).
- **Offline fallback (`data/memes.toml`):** Jika API sedang offline/rate-limit, server menampilkan entri dari `data/memes.toml`:
  ```toml
  [[memes]]
  id = "unik-id"
  category = "borrow-checker"
  title = "Judul Meme"
  body = "Isi teks meme."
  ascii = "opsional ASCII art"
  image_path = "/media/memes/nama-file.png" # opsional
  ```
- **Maskot Home (`assets/memes/hytam-mascot.png`):** Gambar maskot pada window `0:home` disajikan di URL `/media/memes/hytam-mascot.png`. Jangan hapus file ini jika ingin maskot di halaman utama tetap tampil.

---

## 4. Fallback Repository (`data/repos.toml`)

Window `2:repos` mengambil daftar repo organisasi `Hytam-Tech` langsung dari GitHub API. Jika GitHub API sedang terkena rate limit atau offline, server menampilkan daftar dari `data/repos.toml`.
