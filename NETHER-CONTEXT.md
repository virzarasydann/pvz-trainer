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
Spec visual `DESIGN.md` sudah diterapkan (`src/ui.rs`, screenshot di
`evidence/ui-design-*.png`).

## Keputusan terkunci
- File exe game tidak diubah. Uncheck/tutup trainer mengembalikan byte asli.
- Byte asli diverifikasi sebelum patch; tidak cocok berarti fitur mati.
- Label UI `ID: Name` dipertahankan (`antislop` R-02).
- `PatchManager<B: MemoryBackend>` memiliki `B` agar `Drop` otomatis restore.
- Sun freeze memakai `profile.sun.sun_cap` = `9990` (cap `AddSun` `0x2706`).
- Recharge reset periodik 10 Hz pada packet terisi (`type` `0..=52`):
  `counter=0, total=0, active=1, refreshing=0`.
- Task 3: seed-bank packet-transform (`+0x38 = -1`, `+0x34 = plant_id`),
  slot dari `cursor.packet_index` (saat `mode == 1`) -> `last_clicked_slot` ->
  `target_seed_slot` (default 0). Imitater 48 disabled (nol write). ID >= 53
  ditolak (nol write).
- Task 4: full terrain + prerequisite bypass pada 7 situs terverifikasi
  (`0x46B980`, `0x4205A0`, `0x410BDD`, `0x410C45`, `0x410E4D`, `0x410E30`,
  `0x410BB0`). `0x4205A0` (`HasUpgradePrereq`) dan `0x410E30` ditambahkan
  setelah Cattail gagal di `7e2dfe6`. Semua byte diverifikasi sebelum patch;
  rollback bila gagal; restore saat uncheck dan tutup trainer.
- Branch `wip/tasks-2-5` lokal **tidak** di-merge sekaligus.

## Status
- Task 0: Selesai (`TASK0-REPORT.md`, `profile-5f650f52.toml`).
- Task 1: Lolos (`MANUAL-GATE-task1.md`, 10/10 attach/detach). Sisa terbuka:
  pesan elevasi (butuh UAC).
- Task 2: Lolos (`MANUAL-GATE-task2.md`, `ade15a5`). Sisa terbuka: redup
  packet tak terjangkau saat recharge-only.
- Task 3: Lolos (`MANUAL-GATE-task3.md`, `cdaa64e`).
- Task 4 (rev 2): Fix Cattail selesai (`0x4205A0` + `0x410E30`), dideploy
  via SSH ke `C:\Users\VirzaAbsyar\pvz-trainer\` (`pvz-trainer.exe` +
  `profile-5f650f52.toml`, PID `16188`, attached ke PID `6372`), 33/33 test
  pass, build `i686-pc-windows-gnu` release bersih. **Menunggu re-acceptance
  Windows** sebelum Task 5 dimulai.

## Langkah berikutnya
1. Muse / user jalankan ulang acceptance Windows Task 4 rev 2 (lihat
   `REPORT-task4.md`): Cattail tanpa Lily Pad di darat/air, Gold Magnet 45,
   Cob Cannon 47 uji dua tile, catatan jujur perilaku Lily Pad di darat,
   Tangle Kelp/Sea-shroom di darat, Spikeweed di Lily Pad/Flower Pot/kosong,
   tile terisi tetap ditolak, uncheck restore.
2. Setelah Task 4 lolos, lanjut Task 5 (auto 5 Jalapeno/Cherry Bomb — butuh
   verifikasi prolog `0x40FA10`/`0x40F710` & offset `row_count` dari exe).
