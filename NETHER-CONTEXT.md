# PvZ Trainer — Context

Sumber kebenaran eksekusi: `PLAN.md` di folder proyek.
Note ini hanya ringkasan agar sesi Antigravity berikutnya tidak membaca ulang
seluruh riwayat. Target: maksimal sekitar 1-2 ribu token. Perbarui setelah
tiap fase, jangan tambahkan log mentah.

## Peran
- Muse: planning dan data referensi.
- Antigravity: executor kode di mesin Windows pengguna.
- Skill executor: `antislop`, `antislop-ui`.

## Produk
Trainer Rust kecil, floating always-on-top, patch memori runtime saja.
Checklist: unlimited sun, unlimited recharge, bypass prasyarat penempatan
(Cattail, Gatling Pea, Twin Sunflower, Gloom-shroom, Winter Melon, Flower
Pot), auto 5 Jalapeno/Cherry Bomb, one hit. Di bawahnya slider tanaman
kiri/kanan ID 0-52, termasuk Imitater, Explode-o-nut, Giant Wall-nut.

## Keputusan terkunci
- File exe game tidak diubah. Uncheck/tutup trainer mengembalikan byte asli.
- Byte asli diverifikasi sebelum patch; tidak cocok berarti fitur mati.
- Build game tidak resmi, jadi address internet hanya referensi. Phase 0
  membuktikan address di mesin pengguna sebelum kode fitur ditulis.
- Auto 5 = lima total satu kolom, tidak menimpa tanaman, tidak retrigger.
- Imitater ID 48 crash kalau hanya tipenya yang ditulis; eksperimental
  sampai struktur seed-nya ketemu.

## Status
- Fase saat ini: Task 0 sebagian terbukti, board chain terbukti runtime, sisa recharge/seed/add-plant/validasi/damage belum. Belum ada kode trainer.
- Exe game: D:\file FROM C\Plant vs Zombie.PC.update\Plant vs Zombie\PlantsVsZombies.exe,
  3.518.336 byte, SHA-256 5f650f52d12751e08b63e590edb0d9b9f09d087cea900baa0eb39e4af8eda251.
  GOTY-era, bukan identik dengan exe GOTY terdokumentasi.
- Address terbukti statis di exe pengguna: tabel tanaman 0x71E9F0 (53 entri),
  sun di board+0x5578, AddSun 0x41E6E0, SpendSun 0x41E830, CanAfford 0x41E880.
- Rantai board terbukti runtime: [[0x7296FC]+0x868]+0x5578 = sun (5 ditulis 1235, tampil di game).
- Backup save: userdata ProgramData disalin ke folder game
  userdata-programdata-backup-20261219.
- Detail: TASK0-REPORT.md dan profile-5f650f52.toml di folder proyek.

## Address terbukti
| Item | Address/offset | Byte asli | Bukti |
|---|---|---|---|
| Sun | board+0x5578, AddSun 0x41E6E0 | 01 88 78 55 00 00 | disassembly exe pengguna |
| Recharge | | | |
| Seed slot/held seed | | | |
| Add-plant | | | |
| Validasi penempatan | | | |
| Damage zombie | | | |

## Langkah berikutnya
Antigravity menjalankan Phase 0, lalu laporan exe hash dan address terbukti
dikirim ke Muse untuk direview sebelum Phase 1.

- Keputusan scope 2026-12-19: bypass Flower Pot sekalian, semua tanaman boleh di kolam tanpa Lily Pad dan di atap tanpa Flower Pot.
- DESIGN.md di folder proyek: spec visual jendela trainer gaya Linear dark minimal, untuk Task 7.
