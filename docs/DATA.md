# Rancangan Data, Skema, dan Tata Kelola Pembaruan — Ruang Siap CPNS 2026

**Tanggal Pembaruan:** 7 Desember 2026  
**Mesin Basis Data & ORM:** **SQLite 3 (WAL mode, `PRAGMA foreign_keys = ON`)** untuk lokal yang super ringan (*zero-install*), dikelola lewat **SeaORM + `sea-orm-migration`** agar 100% portabel ke **PostgreSQL** cukup lewat perubahan `DATABASE_URL`.  
**Zona Waktu Standar:** Penyimpanan timestamp ISO-8601 UTC (`DateTimeUtc` / `timestamptz`), tampilan dan input operasional menggunakan `Asia/Jakarta` (WIB).

---

## 1. Entity Relationship Diagram (ERD)

```mermaid
erDiagram
    USER ||--o{ SESSION : memiliki
    USER ||--o{ ATTEMPT : mengerjakan
    USER ||--o{ SHORTLIST : menyimpan
    USER ||--o{ BOOKMARK : menandai
    USER ||--o{ STUDY_PLAN : menyusun
    USER ||--o{ CHECKLIST_ITEM : mencentang
    USER ||--o| PARTNER_CONSENT : mengatur

    AGENCY ||--o{ FORMATION : membuka
    AGENCY ||--o{ SCHEDULE_EVENT : menjadwalkan
    FORMATION ||--o{ QUALIFICATION : mensyaratkan
    FORMATION ||--o{ SHORTLIST : disimpan
    JOB_TRACK ||--o{ FORMATION : mengelompokkan
    JOB_TRACK ||--o{ TOPIC : memuat

    SOURCE ||--o{ SOURCE_REFERENCE : dirujuk_oleh
    SOURCE_REFERENCE }o--|| FORMATION : mendukung_formasi
    SOURCE_REFERENCE }o--|| RULESET : mendukung_aturan
    SOURCE_REFERENCE }o--|| SCHEDULE_EVENT : mendukung_jadwal
    SOURCE_REFERENCE }o--|| JOB_TRACK : mendukung_kisi

    RULESET ||--o{ ATTEMPT : dipakai_dalam
    TOPIC ||--o{ QUESTION_VERSION : mengelompokkan
    QUESTION_VERSION ||--o{ CONTENT_REVIEW : ditinjau_pada
    QUESTION_VERSION ||--o{ ATTEMPT_ITEM : direferensi
    QUESTION_VERSION ||--o{ BOOKMARK : ditandai_oleh
    ATTEMPT ||--|{ ATTEMPT_ITEM : memuat
    ATTEMPT_ITEM ||--o| ANSWER : dijawab
```

---

## 2. Kamus Data Inti

### 2.1 Identitas, Profil, dan Kepemilikan

| Tabel | Kolom Kunci & Tipe | Aturan Null / Constraint | Indeks & Catatan |
| --- | --- | --- | --- |
| `users` | `id` (uuid PK), `email` (text unique), `password_hash` (text), `nickname` (text), `education_level` (enum: `D-III`,`D-IV`,`S-1`,`S-2`), `exact_major_name` (text), `need_category` (enum: `umum`,`cumlaude`,`disabilitas`,`papua`,`diaspora`), `target_agency_codes` (jsonb), `preferred_locations` (jsonb), `target_exam_date` (date nullable), `accessibility_extra_time` (boolean default false), `created_at` / `updated_at` (timestamptz) | `exact_major_name` & `target_exam_date` boleh `NULL` sampai dilengkapi | Tidak menyimpan NIK atau dokumen identitas |
| `sessions` | `id` (text PK, hashed token), `user_id` (uuid FK → `users.id`), `expires_at` (timestamptz), `created_at` (timestamptz) | `NOT NULL` semua | Index pada `(user_id, expires_at)` |
| `partner_consents` | `user_id` (uuid PK/FK → `users.id`), `share_summary_enabled` (boolean default false), `updated_at` (timestamptz) | Default `false` | Ringkasan progres berdua hanya tampil jika **kedua** baris bernilai `true` |

### 2.2 Katalog Resmi, Bukti Sumber, Formasi, dan Jadwal

