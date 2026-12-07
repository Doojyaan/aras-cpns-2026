# Rencana Implementasi — Ruang Siap CPNS 2026

**Tanggal:** 7 Desember 2026 (`Asia/Jakarta`)  
**Status Saat Ini:** **Tahap 0 selesai — Menunggu persetujuan pengguna sebelum mulai coding (Tahap 1).**

---

## 1. Gambaran Tahapan dan Gerbang Persetujuan

| Tahap | Fokus Utama | Tugas Kunci | Definisi Selesai (Exit Criteria) |
| --- | --- | --- | --- |
| **Tahap 0 · Bukti & Spesifikasi** | Riset sumber primer CPNS 2026, verifikasi formasi Informatika, dan penyusunan dokumen spesifikasi | `R-01`, `R-02`, `R-03`, `D-01` | Seluruh klaim penting memiliki `source_id` primer, celah/konflik ditandai transparan, seluruh berkas Bagian 10 tersimpan, Artifact ringkasan siap ditinjau. **(Selesai per 7 Des 2026)** |
| **Tahap 1 · Fondasi & Katalog Formasi** | Setup repo Rust (`Loco.rs 1.4`) + SQLite WAL (SeaORM) + React/Vite/TS + Three.js, 2 akun privat terisolasi, validator & importer dataset resmi, UI awal + Pencari Formasi + Jadwal & Checklist | `E-01`, `E-02`, `E-03` | Data terverifikasi tampil bersih di 375 px, 768 px, dan 1440 px; isolasi akun lolos `cargo test`; impor ulang idempoten; runbook setup lokal terverifikasi. |
| **Tahap 2 · SKD & Simulasi CAT** | Mesin penilaian murni berversi (`Kepmen 674/2026`), sesi ujian berbatas waktu server, antrean offline & deteksi multi-tab, latihan + simulasi + hasil/review kesalahan, kurasi 110 soal orisinal tertinjau | `E-04`, `E-05`, `C-01` | Alur `mulai → jawab → refresh → selesai → lihat pembahasan` berjalan mulus; unit & integration test aturan 2026, zero-leak kunci, dan timer lulus 100%. |
| **Tahap 3 · SKB per Jabatan** | Penyusunan 1 modul SKB awal (*Pranata Komputer Ahli Pertama* atau *Sandiman Ahli Pertama* sesuai persetujuan), menghubungkan ke formasi, shortlist, dan progres | `C-02`, `E-06` | Materi, asal regulasi, status kisi-kisi (`Latihan pendukung` atau `resmi_2026` bila sudah terbit), soal latihan, dan pembahasan tampil akurat. |
| **Tahap 4 · QA & Serah Terima** | Uji browser multi-viewport, audit aksesibilitas WCAG 2.2 AA, uji isolasi akun, uji gangguan jaringan, uji impor ulang & adendum, tangkapan layar, pembaruan dokumentasi | `Q-01`, `Q-02` | Build produksi & seluruh suite tes lulus (atau hambatan dilaporkan dengan bukti); tangkapan layar beranda/ujian/hasil/formasi tersimpan; runbook serah terima lengkap. |

---

## 2. Jalur Kritis (Dari Bukti Sumber sampai Ujian Pertama Jalan)

```mermaid
flowchart LR
    R["Tahap 0: Bukti & Spesifikasi (Selesai)"] --> G{"Persetujuan Pengguna"}
    G --> E1["E-01: Setup Repo, DB, Migrasi & Auth 2 Akun"]
    E1 --> E2["E-02: Validator & Importer Dataset Resmi"]
    E1 --> E4["E-04: Mesin Penilaian Murni & API Sesi Ujian"]
    E2 --> E3["E-03: UI Editorial, Beranda, Formasi & Jadwal"]
    E4 --> E5["E-05: UI Ujian CAT, Hasil & Ulang Kesalahan"]
    C1["C-01: Penulisan & Review 110 Soal Orisinal SKD"] --> E5
    E3 --> E6["E-06: Integrasi Modul SKB & Shortlist"]
    C2["C-02: Modul Awal SKB Terpilih"] --> E6
    E5 --> Q1["Q-01: QA Browser, A11y, Keamanan & Offline"]
    E6 --> Q1
    Q1 --> Q2["Q-02: Laporan Serah Terima & Tangkapan Layar"]
```

