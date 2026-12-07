# Desain Produk & Sistem Antarmuka — Ruang Siap CPNS 2026

**Arah Visual:** *Ruang Belajar Editorial* — tenang, terstruktur, berfokus pada keterbacaan naskah soal dan kejelasan keputusan formasi.  
**Standar Aksesibilitas:** WCAG 2.2 Level AA (`SRC-TECH-WCAG-22`).  
**Viewport Wajib:** Mobile `360–430 px`, Tablet `768 px`, Desktop `1440 px`.

---

## 1. Prinsip Desain & Identitas Visual

1. **Editorial, bukan dashboard penuh kartu:** Gunakan tipografi tegas, garis tipis (`1px solid`), spasi lapang, dan tata letak kolom terarah alih-alih puluhan kartu bershadow atau gradien dekoratif.
2. **Hening saat ujian:** Di layar **Ujian**, singkirkan navigasi promosi, animasi dekoratif, dan elemen yang memicu kecemasan. Tampilkan hanya soal, pilihan, navigasi nomor, status simpan, dan timer tabular.
3. **Semantik status selalu ganda (warna + teks + ikon):** Tidak pernah mengandalkan warna saja (penting untuk buta warna dan layar terang/redup).
4. **Identitas mandiri:** Warna dan tata letak Ruang Siap jelas berbeda dari portal resmi pemerintah (`sscasn.bkn.go.id` / `.go.id`) agar pengguna tidak pernah keliru mengira sedang berada di situs resmi pendaftaran.

### Token Visual

| Token | Nilai | Penggunaan | Kontras terhadap `#F8F7F2` |
| --- | --- | --- | --- |
| `--bg-canvas` | `#F8F7F2` | Latar utama (gading pucat / kertas editorial) | — |
| `--bg-surface` | `#FFFFFF` | Permukaan panel ujian, tabel perbandingan, drawer | — |
| `--bg-subtle` | `#EFECE3` | Latar baris aktif, blok kutipan aturan, tag netral | — |
| `--text-primary` | `#182825` | Teks utama, judul, naskah soal (tinta gelap) | `14.5:1` (AAA) |
| `--text-secondary` | `#465954` | Label metadata, tanggal cek, keterangan sumber | `6.8:1` (AA+) |
| `--border-hairline` | `#D7D3C7` | Garis pemisah struktural `1px` | — |
| `--accent-primary` | `#174C43` | Aksi utama (tombol primer, tab aktif, fokus) | `9.2:1` (AAA) |
| `--accent-hover` | `#103831` | Status hover tombol primer | — |
| `--status-verified` | `#1B5E3A` / `#E7F4EC` | Lencana `Terverifikasi`, `Tercantum`, `Memenuhi NAB` | `7.4:1` |
| `--status-warn` | `#8A4B08` / `#FDF3E3` | Lencana `Padanan resmi`, `Perlu konfirmasi`, `Ragu-ragu`, tenggat ≤14 hari | `6.2:1` |
| `--status-danger` | `#991B1B` / `#FDECEC` | Lencana `Tidak tercantum`, `Belum memenuhi NAB`, error koneksi | `7.5:1` |
| `--status-info` | `#1E40AF` / `#EAF0FD` | Lencana `Latihan pendukung`, `Menunggu publikasi` | `7.9:1` |

