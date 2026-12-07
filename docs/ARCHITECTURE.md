# Arsitektur Sistem — Ruang Siap CPNS 2026

**Tanggal Pembaruan:** 7 Desember 2026 (`Asia/Jakarta`)  
**Gaya Arsitektur:** Monolit Modular **Rust (Loco.rs — "Laravel versi Rust")** + **React (Vite + TypeScript) + Three.js** + **SQLite (WAL mode, siap PostgreSQL)** — super ringan (*enteng*), satu biner backend, tanpa microservices.

---

## 1. Perbandingan Alternatif Stack

| Aspek | Opsi A (Dipilih Pengguna): Rust (`Loco.rs 1.4` — Axum + SeaORM) + SQLite (siap PostgreSQL) + React/Vite/TS + Three.js | Opsi B (Alternatif Awal): Next.js App Router (TS) + PostgreSQL + Drizzle ORM |
| --- | --- | --- |
| **Konsep Framework** | **Loco.rs** (*"The one-person framework for Rust"*, konvensi setara Laravel/Rails: `controllers/`, `models/`, `tasks/`, `migration/`, `config/`, dibangun di atas Axum + SeaORM). | Full-stack Node.js/React dalam satu runtime JavaScript. |
| **Keringanan & Performa** | **Sangat enteng:** memori idle kecil (~10–25 MB RAM untuk biner Rust), startup instan, zero-GC pause, aman tipe di compile-time (`rustc 1.100.0` sudah terpasang lokal). | Memori runtime Node.js lebih besar (~150–300 MB) + butuh proses DB terpisah. |
| **Basis Data & Setup Lokal** | **SQLite** (mode WAL, `PRAGMA foreign_keys = ON`, 1 berkas lokal `data/ruang_siap.db`, nol instalasi server DB). Karena memakai **SeaORM**, migrasi ke **PostgreSQL** cukup mengganti `DATABASE_URL` tanpa menulis ulang logika bisnis. | Memerlukan PostgreSQL lokal atau Docker container aktif setiap kali menjalankan aplikasi. |
| **Frontend & Visual 3D** | **React + Vite + TypeScript + Tailwind CSS v4 + Three.js** — SPA cepat untuk UI belajar editorial + elemen 3D Three.js ringan di beranda/login; di produksi disajikan langsung oleh server statis Loco/Axum (1 port tunggal). | React via Next.js App Router (SSR/RSC). |
| **Biaya Operasional** | **Rp0** lokal maupun self-hosted LAN (bisa dibuka dari HP & desktop dalam jaringan lokal atau tunnel pribadi). | **Rp0** lokal, biaya hosting lebih tinggi jika butuh RAM besar. |
| **Keputusan** | **Dipilih sesuai arahan pengguna (7 Des 2026).** | Disimpan sebagai pembanding historis Tahap 0. |

### Komponen Stack Utama (Opsi A)
- **Backend Framework:** `loco-rs 1.4.0` (mengaktifkan fitur ramping `auth_session`, `cli`, `with-db`, `db-sqlite`, `db-postgres`, `compression`, `testing`; menonaktifkan fitur berat tak terpakai seperti `mailer`/`storage_aws_s3` agar kompilasi cepat dan biner tetap kecil).
- **ORM & Migrasi:** `sea-orm` + `sea-orm-migration` (migrasi SQL/kode terversi otomatis saat boot/CLI).
- **Autentikasi Privat (2 Akun):** Password di-hash dengan **Argon2** (bawaan `loco-rs`), sesi disimpan di tabel `sessions` + cookie `HttpOnly`, `SameSite=Lax`, `Secure` (di produksi) bertanda tangan kriptografis (`axum-extra` signed cookie). Tidak ada registrasi publik; akun `Adit` dan `Pasangan` dibuat lewat CLI task `cargo loco task seed_users` dengan kredensial dari `.env`.
- **Frontend:** `frontend/` menggunakan **React 19 + Vite + TypeScript (strict) + Tailwind CSS v4 + Lucide React + Three.js (`three`)**.
- **Pengujian:** `cargo test` (unit test mesin penilaian murni & uji integrasi HTTP `axum-test` dengan SQLite in-memory/file uji terisolasi), `vitest` (komponen/utilitas frontend), dan **Playwright** (uji E2E browser 375 px, 768 px, 1440 px + aksesibilitas).

