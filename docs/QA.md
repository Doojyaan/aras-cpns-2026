# Rencana Verifikasi & Catatan QA — Ruang Siap CPNS 2026

> Dokumen ini memisahkan secara tegas antara **Bagian A (Rencana & Matriks Pengujian)** yang akan dijalankan saat Tahap 1–4, dan **Bagian B (Hasil Verifikasi Aktual)** yang benar-benar telah dijalankan hingga saat ini.

---

## Bagian A — Rencana & Matriks Pengujian (Tahap 1–4)

### A.1 Unit Test Mesin Penilaian & Aturan Katalog (`cargo test` — Rust Pure Module)

| ID Uji | Skenario | Masukan Kunci | Hasil yang Diharapkan |
| --- | --- | --- | --- |
| `UT-01` | Respons kosong seluruhnya | 110 soal tanpa jawaban (`null`) | TWK=0, TIU=0, TKP=0, Total=0, `meetsThreshold = false` |
| `UT-02` | Skor maksimum SKD TA 2026 | 30 TWK benar, 35 TIU benar, 45 TKP skor 5 | TWK=150, TIU=175, TKP=225, Total=550, `meetsThreshold = true` |
| `UT-03` | Ambang batas tepat (Umum) | TWK=65, TIU=80, TKP=166 (Total=311) | `meetsThreshold = true` (`"Memenuhi ambang batas simulasi"`) |
| `UT-04` | Gagal 1 bagian walau total tinggi | TWK=60, TIU=175, TKP=210 (Total=445) | `meetsThreshold = false`, `failedSections = ["TWK"]` |
| `UT-05` | Kebutuhan khusus Cum Laude / Diaspora | TWK=55, TIU=85, TKP=171 (Total=311) | `meetsThreshold = true` (sesuai Kepmen 674/2026 Lamp. II C.1: Total ≥311 & TIU ≥85) |
| `UT-06` | Cum Laude gagal TIU walau total ≥311 | TWK=100, TIU=80, TKP=170 (Total=350) | `meetsThreshold = false` (TIU < 85) |
| `UT-07` | Kebutuhan khusus Disabilitas / Papua | Total=286, TIU=60 | `meetsThreshold = true` (Lamp. II C.2: Total ≥286 & TIU ≥60) |
| `UT-08` | Kompatibilitas versi aturan lama | Attempt merujuk `SKD-2024-ARCHIVE-V1` | Penilaian menggunakan parameter ruleset tersimpan, tidak terpengaruh perubahan ruleset aktif |
| `UT-09` | Padanan prodi khusus 1 instansi | Profil `S-1 Informatika` mengecek Kemlu vs BGN vs Kementan | Kemlu `formasi 64` → **Padanan resmi**; BGN `Prankom 506` → **Tercantum**; Kementan `Prankom BKP` → **Tidak tercantum** (padanan Kemlu tidak bocor ke Kementan!) |
| `UT-10` | Tanggal penutupan tanpa jam | `registration_close_date = 2026-12-21`, `close_time_wib = null` | Formatter menghasilkan `"21 Desember 2026 · Jam perlu dicek"`, tidak mengarang jam `23:59` |
| `UT-11` | Penilaian SKB CAT (80 & 100 soal) | Benar `+5`, salah/kosong `0` | Maks 400 (80 soal) / 500 (100 soal), tidak menampilkan NAB SKB buatan |

### A.2 Uji Integrasi API & Basis Data (`cargo test` + `axum-test` + SQLite Test DB)