### Tipografi & Ritme
- **Font Utama:** `Plus Jakarta Sans` (beban `400`, `500`, `600`, `700`) dengan fallback `system-ui, sans-serif`.
- **Angka Tabular:** `font-variant-numeric: tabular-nums` wajib pada timer ujian, skor TWK/TIU/TKP, nomor soal, kuota formasi, dan hitung mundur hari.
- **Panjang Baris Bacaan:** `max-width: 68ch` pada naskah soal, ringkasan materi, dan pembahasan agar nyaman dibaca tanpa kelelahan mata.
- **Target Sentuh / Klik:** Minimal `44px × 44px` pada seluruh tombol, opsi jawaban, tab navigasi, dan nomor soal.
- **Gerakan & Elemen 3D (Three.js):** Elemen visual 3D prosedural ringan (`EditorialStudyScene` berpalet gading `#F8F7F2` dan hijau tua `#174C43`, bentuk geometris buku catatan & kisi belajar tenang) ditampilkan secara opsional dan *lazy-loaded* hanya di layar **Masuk** dan area header/empty state **Hari Ini**. Elemen 3D **tidak pernah** dimuat di layar **Ujian CAT**, berhenti beranimasi saat `@media (prefers-reduced-motion: reduce)`, dan memiliki fallback SVG editorial jika WebGL tidak tersedia.

---

## 2. Peta Navigasi & Struktur Informasi

| Tujuan | Rute | Navigasi Desktop (Sidebar Kiri `240px`) | Navigasi Mobile (Bottom Bar 5 Tab + Pengaturan di Header) |
| --- | --- | --- | --- |
| **Hari Ini** | `/` | Beranda + aksi lanjut belajar + tenggat | Tab 1: `Hari Ini` |
| **Belajar SKD/SKB** | `/belajar` | Katalog topik SKD (TWK/TIU/TKP) & modul SKB | Tab 2: `Belajar` |
| **Ujian** | `/ujian` & `/ujian/[attemptId]` | Daftar simulasi & mode layar penuh saat aktif | Tab 3: `Ujian` (bottom bar disembunyikan saat ujian aktif) |
| **Hasil** | `/hasil` & `/hasil/[attemptId]` | Riwayat skor, analisis salah, bookmark | Diakses dari selesai ujian & tab `Belajar`/`Hari Ini` |
| **Formasi** | `/formasi` & `/formasi/[id]` | Pencari formasi, perbandingan, jadwal & checklist | Tab 4: `Formasi` |
| **Jadwal & Checklist** | `/jadwal` | Tenggat resmi instansi & checklist SSCASN | Tab 5: `Jadwal` |
| **Pengaturan** | `/pengaturan` | Profil prodi ijazah, target ujian, mode berdua (P1) | Ikon profil di bilah atas mobile |

---

## 3. Wireframe Mobile (375 px) dan Desktop (1440 px)

### 3.1 Layar "Hari Ini" (`/`)

```text
MOBILE (375px)                                  DESKTOP (1440px)
+-----------------------------------+           +------------+----------------------------------------------+
| Ruang Siap          [Adit · Profil]|           | Ruang Siap | Selamat sore, Adit             [Profil: S-1] |
+-----------------------------------+           |            +----------------------------------------------+
| [!] TENGGAT TERDEKAT (7 Des 2026) |           | > Hari Ini | [!] Tenggat Pendaftaran SSCASN: 21 Des 2026  |
| Pendaftaran SSCASN: 21 Des 2026   |           |   Belajar  |     Sisa 14 hari · Jam perlu dicek [Lihat]   |
| Sisa 14 hari · Cek Checklist  [>] |           |   Ujian    +----------------------------------------------+
+-----------------------------------+           |   Formasi  | LANJUTKAN BELAJAR        | RINGKASAN PROGRES |
| LANJUTKAN BELAJAR                 |           |   Jadwal   | Diagnosis SKD TA 2026    | Sesi selesai: 0   |
| Diagnosis Singkat SKD (15 soal)   |           |   -------- | 15 soal · ~15 menit      | Akurasi: —        |
| Ukur kesiapan TWK, TIU, TKP awal  |           |   Pengatur | [ Mulai Diagnosis SKD ]  | Topik lemah:      |
| [     Mulai Diagnosis SKD       ] |           |            |                          | (Butuh 1 sesi)    |
+-----------------------------------+           |            +--------------------------+-------------------+
| RINGKASAN PROGRES                 |           |            | FORMASI TERPILIH (SHORTLIST)                 |
| Sesi: 0 | Topik lemah: Belum ada  |           |            | - Kejaksaan RI · Sandiman Ahli Pertama [260] |
+-----------------------------------+           |            |   S-1 Inf: Tercantum | S-1 TI: Tercantum     |
| FORMASI DISIMPAN (2)              |           |            | - BGN · Pranata Komputer Ahli Pertama [26]   |
| 1. Kejaksaan · Sandiman [260]     |           |            +----------------------------------------------+
| 2. Kementan · Prankom [15 unit]   |           +------------+----------------------------------------------+
+-----------------------------------+
| [Hari] [Belajar][Ujian][Form][Jdw]|
+-----------------------------------+
```