---

## 2. Diagram Konteks dan Komponen

### 2.1 Diagram Konteks

```mermaid
flowchart LR
    Learners["Adit dan Pasangan (Browser HP dan Desktop)"] --> Web["React + Vite + Three.js Frontend"]
    Web --> API["Backend Rust Loco.rs (Axum HTTP API + Static Assets)"]
    API --> Auth["Modul Auth (Argon2 + Signed Session Cookie)"]
    API --> Catalog["Modul Catalog (Formasi, Jadwal, Checklist)"]
    API --> Content["Modul Content (Materi SKD/SKB dan Bank Soal)"]
    API --> Exam["Modul Assessment (Latihan dan Simulasi CAT)"]
    API --> Progress["Modul Progress (Hasil, Bookmark, Rencana)"]
    Exam --> Score["Mesin Penilaian Murni Berversi (Rust Pure Module)"]
    Auth --> DB[("SQLite WAL / PostgreSQL via SeaORM")]
    Catalog --> DB
    Content --> DB
    Exam --> DB
    Progress --> DB
    Official["Portal Resmi SSCASN dan Pengumuman Instansi"] --> Import["CLI Task: cargo loco task import_data"]
    Import --> Review["Validasi Skema dan Deduplikasi"]
    Review --> DB
```

### 2.2 Struktur Proyek Monorepo Ringkas (Gaya Laravel / Loco)

```text
CPNS/
├── backend/                     # Aplikasi Rust (Loco.rs 1.4)
│   ├── config/                  # Konfigurasi development.yaml / test.yaml (DATABASE_URL, cookie)
│   ├── migration/               # SeaORM migrations terversi (m20261207_*)
│   └── src/
│       ├── controllers/         # HTTP handlers (auth, catalog, content, assessment, progress)
│       ├── models/              # SeaORM entities & query terisolasi per user_id
│       ├── services/            # Logika domain modular (auth, catalog, content, assessment, progress)
│       │   └── scoring.rs       # Mesin penilaian fungsi murni (100% unit-tested)
│       ├── tasks/               # CLI tasks gaya Artisan (seed_users, validate_data, import_data)
│       └── middleware/          # Auth session extractor & security headers
├── frontend/                    # React + Vite + TypeScript + Tailwind + Three.js
│   └── src/
│       ├── pages/               # HariIni, Belajar, Ujian, Hasil, Formasi, Jadwal, Pengaturan
│       ├── components/          # UI editorial, CAT nav, formasi compare
│       ├── three/               # EditorialStudyScene.tsx (Three.js ringan, nonaktif saat Ujian)
│       └── lib/                 # API client, offline queue, formatter WIB Asia/Jakarta
├── data/                        # Dataset resmi terverifikasi (sources.json, formations.csv, questions)
└── docs/                        # Dokumentasi spesifikasi, riset, dan QA
```

---

## 3. Alur Ujian Otoritatif di Server (Sequence Diagram)

