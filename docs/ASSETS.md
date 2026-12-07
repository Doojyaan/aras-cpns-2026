# Panduan dan Inventaris Aset — ARAS CPNS 2026/2027

**Tanggal Pembaruan:** 7 Desember 2026  
**Status:** Terverifikasi penuh (Tahap 4 Serah Terima).

---

## 1. Prinsip Pengelolaan Aset

1. **Kepatuhan lisensi:** Seluruh pustaka ikon, font, dan animasi memiliki lisensi terbuka yang jelas (`ISC`, `OFL 1.1`, `MIT`, `Standard No-Charge GSAP`).
2. **Keutuhan tanpa animasi / transparansi:** Kanvas latar optik bergerak (`KineticOpticalCanvas.tsx`) otomatis menghormati `prefers-reduced-motion` dan **dinonaktifkan total** saat mode ujian CAT aktif. Permukaan Liquid Glass menyediakan fallback solid pada `prefers-reduced-transparency: reduce`.
3. **Penggunaan Logo Instansi Resmi:** Atas permintaan pengguna, logo resmi SSCASN, BKN, KemenPANRB, dan 5 instansi tujuan ditampilkan murni sebagai penanda visual referensi formasi & sumber pengumuman, selalu disertai disclaimer tegas bahwa **ARAS adalah aplikasi belajar pribadi dan bukan situs resmi pemerintah**.

---

## 2. Daftar Aset Terpasang

| ID Aset | Jenis | Sumber / Asal | Lisensi | Lokasi | Status |
| --- | --- | --- | --- | --- | --- |
| `AST-LOGO-ARAS` | Logo orisinal ARAS v2 (monogram arsitektural Swiss `#0D0F12` + `#C42B2B`, skor audit `svg_audit.py` **100/100**) | Orisinal proyek (`logo-design` skill) | Orisinal proyek | `frontend/public/favicon.svg`, `frontend/public/aras-mono.svg` | Terpasang & terverifikasi |
| `AST-FONT-GEIST` | Font `Geist` & `Geist Mono` | Google Fonts / Vercel Geist | SIL OFL 1.1 | `frontend/index.html` + `frontend/src/index.css` | Terpasang & terverifikasi |
| `AST-ICON-LUCIDE` | Paket ikon UI (`lucide-react`) | [Lucide](https://lucide.dev/license) | ISC License | `frontend/public/licenses/LUCIDE-LICENSE.txt` | Terpasang & terverifikasi |
| `AST-ANIM-GSAP` | Koreografi animasi ringan (`gsap@3.15.1`) | GreenSock (GSAP) | GSAP Standard License | `frontend/package.json` | Terpasang & terverifikasi |
| `AST-CANVAS-OPTIC` | Kanvas optik kinetik 60fps (`KineticOpticalCanvas.tsx`) | Orisinal proyek (nonaktif pada mode ujian CAT) | Orisinal proyek | `frontend/src/components/KineticOpticalCanvas.tsx` | Terpasang & terverifikasi |
| `AST-FIGURAL-SVG` | 6 diagram SVG inline untuk soal TIU Figural & Penalaran Matriks | Orisinal proyek (divalidasi anti-script & bebas tautan eksternal oleh importer Rust) | Orisinal proyek | `data/questions/skd-2026-paket-1/tiu.json` | Terimpor & terverifikasi |
| `AST-GOV-EMBLEMS` | 9 berkas logo referensi portal & instansi resmi (`sscasn.png`, `bkn.webp`, `bkn-alt.png`, `kemenpanrb.svg`, `kejaksaan.png`, `kementan.svg`, `bgn.png`, `kemdiktisaintek-logo.svg`, `kemlu.png`) | Domain resmi `.go.id` (`sscasn.bkn.go.id`, `bkn.go.id`, `rekrutmen.kejaksaan.go.id`, `casn.pertanian.go.id`, `bgn.go.id`, `kemdiktisaintek.go.id`, `e-casn.kemlu.go.id`) & Wikimedia Commons (`PD-IDGov` untuk KemenPANRB) | Domain publik pemerintah RI (`PD-IDGov`) — referensi identifikasi non-komersial | `frontend/public/assets/agencies/` | Terpasang & terverifikasi (HTTP 200) |
