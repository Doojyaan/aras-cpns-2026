# Product Requirements Document (PRD) — Ruang Siap CPNS 2026

**Versi:** 1.0 (Tahap 0 — Menunggu Persetujuan)  
**Tanggal:** 7 Desember 2026 (`Asia/Jakarta`)  
**Nama Kerja:** Ruang Siap  
**Pengguna Awal:** 2 akun privat — Adit dan pasangan (latar pendidikan `Teknik Informatika` atau `Informatika`).

---

## 1. Latar Belakang dan Masalah

Persiapan seleksi CPNS Tahun Anggaran 2026 menghadapi tiga hambatan nyata:
1. **Materi belajar tersebar dan cepat usang:** KepmenPANRB Nomor 674 Tahun 2026 memperbarui rincian materi TIU (menambahkan *Penalaran Induktif* dan *Penalaran Matriks*) serta TKP (*Adaptasi terhadap Perkembangan TIK*), sehingga bank soal generik tahun lama tidak sepenuhnya selaras.
2. **Perbedaan nomenklatur ijazah lintas instansi:** Bukti riset 7 Desember 2026 menunjukkan bahwa `S-1 Informatika` dan `S-1 Teknik Informatika` diperlakukan berbeda di tiap instansi (mis. BGN `Pranata Komputer Ahli Pertama` mencantumkan `S-1 Informatika` tanpa `S-1 Teknik Informatika`, Kementan sebaliknya, Kejaksaan mencantumkan keduanya, dan Kemlu menerima `S-1 Informatika` sebagai padanan resmi `S-1 Teknik Informatika` khusus di lingkup Kemlu).
3. **Tenggat pendaftaran yang dekat (H-14 menuju 21 Desember 2026):** Pelamar perlu segera memilih formasi yang valid berdasarkan dokumen resmi, melengkapi checklist pendaftaran SSCASN, lalu fokus berlatih SKD (H-57 menuju 2 Februari 2027) dan SKB per jabatan (30 Maret – 6 April 2027).

**Tujuan Produk:** Menyediakan satu web app berbahasa Indonesia yang nyaman di HP maupun desktop agar Adit dan pasangan dapat langsung berlatih SKD/SKB, memantau progres masing-masing secara privat, dan mengambil keputusan pemilihan formasi berbasis bukti resmi yang bisa diaudit.

---

## 2. Pengguna dan Pengaturan Profil

| Pengguna | Kebutuhan Utama | Isolasi Data |
| --- | --- | --- |
| **Adit** | Mengatur nama prodi persis ijazah, jenjang, target formasi, latihan SKD/SKB, dan checklist dokumen pribadi | Akun, sesi ujian, jawaban, bookmark, catatan, dan shortlist sepenuhnya terisolasi per `user_id` di server |
| **Pasangan** | Sama seperti Adit dengan prodi/jenjang/target instansi yang bisa berbeda | Sama; berbagi progres ringkas bersifat *opt-in* (P1) dan dapat dicabut kapan saja |

**Pengaturan yang Dapat Diubah Kapan Saja (Tanpa Menghambat Riset Awal):**
- Nama panggilan, jenjang (`D-III`, `D-IV`, `S-1`, `S-2`), dan nama program studi **persis seperti pada ijazah**.
- Target jenis kebutuhan (`Umum`, `Cum Laude`, `Disabilitas`, `Putra/Putri Papua`) yang memengaruhi ambang batas simulasi SKD (KepmenPANRB 674/2026 Lampiran II).
- Target instansi, lokasi penempatan preferensi, dan tanggal ujian target pribadi.
- Seluruh tampilan waktu menggunakan `Asia/Jakarta` (WIB) dan penyimpanan menggunakan timestamp berzona (`timestamptz`).

---

## 3. Cakupan Belajar (Berbasis Bukti Resmi)

### 3.1 SKD (KepmenPANRB Nomor 674 Tahun 2026, Lampiran I Bagian F & Lampiran II)
- **TWK (30 soal; benar +5, salah/kosong 0; maks 150; NAB Umum 65):** Nasionalisme, Integritas, Bela Negara, Empat Konsensus Kebangsaan, Bahasa Indonesia.
- **TIU (35 soal; benar +5, salah/kosong 0; maks 175; NAB Umum 80):**
  - Verbal: Silogisme, Penalaran Induktif, Analitis.
  - Numerik: Berhitung, Deret Angka, Perbandingan Kuantitatif, Soal Cerita.
  - Figural: Serial, Analogi, Penalaran Matriks.
