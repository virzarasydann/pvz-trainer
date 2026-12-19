# Task 0 di Windows — checklist pengguna

Game dan Cheat Engine ada di laptop Windows. Antigravity ada di ThinkPad
Linux dan tidak bisa melihat proses game ini. Bagian ini kamu kerjakan di
Windows, hasilnya (atau file ini yang sudah terisi) dibawa ke ThinkPad /
dikirim ke Muse untuk direview sebelum kode fitur ditulis.

## 1. Identitas exe

Jalankan game dulu, lalu di PowerShell:

```powershell
Get-Process | Where-Object { $_.ProcessName -match 'plants|popcap' } |
  Select-Object ProcessName, Id, Path
```

Ambil `Path` dari hasil itu, lalu:

```powershell
$p = 'ISI_PATH_EXE_DARI_HASIL_DI_ATAS'
Get-Item $p | Select-Object Name, Length, FullName
Get-FileHash $p -Algorithm SHA256
```

Catat: nama exe, ukuran (byte), SHA-256, path folder game.

Opsional tapi sangat membantu: salin file `.exe` saja (bukan seluruh folder
game) ke ThinkPad di `~/Project/Pvz-trainer/game-copy/`, supaya Antigravity
bisa analisis statis. File ini hanya untuk mesinmu sendiri, jangan dipublish.

## 2. Backup save

Profil biasanya di `C:\ProgramData\PopCap Games\PlantsVsZombies\userdata\`.
Salin folder itu ke tempat aman sebelum Cheat Engine menyentuh apa pun:

```powershell
Copy-Item 'C:\ProgramData\PopCap Games\PlantsVsZombies\userdata' `
  "$env:USERPROFILE\Desktop\pvz-userdata-backup" -Recurse
```

Kalau path itu tidak ada, catat apa adanya; jangan menebak lokasi lain.

## 3. Pembuktian Cheat Engine (runtime, di Windows)

Untuk tiap baris: address/offset yang ketemu, byte asli di situ, dan bukti
apa yang berubah di game saat nilainya diubah. Yang tidak ketemu tulis
"belum ketemu", jangan diisi address dari internet.

| Yang dibuktikan | Address/offset | Byte asli | Bukti di game |
|---|---|---|---|
| Field sun + rantai pointer board | | | |
| Recharge seed packet | | | |
| Field tipe seed (yang dipegang / slot pertama) | | | |
| Fungsi add-plant | | | |
| Fungsi validasi penempatan | | | |
| Fungsi damage zombie | | | |

Cara mulai yang paling gampang: sun. Masuk level, catat jumlah sun, scan
nilai persisnya di Cheat Engine, ubah sun di game (ambil/pakai), scan lagi
dengan nilai baru, ulangi sampai tersisa satu address. Freeze address itu
dan pastikan sun tidak berkurang saat menanam. Itu bukti baris pertama.

## 4. Serahkan

Isi hasil langkah 1-3 ke laporan, lalu kirim ke Muse untuk direview.
Antigravity menulis `TASK0-REPORT.md` dan profil build dari bukti ini.
Kode fitur tidak ditulis sebelum review itu lolos.