| Tabel | Kolom Kunci & Tipe | Aturan Null / Constraint | Indeks & Catatan |
| --- | --- | --- | --- |
| `sources` | `source_id` (text PK, mis. `SRC-KEJAKSAAN-PENG1-2026`), `url` (text), `portal_url` (text nullable), `issuer` (text), `doc_number` (text), `title` (text), `published_date` (date nullable), `checked_at` (timestamptz), `scope` (text), `status` (enum: `terverifikasi`,`historis`,`menunggu_publikasi`,`akses_terbatas`,`perlu_konfirmasi`), `version` (text), `supersedes_source_id` (text nullable FK), `notes` (text nullable) | `published_date` & `supersedes_source_id` nullable | Mendukung jejak revisi adendum (`published` → `superseded`) |
| `source_references` | `id` (uuid PK), `source_id` (text FK), `entity_type` (enum: `formation`,`ruleset`,`schedule_event`,`job_track`,`question_version`), `entity_id` (text), `claim_type` (text, mis. `quota`,`qualification`,`english_req`,`schedule`,`skb_format`), `page_or_section` (text), `excerpt` (text nullable), `status` (enum) | Banyak bukti per satu entitas | Index komposit `(entity_type, entity_id)` |
| `agencies` | `code` (text PK, mis. `KEJAKSAAN`,`KEMLU`,`BGN`,`KEMENTAN`,`KEMDIKTISAINTEK`), `name` (text), `portal_url` (text), `sscasn_registered` (boolean) | `NOT NULL` | Satu baris per instansi |
| `job_tracks` | `id` (text PK, mis. `TRK-PRANKOM-AP`, `TRK-SANDIMAN-AP`), `title` (text), `governing_agency` (text, mis. `BPS`, `BSSN`), `syllabus_status` (enum: `resmi_2026`,`latihan_pendukung`,`arsip_tahun_lalu`), `syllabus_checked_at` (timestamptz), `skb_question_count` (int: `80` atau `100`), `skb_duration_minutes` (int default `90`), `summary_md` (text) | `NOT NULL` | Memisahkan format CAT dari status kisi-kisi materi |
| `formations` | `id` (text PK, mis. `FRM-KEJ-SANDIMAN-01`), `fiscal_year` (int: `2026`), `agency_code` (text FK), `job_track_id` (text nullable FK), `job_title` (text), `formation_code` (text nullable), `education_level` (text), `need_category` (text), `quota_total` (int), `quota_umum` (int nullable), `quota_cumlaude` (int nullable), `quota_disabilitas` (int nullable), `quota_papua` (int nullable), `placement_unit` (text), `placement_location` (text), `registration_open_date` (date), `registration_close_date` (date), `registration_close_time_wib` (time nullable — `NULL` berarti tampil `"Jam perlu dicek"`), `min_gpa` (numeric(3,2) nullable), `accreditation_req` (text nullable), `english_req` (text nullable), `skb_format` (text), `special_requirements` (text nullable), `lifecycle_status` (enum: `draft`,`verified`,`published`,`superseded`), `verification_status` (enum), `checked_at` (timestamptz) | Kuota disimpan **sekali per baris formasi** (tidak digandakan per jurusan!) | Unique key deduplikasi: `(fiscal_year, agency_code, job_title, COALESCE(formation_code,''), placement_unit, need_category)` |
| `qualifications` | `id` (uuid PK), `formation_id` (text FK → `formations.id`), `raw_label` (text persis sumber), `normalized_label` (text lowercase tanpa tanda baca), `education_level` (text), `match_type` (enum: `tercantum`,`padanan_resmi`), `scope_agency_code` (text nullable — wajib diisi bila `padanan_resmi`, mis. `KEMLU`), `evidence_source_id` (text FK → `sources.source_id`) | `scope_agency_code` mencegah padanan Kemlu bocor ke instansi lain | Index pada `(normalized_label, education_level)` |
| `schedule_events` | `id` (uuid PK), `fiscal_year` (int), `calendar_year_label` (text, mis. `2026` atau `2027`), `agency_code` (text nullable — `NULL` = jadwal nasional), `stage_name` (text), `start_date` (date), `end_date` (date), `close_time_wib` (time nullable), `time_precision` (enum: `date_only`,`datetime_wib`), `source_id` (text FK), `checked_at` (timestamptz), `status` (enum) | Memisahkan tahun anggaran dan tahun kalender pelaksanaan | Index pada `(agency_code, end_date)` |

### 2.3 Aturan Penilaian, Bank Soal Berversi, Sesi Ujian, dan Progres

