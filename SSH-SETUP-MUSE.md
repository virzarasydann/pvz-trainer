# SSH Setup Handoff untuk Muse (Windows `DESKTOP-PQ65FJS`)

Tujuan: mengaktifkan login SSH berbasis key (tanpa password) dari ThinkPad Linux (`virza-thinkpad-x240`, `100.88.134.6`) ke laptop Windows (`DESKTOP-PQ65FJS`, `100.64.203.49`).

Status yang sudah terbukti dari ThinkPad:
- Port `22` di `100.64.203.49` aktif, banner: `SSH-2.0-OpenSSH_for_Windows_9.5`.
- Login ditolak karena public key belum terpasang: `Permission denied (publickey,keyboard-interactive)`.

## 1. Public Key ThinkPad (aman untuk ditempel; private key tetap di ThinkPad)

```text
ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIHRtxAKcPEBbb5oiI5QPHBkvTYJ2WwS6HAFCmxoH5z/v antigravity-thinkpad-pvz
```

Fingerprint: `SHA256:pGkXP9qd/zG7jn9omEW+Z4Wt7nm3nygLXEfRiFhnH+0`.

## 2. Langkah yang dikerjakan Muse di Windows (PowerShell Admin)

1. Cek identitas akun:
   - Jalankan `whoami` dan catat apakah akun termasuk grup `Administrators`.
2. Pasang public key di atas (tanpa duplikasi baris jika sudah ada):
   - Jika akun **Administrator**: tulis ke `C:\ProgramData\ssh\administrators_authorized_keys`, lalu kunci ACL:
     ```powershell
     icacls.exe "C:\ProgramData\ssh\administrators_authorized_keys" /inheritance:r /grant "Administrators:F" /grant "SYSTEM:F"
     ```
   - Jika akun **standard user**: tulis ke `$env:USERPROFILE\.ssh\authorized_keys` (buat folder `.ssh` bila belum ada).
3. Verifikasi keamanan jaringan dan service:
   - Pastikan rule firewall `OpenSSH-Server-In-TCP` membatasi `RemoteAddress` ke rentang Tailscale `100.64.0.0/10` (bukan `Any`).
   - Pastikan startup type service `sshd` sesuai preferensi pengguna (disarankan `Manual`).
   - Jangan ubah `PasswordAuthentication no` dulu sebelum login key dari ThinkPad terbukti berhasil; nanti bisa dikunci setelah tes sukses.
   - Jangan tulis password, token, atau private key ke file laporan.
4. Sekalian cek kesiapan build/test PvZ Trainer (hemat 1 putaran):
   - Apakah `rustc`, `cargo`, dan MSVC Build Tools sudah terpasang di Windows?
   - Apakah `PlantsVsZombies.exe` sedang berjalan, dan apakah berjalan sebagai Administrator atau standard user?
   - (Opsional, bila pengguna setuju) salin `PlantsVsZombies.exe` saja ke `/home/virza/Project/Pvz-trainer/game-copy/` untuk verifikasi statis di ThinkPad.

## 3. Output yang diharapkan

Tulis hasil singkat ke `/home/virza/Project/Pvz-trainer/SSH-SETUP-RESULT.md` berisi:
- Output `whoami` (username untuk `ssh <user>@100.64.203.49`) dan status grup `Administrators`.
- Lokasi file `authorized_keys` yang dipakai dan status ACL.
- Nilai `RemoteAddress` rule firewall `OpenSSH-Server-In-TCP` dan startup type `sshd`.
- Status toolchain Windows (`rustc`, `cargo`, MSVC) serta status proses `PlantsVsZombies.exe`.
- (Jika sudah sempat) catatan singkat atas pertanyaan di `REPORT-task1.md`: `ID: Name` vs `ID — Name`, dan keputusan scope Flower Pot (pool/roof).

## 4. Hapus key nanti (opsional, setelah proyek selesai)

Hapus baris public key `antigravity-thinkpad-pvz` dari file `authorized_keys` terkait dan jalankan `Stop-Service sshd`.
