# PvZ Trainer — Context

Sumber kebenaran eksekusi: `PLAN.md` di folder proyek.
Note ini hanya ringkasan agar sesi berikutnya tidak membaca ulang seluruh
riwayat. Target: maksimal sekitar 1-2 ribu token. Perbarui setelah tiap fase,
jangan tambahkan log mentah.

## Peran
- Muse: planning, data referensi, dan akses Windows/Cheat Engine.
- Antigravity: executor kode di ThinkPad Linux.
- Skill executor: `antislop` (mode `during`), `antislop-ui`.

## Produk
Trainer Rust kecil, floating always-on-top (300x420), patch memori runtime
saja. Checklist: unlimited sun, unlimited recharge, bypass prasyarat penempatan
+ full terrain bypass (keputusan 2026-12-19: semua tanaman boleh di kolam
tanpa Lily Pad dan di atap tanpa Flower Pot; aturan tile terisi tetap), auto 5
Jalapeno/Cherry Bomb, one hit. Di bawahnya slider tanaman kiri/kanan ID 0-52.
Spec visual `DESIGN.md` **sudah diterapkan** (diminta user 2026-12-19).

## Keputusan terkunci
- File exe game tidak diubah. Uncheck/tutup trainer mengembalikan byte asli.
- Byte asli diverifikasi sebelum patch; tidak cocok berarti fitur mati.
- Label UI `ID: Name` dipertahankan (patuh `antislop` R-02).
- `PatchManager<B: MemoryBackend>` memiliki `B` agar `Drop` otomatis restore.
- Sun freeze memakai `profile.sun.sun_cap` = `9990` (sesuai cap `AddSun`
  `0x2706`, bukan `9999`).
- Recharge memakai reset periodik 10 Hz pada packet terisi (`type` `0..=52`):
  `counter=0, total=0, active=1, refreshing=0`; tabel tanaman `+0x14` tidak
  diubah.
- `PLAN.md` Task 3 diamendemen ke **seed-bank packet-transform**: tulis
  `+0x38 = -1` lalu `+0x34 = plant_id`; resolusi slot: `cursor.packet_index`
  (hanya saat `cursor.mode == 1`) -> `last_clicked_slot` -> `target_seed_slot`
  (default 0). Crash rev 2 (Kernel-pult Fatal Error) dicatat sebagai hipotesis
  probable (tanpa stack trace).
- Imitater ID 48 **tetap eksperimental dan disabled** (nol write). ID >= 53
  ditolak (nol write). Explode-o-nut 49 dan Giant Wall-nut 50 aktif.
- Branch `wip/tasks-2-5` lokal **tidak** di-merge sekaligus.

## Status
- Task 0: Selesai (`TASK0-REPORT.md`, `profile-5f650f52.toml`).
- Task 1: Lolos (`MANUAL-GATE-task1.md`, 10/10 attach/detach).
  - Sisa terbuka (non-blocker): pesan elevasi belum diuji (butuh UAC).
- Task 2: Lolos (`MANUAL-GATE-task2.md`, commit `ade15a5`).
  - Sisa terbuka: redup packet tak terjangkau saat recharge saja belum diuji.
- Task 3 rev 4 + `DESIGN.md` UI: selesai di `main` (`REPORT-task3.md`),
  31/31 test pass, screenshot UI di `evidence/ui-design-*.png`, build
  `i686-pc-windows-gnu` release bersih. **Menunggu acceptance Windows**
  sebelum Task 4.

## Langkah berikutnya
1. Muse jalankan acceptance Windows Task 3 rev 4: Kernel-pult tanpa crash,
   slot non-pertama, Workflow A (klik-slide-cancel-klik-tanam) dan Workflow B
   (klik-slide-tanam langsung), slide `0..=52`, tanam `49`/`50`/`51`/`52`,
   `48` nol write, `PageUp`/`PageDown`, transform packet cooldown, cek icon &
   cost, plus penilaian visual `DESIGN.md` di Windows.
2. Setelah Task 3 lolos, lanjut Task 4 (full terrain + prerequisite bypass).