| ID Uji | Skenario | Kriteria Lulus |
| --- | --- | --- |
| `IT-01` | Impor ulang idempoten (`data:import` 2×) | Jumlah baris `sources`, `formations`, `qualifications` identik; nol duplikasi kuota |
| `IT-02` | Koreksi berbasis adendum | Impor versi baru menandai baris/sumber lama `superseded`, menampilkan versi baru + jejak riwayat |
| `IT-03` | Simpan jawaban & muat ulang (refresh) | Jawaban & tanda ragu pada `PATCH /answers` tetap utuh saat `GET /attempts/[id]` dipanggil ulang |
| `IT-04` | Konflik dua tab (`answer_version`) | Tab A (v1) dan Tab B (v1) menulis bergantian; permintaan usang menerima `409 Conflict` beserta state terbaru |
| `IT-05` | Habis waktu server | `PATCH /answers` setelah `expires_at + 10s` ditolak (`409`/`410`) dan memicu finalisasi deterministik |
| `IT-06` | Submit ganda serentak (`POST /finish` 2×) | Keduanya mengembalikan hasil final identik dalam transaksi `FOR UPDATE`; hanya 1 skor tersimpan |
| `IT-07` | Koneksi putus & pulih | Antrean lokal mengirim jawaban tersimpan otomatis saat kembali online sebelum `expires_at`; jawaban lewat batas waktu diberi keterangan eksplisit |
| `IT-08` | Isolasi lintas akun | Akun Pasangan meminta `GET/PATCH/POST` pada `attemptId`, `shortlist`, `bookmark`, atau `checklist` milik Adit → ditolak `403`/`404` |
| `IT-09` | Zero-leak kunci jawaban saat ujian aktif | Respons `POST /api/attempts` dan `GET /api/attempts/[id]` pada mode ujian aktif **tidak mengandung** `correctKey`, `weights`, `explanation`, maupun `distractorNotes` |
| `IT-10` | Mode berdua (*opt-in* timbal balik, P1) | Ringkasan tidak tampil jika hanya 1 pihak setuju; tampil saat keduanya setuju; langsung hilang ketika salah satu mencabut |

### A.3 Uji Browser, Responsivitas & Aksesibilitas (Playwright)

| Viewport | Cakupan Uji |
| --- | --- |
| **375 px** (dan **360 px**) | Navigasi mobile ringkas, soal 1 kolom, timer tetap terbaca, tombol Seb/Ragu/Berikut mudah dijangkau (≥44 px), tidak ada *horizontal overflow*, filter formasi dalam drawer. |
| **768 px** | Transisi navigasi tablet, keterbacaan tabel perbandingan formasi dan panel nomor soal. |
| **1440 px** | Sidebar kiri, panel nomor soal di samping naskah ujian, panjang baris bacaan ≤68ch. |
| **Aksesibilitas (WCAG 2.2 AA)** | Navigasi penuh via keyboard (`Tab`, `Shift+Tab`, panah radio, `Enter`/`Space`), indikator `:focus-visible` kontras tinggi, rasio kontras ≥4.5:1, zoom 200% tanpa teks terpotong, `prefers-reduced-motion`, penanda status teks+ikon (bukan warna saja), operasi inti bebas hover/gestur. |
| **Keadaan Layar** | Verifikasi empty state, error state, koneksi putus, sesi kedaluwarsa, dan waktu ujian habis. |
| **Bukti Tangkapan Layar** | Wajib disimpan di Tahap 4 untuk: Beranda (`/`), Ujian aktif (`/ujian/[id]`), Hasil (`/hasil/[id]`), dan Formasi (`/formasi`) pada mobile & desktop. |

---

## Bagian B — Hasil Verifikasi Aktual

### Putaran Tahap 0 — 7 Desember 2026 (19:43 WIB)

| Item yang Diverifikasi | Status | Bukti / Catatan |
| --- | --- | --- |
| **Kelengkapan 13 berkas Bagian 10** | `lulus` | Seluruh 13 berkas (`docs/*.md`, `data/sources.json`, `data/formations.csv`, `README.md`) terverifikasi ada di workspace. |
| **Validitas JSON `data/sources.json`** | `lulus` | Lolos `json.load`: 27 sumber unik, 0 duplikasi `source_id`. |
| **Validitas CSV `data/formations.csv`** | `lulus` | Lolos `csv.DictReader`: 18 baris terverifikasi, 0 duplikasi `formation_id`, 0 referensi `source_id` putus, 0 ketidakcocokan kolom. |
### Putaran Tahap 1 — 7 Desember 2026 (20:25 WIB)