### 3.2 Layar "Belajar SKD/SKB" (`/belajar`)

```text
MOBILE (375px)                                  DESKTOP (1440px)
+-----------------------------------+           +------------+----------------------------------------------+
| Belajar             [SKD] [SKB]   |           | Sidebar    | Belajar           [ SKD TA 2026 ] [ SKB ]    |
+-----------------------------------+           |            +----------------------------------------------+
| Aturan: KepmenPANRB 674/2026      |           |            | Tab SKD: [Semua] [TWK] [TIU] [TKP]           |
| [TWK] [TIU] [TKP]                 |           |            |----------------------------------------------|
|-----------------------------------|           |            | TIU — Penalaran Induktif (Materi Baru 2026)  |
| TIU · Penalaran Induktif [Baru]   |           |            | Tujuan: Menarik generalisasi dari pola data  |
| Latihan: 0/10 · Akurasi: —        |           |            | [ Baca Ringkasan ]   [ Latihan 10 Soal ]     |
| [Ringkasan]  [Latihan 10 Soal]    |           |            |----------------------------------------------|
|-----------------------------------|           |            | Tab SKB (Badge: Latihan pendukung — kisi-kisi|
| TIU · Penalaran Matriks [Baru]    |           |            | TA 2026 belum terbit per 7 Des 2026)         |
| [Ringkasan]  [Latihan 10 Soal]    |           |            | Jabatan: [Pranata Komputer Ahli Pertama v]   |
+-----------------------------------+           |            | Sumber: Peraturan BPS 7/2023, Perpres SPBE   |
                                                +------------+----------------------------------------------+
```

### 3.3 Layar "Ujian CAT" (`/ujian/[attemptId]`)

```text
MOBILE (375px) — Fokus Penuh, Tanpa Bottom Bar  DESKTOP (1440px) — 2 Kolom (Naskah + Panel Nomor)
+-----------------------------------+           +------------------------------------+----------------------+
| SKD CAT · No 14/110    [01:24:18] |           | Simulasi SKD TA 2026 (Kebutuhan:   | WAKTU TERSISA        |
| Status: Tersimpan · [Daftar Soal] |           | Umum) · Status: Tersimpan 19:42 WIB| 01:24:18             |
+-----------------------------------+           +------------------------------------+----------------------+
| TIU · Penalaran Induktif          |           | Soal 14 dari 110 · TIU             | NAVIGASI SOAL        |
|                                   |           |                                    | [1][2][3][4][5]      |
| Perhatikan pola data layanan      |           | Perhatikan pola data layanan       | [6][7][8][9][10]     |
| berikut... (max 68ch, 16px)       |           | berikut...                         | [11][12][13][14*][15]|
|                                   |           |                                    | ...                  |
| ( ) A. Pilihan pertama            |           | ( ) A. Pilihan pertama             |                      |
| (*) B. Pilihan kedua              |           | (*) B. Pilihan kedua               | Legenda:             |
| ( ) C. Pilihan ketiga             |           | ( ) C. Pilihan ketiga              | [■] Dijawab (42)     |
| ( ) D. Pilihan keempat            |           | ( ) D. Pilihan keempat             | [?] Ragu-ragu (3)    |
| ( ) E. Pilihan kelima             |           | ( ) E. Pilihan kelima              | [ ] Belum (65)       |
|                                   |           |                                    |                      |
| [ ] Tandai Ragu-ragu              |           | [ ] Tandai Ragu-ragu               | [ Selesaikan Ujian ] |
+-----------------------------------+           | [ < Sebelumnya ]  [ Berikutnya > ] |                      |
| [ < Seb ] [ Ragu ] [ Berikut > ]  |           +------------------------------------+----------------------+
+-----------------------------------+
```