- **TKP (45 soal; bobot 1–5, kosong 0; maks 225; NAB Umum 166):** Pelayanan Publik, Jejaring Kerja, Sosial Budaya, Adaptasi terhadap Perkembangan TIK, Profesionalisme, Anti Radikalisme.
- **Durasi:** 100 menit (umum) / 130 menit (opsi aksesibilitas disabilitas sensorik netra pada kebutuhan khusus disabilitas).
- **Setiap topik mencakup:** tujuan belajar, ringkasan konsep ringkas, contoh beralasan, soal latihan orisinal, dan pembahasan yang mengajarkan pola menjawab beserta alasan mengapa pengecoh salah.

### 3.2 SKB per Jabatan
- Karena kisi-kisi resmi SKB CAT TA 2026 dari KemenPANRB **belum terbit per 7 Desember 2026**, modul SKB awal diberi label transparan **`Latihan pendukung`** (dengan asal regulasi instansi pembina dan tanggal pemeriksaan).
- Format simulasi SKB mengikuti KepmenPANRB 674/2026 Lampiran I Bagian G: 90 menit (120 menit akomodasi netra), 80 atau 100 soal sesuai karakter jabatan, benar `+5`, salah/kosong `0`.
- Tidak menebak skor integrasi final instansi, bobot tes tambahan yang belum diumumkan, atau peringkat pelamar nasional.

---

## 4. Prioritas Kebutuhan dan Kriteria Penerimaan

| Prioritas | ID | Fitur / Kebutuhan | Kriteria Penerimaan (Acceptance Criteria) |
| --- | --- | --- | --- |
| **P0** | `F-01` | **Profil pribadi & akses privat (2 pengguna)** | Login privat untuk Adit dan pasangan. Pengaturan nama panggilan, jenjang, prodi persis ijazah, kategori kebutuhan, target instansi, lokasi, dan tanggal ujian. Permintaan API akun B terhadap sesi/riwayat/shortlist akun A selalu ditolak (`403`/`404`) di server. |
| **P0** | `F-02` | **Beranda belajar ("Hari Ini")** | Menampilkan 1 aksi lanjut belajar utama (dari beranda ke soal pertama ≤2 klik/tindakan), ringkasan progres berbasis percobaan nyata, daftar topik terlemah setelah ambang minimum percobaan tercapai, dan tenggat resmi terdekat (bersumber). Pengguna baru tanpa riwayat langsung melihat CTA mulai diagnosis singkat. |
| **P0** | `F-03` | **Latihan & Simulasi CAT SKD** | Tersedia diagnosis singkat, latihan per topik, dan 1 paket penuh 110 soal (30/35/45, 100 menit) dari soal orisinal tertinjau. Mendukung navigasi nomor soal, tandai ragu, timer tersinkron dari tenggat server, simpan jawaban idempoten, dan lanjut sesi setelah refresh tanpa kehilangan jawaban. Mode latihan menampilkan pembahasan sesuai alur; mode ujian **tidak pernah** mengirim kunci/bobot/pembahasan ke browser sebelum sesi selesai. |
| **P0** | `F-04` | **Hasil, Analisis, dan Ulang Kesalahan** | Menampilkan skor per bagian (TWK/TIU/TKP), total kumulatif, lencana "Memenuhi ambang batas simulasi" sesuai `ruleset` & kategori kebutuhan yang dipilih (beserta catatan bahwa kelulusan nyata bergantung pemeringkatan 3×), pembahasan lengkap + alasan pengecoh, filter soal salah/ragu, bookmark soal, serta aksi "Ulangi topik terlemah". |
| **P0** | `F-05` | **Pencari Formasi & Perbandingan Syarat** | Filter berdasarkan jurusan/prodi, jenjang, instansi, jabatan, lokasi, jenis kebutuhan, dan status pendaftaran. Kartu & detail menampilkan label kecocokan berbasis bukti (**Tercantum**, **Padanan resmi**, **Perlu konfirmasi**, **Tidak tercantum**), kuota tanpa penggandaan, syarat tambahan, konflik/catatan verifikasi, tanggal pemeriksaan WIB, dan tautan langsung ke sumber resmi yang dapat dibuka. Mendukung simpan ke shortlist pribadi dan bandingkan 2–3 formasi berdampingan. |
| **P0** | `F-06` | **Modul SKB per Jabatan** | Pengguna memilih jabatan dari shortlist atau katalog terverifikasi (prioritas awal: *Pranata Komputer Ahli Pertama* atau *Sandiman Ahli Pertama*). Menampilkan asal & status kisi-kisi (termasuk lencana **Latihan pendukung**), ringkasan materi bersumber, dan sesi latihan teknis terkait dengan pembahasan. |
| **P0** | `F-07` | **Jadwal Resmi & Checklist Pendaftaran** | Menampilkan tenggat per instansi (beserta jarak hari dari tanggal hari ini WIB dan label "Jam perlu dicek" bila sumber tidak memuat jam tutup), tautan langsung ke pengumuman resmi dan portal SSCASN, serta checklist dokumen berbasis centang lokal/server. **Tidak ada** fitur unggah ijazah/KTP/transkrip dan **tidak ada** input NIK. |
| **P1** | `F-08` | **Rencana Belajar Mingguan & Mode Berdua** | Rencana target soal/topik mingguan yang bisa diedit. Ringkasan progres (mis. jumlah sesi minggu ini & kesiapan topik, bukan skor mentah kompetitif) hanya terlihat oleh pasangan bila **kedua akun** mengaktifkan persetujuan berbagi, dan dapat dicabut sepihak kapan saja. |
| **P1** | `F-09` | **Ketahanan Koneksi Buruk** | Antrean lokal jawaban sementara (`localStorage`/IndexedDB) saat offline/jaringan lambat dengan indikator status sinkronisasi eksplisit ("Tersimpan di perangkat, menunggu koneksi"). Kebijakan eksplisit: saat tenggat server berakhir, hanya jawaban yang telah diterima server sebelum batas waktu + tenggang sinkron yang dihitung. |

