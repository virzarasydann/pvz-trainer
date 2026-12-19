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
Trainer Rust kecil, floating always-on-top (~300x420), patch memori runtime
saja. Checklist: unlimited sun, unlimited recharge, bypass prasyarat penempatan
(Cattail, Gatling Pea, Twin Sunflower, Gloom-shroom, Winter Melon, Flower Pot),
auto 5 Jalapeno/Cherry Bomb, one hit. Di bawahnya slider tanaman kiri/kanan ID
0-52, termasuk Imitater, Explode-o-nut, Giant Wall-nut.

## Keputusan terkunci
- File exe game tidak diubah. Uncheck/tutup trainer mengembalikan byte asli.
- Byte asli diverifikasi sebelum patch; tidak cocok berarti fitur mati.
- Auto 5 = lima total satu kolom, tidak menimpa tanaman, tidak retrigger.
- Imitater ID 48 eksperimental sampai struktur seed (+0x2C) teruji runtime.
- `PatchManager<B: MemoryBackend>` memiliki `B` agar `Drop` otomatis restore.
- Label UI memakai `ID: Name` (bukan em dash) untuk patuh `antislop` R-02;
  tunggu konfirmasi jika ingin override.

## Status
- Task 0: Selesai oleh Muse (`TASK0-REPORT.md`, `profile-5f650f52.toml`).
  - Exe: `PlantsVsZombies.exe`, 3.518.336 byte, tanpa ASLR,
    SHA-256 `5f650f52d12751e08b63e590edb0d9b9f09d087cea900baa0eb39e4af8eda251`.
  - Backup save: `userdata-programdata-backup-20261219` di folder game.
- Task 1: Skeleton Rust selesai di ThinkPad Linux (`REPORT-task1.md`).
  - 13/13 test pass, `cargo build` bersih tanpa warning, smoke-launch X11 OK.
  - Semua 5 fitur dan slider masih disabled sesuai spesifikasi Task 1.
  - Belum diuji/dikompilasi di target Windows (belum ada toolchain Windows di
    ThinkPad; manual gate 10x attach/detach Windows belum dijalankan).

## Address terbukti (`profile-5f650f52.toml`)
| Item | Address/offset | Byte asli | Bukti |
|---|---|---|---|
| Plant table | `0x71E9F0` (stride `0x24`, 53 entri) | - | statis + runtime |
| Sun | `[[0x7296FC]+0x868]+0x5578`, AddSun `0x41E6E0`, SpendStore `0x41E846` | `01 88 78 55 00 00` / `89 B7 78 55 00 00` | runtime (5 -> 1235) + statis |
| Recharge | board+`0x15C`, pkts+`0x28` stride `0x50`, inc `0x491E4C` | `ff 47 24` | statis |
| Cursor/held seed | board+`0x150` (`+0x28` type, `+0x2C` imitater, `+0x30` mode) | - | statis |
| Add-plant | wrapper `0x40FA10`, raw `0x40F710`, init `0x461480` | - | statis |
| Validasi penempatan | `CanPlantAt` `0x410990`, `IsUpgrade` `0x46B980` | `83 f8 28` | statis |
| Damage zombie | `TakeDamage` `0x542180`, pool board+`0xA8` stride `0x168` | `53 55 8b 6c 24 0c 56 57` | statis |

## Langkah berikutnya
1. Muse review `REPORT-task1.md` + putuskan scope Flower Pot (pool/roof) sebelum
   Task 4 dan konfirmasi `ID: Name` vs `ID — Name` (R-02).
2. Siapkan build Windows (pasang target Windows/mingw atau build di Windows)
   dan jalankan manual gate Task 1 Step 5 (10x attach/detach di atas game).
3. Lanjut Task 2 (unlimited sun & recharge) setelah disetujui.
