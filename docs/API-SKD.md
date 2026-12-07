# Kontrak API SKD CAT — Tahap 2 (`E-04` / `E-05`)

Semua endpoint di bawah membutuhkan cookie sesi `ruang_siap_session` (401 `UNAUTHORIZED` bila tidak ada). Format galat tetap: `{ "error": { "code": string, "message": string } }`. Semua waktu ISO-8601 UTC (`2026-12-07T13:58:00Z`); frontend menampilkan dalam WIB.

> [!IMPORTANT]
> **Zero-leak:** selama attempt `active`, server **tidak pernah** mengirim `weight`, `correct_key`, maupun `explanation`. Tipe DTO aktif di Rust memang tidak punya field itu (dijamin saat kompilasi). Kunci & pembahasan hanya ada di `GET /result` setelah attempt `finished`.

## 1. `GET /api/skd/packages`
```json
[{
  "package_id": "SKD-2026-P1",
  "title": "Paket 1 · Simulasi SKD TA 2026",
  "ruleset_code": "SKD-2026-KEPMEN674-V1",
  "question_count": 110,
  "section_counts": { "TWK": 30, "TIU": 35, "TKP": 45 },
  "diagnostic_count": 15,
  "duration_minutes": 100,
  "accessibility_duration_minutes": 130,
  "topics": [{ "section": "TIU", "topic": "Penalaran Matriks", "count": 3 }]
}]
```

## 2. `POST /api/skd/attempts`
Body:
```json
{ "package_id": "SKD-2026-P1", "mode": "simulasi" | "diagnosis" | "latihan", "section": "TWK" | "TIU" | "TKP" | null, "topic": "string | null" }
```
- `simulasi` = 110 soal, durasi ruleset (100 mnt; 130 mnt bila profil `accessibility_extra_time = true`).
- `diagnosis` = 15 soal bertanda `diagnostic`, durasi 15 mnt.
- `latihan` = semua soal pada `section` (opsional `topic`), durasi `count × 60 detik`.
- Bila user sudah punya attempt `active` yang belum lewat tenggat → **409 `ATTEMPT_ACTIVE`** dengan `message` dan header-less body `{"error":{...}}`; frontend menawarkan "Lanjutkan". Respon sukses: **201** + `AttemptState`.

## 3. `GET /api/skd/attempts`
Riwayat milik user (terbaru dulu):
```json
[{ "id": "uuid", "package_id": "SKD-2026-P1", "mode": "simulasi", "section": null, "status": "active" | "finished",
   "started_at": "...", "deadline_at": "...", "finished_at": null, "question_count": 110, "answered_count": 12,
   "total_score": null, "passed_all": null }]
```

## 4. `GET /api/skd/attempts/{id}` → `AttemptState`
Attempt user lain → 404. Bila tenggat sudah lewat, server **otomatis memfinalisasi** (`finish_reason = "timeout"`) lalu mengembalikan state `finished` (tanpa item soal; frontend lalu memanggil `/result`).
```json
{
  "id": "uuid", "package_id": "SKD-2026-P1", "mode": "simulasi", "section": null,
  "status": "active" | "finished",
  "started_at": "...", "deadline_at": "...", "server_now": "...", "duration_seconds": 6000,
  "items": [{
    "position": 1, "question_id": "TWK-001", "section": "TWK", "topic": "Nasionalisme",
    "stem": "teks soal (boleh berisi baris baru \\n)", "figure_svg": "<svg ...>" | null,
    "options": [{ "key": "A", "text": "..." }, { "key": "B", "text": "..." }],
    "selected_key": "B" | null, "flagged": false, "answer_version": 3
  }]
}
```
Timer frontend **wajib** dihitung dari `deadline_at - server_now` (koreksi offset jam klien), bukan jam lokal.

## 5. `PUT /api/skd/attempts/{id}/answers/{position}`
Body: `{ "selected_key": "A" | null, "flagged": boolean, "client_seq": number }`
- `client_seq` naik monoton per item di klien (dipakai antrean offline & multi-tab).
- `client_seq > answer_version` tersimpan → disimpan, respon 200 `{ "position": 1, "selected_key": "A", "flagged": false, "answer_version": 4, "saved_at": "..." }`.
- `client_seq == answer_version` dan payload sama → 200 idempoten (replay aman).
- `client_seq <= answer_version` selain itu → **409 `STALE_ANSWER`** (frontend mengambil ulang state).
- Attempt sudah `finished` / lewat tenggat → **409 `ATTEMPT_CLOSED`**.
- `selected_key` bukan opsi valid → 400.

## 6. `POST /api/skd/attempts/{id}/finish`
Idempoten: panggilan kedua mengembalikan hasil yang sama. Respon 200 = `AttemptResult`.

## 7. `GET /api/skd/attempts/{id}/result` → `AttemptResult`
Attempt masih `active` → **409 `ATTEMPT_ACTIVE`** (kunci tidak bocor).
```json
{
  "attempt_id": "uuid", "mode": "simulasi", "section": null, "ruleset_code": "SKD-2026-KEPMEN674-V1",
  "finish_reason": "submitted" | "timeout",
  "started_at": "...", "finished_at": "...", "duration_used_seconds": 4210,
  "thresholds_applicable": true,
  "need_category": "umum",
  "sections": [{ "section": "TWK", "score": 85, "max": 150, "threshold": 65, "passed": true,
                 "correct": 17, "answered": 28, "total": 30 }],
  "total_score": 412, "max_total": 550, "passed_all": true,
  "topics": [{ "section": "TIU", "topic": "Penalaran Matriks", "earned": 10, "max": 15, "count": 3 }],
  "review": [{
    "position": 1, "question_id": "TWK-001", "section": "TWK", "topic": "Nasionalisme",
    "stem": "...", "figure_svg": null,
    "options": [{ "key": "A", "text": "...", "weight": 0 }, { "key": "B", "text": "...", "weight": 5 }],
    "selected_key": "A", "correct_key": "B", "earned": 0, "max": 5, "flagged": true, "explanation": "..."
  }]
}
```
- TWK/TIU: benar 5, salah/kosong 0, `correct_key` = opsi berbobot 5.
- TKP: `earned` = bobot opsi terpilih (1–5), kosong 0, `correct_key` = opsi berbobot 5.
- `thresholds_applicable = false` untuk `diagnosis`/`latihan` (NAB hanya berlaku pada simulasi penuh); `threshold`/`passed`/`passed_all` bernilai `null`.
- Kategori NAB mengikuti `need_category` profil (`umum` → NAB per bagian 65/80/166).