---

## 5. Urutan MVP dan Batas Ruang Lingkup

### Urutan Penyampaian MVP
1. **Fondasi & Katalog Formasi/Jadwal Resmi** (karena tenggat pendaftaran 21 Desember 2026 tinggal 14 hari).
2. **Alur Belajar & Simulasi CAT SKD** (menuju pelaksanaan SKD 2–21 Februari 2027).
3. **Modul SKB per Jabatan** (menuju SKB 30 Maret – 6 April 2027).

### Secara Eksplisit di Luar MVP
- Sistem pembayaran, langganan, atau fitur transaksi komersial.
- Papan peringkat (*leaderboard*) publik atau fitur media sosial.
- Chatbot AI atau generator soal otomatis tanpa peninjauan manusia.
- Integrasi otomatis pendaftaran SSCASN, pengisian NIK, atau unggah dokumen pribadi (ijazah/KTP/SWAFOTO).
- Aplikasi mobile native (cukup responsive web app yang nyaman di 360–430 px).

---

## 6. Ukuran Keberhasilan Produk (MVP)

| Metrik | Target | Cara Uji |
| --- | --- | --- |
| **Kecepatan mulai belajar** | Dari beranda ke soal pertama dalam **≤ 2 tindakan** (klik/ketuk) | Uji manual & Playwright E2E di 375 px dan 1440 px |
| **Keandalan sesi ujian** | **0 jawaban hilang** setelah refresh halaman pada sesi aktif; skor dihitung deterministik di server | Uji integrasi + Playwright reload test |
| **Aksi belajar terarah** | Setiap hasil latihan/simulasi dengan jawaban salah menyorot **≥ 1 topik prioritas ulang** | Uji integrasi & E2E alur Hasil → Ulang Topik |
| **Auditabilitas formasi** | **100%** kartu formasi berstatus `terverifikasi` memiliki `source_url` resmi yang dapat dibuka & tanggal cek WIB | Uji otomatis validasi dataset & UI test |
| **Keamanan & privasi** | **0 kebocoran kunci jawaban** pada payload ujian aktif; **0 akses lintas akun** | Uji integrasi API & inspeksi respons jaringan |

---

## 7. Status Keputusan Tahap 0

1. **Arsitektur stack — SUDAH DIPUTUSKAN (7 Des 2026):** Menggunakan **Rust (`Loco.rs 1.4` — Laravel versi Rust, Axum + SeaORM) + SQLite WAL (zero-install, siap pindah PostgreSQL) + React (Vite + TypeScript) + Three.js** sesuai arahan pengguna agar super enteng.
2. **Aset visual beranda — SUDAH DIPUTUSKAN (7 Des 2026):** Menggunakan komponen **Three.js** editorial ringan (`EditorialStudyScene`, lazy-loaded di Masuk/Beranda, nonaktif saat Ujian CAT).
3. **Pilihan modul SKB perdana (Tahap 3) — Menunggu konfirmasi (default rekomendasi: `Pranata Komputer Ahli Pertama`):** Apakah ingin memakai **Pranata Komputer Ahli Pertama** atau **Sandiman Ahli Pertama**?
4. **Nama prodi persis ijazah & jenjang awal** untuk Adit dan pasangan *(opsional — dapat diatur kapan saja di halaman Pengaturan)*.