### 3.4 Layar "Hasil & Ulang Kesalahan" (`/hasil/[attemptId]`)

```text
MOBILE & DESKTOP (Ringkasan Skor + Analisis + Pembahasan)
+-------------------------------------------------------------------------+
| HASIL SIMULASI SKD TA 2026 · 7 Des 2026, 21:15 WIB                      |
| Aturan: KepmenPANRB 674/2026 (Kebutuhan Umum)                           |
| [✓ Memenuhi ambang batas simulasi]                                      |
| Catatan: Kelolosan nyata ke SKB juga bergantung pemeringkatan maks 3x.  |
+-------------------+-------------------+-------------------+-------------+
| TWK               | TIU               | TKP               | TOTAL       |
| 95 / 150 (NAB 65) | 125 / 175 (NAB 80)| 184 / 225 (NAB166)| 404 / 550   |
| [Memenuhi]        | [Memenuhi]        | [Memenuhi]        |             |
+-------------------+-------------------+-------------------+-------------+
| TOPIK PRIORITAS ULANG                                                   |
| 1. TIU · Penalaran Matriks (Akurasi 40%)         [ Ulangi Topik Ini ]   |
| 2. TWK · Empat Konsensus Kebangsaan (Akurasi 60%)[ Ulangi Topik Ini ]   |
+-------------------------------------------------------------------------+
| PEMBAHASAN SOAL · Filter: [Semua] [Salah (18)] [Ragu (4)] [Bookmark (3)]|
| Soal #14 · Jawaban Anda: B (Salah) · Kunci: C       [ ☆ Simpan Bookmark]|
| Pembahasan: ... | Mengapa B kurang tepat: ...                           |
+-------------------------------------------------------------------------+
```

### 3.5 Layar "Formasi & Perbandingan" (`/formasi`) & "Pengaturan" (`/pengaturan`)

```text
FORMASI (Desktop 1440px; di Mobile filter masuk Drawer)
+-------------------------------------------------------------------------+
| Pencari Formasi CPNS TA 2026 · Diperiksa: 7 Des 2026 WIB                |
| Profil aktif: Adit (S-1 Teknik Informatika)  [Ubah di Pengaturan]       |
| Filter: [Prodi v] [Jenjang v] [Instansi v] [Jenis Kebutuhan v] [Cari]   |
+-------------------------------------------------------------------------+
| Kejaksaan RI · Sandiman Ahli Pertama                  [Terverifikasi]   |
| Kuota: 260 (226 Umum, 26 Cum Laude, 8 Papua) · Tutup: 21 Des 2026       |
| Kecocokan: [✓ Tercantum: S-1 Teknik Informatika & S-1 Informatika]      |
| Syarat kunci: IPK ≥3,00 · TOEFL ≥450 · BMI 18,5–28 · SKB + Praktik      |
| [ Simpan Shortlist ] [ Bandingkan ] [ Buka Pengumuman Resmi ↗ ]         |
+-------------------------------------------------------------------------+
| BANDINGKAN FORMASI (2–3 kolom berdampingan)                             |
| Kriteria | Kejaksaan (Sandiman) | BGN (Prankom)    | Kemlu (PID)        |
| Prodi    | S-1 Inf & TI         | S-1 Inf saja     | S-1 TI (+Padanan)  |
| IPK/Eng  | ≥3,00 / TOEFL ≥450   | ≥3,00 / Non-Eng  | ≥2,80 / TOEFL ≥475 |
| SKB      | CAT+Praktik+Waw+Kes  | 100% CAT BKN     | CAT + SKB Kemlu    |
+-------------------------------------------------------------------------+
```

