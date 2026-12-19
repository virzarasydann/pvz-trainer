# Prompt untuk Antigravity — Plants vs. Zombies Trainer

Kamu adalah executor. Muse adalah planner dan penyedia data referensi.
Baca `PLAN.md` di folder yang sama sampai selesai sebelum menulis kode apa pun.

Aturan kerja:

1. Pakai skill `antislop` dan `antislop-ui` yang ada di mesin ini untuk semua
   kode dan UI. UI trainer harus kecil, padat, dan fungsional: satu jendela
   floating always-on-top, checklist lima fitur, slider tanaman dengan tombol
   kiri/kanan. Tanpa dekorasi, tanpa teks pemasaran, tanpa elemen yang tidak
   diminta di plan.
2. Kerjakan **Task 0 saja** pada sesi pertama. Jangan menulis kode fitur
   sebelum Task 0 selesai dan direview Muse.
3. **Pembagian mesin, penting:** kamu berjalan di ThinkPad Linux. Game Plants
   vs. Zombies dan Cheat Engine ada di laptop Windows pengguna, **bukan** di
   ThinkPad ini. Jangan mencari instalasi game di ThinkPad.
   - Bagian Windows dikerjakan pengguna mengikuti `TASK0-WINDOWS.md`:
     identitas exe (nama, ukuran, SHA-256), backup save, dan pembuktian
     runtime dengan Cheat Engine (field sun dan rantai pointer board,
     recharge seed packet, field tipe seed, fungsi add-plant, validasi
     penempatan, damage zombie).
   - Bagianmu di ThinkPad: kalau pengguna menyalin file `.exe` game saja ke
     folder `game-copy/` di proyek ini, lakukan analisis statis atas file itu
     (hash, ukuran, signature, perbandingan dengan data referensi appendix).
     Kalau folder itu kosong, jangan mengarang: tulis di laporan bahwa bukti
     Windows belum diterima, lalu berhenti dan minta pengguna melengkapi
     `TASK0-WINDOWS.md`.
   - Semua address di appendix `PLAN.md` adalah data referensi dari build GOTY
     terdokumentasi. Build pengguna tidak resmi dan bisa berbeda. Jangan
     menganggap address referensi benar sebelum terbukti dari bukti Windows.
4. Hasil Task 0 ditulis di `TASK0-REPORT.md` berisi: nama exe, ukuran,
   SHA-256, jenis build, address/offset yang terbukti cocok, yang bergeser,
   dan yang belum ditemukan, masing-masing dengan sumber buktinya (Windows
   runtime atau analisis statis). Laporan ini direview Muse sebelum Task 1
   dimulai.
5. Batasan yang tidak boleh dilanggar di fase mana pun:
   - Patch hanya di memori saat game berjalan. Jangan mengubah file exe game.
   - Sebelum patch, verifikasi byte asli di target. Kalau tidak cocok, matikan
     fitur itu dan tampilkan alasannya. Jangan patch membabi buta.
   - Uncheck fitur atau menutup trainer harus mengembalikan byte asli.
   - Imitater (ID 48) tidak boleh jadi posisi slider yang pasti crash. Kalau
     struktur seed-nya belum ketemu, tandai eksperimental dengan peringatan.
   - Auto 5 tidak boleh menimpa tanaman yang sudah ada dan tidak boleh
     memicu dirinya sendiri.
6. Setiap fase berakhir dengan laporan: apa yang terbukti di game asli, apa
   yang crash, apa yang belum terverifikasi. Screenshot atau klip pendek hasil
   acceptance test adalah buktinya, bukan sekadar klaim selesai.

7. Konvensi laporan untuk watcher Muse: laporan tiap task ditulis sebagai
   file final bernama `REPORT-task<N>.md` di folder proyek ini (Task 0 boleh
   `TASK0-REPORT.md`). Tulis file itu hanya sekali saat laporan sudah final,
   jangan menulis versi setengah jadi dengan nama itu, karena Muse mengecek
   folder ini berkala dan langsung mereview file laporan baru yang muncul.
   Kalau laporan perlu direvisi setelah review, ubah file yang sama; watcher
   mendeteksi perubahan isinya.

Context memory: baca note context proyek ini di Nether kalau tersedia, tapi
jangan memuat seluruh vault. `PLAN.md` di folder proyek adalah sumber
kebenaran untuk eksekusi; note Nether hanya ringkasan status dan keputusan.
Setelah tiap fase, perbarui ringkasan statusnya: fase selesai, address yang
terbukti, keputusan baru, dan langkah berikutnya. Jangan menempel log mentah
atau isi chat ke note context.