| Item yang Diverifikasi | Status | Bukti / Catatan |
| --- | --- | --- |
| **Backend Rust `Loco.rs 1.4` (`cargo test --test tahap1_tests`)** | `lulus` (5/5) | `test_closing_date_without_time_shows_jam_perlu_dicek`, `test_major_match_kemlu_equivalence_is_strictly_agency_scoped`, `test_real_dataset_validates_cleanly`, `test_idempotent_reimport_and_addendum_superseding`, `test_two_account_isolation_and_auth_guards` — semua lulus dalam 4,71 dtk (`stable-x86_64-pc-windows-msvc`). |
| **CLI Runbook Loco.rs (`db migrate`, `seed_users`, `validate_data`, `import_data` 2×)** | `lulus` | Migrasi `m20261207_000001_init_schema` diterapkan; 2 akun privat disiapkan; validasi lulus (27 sumber, 18 formasi, 16 jadwal); impor 2× idempoten menghasilkan 27 sumber, 5 instansi, 18 formasi, 108 kualifikasi, 16 jadwal, 3 ruleset. |
| **Frontend Build (`bun run build` — `tsc -b && vite build`)** | `lulus` | 0 error TypeScript; `index-*.js` 83,69 kB gzip, `EditorialStudyScene-*.js` 2,14 kB gzip (lazy), `three-*.js` 118,03 kB gzip (terpisah), font `Plus Jakarta Sans` & lisensi `public/licenses/` terbundel. |
| **QA Browser Langsung (`http://127.0.0.1:5150`, `1440x900` & `375x812`)** | `lulus` | Login Adit, Beranda (`Hari Ini` + WebGL Three.js `<canvas>` aktif), Formasi (18 baris, Simpan Shortlist, Bandingkan 2 formasi berdampingan), Jadwal (16 tahap), Checklist Pribadi (toggle tersimpan ke server), Audit Sumber (27 sumber), Logout bersih. 0 error konsol, 0 horizontal overflow pada `375px`. |

### Putaran Tahap 2, Redesign ARAS, Tahap 3 & Tahap 4 — 7 Desember 2026 (21:51 WIB)

| Item yang Diverifikasi | Status | Bukti / Catatan |
| --- | --- | --- |
| **Suite Uji Rust Lengkap (`cargo test --test tahap1_tests --test tahap2_tests --test tahap3_tests`)** | `lulus` (9/9) | Tahap 1 (5/5) + Tahap 2 (3/3: scoring kosong/maks/NAB tepat/gagal 1 bagian/Cum Laude/Disabilitas/ruleset lama + HTTP E2E zero-leak, `STALE_ANSWER`, `ATTEMPT_CLOSED`, idempotent finish, isolasi akun) + Tahap 3 (1/1: impor 140 soal SKD+SKB, latihan domain SKB `Latihan pendukung`, persetujuan timbal balik & pencabutan Mode Berdua). |
| **Impor Bank Soal Idempoten (`cargo run -- task import_questions`)** | `lulus` | `2 paket, 140 soal, 700 opsi` (110 SKD TA 2026 termasuk 6 SVG Figural/Matriks + 30 SKB Pranata Komputer Ahli Pertama). |
| **Frontend Production Build (`bun run build`)** | `lulus` | `tsc -b && vite build` lulus 0 error dalam 3,38 dtk (`ARAS` Liquid Glass + GSAP + KineticOpticalCanvas + Calm CAT UI). |
| **E2E Browser SKD CAT & SKB (`1440x900`)** | `lulus` | Alur `Login → Ikhtisar ARAS → Formasi → Pelajari SKB Jabatan Ini → SKB Teknis → Latihan Basis Data & SQL (scroll stabil melintasi detak timer) → Selesai → Hasil & Pembahasan` + alur `Diagnosis SKD 15 soal → Jawab & Ragu → Refresh bertahan → SVG Matriks → Selesai → Bookmark → Ulang Kesalahan`, 0 error konsol, zero-leak terkonfirmasi, mode ujian bebas kanvas animasi. |
| **Responsivitas Multi-Viewport (`375x812`, `768x1024`, `1440x900`)** | `lulus` | 0 horizontal overflow di seluruh 5 tab pada mobile `375px` (5 label navigasi bawah 1 baris rapi), tablet `768px`, dan desktop `1440px`. |
| **Aksesibilitas (WCAG 2.2 AA Spot-Check)** | `lulus` | Landmark `<header>`, `<nav>`, `<main>` lengkap; 0 kontrol tanpa label aksesibel; navigasi `Tab` menampilkan fokus jelas tanpa *focus trap*; `prefers-reduced-motion` & `prefers-reduced-transparency` ditangani. |
| **Isolasi Dua Akun (Adit ↔ Debby)** | `lulus` | Logout Adit → login Debby (`S-1 Informatika`) menampilkan `Riwayat (0)`, `Bookmark (0)`, kecocokan `Tercantum` pada BGN Prankom & `Padanan resmi` pada Kemlu PID; persetujuan Mode Berdua satu pihak tidak membocorkan ringkasan. |
