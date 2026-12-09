---
title: ARAS CPNS 2026
emoji: 🎯
colorFrom: gray
colorTo: red
sdk: docker
app_port: 7860
pinned: false
---

<div align="center">
  <img src="frontend/public/aras-mono.svg" alt="ARAS Logo" width="56" height="56" />
  <h1>ARAS — Ambang Presisi CPNS 2026/2027</h1>
  <p>
    <strong>Ruang belajar, pemetaan formasi, dan simulasi CAT SKD/SKB CPNS Tahun Anggaran 2026/2027</strong><br />
    Dirancang khusus & privat untuk <strong>Adit</strong> (<em>S-1 Teknik Informatika</em>) dan <strong>Debby</strong> (<em>S-1 Informatika</em>).
  </p>

  <p>
    <img src="https://img.shields.io/badge/Backend-Rust%20%7C%20Loco.rs%201.4-0D0F12?style=flat-square" alt="Rust Loco.rs" />
    <img src="https://img.shields.io/badge/Frontend-React%2019%20%7C%20Vite%206%20%7C%20Tailwind%20v4-0D0F12?style=flat-square" alt="React 19" />
    <img src="https://img.shields.io/badge/Database-SQLite%20WAL%20%2B%20PostgreSQL-C42B2B?style=flat-square" alt="SQLite and PostgreSQL" />
    <img src="https://img.shields.io/badge/Aturan%20SKD-KepmenPANRB%20674%2F2026-C42B2B?style=flat-square" alt="KepmenPANRB 674/2026" />
    <img src="https://img.shields.io/badge/Akses-Privat%202%20Slot%20(Invite--Only)-1F2937?style=flat-square" alt="Private 2-Slot Auth" />
  </p>
</div>

