# Daftar Tugas dan Pelacakan Skill — Ruang Siap CPNS 2026

**Pembaruan Terakhir:** 7 Desember 2026, 19:40 WIB (`Asia/Jakarta`)

---

## 1. Skill yang Digunakan dan Direncanakan

### Dipakai pada Tahap 0 (Bukti & Spesifikasi)
| Skill | Sumber | Penerapan Nyata pada Tahap 0 |
| --- | --- | --- |
| `brainstorming` | Katalog global (`~/.gemini/config/skills/brainstorming/SKILL.md`) | Menetapkan klasifikasi proyek *Architectural*, menyelaraskan kebutuhan, serta menahan implementasi kode sebelum persetujuan tertulis pengguna (*hard-gate*). |
| `research-deep` | Katalog global (`~/.gemini/config/skills/research-deep/SKILL.md`) | Menerapkan disiplin anti-fabrikasi, pelabelan status sumber (`terverifikasi`, `akses terbatas`, `menunggu publikasi`, `perlu konfirmasi`), serta pelaporan celah verifikasi secara eksplisit. |
| `pdf-processing` | Katalog global (`~/.gemini/config/skills/pdf-processing/SKILL.md`) | Membaca dan mengekstrak teks/tabel langsung dari PDF resmi (KepmenPANRB 674/2026, PermenPANRB 18/2026, Kejaksaan PENG-1, BSSN PENG.102, BGN 001, Kementan B-3728, Kemdiktisaintek 4471, Kemenkes perbaikan 3 Des, Perban BPS 7/2023) menggunakan `pypdf` (padanan lokal terpasang; `pdfplumber` tidak terpasang di Python lokal). |
| `planning-and-task-breakdown` | Katalog global (`~/.gemini/config/skills/planning-and-task-breakdown/SKILL.md`) | Memecah backlog menjadi irisan vertikal dengan dependensi, ukuran `S/M/L`, kriteria penerimaan, dan pos pemeriksaan (*checkpoint*). |

### Dipakai pada Tahap 1 (Fondasi & Katalog Formasi/Jadwal)
| Skill | Sumber | Penerapan Nyata pada Tahap 1 |
| --- | --- | --- |
| `api-and-interface-design` | Katalog global (`~/.gemini/config/skills/api-and-interface-design/SKILL.md`) | Menetapkan amplop error REST konsisten `{ error: { code, message } }`, pemetaan kode HTTP (`400`/`401`/`404`), dan validasi batas input pada controller Rust Loco.rs. |
| `fixing-accessibility` | Katalog global (`~/.gemini/config/skills/fixing-accessibility/SKILL.md`) | Memastikan kontrol aksesibel (`role="checkbox"`, `aria-checked`, `aria-current`, label form eksplisit, target sentuh ≥44 px, fokus keyboard, dan `prefers-reduced-motion`). |

### Direncanakan untuk Tahap 2–4 (Setelah Persetujuan Lanjut)
- `frontend-design` / `design-taste-frontend` & `frontend-ui-engineering` — implementasi antarmuka editorial responsif.
- `api-and-interface-design` — perancangan endpoint API tervalidasi Zod & semantik konkurensi.
- `fixing-accessibility` — audit kontras WCAG 2.2 AA, fokus keyboard, dan `prefers-reduced-motion`.
- `test-driven-development` — pembangunan mesin penilaian murni (`scoring.ts`) secara TDD.
- `playwright` (atau kemampuan browser bawaan) & `verification-before-completion` — uji lintas viewport (`375px`, `768px`, `1440px`), tangkapan layar bukti, dan verifikasi pra-serah terima.

*(Catatan: Tidak ada skill pihak ketiga baru yang dipasang pada Tahap 0.)*

---

## 2. Backlog Tugas Terperinci