---

## 4. Alur Pengguna Kritis

1. **Alur Belajar Cepat (≤ 2 tindakan):** `Hari Ini (/)` → klik **"Mulai Diagnosis SKD"** atau **"Lanjutkan Latihan"** → langsung masuk soal #1 (`/ujian/[attemptId]`).
2. **Alur Ujian Tahan Refresh:** Pilih jawaban → kirim `PATCH /api/attempts/[id]/answers` dengan `clientVersion` → indikator berubah `"Menyimpan..."` → `"Tersimpan HH:mm WIB"` → saat refresh, server memulihkan soal terakhir, pilihan tersimpan, tanda ragu, dan sisa waktu dari `expires_at` server.
3. **Alur Keputusan Formasi:** `Formasi (/formasi)` → filter sesuai ijazah → baca lencana kecocokan + syarat tambahan + klik tautan sumber resmi → simpan ke shortlist → klik **Bandingkan** → buka **Jadwal & Checklist** untuk menandai kesiapan dokumen sebelum daftar mandiri di SSCASN.

---

## 5. Matriks Keadaan Layar (Edge States) dan Copy Bahasa Indonesia

| Keadaan | Perilaku UI | Copy Standar Bahasa Indonesia |
| --- | --- | --- |
| **Kosong (Belum ada latihan)** | Tampilkan ajakan diagnosis singkat + penjelasan format SKD 2026 | *"Belum ada riwayat latihan. Mulai diagnosis singkat 15 soal untuk melihat topik prioritasmu."* |
| **Kosong (Filter formasi nihil)** | Tampilkan saran longgarkan filter + tautan cek SSCASN langsung | *"Tidak ada formasi terverifikasi yang cocok dengan saringan ini. Coba ubah kata kunci atau periksa langsung di SSCASN."* |
| **Memuat (Loading)** | Skeleton baris tenang tanpa spinner berputar berlebihan | *"Memuat data..."* |
| **Gagal (Error API/Server)** | Pesan jelas + tombol muat ulang tanpa menghapus jawaban di memori lokal | *"Gagal terhubung ke server. Jawaban terakhirmu masih aman di perangkat ini. [Coba Lagi]"* |
| **Sesi Login Kedaluwarsa** | Modal non-destruktif; simpan draft lokal sebelum arahkan ke login | *"Sesi masuk telah berakhir. Masuk kembali untuk melanjutkan tanpa kehilangan progres tersimpan."* |
| **Koneksi Terputus saat Ujian** | Banner kuning permanen di header ujian + simpan antrean lokal + auto-retry saat online | *"Koneksi terputus. Jawaban disimpan sementara di perangkat dan akan dikirim ulang otomatis saat terhubung."* |
| **Waktu Ujian Habis** | Timer mencapai `00:00:00` → kunci input → panggil `POST /finish` otomatis → tampilkan hasil | *"Waktu ujian berakhir. Jawaban yang telah diterima server sedang dinilai."* |
| **Data Resmi Berubah / Ada Konflik** | Banner info berbingkai pada kartu/detail formasi dengan tautan dokumen revisi | *"Ada pembaruan atau catatan konfirmasi pada pengumuman resmi. Periksa dokumen sumber sebelum mendaftar."* |
| **Jam Penutupan Tidak Tersedia** | Tampilkan tanggal penutupan + label eksplisit tanpa mengarang jam | *"Tutup: 21 Desember 2026 · Jam perlu dicek di SSCASN"* |
| **Soal Figural TIU** | Sajikan SVG/grafis vektor tajam beresolusi tinggi + deskripsi teks terstruktur pada mode latihan untuk membantu belajar pola | *"Perhatikan perubahan bentuk pada setiap baris dan kolom matriks berikut."* |
