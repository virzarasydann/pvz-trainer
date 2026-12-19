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
  diubah sehingga uncheck langsung kembali normal.
- Imitater ID 48 eksperimental sampai struktur seed (`+0x2C`) teruji runtime.
- Branch `wip/tasks-2-5` lokal **tidak** di-merge sekaligus.

## Status
- Task 0: Selesai oleh Muse (`TASK0-REPORT.md`, `profile-5f650f52.toml`).
  - Exe: `PlantsVsZombies.exe`, 3.518.336 byte, tanpa ASLR,
    SHA-256 `5f650f52d12751e08b63e590edb0d9b9f09d087cea900baa0eb39e4af8eda251`.
  - Backup save: `userdata-programdata-backup-20261219` di folder game.
- Task 1: Lolos review Muse + manual gate revisi 2 (`MANUAL-GATE-task1.md`):
  attach/detach 10/10 siklus bersih, trainer-before-game OK.
  - Sisa terbuka (non-blocker): pesan elevasi belum diuji karena butuh UAC.
- Task 2: Kode selesai di `main` (`REPORT-task2.md`), 20/20 test pass,
  build `i686-pc-windows-gnu` release bersih. **Menunggu uji runtime Windows**
  (acceptance & restore gate) sebelum Task 3 dimulai.

## Address terbukti (`profile-5f650f52.toml`)
| Item | Address/offset | Byte asli | Bukti |
|---|---|---|---|
| Plant table | `0x71E9F0` (stride `0x24`, 53 entri) | - | statis + runtime |
| Sun | `[[0x7296FC]+0x868]+0x5578`, AddSun `0x41E6E0`, SpendStore `0x41E846` | `01 88 78 55 00 00` / `89 B7 78 55 00 00` | runtime (5 -> 1235) + statis |
| Recharge | board+`0x15C`, pkts+`0x28` stride `0x50`, inc `0x491E4C` | `ff 47 24` | statis (uji runtime pending) |
| Cursor/held seed | board+`0x150` (`+0x28` type, `+0x2C` imitater, `+0x30` mode) | - | statis |
| Add-plant | wrapper `0x40FA10`, raw `0x40F710`, init `0x461480` | - | statis |
| Validasi penempatan | `CanPlantAt` `0x410990`, `IsUpgrade` `0x46B980`, terrain sites | `83 f8 28` + 4 site | statis (`evidence/canplantat.asm`) |
| Damage zombie | `TakeDamage` `0x542180`, pool board+`0xA8` stride `0x168` | `53 55 8b 6c 24 0c 56 57` | statis |

## Langkah berikutnya
1. Uji runtime Task 2 di Windows (sun freeze 9990, tanam 10 tanaman mahal,
   tanam seed sama 5x dalam 5 detik, uncheck dan tutup trainer di tengah level).
2. Setelah Muse menyetujui `REPORT-task2.md` dan bukti runtime Task 2, lanjut
   Task 3 (plant slider + hotkeys + uji Imitater `+0x2C`).