| ID | Tahap | Tugas | Prio | Dependensi | Ukuran | Status | Output Utama | Cara Verifikasi |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `R-01` | 0 | Riset dasar hukum (Permen 18/2026, Kepmen 674/2026) & jadwal nasional (Surat BKN 7758/2026) | P0 | — | M | `done` | `docs/RESEARCH-CPNS-2026.md` §1 & §3, `data/sources.json` | Cek nomor dokumen, tanggal penetapan, dan halaman PDF primer |
| `R-02` | 0 | Verifikasi formasi CPNS 2026 untuk S-1 Informatika & S-1 Teknik Informatika lintas instansi + adendum | P0 | `R-01` | L | `done` | `docs/RESEARCH-CPNS-2026.md` §2 & §4, `data/formations.csv` | Validasi setiap baris CSV terhadap PDF/portal resmi & cek tidak ada duplikat |
| `R-03` | 0 | Cek kisi-kisi SKB TA 2026 dan regulasi kompetensi jabatan fungsional TI | P0 | `R-01` | S | `done` | `docs/RESEARCH-CPNS-2026.md` §5, `docs/CONTENT-GUIDE.md` §2 | Cek status pencarian di `menpan.go.id`/`jdih.menpan.go.id` & verifikasi Perban BPS 7/2023 + Permenkomdigi 11/2025 |
| `D-01` | 0 | Susun paket spesifikasi lengkap (PRD, Desain, Arsitektur, Data, Konten, Aset, Rencana, Tugas, QA, README) + Artifact persetujuan | P0 | `R-01`, `R-02`, `R-03` | L | `done` | Seluruh 13 berkas Bagian 10 + Artifact Tahap 0 | Audit kelengkapan terhadap daftar Bagian 10 & validasi sintaks JSON/CSV/Mermaid |
| `E-01` | 1 | Inisialisasi monorepo Rust (`Loco.rs 1.4` + SeaORM + SQLite WAL) & Frontend (`React + Vite + TS + Tailwind + Three.js`), migrasi awal, dan autentikasi 2 akun privat (`Adit`, `Pasangan`) | P0 | `D-01` + Persetujuan | M | `done` | `backend/`, `frontend/`, `backend/src/migration/`, `.env.example`, modul `auth`, CLI task `seed_users` | `cargo run -- db migrate`, `cargo run -- task seed_users`, uji login & isolasi 2 akun (`cargo test` 5/5 lulus) |
| `E-02` | 1 | Bangun CLI task validasi skema Rust (`serde`) & impor idempoten untuk `sources.json`, `formations.csv`, `schedules.json`, dan `rulesets` | P0 | `E-01` *(paralel dgn `E-04`)* | M | `done` | `backend/src/tasks/mod.rs`, `backend/src/services/catalog.rs`, `data/schedules.json` | `cargo run -- task validate_data` & `import_data` 2× lulus (27 sumber, 18 formasi, 108 kualifikasi, 16 jadwal, 3 ruleset); tes adendum `superseded` lulus |
| `E-03` | 1 | Implementasi shell editorial React (mobile & desktop) + `EditorialStudyScene` (Three.js ringan, nonaktif saat ujian), Beranda ("Hari Ini"), Pencari Formasi + Perbandingan, Jadwal & Checklist, Pengaturan Profil | P0 | `E-02` | L | `done` | `frontend/src/pages/*`, `frontend/src/three/EditorialStudyScene.tsx` | Build Vite lulus (`tsc -b && vite build`), QA browser langsung di `http://127.0.0.1:5150` pada `1440x900` & `375x812` lulus (0 error konsol, 0 overflow, WebGL Three.js aktif, seluruh tautan sumber resmi terbuka) |
| `E-04` | 2 | Bangun mesin penilaian murni berversi (`backend/src/services/scoring.rs`) & API sesi ujian otoritatif (deadline server, `answer_version`, idempotent finish, zero-leak DTO) | P0 | `E-01` *(paralel dgn `E-02`)* | L | `done` | `backend/src/services/scoring.rs`, `backend/src/services/assessment.rs`, `backend/src/controllers/assessment.rs`, `backend/src/migration/m20261207_000002_skd_assessment.rs` | `cargo test --test tahap2_tests` 3/3 lulus (scoring kosong/maks/NAB tepat/gagal 1 bagian/kategori khusus/ruleset lama + HTTP E2E zero-leak, `STALE_ANSWER`, `ATTEMPT_CLOSED`, idempotent finish, isolasi akun) |
| `C-01` | 2 | Tulis, tinjau (`content_reviews`), dan impor 1 paket penuh 110 soal orisinal SKD TA 2026 (30/35/45) + SVG figural + subset diagnosis 15 soal | P0 | `E-02` *(paralel dgn `E-04`/`E-05`)* | L | `done` | `data/questions/skd-2026-paket-1/{package,twk,tiu,tkp}.json` | `cargo run -- task import_questions` lulus idempoten (1 paket, 110 soal, 550 opsi; 30 TWK, 35 TIU incl. 6 SVG Figural & Penalaran Matriks, 45 TKP incl. Adaptasi TIK; 15 diagnosis; status `published`) |
| `E-05` | 2 | Implementasi layar Belajar SKD, Ujian CAT (timer server, navigasi nomor, ragu-ragu, antrean offline, deteksi multi-tab), Hasil & Ulang Kesalahan, Bookmark + Redesign ARAS Liquid Glass | P0 | `E-04`, `C-01` | L | `done` | `frontend/src/pages/{StudyPage,ExamPage,ResultPage,DashboardPage,FormationsPage,LoginPage}.tsx`, `frontend/src/components/KineticOpticalCanvas.tsx` | `bun run build` lulus 0 error; E2E browser `1440px` & `375px` lulus (`mulai → jawab & ragu → refresh → selesai → pembahasan → bookmark → ulang kesalahan`, zero-leak & mode tenang tanpa kanvas aktif) |
| `C-02` | 3 | Susun 1 modul SKB awal (*Pranata Komputer Ahli Pertama* — 30 soal, 5 domain teknis) berlabel transparan `Latihan pendukung` | P0 | `E-02` | M | `done` | `data/questions/skb-pranata-komputer-2026/{package,skb}.json` | `task import_questions` lulus idempoten (2 paket, 140 soal, 700 opsi); 30 soal SKB tervalidasi (6 per domain) dengan lencana `Latihan pendukung` |
| `E-06` | 3 | Hubungkan modul SKB ke katalog formasi, shortlist, filter jabatan, dan pelacakan progres | P0 | `E-03`, `E-05`, `C-02` | M | `done` | Tab `SKB Teknis` di `StudyPage.tsx`, tombol "Pelajari SKB Jabatan Ini" di `FormationsPage.tsx` | E2E browser lulus: Formasi → "Pelajari SKB Jabatan Ini" → Tab SKB Teknis → Latihan Basis Data & SQL → Hasil & Pembahasan |
| `E-07` | 3/4 | Rencana belajar mingguan & mode berdua (*opt-in* timbal balik, dapat dicabut) | P1 | `E-05` | M | `done` | `m20261207_000003_skb_and_study_plan.rs`, `services/planning.rs`, `controllers/planning.rs`, `SettingsPage.tsx`, `DashboardPage.tsx` | `cargo test --test tahap3_tests` & browser E2E lulus: ringkasan tidak muncul jika hanya 1 pihak setuju; muncul saat keduanya setuju; hilang segera saat dicabut |
| `Q-01` | 4 | Eksekusi QA menyeluruh: Playwright `375px`/`768px`/`1440px`, aksesibilitas WCAG 2.2 AA, keyboard/fokus, isolasi akun, gangguan jaringan, impor ulang | P0 | `E-06` | M | `done` | `docs/QA.md`, verifikasi browser langsung pada `375px`/`768px`/`1440px` | Seluruh 9/9 test Rust hijau, build Vite 0 error, QA browser 3 viewport + A11y + isolasi Adit/Debby lulus 100% |
| `Q-02` | 4 | Pembaruan akhir `docs/QA.md`, `docs/ASSETS.md`, `README.md`, dan laporan serah terima | P0 | `Q-01` | S | `done` | `README.md`, `docs/ASSETS.md`, `docs/QA.md`, `docs/TASKS.md` | Seluruh dokumentasi sinkron dengan build ARAS aktual, nama Adit & Debby, dan perintah runbook teruji |

---

## 3. Pos Pemeriksaan (Checkpoints)

- **Checkpoint 0 (Saat Ini):** Semua tugas Tahap 0 (`R-01`, `R-02`, `R-03`, `D-01`) selesai. **Berhenti dan tunggu persetujuan pengguna.**
- **Checkpoint 1 (Akhir Tahap 1):** `E-01`–`E-03` selesai → build sukses, data formasi resmi tampil di HP/desktop, isolasi 2 akun teruji.
- **Checkpoint 2 (Akhir Tahap 2):** `E-04`, `E-05`, `C-01` selesai → simulasi CAT 110 soal + scoring aturan 2026 + refresh/offline/zero-leak lulus tes.
- **Checkpoint 3 (Akhir Tahap 4):** `Q-01`–`Q-02` selesai → siap serah terima untuk dipakai harian oleh Adit dan pasangan.