| Tabel | Kolom Kunci & Tipe | Aturan Null / Constraint | Indeks & Catatan |
| --- | --- | --- | --- |
| `rulesets` | `id` (text PK), `code` (text unique), `name` (text), `exam_kind` (enum: `skd_cat`,`skb_cat`,`practice`,`diagnosis`), `fiscal_year` (int), `version` (text), `effective_from` (date), `effective_until` (date nullable), `duration_minutes` (int), `accessibility_duration_minutes` (int), `config_json` (jsonb — rincian jumlah soal per subtes, bobot benar/salah/kosong, ambang batas per kategori kebutuhan), `source_id` (text FK), `is_active` (boolean) | Tidak pernah menimpa ruleset lama; versi baru menambah baris baru | Menjamin hasil ujian lama tetap konsisten dengan aturan saat dikerjakan |
| `topics` | `id` (text PK, mis. `TWK-NAS`, `TIU-VER-IND`, `TKP-TIK`, `SKB-PK-SQL`), `exam_kind` (`skd` / `skb`), `section` (`TWK`,`TIU`,`TKP`,`SKB`), `job_track_id` (text nullable FK), `title` (text), `objective` (text), `summary_md` (text), `worked_example_md` (text), `is_new_in_2026` (boolean default false), `source_id` (text FK) | `job_track_id` hanya untuk topik SKB | Turunan langsung dari Kepmen 674/2026 & regulasi pembina |
| `question_versions` | `id` (uuid PK), `question_code` (text), `version_number` (int), `topic_id` (text FK), `exam_kind` (`skd` / `skb`), `section` (`TWK`,`TIU`,`TKP`,`SKB`), `question_type` (enum: `single_choice`,`tkp_weighted`,`figural_single_choice`), `difficulty` (enum: `mudah`,`sedang`,`sulit`), `learning_objective` (text), `stem_md` (text), `asset_url` (text nullable — SVG figural), `asset_alt_text` (text nullable), `options_json` (jsonb: `[{key, text}]`), `scoring_json` (jsonb: `{correctKey}` atau `{weights: {A:5,B:4,...}}`), `explanation_md` (text), `distractor_notes_json` (jsonb), `concept_source_ref` (text), `origin` (enum: `original_authored`), `editorial_status` (enum: `draft`,`verified`,`published`,`superseded`), `created_at` (timestamptz) | Validasi Zod: `single_choice` wajib 1 kunci valid; `tkp_weighted` wajib 5 bobot unik 1–5; `figural` wajib `asset_url` & `asset_alt_text` | Unique `(question_code, version_number)`; hanya `published` yang tampil ke pengguna |
| `content_reviews` | `id` (uuid PK), `question_version_id` (uuid FK), `reviewer_name` (text), `decision` (enum: `approved`,`needs_revision`,`rejected`), `checklist_json` (jsonb: cek kunci, bobot TKP, duplikat, keterbacaan, kesesuaian topik), `notes` (text nullable), `reviewed_at` (timestamptz) | Jejak audit editorial | Wajib minimal 1 `approved` sebelum promosi ke `published` |
| `attempts` | `id` (uuid PK), `user_id` (uuid FK), `mode` (enum: `diagnosis`,`practice`,`cat_simulation`,`skb_practice`), `ruleset_id` (text FK), `need_category_snapshot` (text), `status` (enum: `in_progress`,`submitted`,`expired_finalized`), `started_at` (timestamptz), `expires_at` (timestamptz nullable untuk mode practice tanpa timer), `finished_at` (timestamptz nullable), `result_json` (jsonb nullable — skor per bagian, total, status NAB, breakdown topik) | Kepemilikan mutlak oleh `user_id` | Index pada `(user_id, created_at DESC)` & `(user_id, status)` |
| `attempt_items` | `id` (uuid PK), `attempt_id` (uuid FK), `question_version_id` (uuid FK), `item_order` (int), `option_order_json` (jsonb), `section` (text) | Snapshot urutan soal & opsi tetap stabil setelah refresh | Unique `(attempt_id, item_order)` |
| `answers` | `id` (uuid PK), `attempt_item_id` (uuid unique FK), `selected_option` (text nullable), `is_flagged` (boolean default false), `answer_version` (int default 1), `saved_at` (timestamptz) | Optimistic locking via `answer_version` | Mencegah tab lama menimpa tab baru |
| `shortlists` | `id` (uuid PK), `user_id` (uuid FK), `formation_id` (text FK), `personal_notes` (text nullable), `priority_rank` (int nullable), `created_at` (timestamptz) | Unique `(user_id, formation_id)` | Privat per pengguna |
| `bookmarks` | `id` (uuid PK), `user_id` (uuid FK), `question_version_id` (uuid FK), `note` (text nullable), `created_at` (timestamptz) | Unique `(user_id, question_version_id)` | Privat per pengguna |
| `checklist_items` | `id` (uuid PK), `user_id` (uuid FK), `formation_id` (text nullable FK), `item_key` (text), `label` (text), `is_checked` (boolean default false), `updated_at` (timestamptz) | Hanya status centang, tanpa berkas/NIK | Privat per pengguna |
| `study_plans` | `id` (uuid PK), `user_id` (uuid FK), `week_start_date` (date), `target_questions` (int), `focus_topic_ids` (jsonb), `notes` (text nullable), `updated_at` (timestamptz) | Unique `(user_id, week_start_date)` | Rencana belajar mingguan (P1) |