```mermaid
sequenceDiagram
    participant B as Browser React
    participant A as Controller Assessment (Rust/Loco)
    participant S as scoring.rs (Fungsi Murni)
    participant D as SQLite WAL / PostgreSQL

    B->>A: POST /api/attempts (mode, ruleset_code, topic_ids)
    A->>D: Cek sesi user dan ambil soal status=published
    A->>D: Simpan attempt (started_at, expires_at, ruleset_id) dan attempt_items
    A-->>B: Kirim attempt_id, expires_at, soal TANPA kunci/bobot/pembahasan

    loop Setiap perubahan pilihan atau tanda ragu
        B->>A: PATCH /api/attempts/:id/answers (item_id, selected_option, is_flagged, client_version)
        A->>D: Cek kepemilikan user_id, status=in_progress, now <= expires_at + 10s
        A->>D: Update bersyarat WHERE answer_version < client_version (deteksi tab usang)
        A-->>B: 200 OK (saved_version, saved_at_wib) atau 409 Conflict (server_state)
    end

    B->>A: POST /api/attempts/:id/finish (idempoten)
    A->>D: BEGIN IMMEDIATE TRANSACTION (kunci tulis atomik)
    alt Sudah berstatus submitted / expired_finalized
        A-->>B: Kembalikan hasil final stabil yang sudah tersimpan
    else Masih in_progress
        A->>S: Hitung skor murni TWK/TIU/TKP & status NAB sesuai ruleset dan kategori kebutuhan
        S-->>A: AttemptResult deterministik
        A->>D: Simpan result_json, status=submitted, finished_at lalu COMMIT
        A-->>B: 200 OK + skor lengkap + kunci dan pembahasan
    end
```

---

## 4. Kebijakan Keamanan, Konkurensi, Three.js, dan Ketahanan Sesi

### 4.1 Zero-Leak Kunci Jawaban saat Ujian Aktif
- Struct respons Rust (`ActiveExamItemResponse`) secara ketat di level tipe (*compile-time*) hanya memiliki field `item_id`, `item_order`, `section`, `stem_md`, `asset_url`, `asset_alt_text`, `options`, `selected_option`, `is_flagged`, dan `answer_version`. Field `scoring_json`, `explanation_md`, dan `distractor_notes_json` **tidak ada di struct** sehingga mustahil bocor ke JSON saat sesi ujian aktif.

### 4.2 Otoritas Waktu, Multi-Tab, dan Transaksi Atomik
- Server menetapkan `started_at` dan `expires_at` dalam UTC (`chrono::DateTime<Utc>`); klien menampilkan hitung mundur berdasarkan `expires_at - server_now` dalam format `tabular-nums`.
- Finalisasi `POST /api/attempts/:id/finish` dijalankan dalam transaksi atomik (`BEGIN IMMEDIATE` di SQLite / `FOR UPDATE` di PostgreSQL) sehingga klik ganda atau submit simultan dari dua tab selalu menghasilkan tepat satu skor final yang stabil.
- Multi-tab memakai `answer_version` monotonik; permintaan dengan `client_version <= stored_version` mengembalikan `409 Conflict` beserta state terbaru server.

### 4.3 Ketahanan Koneksi Buruk (Offline Queue)
- Browser menyimpan antrean sementara di `localStorage` (`ruangsiap:queue:<attemptId>`) saat offline dengan status UI `"Tersimpan di perangkat · Menunggu koneksi"`. Saat online kembali, antrean dikirim berurutan.
- Kebijakan batas waktu transparan: hanya jawaban yang diterima server hingga `expires_at + 10 detik` yang masuk penilaian final.

### 4.4 Disiplin Penggunaan Three.js (Enteng & Tanpa Gangguan Ujian)
- Modul Three.js di-import secara **lazy (`React.lazy` + code splitting)** sehingga halaman Ujian CAT sama sekali tidak memuat bundle Three.js (`0 KB` overhead saat ujian!).
- Kanvas WebGL hanya aktif di layar non-ujian (**Hari Ini** / **Masuk**), dibatasi `devicePixelRatio <= 1.5`, mematikan loop render ketika tab tidak terlihat (`document.visibilityState === 'hidden'`) atau saat `prefers-reduced-motion: reduce`, dan jatuh kembali (*fallback*) mulus ke grafis editorial statis bila WebGL tidak didukung.

### 4.5 Isolasi Akun & Privasi
- Extractor middleware Rust `AuthUser` memvalidasi cookie sesi bertanda tangan pada setiap endpoint privat; seluruh query repository wajib menyertakan filter `user_id == auth_user.id`.
- Tanpa input NIK, tanpa unggah ijazah/KTP, dan kredensial/rahasia hanya disimpan di `.env` (masuk `.gitignore`).
