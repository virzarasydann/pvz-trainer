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
Spec visual Task 7: `DESIGN.md` di root proyek.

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
- Imitater ID 48 **tetap eksperimental dan disabled** (tidak menulis memori)
  sampai uji tanam runtime di Windows lolos. Explode-o-nut 49 dan Giant
  Wall-nut 50 aktif di slider.
- Branch `wip/tasks-2-5` lokal **tidak** di-merge sekaligus.

## Status
- Task 0: Selesai oleh Muse (`TASK0-REPORT.md`, `profile-5f650f52.toml`).
  - Exe: `PlantsVsZombies.exe`, 3.518.336 byte, tanpa ASLR,
    SHA-256 `5f650f52d12751e08b63e590edb0d9b9f09d087cea900baa0eb39e4af8eda251`.
  - Backup save: `userdata-programdata-backup-20261219` di folder game.
- Task 1: Lolos (`MANUAL-GATE-task1.md`): attach/detach 10/10 siklus bersih.
  - Sisa terbuka (non-blocker): pesan elevasi belum diuji (butuh UAC).
- Task 2: Lolos (`MANUAL-GATE-task2.md`, commit `ade15a5`): sun tetap 9990,
  Puff-shroom 5x OK, recharge tanpa sun 9990 -> 9865, restore gate OK.
  - Sisa terbuka: redup packet tak terjangkau saat recharge saja belum diuji.
- Task 3: Kode selesai di `main` (`REPORT-task3.md`), 25/25 test pass,
  build `i686-pc-windows-gnu` release bersih. **Menunggu uji runtime Windows**
  sebelum Task 4 dimulai.

## Address terbukti (`profile-5f650f52.toml`)
| Item | Address/offset | Byte asli | Bukti |
|---|---|---|---|
| Plant table | `0x71E9F0` (stride `0x24`, 53 entri) | - | statis + runtime |
| Sun | `[[0x7296FC]+0x868]+0x5578`, AddSun `0x41E6E0`, SpendStore `0x41E846` | `01 88 78 55 00 00` / `89 B7 78 55 00 00` | runtime (Task 2 PASS) |
| Recharge | board+`0x15C`, pkts+`0x28` stride `0x50`, inc `0x491E4C` | `ff 47 24` | runtime (Task 2 PASS) |
| Cursor/held seed | `*[board+0x150]` (`+0x28` type, `+0x2C` imitater, `+0x30` mode) | - | statis (uji runtime pending) |
| Add-plant | wrapper `0x40FA10`, raw `0x40F710`, init `0x461480` | - | statis |
| Validasi penempatan | `CanPlantAt` `0x410990`, `IsUpgrade` `0x46B980`, terrain sites | `83 f8 28` + 4 site | statis (`evidence/canplantat.asm`) |
| Damage zombie | `TakeDamage` `0x542180`, pool board+`0xA8` stride `0x168` | `53 55 8b 6c 24 0c 56 57` | statis |

## Langkah berikutnya
1. Uji runtime Task 3 di Windows (slider `0..=52`, `PageUp`/`PageDown`,
   verifikasi `48: Imitater` menolak tulis memori, uji Explode-o-nut 49, Giant
   Wall-nut 50, Sprout 51, Backwards Repeater 52, cek efek `cursor+0x24`).
2. Setelah Muse menyetujui `REPORT-task3.md` dan bukti runtime Task 3, lanjut
   Task 4 (full terrain + prerequisite bypass).