**Pekerjaan yang Dapat Dijalankan Paralel:**
- Setelah `E-01` selesai: `E-02` (katalog & importer) dapat berjalan paralel dengan `E-04` (mesin penilaian & API sesi ujian) dan `C-01` (penulisan + review paket soal SKD).
- Di Tahap 3: `C-02` (konten modul SKB) dapat disusun paralel dengan penyesuaian UI integrasi `E-06`.

---

## 3. Strategi Urutan Nilai Terhadap Tenggat Nyata

1. **Prioritas Minggu 1 (menuju tutup pendaftaran 21 Desember 2026 — H-14):** Selesaikan **Tahap 1** lebih dahulu agar Adit dan pasangan langsung bisa membandingkan formasi terverifikasi, memeriksa perbedaan `S-1 Informatika` vs `S-1 Teknik Informatika`, dan mencentang checklist dokumen SSCASN.
2. **Prioritas Minggu 2–3 (menuju SKD 2–21 Februari 2027 — H-57):** Selesaikan **Tahap 2** (Diagnosis SKD + Latihan Topik + Simulasi 110 soal) agar latihan intensif SKD termasuk materi baru 2026 (*Penalaran Induktif*, *Penalaran Matriks*, *Adaptasi TIK*) dapat langsung dipakai.
3. **Prioritas Minggu 4 (menuju SKB 30 Maret – 6 April 2027 — H-113):** Selesaikan **Tahap 3 & Tahap 4**, sekaligus pantau publikasi surat resmi Materi Pokok SKB TA 2026 dari KemenPANRB agar lencana `Latihan pendukung` dapat ditingkatkan bila kisi-kisi resmi terbit.

---

## 4. Manajemen Risiko

| Risiko | Dampak | Mitigasi |
| --- | --- | --- |
| **Adendum / perubahan jadwal atau kualifikasi instansi** | Data formasi kedaluwarsa sebelum 21 Des 2026 | Skrip impor idempoten dengan status `superseded`, tampilan tanggal cek WIB & tautan langsung ke pengumuman resmi pada setiap kartu. |
| **Portal BPS / Kemendikdasmen / Kemlu PDF scan belum terbaca penuh** | Ada formasi relevan yang terlewat di Tahap 0 | Tercatat eksplisit di [docs/RESEARCH-CPNS-2026.md](./RESEARCH-CPNS-2026.md) dengan status `akses terbatas` / `perlu konfirmasi`; cek ulang sebelum pendaftaran final di SSCASN. |
| **Kapasitas review 110 soal orisinal tertinjau** | Risiko soal cacat kunci atau ambigu bila terburu-buru | Terapkan gerbang `content_reviews`; rilis subset diagnosis (15 soal) & latihan topik tertinjau lebih awal sambil melengkapi paket 110 soal dengan indikator progres transparan. |
| **Koneksi HP tidak stabil saat simulasi** | Kehilangan jawaban di tengah ujian | Simpan otomatis per klik dengan `answer_version`, antrean `localStorage`, indikator status sinkronisasi jelas, dan kebijakan batas waktu transparan. |
| **Waktu kompilasi awal crate Rust (Loco.rs + SeaORM) di Windows** | Build pertama memerlukan 2–4 menit | Nonaktifkan fitur Loco yang tidak dipakai (`default-features = false`), gunakan SQLite WAL tanpa dependensi server eksternal, dan jalankan `cargo test` terfokus per modul. |
