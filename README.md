---
title: ARAS CPNS 2026
emoji: 🎯
colorFrom: gray
colorTo: red
sdk: docker
app_port: 7860
pinned: false
---

# ARAS — Pemetaan Formasi & Persiapan CPNS 2026/2027

**ARAS** *(Ambang Presisi CPNS 2026)* adalah aplikasi web belajar dan pemetaan formasi CPNS Tahun Anggaran 2026 (kalender 2026–2027) berbahasa Indonesia yang dirancang khusus untuk dua pengguna privat: **Adit** *(Syahadatul Aditya — S-1 Teknik Informatika)* dan **Debby** *(Debby Amanda Rosaline Pannuw — S-1 Informatika)*, responsif di HP (`375px`), tablet (`768px`), dan desktop (`1440px`).

> **Status Proyek (7 Desember 2026):** **Seluruh Tahap 0–4 selesai dan terverifikasi penuh.** Backend Rust (`Loco.rs 1.4` + `SeaORM 2.0` + `SQLite WAL`) dan frontend (`React 19 + Vite 6 + TypeScript + Tailwind CSS v4 + GSAP`) berjalan pada satu server lokal di **`http://127.0.0.1:5150`**.
>
> **Catatan Independensi:** ARAS adalah ruang belajar & verifikasi pribadi, **bukan situs resmi pemerintah**. Logo resmi SSCASN, BKN, KemenPANRB, dan 5 instansi ditampilkan semata sebagai penanda referensi sumber pengumuman; pendaftaran resmi hanya melalui [sscasn.bkn.go.id](https://sscasn.bkn.go.id/). ARAS **tidak pernah** meminta NIK, KTP, atau unggah ijazah.

---

## Fitur Utama yang Sudah Terverifikasi

1. **Katalog Formasi & Verifikasi Prodi Persis (Tahap 1):**
   - 18 formasi terverifikasi dari **5 instansi pusat** (*Kejaksaan RI, Kementerian Pertanian, Badan Gizi Nasional, Kemdiktisaintek, Kementerian Luar Negeri*) dengan 27 sumber primer `.go.id` dan evaluasi terpisah `Tercantum` / `Padanan resmi` (ketat per instansi) / `Tidak tercantum`.
   - Linimasa 16 tahap resmi **Surat Kepala BKN `7758/B-KS.04.01/SD/K/2026`** (27 Nov–21 Des 2026 pendaftaran, 2–21 Feb 2027 SKD CAT, 30 Mar–12 Apr 2027 SKB, Mei 2027 NIP) + checklist berkas SSCASN per akun.
2. **Simulasi SKD CAT 110 Soal & Mesin Penilaian Berversi (Tahap 2):**
   - **110 soal orisinal SKD TA 2026** (`30 TWK`, `35 TIU` termasuk *Penalaran Induktif* & *Penalaran Matriks* dengan 6 inline SVG, `45 TKP` termasuk *Adaptasi terhadap Perkembangan TIK*) + subset **Diagnosis Cepat 15 soal** & latihan per topik.
   - Mesin penilaian murni Rust (`backend/src/services/scoring.rs`) mengikuti **KepmenPANRB 674/2026** (100 mnt / 130 mnt disabilitas netra, NAB Umum `65/80/166`, kategori khusus `cumlaude`, `diaspora`, `disabilitas`, `papua`).
   - Mode ujian **CAT Tenang** (tanpa kanvas animasi), timer sinkron server, navigasi 1–110, tanda ragu-ragu (`F`), pintasan keyboard (`A–E`, `←`/`→`), antrean offline (`localStorage`), deteksi multi-tab (`BroadcastChannel`), **zero-leak** kunci jawaban saat aktif, serta halaman Hasil, Peta Topik, Pembahasan, **Ulang Kesalahan**, dan Bookmark.
3. **Modul SKB Teknis, Rencana Belajar Mingguan & Mode Berdua (Tahap 3):**
   - **30 soal SKB Pranata Komputer Ahli Pertama** (5 domain: *Basis Data & SQL*, *Algoritma & Pemrograman*, *Jaringan & Keamanan Informasi*, *Rekayasa Perangkat Lunak*, *Tata Kelola TI & SPBE*) berlabel transparan **`Latihan pendukung`**, terhubung langsung dari tombol *"Pelajari SKB Jabatan Ini"* di Dossier Formasi.
   - **Rencana Belajar Mingguan** (target sesi & soal 7 hari terakhir) + **Mode Berdua Adit & Debby (*opt-in* timbal balik)** yang hanya menampilkan ringkasan progres bila keduanya menyetujui dan langsung hilang begitu dicabut.

---

## Cara Menjalankan Secara Lokal

Prasyarat terverifikasi (Windows):
- **Rust / Cargo:** `stable-x86_64-pc-windows-msvc` (otomatis via `backend/rust-toolchain.toml`)
- **Bun / Node.js:** `bun 1.4+` / `Node.js 24+`
- **Database:** SQLite 3 WAL lokal di `data/ruang_siap.db` (nol instalasi server DB; siap migrasi PostgreSQL via `DATABASE_URL`)

### 1. Siapkan Basis Data, Akun Privat, Data Resmi & 140 Soal
```powershell
Set-Location backend
cargo run -- db migrate
cargo run -- task seed_users
cargo run -- task validate_data
cargo run -- task import_data
cargo run -- task import_questions
```

### 2. Build Frontend & Jalankan Server Tunggal ARAS
```powershell
Set-Location ..\frontend
bun install
bun run build

Set-Location ..\backend
cargo run -- start
```
Buka **`http://127.0.0.1:5150`** di browser desktop atau HP.

**Akun Privat Awal (ubah di `.env` sesuai kebutuhan):**
- **Adit (Syahadatul Aditya):** `adit@ruangsiap.local` / `ruangsiap-adit-2026` (`S-1 Teknik Informatika`)
- **Debby (Debby Amanda Rosaline Pannuw):** `pasangan@ruangsiap.local` / `ruangsiap-pasangan-2026` (`S-1 Informatika`)

### 3. Menjalankan Seluruh Pengujian Otomatis
```powershell
Set-Location backend
cargo test --test tahap1_tests --test tahap2_tests --test tahap3_tests -- --nocapture
```

---

## Peta Dokumentasi Proyek

| Berkas | Ringkasan |
| --- | --- |
| [docs/RESEARCH-CPNS-2026.md](docs/RESEARCH-CPNS-2026.md) | Riset resmi 7 Des 2026 WIB: jadwal BKN 7758, KepmenPANRB 674/2026, peringkat formasi IT |
| [docs/API-SKD.md](docs/API-SKD.md) | Kontrak REST API sesi ujian CAT, `client_seq`/`answer_version`, zero-leak DTO |
| [docs/SKD-CONTENT-SCHEMA.md](docs/SKD-CONTENT-SCHEMA.md) | Skema validasi paket soal SKD & SKB |
| [docs/ASSETS.md](docs/ASSETS.md) | Inventaris logo ARAS v2, font Geist, ikon Lucide, GSAP, & aset referensi instansi `.go.id` |
| [docs/QA.md](docs/QA.md) | Matriks uji & hasil verifikasi aktual Tahap 0–4 |
| [docs/TASKS.md](docs/TASKS.md) | Log penyelesaian seluruh backlog `R-01` s.d. `Q-02` |