> **Catatan Independensi:** ARAS adalah aplikasi belajar dan verifikasi pribadi, **bukan situs resmi pemerintah**. Logo resmi SSCASN, BKN, KemenPANRB, dan 5 instansi ditampilkan semata sebagai penanda referensi sumber pengumuman; pendaftaran resmi hanya dilakukan di [sscasn.bkn.go.id](https://sscasn.bkn.go.id/). ARAS **tidak pernah** meminta NIK, KTP, atau unggah ijazah.

---

## Pratinjau Aplikasi

<table>
  <tr>
    <td width="50%">
      <strong>1. Login & Pendaftaran Privat 2-Slot</strong><br />
      <img src="docs/screenshots/aras-login.png" alt="Halaman Login dan Daftar Privat ARAS" width="100%" />
    </td>
    <td width="50%">
      <strong>2. Dashboard Ringkasan & Rencana Mingguan</strong><br />
      <img src="docs/screenshots/aras-dashboard.png" alt="Dashboard ARAS CPNS 2026" width="100%" />
    </td>
  </tr>
  <tr>
    <td width="50%">
      <strong>3. Katalog Formasi & Verifikasi Prodi Persis</strong><br />
      <img src="docs/screenshots/aras-formasi.png" alt="Katalog Formasi 5 Instansi Pusat" width="100%" />
    </td>
    <td width="50%">
      <strong>4. Simulasi Ujian CAT Tenang (SKD & SKB)</strong><br />
      <img src="docs/screenshots/aras-cat-exam.png" alt="Simulasi CAT SKD Tenang ARAS" width="100%" />
    </td>
  </tr>
</table>

---

## Fitur Utama

### 1. Akses Privat Eksklusif 2 Slot (Adit & Debby)
- **Hard-Cap 2 Pengguna:** Hanya tersedia 2 slot akun (`adit` dan `debby`). Pihak luar tidak bisa membuat akun ke-3.
- **Pendaftaran Wajib Kode Undangan (`ARAS_INVITE_CODE`):** Setiap slot hanya bisa diklaim satu kali dengan kode undangan rahasia, email pribadi, dan kata sandi minimal 8 karakter (di-hash **Argon2**).
- **Otomatis Terkunci Permanen:** Begitu kedua slot diklaim, endpoint registrasi otomatis terkunci (`open_slots: []`) dan akun placeholder awal langsung tidak berlaku.
- **Isolasi Data Penuh:** Seluruh riwayat tryout, checklist berkas, bookmark, dan rencana belajar terisolasi ketat per akun melalui cookie sesi `HttpOnly`.

### 2. Katalog Formasi & Linimasa Resmi TA 2026/2027
- **18 Formasi Terverifikasi** dari **5 instansi pusat** (*Kejaksaan RI, Kementerian Pertanian, Badan Gizi Nasional, Kemdiktisaintek, Kementerian Luar Negeri*) beserta **27 sumber primer `.go.id`**.
- **Evaluasi Kecocokan Prodi Ketat per Instansi:** Membedakan secara transparan antara `Tercantum`, `Padanan resmi` (hanya berlaku di instansi yang menetapkan padanan), dan `Tidak tercantum`.
- **Linimasa 16 Tahap Resmi** sesuai **Surat Kepala BKN `7758/B-KS.04.01/SD/K/2026`** + checklist berkas SSCASN pribadi per akun.

### 3. Simulasi SKD CAT 110 Soal & Mesin Penilaian Berversi
- **110 Soal Orisinal SKD TA 2026** (`30 TWK`, `35 TIU` termasuk *Penalaran Induktif* & *Penalaran Matriks* dengan 6 diagram SVG inline, `45 TKP` termasuk *Adaptasi terhadap Perkembangan TIK*) + mode **Diagnosis Cepat 15 Soal** & latihan per topik.
- **Mesin Penilaian Murni Rust** ([scoring.rs](backend/src/services/scoring.rs)) mengikuti **KepmenPANRB 674/2026**: durasi `100 menit` (`130 menit` disabilitas netra), NAB Umum `65 / 80 / 166`, serta aturan kategori khusus (`cumlaude`, `diaspora`, `disabilitas`, `papua`).
- **Mode CAT Tenang:** Tanpa kanvas animasi selama ujian berlangsung, timer sinkron server, navigasi nomor 1–110, tanda ragu-ragu (`F`), pintasan keyboard (`A–E`, `←`/`→`), antrean simpan offline (`localStorage`), deteksi multi-tab (`BroadcastChannel`), **zero-leak** kunci jawaban saat ujian aktif, serta halaman Hasil, Peta Topik, Pembahasan, **Ulang Kesalahan**, dan Bookmark.

### 4. Modul SKB Teknis, Rencana Belajar & Mode Berdua
- **30 Soal SKB Pranata Komputer Ahli Pertama** (5 domain: *Basis Data & SQL*, *Algoritma & Pemrograman*, *Jaringan & Keamanan Informasi*, *Rekayasa Perangkat Lunak*, *Tata Kelola TI & SPBE*) berlabel transparan **`Latihan pendukung`**, terhubung langsung dari kartu formasi.
- **Rencana Belajar Mingguan** (target sesi & soal 7 hari terakhir) + **Mode Berdua (*opt-in* timbal balik)** yang hanya menampilkan ringkasan progres pasangan jika keduanya aktif menyetujui dan langsung hilang begitu salah satu mencabut izin.

---

## Arsitektur & Tech Stack

| Lapisan | Teknologi |
| :--- | :--- |
| **Backend API & Server** | Rust · `Loco.rs 1.4` · `Axum 0.8` · `SeaORM 2.0` |
| **Database (Dual-Dialect)** | `SQLite 3 (WAL)` untuk lokal & tes · `PostgreSQL` (Neon / Supabase) untuk produksi cloud |
| **Frontend SPA** | `React 19` · `Vite 6` · `TypeScript` · `Tailwind CSS v4` · `GSAP 3.15` |
| **Tipografi & Desain** | `Geist` + `Geist Mono` · Cold Architectural Silver (`#E9EDF2`), Paper (`#FFFFFF`), Garnet (`#C42B2B`) |
| **Container & Deploy** | Multi-stage `Dockerfile` (non-root `UID 1000`, port `7860`) · `render.yaml` |

```text
CPNS/
├── backend/                  # Server Rust (Loco.rs + Axum + SeaORM)
│   ├── config/               # Konfigurasi development, test, production
│   ├── src/
│   │   ├── controllers/      # REST API: auth, catalog, assessment, planning
│   │   ├── services/         # Scoring engine 674/2026, CAT lifecycle, dual-DB importer
│   │   ├── migration/        # 3 migrasi ANSI SQL (kompatibel SQLite & PostgreSQL)
│   │   └── db.rs             # Helper query dual-dialect (? <-> $1, $2)
│   └── tests/                # 11 tes unit & integrasi (tahap 1–3 + private auth)
├── frontend/                 # Aplikasi React 19 + Vite + Tailwind v4
│   ├── public/               # Logo ARAS SVG & logo referensi instansi .go.id
│   └── src/pages/            # LoginPage, DashboardPage, FormationsPage, ExamPage, dll.
├── data/                     # Dataset resmi (27 sumber, 18 formasi, 16 jadwal, 140 soal)
├── docs/                     # Riset CPNS 2026, spesifikasi API, QA, & screenshots/
├── Dockerfile                # Build 3-stage siap produksi (Bun + Rust + Debian Slim)
└── render.yaml               # Blueprint deploy Render
```

---

## Cara Menjalankan Secara Lokal

### Prasyarat
- **Rust / Cargo** (`stable`, otomatis terdeteksi via `backend/rust-toolchain.toml`)
- **Bun** (`1.2+`) atau Node.js (`22+`)
- **Database:** Default menggunakan SQLite lokal (`data/ruang_siap.db`, tanpa instalasi server DB). Bisa langsung diganti ke PostgreSQL cukup dengan mengisi `DATABASE_URL`.

### Langkah 1 — Salin Konfigurasi `.env` (Opsional)
Salin `.env.example` menjadi `.env` di root proyek bila ingin menyesuaikan kode undangan (`ARAS_INVITE_CODE`) atau `DATABASE_URL`.

### Langkah 2 — Migrasi Database, Seed Akun & Impor 140 Soal
```powershell
Set-Location backend
cargo run -- db migrate
cargo run -- task seed_users
cargo run -- task validate_data
cargo run -- task import_data
cargo run -- task import_questions
```

### Langkah 3 — Build Frontend & Jalankan Server ARAS
```powershell
Set-Location ..\frontend
bun install
bun run build

Set-Location ..\backend
cargo run -- start
```

Buka **`http://127.0.0.1:5150`** di browser desktop atau HP.

### Cara Klaim 2 Slot Akun Privat (Pertama Kali)
1. Buka halaman utama → klik tab **Daftar (2 slot)**.
2. Pilih slot (**Adit** atau **Debby**), masukkan **Kode Undangan** (`ARAS_INVITE_CODE`, default lokal: `ARAS-ADIT-DEBBY-2026`), email pribadi, dan kata sandi (min. 8 karakter).
3. Setelah kedua slot diklaim, tab **Daftar** otomatis tertutup permanen dan hanya kalian berdua yang bisa masuk.

*(Untuk pengujian cepat di lokal sebelum mengklaim slot, akun placeholder awal tersedia di `.env.example`.)*

---

## Menjalankan Pengujian Otomatis

```powershell
Set-Location backend
cargo test -- --nocapture
```

Mencakup **11 tes otomatis** (unit test dual-dialect SQL, isolasi 2 akun, aturan ketat padanan prodi per instansi, mesin skor KepmenPANRB 674/2026, lifecycle CAT zero-leak & concurrency, SKB & mutual opt-in consent, serta registrasi privat 2-slot).

---

## Cara Deploy ke Cloud (Docker + PostgreSQL)

ARAS dikemas sebagai **satu container Docker** ([Dockerfile](Dockerfile)) yang langsung menyajikan frontend + backend sekaligus, dan secara otomatis menjalankan migrasi + seeding dataset saat pertama kali menyala (`auto_migrate: true`).

### Environment Variables Produksi

| Variabel | Wajib? | Contoh / Keterangan |
| :--- | :---: | :--- |
| `LOCO_ENV` | Ya | `production` (mengaktifkan cookie `Secure; SameSite=None`) |
| `PORT` | Ya | `7860` (default Docker/HF Spaces) atau `10000` (Render) |
| `DATABASE_URL` | Ya | `postgresql://user:pass@host/neondb?sslmode=require` *(disarankan untuk data permanen)* atau `sqlite:///app/data/ruang_siap.db?mode=rwc` |
| `ARAS_INVITE_CODE` | Ya | Kode undangan rahasia untuk klaim 2 slot privat Adit & Debby |
| `SEED_ADIT_NICKNAME` | Opsional | `Adit` |
| `SEED_PARTNER_NICKNAME` | Opsional | `Debby` |

### Opsi Platform Deploy
1. **Docker + PostgreSQL Gratis (Neon / Supabase):**
   - Buat database PostgreSQL gratis di [Neon.tech](https://console.neon.tech) → salin `DATABASE_URL`.
   - Deploy repo ini menggunakan `Dockerfile` di platform Docker pilihanmu (**ClawCloud Run**, **Render**, **Hugging Face Spaces**, atau **VPS/Docker Compose**), lalu pasang Environment Variables di atas.
2. **Menjalankan via Docker Lokal:**
   ```powershell
   docker build -t aras-cpns-2026 .
   docker run -p 7860:7860 `
     -e LOCO_ENV=production `
     -e ARAS_INVITE_CODE="KODE-RAHASIA-KALIAN" `
     -e DATABASE_URL="postgresql://..." `
     aras-cpns-2026
   ```

---

## Peta Dokumentasi Proyek

| Berkas | Ringkasan |
| :--- | :--- |
| [docs/RESEARCH-CPNS-2026.md](docs/RESEARCH-CPNS-2026.md) | Riset resmi CPNS TA 2026: jadwal BKN 7758, KepmenPANRB 674/2026, peringkat formasi IT |
| [docs/API-SKD.md](docs/API-SKD.md) | Kontrak REST API sesi ujian CAT, `client_seq`/`answer_version`, zero-leak DTO |
| [docs/SKD-CONTENT-SCHEMA.md](docs/SKD-CONTENT-SCHEMA.md) | Skema validasi paket soal SKD (110 soal) & SKB (30 soal) |
| [docs/ASSETS.md](docs/ASSETS.md) | Inventaris logo ARAS v2, font Geist, ikon Lucide, GSAP, & aset referensi instansi `.go.id` |
| [docs/QA.md](docs/QA.md) | Matriks uji & hasil verifikasi aktual Tahap 0–4 |
| [docs/TASKS.md](docs/TASKS.md) | Log penyelesaian seluruh backlog `R-01` s.d. `Q-02` |