---

## 3. Tabel Versi Aturan (`rulesets`)

| `code` | Nama | `fiscal_year` | Durasi (Normal / Netra) | Komposisi & Bobot | Ambang Batas (`config_json`) | Sumber |
| --- | --- | --- | --- | --- | --- | --- |
| `SKD-2026-KEPMEN674-V1` | SKD CPNS TA 2026 | `2026` | 100 / 130 mnt | 30 TWK (+5/0), 35 TIU (+5/0), 45 TKP (1–5, kosong 0); maks 550 | Umum: TWK ≥65, TIU ≥80, TKP ≥166; Cum Laude/Diaspora: Total ≥311 & TIU ≥85; Disabilitas/Papua: Total ≥286 & TIU ≥60 | `SRC-PANRB-KEPMEN-674-2026` |
| `SKB-2026-KEPMEN674-100-V1` | SKB CAT Non-Hitungan Dominan TA 2026 | `2026` | 90 / 120 mnt | 100 soal (+5/0); maks 500 | Tidak ada NAB SKB nasional (kelulusan berbasis integrasi 40/60 & peringkat) | `SRC-PANRB-KEPMEN-674-2026` Lamp. I G |
| `SKB-2026-KEPMEN674-80-V1` | SKB CAT Dominan Hitungan TA 2026 | `2026` | 90 / 120 mnt | 80 soal (+5/0); maks 400 | Sama seperti di atas | `SRC-PANRB-KEPMEN-674-2026` Lamp. I G |
| `SKD-2024-ARCHIVE-V1` *(arsip uji)* | Arsip Aturan SKD TA 2024 | `2024` | 100 / 130 mnt | Dipakai untuk pengujian kompatibilitas versi aturan lama pada unit test | Tercatat berstatus `is_active = false`, `historis` | Referensi uji regresi versi |

---

## 4. Pemisahan Data, Format Impor/Ekspor, dan Prosedur Pembaruan

### 4.1 Pemisahan Kelas Data
1. **Data Kerja Terverifikasi (`data/`):** `data/sources.json`, `data/formations.csv`, `data/schedules.json`, `data/questions/published/*.json`. Hanya memuat fakta bersumber resmi atau soal orisinal berstatus `published`.
2. **Data Uji (`tests/fixtures/`):** Dataset kecil deterministik khusus Vitest & Playwright; tidak pernah diimpor ke database kerja.
3. **Data Demo (opsional):** Jika ada baris simulasi/contoh untuk demonstrasi, wajib membawa tanda `is_demo = true` dan lencana jelas **"Contoh — bukan data resmi"** di UI, ekspor, dan dokumentasi. (Pada dataset awal `data/formations.csv`, seluruh 18 baris adalah **data resmi terverifikasi**, bukan data demo.)

### 4.2 Alur Impor Idempoten & Siklus Hidup (`draft → verified → published → superseded`)
1. Peneliti memperbarui `data/sources.json` dan `data/formations.csv` (atau JSON adendum).
2. Jalankan `cargo loco task validate_data` (di folder `backend/`) — memvalidasi skema Rust (`serde` + aturan integritas: URL valid, `source_id` terhubung, tanggal ISO valid, tidak ada duplikat kunci unik, `quota_total` konsisten, nilai status termasuk enum sah).
3. Jalankan `cargo loco task import_data` — melakukan *upsert* idempoten berdasarkan kunci identitas resmi. Menjalankan perintah 2× atau 10× menghasilkan jumlah baris persis sama tanpa duplikasi.
4. Ketika instansi menerbitkan adendum/perbaikan (mis. perubahan kualifikasi atau perpanjangan pendaftaran), sumber baru dicatat dengan `supersedes_source_id` menunjuk sumber lama; baris lama ditandai `superseded`, dan baris baru berstatus `published` dengan tanggal pemeriksaan baru.

### 4.3 Retensi dan Migrasi
- Migrasi skema dikelola secara maju (*forward-only migrations*) lewat `sea-orm-migration` di `backend/migration/`.
- Riwayat ujian (`attempts`, `answers`) disimpan permanen selama masa seleksi 2026–2027 dan dapat diekspor pengguna dalam format JSON pribadi kapan saja.
- Catatan portabilitas SQLite ↔ PostgreSQL: kolom JSON disimpan sebagai `JSONB` (PostgreSQL) / teks JSON tervalidasi (SQLite) melalui tipe `Json` milik SeaORM; UUID disimpan dalam format teks standar RFC 4122 (`36` karakter) agar konsisten di kedua mesin DB.
