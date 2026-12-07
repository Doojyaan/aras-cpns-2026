# Skema Konten Soal SKD — `data/questions/`

Setiap paket soal = satu folder `data/questions/<package-slug>/` berisi `package.json` dan satu file per bagian (`twk.json`, `tiu.json`, `tkp.json`). Importer Rust (`task import_questions`) membaca semua file, memvalidasi, lalu upsert idempoten.

## `package.json`
```json
{
  "schema_version": "1.0.0",
  "package_id": "SKD-2026-P1",
  "title": "Paket 1 · Simulasi SKD TA 2026",
  "ruleset_code": "SKD-2026-KEPMEN674-V1",
  "version": "1.0.0",
  "status": "published",
  "review": { "reviewed_by": "string", "reviewed_at": "2026-12-07", "notes": "string" },
  "section_files": ["twk.json", "tiu.json", "tkp.json"]
}
```

## File bagian (`twk.json` / `tiu.json` / `tkp.json`)
```json
{
  "section": "TWK",
  "questions": [
    {
      "id": "TWK-001",
      "topic": "Nasionalisme",
      "subtopic": "Sikap nasionalisme di era digital",
      "difficulty": "mudah" | "sedang" | "sulit",
      "diagnostic": false,
      "stem": "Teks soal lengkap. Boleh memakai \n untuk baris baru.",
      "figure_svg": null,
      "options": [
        { "key": "A", "text": "...", "weight": 0 },
        { "key": "B", "text": "...", "weight": 5 },
        { "key": "C", "text": "...", "weight": 0 },
        { "key": "D", "text": "...", "weight": 0 },
        { "key": "E", "text": "...", "weight": 0 }
      ],
      "explanation": "Pembahasan 2–5 kalimat: mengapa kunci benar dan mengapa pengecoh salah.",
      "status": "published"
    }
  ]
}
```

## Aturan validasi (ditegakkan importer — gagal = impor dibatalkan)
1. Tepat 5 opsi berkunci `A`–`E`, teks opsi tidak kosong & tidak duplikat dalam satu soal.
2. **TWK/TIU:** tepat satu opsi `weight: 5`, empat lainnya `weight: 0`.
3. **TKP:** bobot opsi adalah permutasi `{1,2,3,4,5}` (unik, tidak ada 0).
4. `id` unik di seluruh paket, berpola `TWK-###`, `TIU-###`, `TKP-###`; `stem` tidak duplikat.
5. Jumlah per paket simulasi: **TWK 30, TIU 35, TKP 45** (KepmenPANRB 674/2026).
6. Tepat **15 soal `diagnostic: true`**: 4 TWK, 5 TIU, 6 TKP.
7. `figure_svg` (opsional) harus diawali `<svg`, memakai `viewBox`, tanpa `<script>`, tanpa atribut `on*`, tanpa `href` eksternal, ≤ 12 KB, warna stroke/fill hitam/abu (`#0d0f12`, `#434a54`, `#9ca3af`, `none`, `#ffffff`) agar tajam di tema terang.
8. Semua soal `status: "published"`.
9. Konten **orisinal** (bukan salinan soal resmi BKN/bimbel), bahasa Indonesia baku, fakta hukum/kenegaraan akurat per UUD NRI 1945 hasil amendemen dan peraturan yang berlaku.

## Sebaran topik (Paket 1)
- **TWK (30):** Nasionalisme 6, Integritas 6, Bela Negara 6, Pilar Negara (Pancasila, UUD 1945, NKRI, Bhinneka Tunggal Ika) 8, Bahasa Indonesia 4.
- **TIU (35):** Verbal–Analogi 4, Verbal–Silogisme 4, Verbal–Analitis 3, Numerik–Berhitung 4, Numerik–Deret 4, Numerik–Perbandingan Kuantitatif 3, Numerik–Soal Cerita 4, Figural 3, **Penalaran Induktif 3**, **Penalaran Matriks 3** (dua topik baru 674/2026; soal figural & matriks memakai `figure_svg`).
- **TKP (45):** Pelayanan Publik 7, Jejaring Kerja 6, Sosial Budaya 6, Teknologi Informasi & Komunikasi 6, Profesionalisme 7, Anti Radikalisme 6, **Adaptasi terhadap Perkembangan TIK 7** (topik baru 674/2026).
