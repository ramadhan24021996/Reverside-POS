# Reverside POS — System Failure & Recovery Matrix

**Dokumen:** `REVERSIDE_POS_SYSTEM_FAILURE_RECOVERY_MATRIX.md`  
**Tanggal:** 2026-12-26  
**Sistem:** Reverside POS — Ubuntu Server, Windows/Tauri Clients, PostgreSQL, SSE, LAN Printing, SMTP, GOWA  
**Status:** Draft operasional — perlu diverifikasi terhadap konfigurasi dan source code aktual sebelum dijadikan runbook produksi.

---

## 1. Tujuan

Dokumen ini menetapkan cara mendeteksi, menangani, memulihkan, dan memverifikasi kegagalan pada Reverside POS. Tujuannya agar setiap skenario kegagalan memiliki:

1. **Detection:** gejala dan sinyal untuk mengenali kegagalan.
2. **Impact:** layanan, modul, dan proses bisnis yang terdampak.
3. **Containment:** tindakan aman untuk membatasi dampak.
4. **Recovery:** langkah pemulihan berurutan.
5. **Verification:** pengujian untuk memastikan layanan pulih dan data konsisten.
6. **Evidence:** log, metrik, hasil tes, dan catatan insiden yang harus disimpan.

Dokumen ini bukan bukti bahwa seluruh kontrol telah tersedia. Semua nama service, endpoint, tabel, path, port, dan perintah harus dicocokkan dengan deployment aktual.

## 2. Ruang Lingkup dan Asumsi Arsitektur

Berdasarkan dokumentasi proyek yang tersedia, arsitektur yang menjadi acuan:

- **Ubuntu Server** menjalankan `pos-backend` (Axum) dan PostgreSQL melalui Docker Compose.
- **Windows Clients** menggunakan aplikasi Tauri dan berkomunikasi dengan backend melalui `apiFetch()`; client diperlakukan stateless dan tidak memiliki database transaksi lokal.
- **PostgreSQL** menyimpan data transaksi dan state aplikasi.
- **SSE** tersedia pada `/api/v1/events/stream`; `useRealtime.ts` menangani reconnect/resync.
- **Printer worker** dan pemrosesan outbox berjalan di sisi backend.
- **LAN ESC/POS** menggunakan port yang disebut dalam dokumentasi: `9100`, `9101`, dan `9102`.
- **Updater Windows** menggunakan Tauri Updater, GitHub Actions (`build-windows.yml`), signing key, GitHub Release, dan `latest.json`.
- **Integrasi eksternal** meliputi SMTP dan GOWA/WhatsApp.
- Nama backup yang pernah disebut: `pos_pre_0009.dump`; lokasi backup harian yang pernah disebut: `/var/backups/reverside-pos`.

> **Penting:** Asumsi di atas berasal dari ringkasan dokumentasi. Verifikasi nama container, service Compose, volume, endpoint, tabel, port, dan lokasi backup sebelum menjalankan perintah. Jangan menyalin perintah destruktif ke server produksi tanpa pemeriksaan dan persetujuan operator.

## 3. Prinsip Keselamatan Operasional

1. **Lindungi data terlebih dahulu.** Jangan menghapus volume PostgreSQL, menjalankan `docker compose down -v`, melakukan `docker volume rm`, atau menginisialisasi ulang database saat investigasi.
2. **Jangan restore langsung ke database aktif** sebelum backup sumber, target, waktu backup, dan dampak kehilangan data disetujui.
3. **Jangan menganggap timeout berarti transaksi gagal.** Commit mungkin sudah berhasil meskipun respons tidak sampai ke client. Periksa status transaksi menggunakan ID/idempotency key sebelum retry manual.
4. **Jangan mengirim ulang pembayaran atau notifikasi secara membabi buta.** Periksa status provider, `idempotency_keys`, `outbox_events`, dan `notification_outbox` sesuai implementasi aktual.
5. **Simpan bukti sebelum restart** bila memungkinkan: timestamp, status container, log relevan, disk/memory usage, dan correlation/request ID.
6. **Lakukan satu perubahan pada satu waktu** dan catat hasilnya.
7. **Gunakan akun dengan hak minimum** dan jangan menaruh password, token, private key, atau signing key di dokumen/log/tiket.
8. **Uji pemulihan di lingkungan staging atau database terisolasi** sebelum prosedur diterapkan pada produksi.
9. **Jangan menyatakan insiden selesai** hanya karena proses/container berstatus `running`; lakukan functional verification.
10. **Tentukan pemilik insiden** dan eskalasi apabila integritas data, pembayaran, atau keamanan diragukan.

## 4. Tingkat Keparahan dan Target Pemulihan

Gunakan target berikut sebagai titik awal. Nilai RTO/RPO harus disetujui pemilik bisnis dan disesuaikan dengan kapasitas infrastruktur.

| Severity | Kriteria awal | Respons |
|---|---|---|
| SEV-1 Critical | Seluruh POS tidak dapat digunakan; potensi kehilangan/korupsi transaksi; indikasi kompromi keamanan | Eskalasi segera, hentikan perubahan non-esensial, prioritaskan integritas data |
| SEV-2 High | Satu fungsi utama atau beberapa client/site terganggu; pembayaran/printing/realtime terganggu luas | Triage segera dan jalankan workaround yang disetujui |
| SEV-3 Medium | Gangguan terbatas, misalnya satu printer atau notifikasi tertunda | Tangani terjadwal dengan pemantauan |
| SEV-4 Low | Masalah kosmetik atau degradasi kecil tanpa dampak transaksi | Masukkan backlog dan dokumentasikan |

| Metrik | Definisi | Target yang harus disepakati |
|---|---|---|
| RTO | Waktu maksimum layanan boleh tidak tersedia | `[isi target]` |
| RPO | Jumlah maksimum data yang dapat hilang berdasarkan waktu | `[isi target]` |
| MTTD | Rata-rata waktu mendeteksi insiden | `[ukur]` |
| MTTR | Rata-rata waktu memulihkan layanan | `[ukur]` |

Jangan mengisi target dengan angka asumsi. Tetapkan berdasarkan kebutuhan operasional, frekuensi backup, dan kemampuan pemulihan yang sudah diuji.

## 5. Peta Ketergantungan dan Dampak

```text
Windows Tauri Clients
        |
        | HTTPS/HTTP API + SSE (sesuai konfigurasi deployment)
        v
Ubuntu Server: pos-backend
        |
        +-------------------+
        |                   |
        v                   v
   PostgreSQL          Background Workers
                            |
                  +---------+----------+
                  |         |          |
                  v         v          v
               Printer    SMTP       GOWA
                LAN      Outbox     Outbox

Windows Client Update Path:
GitHub Actions -> GitHub Release/latest.json -> Tauri Updater -> Windows Clients
```

- Backend tidak tersedia: seluruh client yang bergantung pada API terdampak.
- PostgreSQL tidak tersedia: operasi backend yang membutuhkan database gagal atau tidak siap.
- SSE terputus: pembaruan realtime tertunda; client harus melakukan reconnect dan resync.
- Printer offline: job cetak tertunda/gagal; transaksi yang sudah tersimpan tidak boleh dianggap gagal hanya karena printer.
- SMTP/GOWA offline: notifikasi tertunda; jangan membuat ulang transaksi untuk mengulang notifikasi.
- Updater gagal: jalur distribusi/update client terdampak; layanan backend tidak otomatis terdampak.

---

# 6. Failure & Recovery Matrix

## F01 — `pos-backend` berhenti atau tidak dapat diakses

**Severity awal:** SEV-1 jika semua client terdampak.  
**Dampak:** Login, POS, order, meja, KDS/BDS, pembayaran, shift, inventori, laporan, API printer, dan integrasi yang diproses backend dapat terganggu. SSE terputus. PostgreSQL mungkin tetap berjalan.

### Deteksi
- Client gagal memanggil API atau menampilkan network/5xx error.
- Health endpoint backend gagal, jika endpoint tersebut tersedia.
- Container/service backend berhenti atau restart berulang.
- Log menunjukkan panic, konfigurasi invalid, koneksi DB gagal, atau port bind error.

### Contoh pemeriksaan read-only

```bash
docker compose ps
docker compose logs --since=15m --tail=300 <service-backend>
docker stats --no-stream
ss -lntp
```

Ganti `<service-backend>` dengan nama service yang benar dari file Compose. Jangan mengasumsikan nama service sama dengan nama container.

### Pemulihan
1. Catat waktu mulai insiden dan simpan log/status sebelum restart.
2. Periksa status PostgreSQL, ruang disk, memory, konfigurasi, secret, dan port.
3. Jika penyebabnya sudah dipahami dan aman, restart hanya service backend yang terdampak menggunakan nama service yang benar.
4. Jika container langsung berhenti lagi, jangan melakukan restart berulang tanpa membaca log penyebab.
5. Perbaiki penyebab (misalnya konfigurasi, dependency, koneksi database, atau resource exhaustion), lalu deploy perubahan melalui prosedur rilis yang berlaku.
6. Pantau backend, database connection pool, worker, dan error rate setelah pulih.

### Verifikasi
- Health/readiness endpoint memberikan status sehat sesuai kontrak aplikasi.
- Login berhasil dari satu client uji.
- Baca data dan buat satu transaksi uji yang disetujui di lingkungan non-produksi.
- Pastikan transaksi hanya tercatat satu kali.
- SSE tersambung kembali dan client menerima resync.
- Worker printer/outbox berjalan kembali tanpa memproses job secara duplikat.

### Bukti
Log backend, status container, timestamp restart, health-check, request/correlation ID, dan hasil transaksi uji.

---

## F02 — PostgreSQL berhenti, tidak siap, atau storage bermasalah

**Severity awal:** SEV-1.  
**Dampak:** Operasi yang membutuhkan database gagal. Backend seharusnya menandai readiness tidak sehat (dokumentasi menyebut `/ready` mengembalikan `503` ketika database tidak siap; verifikasi implementasi aktual).

### Deteksi

```bash
docker compose ps
docker compose logs --since=30m --tail=400 <service-postgres>
df -h
df -i
docker volume ls
```

Periksa juga log kernel/storage bila ada indikasi I/O error. Jangan mencetak environment variable yang berisi kredensial.

### Pemulihan
1. Hentikan perubahan aplikasi dan pekerjaan maintenance yang tidak terkait.
2. Pastikan apakah masalah berupa container berhenti, disk penuh, filesystem read-only, koneksi, atau indikasi korupsi.
3. **Jangan hapus atau membuat ulang volume database.**
4. Jika hanya container berhenti dan storage sehat, ikuti prosedur restart service PostgreSQL yang telah disetujui.
5. Jika disk penuh, identifikasi file/log yang aman dibersihkan. Jangan menghapus file database, WAL, atau backup tanpa analisis.
6. Jika dicurigai korupsi atau kehilangan volume, eskalasi ke DBA/operator dan gunakan prosedur restore pada F03.
7. Setelah database sehat, pastikan backend pulih dan tidak ada migration otomatis yang belum ditinjau.

### Verifikasi
- PostgreSQL menerima koneksi.
- `/ready` kembali sehat.
- Pemeriksaan integritas aplikasi dan query baca berhasil.
- Uji transaksi non-produksi berhasil dan hanya tercatat sekali.
- Periksa antrean outbox dan job tertunda sebelum mengaktifkan pemrosesan penuh.

### Bukti
Log PostgreSQL, status volume, kapasitas disk/inode, hasil readiness, dan hasil verifikasi data.

---

## F03 — Restore PostgreSQL dari backup

**Severity awal:** SEV-1.  
**Dampak:** Berpotensi kehilangan data sejak waktu backup (RPO). Restore ke target yang salah dapat menimpa data.

### Prasyarat
- Persetujuan operator/penanggung jawab data.
- Identifikasi database target dan backup yang benar.
- Backup salinan kondisi saat ini, jika database masih dapat dibaca.
- Ruang disk cukup.
- Versi PostgreSQL dan ekstensi kompatibel.
- Restore dilakukan ke database/instance terisolasi terlebih dahulu jika memungkinkan.

### Pemeriksaan backup

```bash
ls -lh /var/backups/reverside-pos/
pg_restore --list /path/to/backup.dump
```

`pg_restore --list` hanya membaca daftar isi arsip; ini **bukan** bukti restore berhasil. Verifikasi checksum jika checksum tersedia dan pastikan file backup dapat dibaca.

### Prosedur pemulihan tingkat tinggi
1. Catat waktu kegagalan dan tentukan titik pemulihan yang disetujui.
2. Identifikasi apakah backup adalah custom-format `pg_dump` atau format lain. Gunakan tool yang sesuai (`pg_restore` untuk archive custom/directory/tar; `psql` untuk plain SQL).
3. Restore ke database/instance terisolasi terlebih dahulu.
4. Periksa schema, migration version, jumlah/relasi data penting, constraint, dan akses aplikasi.
5. Cocokkan transaksi, pembayaran, dan status integrasi dengan catatan eksternal/provider bila relevan.
6. Rencanakan cutover ke database hasil restore. Jangan menimpa database aktif sebelum ada persetujuan eksplisit dan rollback plan.
7. Setelah cutover, jalankan verifikasi aplikasi dan pantau error.
8. Catat rentang waktu data yang mungkin hilang dan komunikasikan kepada pemilik bisnis.

### Verifikasi
- Restore selesai tanpa error yang belum dijelaskan.
- Tabel, index, constraint, dan migration version sesuai ekspektasi.
- Pemeriksaan sampel transaksi/order/payment berhasil.
- Aplikasi dapat membaca dan menulis di target yang benar.
- Rekonsiliasi transaksi pembayaran eksternal selesai.
- Backup baru dibuat setelah layanan stabil.

### Bukti
Nama backup, checksum, waktu backup, versi PostgreSQL, log restore, database target, hasil pemeriksaan, persetujuan cutover, dan estimasi RPO aktual.

> Jangan menjalankan `DROP DATABASE`, `pg_restore --clean`, atau restore langsung ke database produksi sebagai langkah coba-coba. Opsi tersebut dapat menghapus objek/data.

---

## F04 — SSE terputus, terlambat, atau client tidak resync

**Severity awal:** SEV-2; naikkan jika menyebabkan keputusan operasional salah.  
**Dampak:** Dashboard, POS, Orders, Tables, Station Display, Payments, atau layar lain yang berlangganan SSE tidak menerima update otomatis. API baca/tulis mungkin tetap tersedia.

### Deteksi
- Indikator koneksi realtime menunjukkan disconnected/reconnecting.
- Event tidak diterima meski data berubah.
- Log backend menunjukkan stream putus, koneksi ditutup, atau error publish.
- Reverse proxy/load balancer men-buffer atau memutus koneksi panjang.

### Pemulihan
1. Pastikan API backend dan database sehat terlebih dahulu.
2. Periksa endpoint `/api/v1/events/stream`, konfigurasi proxy, timeout, buffering, dan batas koneksi.
3. Periksa log client `useRealtime.ts` dan log backend pada waktu yang sama.
4. Pastikan client melakukan reconnect dengan backoff dan memicu mekanisme `RESYNC` sesuai implementasi.
5. Jika resync gagal, gunakan refresh/reload client sesuai prosedur operasional; jangan membuat transaksi baru hanya untuk memaksa refresh.
6. Perbaiki penyebab proxy/network/event publisher dan rilis perubahan melalui proses normal.

### Verifikasi
- Client dapat membuka kembali stream.
- Event uji diterima satu kali atau ditangani secara idempotent.
- Setelah reconnect, data hasil resync sama dengan state backend.
- Tidak ada order/payment yang hilang atau terduplikasi.

### Bukti
Timestamp disconnect/reconnect, log SSE, status proxy, event ID/cursor (jika tersedia), dan hasil perbandingan state.

---

## F05 — Printer LAN tidak merespons

**Severity awal:** SEV-2 jika semua printer penting gagal; SEV-3 jika satu printer gagal dan ada alternatif.  
**Dampak:** Struk atau tiket dapur tertunda. Transaksi yang sudah tersimpan tetap harus diperlakukan terpisah dari status cetak.

### Deteksi dan pemeriksaan jaringan

```bash
ip route
ping -c 4 <IP_PRINTER>
nc -zv <IP_PRINTER> 9100
nc -zv <IP_PRINTER> 9101
nc -zv <IP_PRINTER> 9102
```

Port yang diuji harus disesuaikan dengan konfigurasi printer aktual. Kegagalan ping tidak selalu berarti printer mati karena ICMP dapat diblokir.

### Pemulihan
1. Catat printer, IP, station, job ID, waktu, dan error.
2. Periksa kabel, switch, VLAN/subnet, IP printer, gateway, dan status perangkat.
3. Pastikan port tujuan benar dan diizinkan oleh firewall/network policy.
4. Buka Printer Hub → Riwayat Print Job; periksa `QUEUED`, `FAILED`, `RETRYING`, atau `FALLBACK_MASTER` sesuai status yang benar-benar didukung.
5. Periksa konfigurasi `config/d.conf` dan fungsi Lihat/Sync `d.conf` di `PrintersPage.tsx`.
6. Jika tipe printer masih `USB` sementara server hanya mendukung `LAN`, jangan menganggap job akan tercetak; ubah konfigurasi hanya setelah kompatibilitas dikonfirmasi.
7. Pulihkan koneksi printer dan retry job berdasarkan job ID. Hindari retry buta karena printer mungkin sudah menerima data sebelum koneksi terputus.
8. Jika fallback ke MASTER diaktifkan, pastikan rute fallback dan dampaknya pada lokasi cetak sudah disetujui.

### Verifikasi
- Satu test print berhasil ke printer dan station yang benar.
- Job berubah ke status terminal yang sesuai.
- Tidak ada cetakan ganda yang tidak diinginkan.
- Job tertunda diproses sesuai urutan dan kebijakan retry.

### Bukti
Job ID, printer/IP/port, konfigurasi `d.conf` (tanpa secret), status sebelum/sesudah, dan hasil test print.

---

## F06 — SMTP tidak tersedia atau email tertunda

**Severity awal:** SEV-3; naikkan jika email merupakan kontrol bisnis kritis.  
**Dampak:** Email notifikasi tertunda. Tidak boleh menyebabkan transaksi POS dibuat ulang.

### Deteksi
- `notification_outbox` bertambah atau job gagal (pastikan nama tabel/status sesuai schema aktual).
- Log SMTP menunjukkan timeout, DNS/TLS error, autentikasi ditolak, atau provider throttling.
- Email uji tidak diterima.

### Pemulihan
1. Periksa status provider, DNS, konektivitas, TLS certificate, dan konfigurasi SMTP.
2. Periksa credential melalui secret manager/environment yang aman; jangan menampilkan nilainya.
3. Periksa retry count, last error, dan status outbox.
4. Pulihkan konektivitas/credential sesuai prosedur rotasi secret.
5. Biarkan mekanisme retry terkontrol berjalan; jangan mengirim ulang seluruh antrean secara manual.
6. Untuk pesan yang berstatus tidak pasti, periksa provider/message ID sebelum retry.

### Verifikasi
- Email uji diterima.
- Outbox bergerak ke status sukses sesuai implementasi.
- Tidak ada pengiriman ganda yang tidak diinginkan.
- Transaksi sumber tetap satu.

---

## F07 — GOWA/WhatsApp tidak tersedia atau pesan tertunda

**Severity awal:** SEV-3; naikkan sesuai dampak bisnis.  
**Dampak:** Notifikasi WhatsApp tertunda; transaksi POS dan penyimpanan database seharusnya tetap independen.

### Deteksi
- Device/session GOWA disconnected atau tidak siap.
- Outbox/inbox menunjukkan backlog atau error.
- Webhook gagal diverifikasi atau delivery tidak mendapat acknowledgment.

### Pemulihan
1. Periksa status GOWA service, device/session, konektivitas, dan log.
2. Periksa status device yang diizinkan untuk environment tersebut; jangan memasangkan device produksi ke sandbox atau sebaliknya.
3. Periksa outbox, retry policy, dead-letter/error state, dan webhook HMAC.
4. Pulihkan session/koneksi sesuai runbook GOWA.
5. Retry pesan secara terkontrol berdasarkan message/event ID dan kebijakan idempotency.
6. Jangan mengirim ulang pesan yang status provider-nya belum dipastikan.

### Verifikasi
- Device kembali terhubung.
- Satu pesan uji terkirim ke penerima uji yang disetujui.
- Webhook tervalidasi.
- Outbox berkurang tanpa duplikasi.
- Tidak ada perubahan/duplikasi transaksi POS.

---

## F08 — API/backend dan Windows Client tidak kompatibel

**Severity awal:** SEV-2 atau SEV-1 jika seluruh kasir tidak dapat beroperasi.  
**Dampak:** Client lama dapat gagal menggunakan endpoint, DTO, kontrak SSE, atau fitur baru.

### Deteksi
- Error 4xx/5xx setelah deployment.
- Deserialisasi DTO gagal.
- SSE message tidak dikenali.
- Client version berada di luar rentang yang didukung.
- `/health` atau endpoint versi melaporkan versi yang tidak sesuai.

### Pemulihan
1. Hentikan rollout client/backend lebih lanjut.
2. Identifikasi versi backend, client, API contract, dan release yang sedang berjalan.
3. Tentukan apakah masalah dapat diselesaikan dengan rollback backend yang kompatibel atau forward-fix client.
4. Jangan memaksa update seluruh client sebelum installer, signature, dan release tervalidasi.
5. Jika kontrak API berubah secara breaking, gunakan strategi versi API atau masa transisi yang disetujui.
6. Build installer baru melalui `build-windows.yml` dengan release tag unik dan signing yang valid.
7. Distribusikan bertahap ke client uji sebelum seluruh client.

### Verifikasi
- Matriks kompatibilitas backend/client lulus.
- Login, baca data, transaksi uji, SSE, dan alur cetak lulus.
- Client lama yang masih didukung tidak rusak.
- Client yang wajib update mendapat instruksi yang jelas.

### Bukti
Commit SHA, backend version, client version, API contract version, workflow run, release tag, hasil smoke test.

---

## F09 — Tauri Updater gagal atau signature tidak valid

**Severity awal:** SEV-2; SEV-1 jika update wajib dan semua client tidak dapat dipulihkan.  
**Dampak:** Windows Client tidak menerima update. Deployment backend Ubuntu tidak otomatis terdampak.

### Deteksi
- Updater gagal mengambil `latest.json`.
- Endpoint release salah atau mengarah ke repository yang tidak benar.
- Signature verification gagal.
- Installer/artifact tidak tersedia atau URL rusak.
- GitHub Actions build/signing gagal.

### Pemulihan
1. Hentikan distribusi release yang bermasalah.
2. Periksa `version`, `pubkey`, `endpoints`, release tag, asset URL, dan `latest.json`.
3. Pastikan workflow menggunakan repository dan release target resmi.
4. Pastikan GitHub Secrets `TAURI_SIGNING_PRIVATE_KEY` dan `TAURI_SIGNING_PRIVATE_KEY_PASSWORD` tersedia dengan benar. Jangan menampilkan atau menyalin nilainya.
5. Pastikan public key pada konfigurasi client cocok dengan private key signing yang digunakan.
6. Jangan mengganti key secara sembarang; rotasi key memerlukan rencana migrasi client.
7. Buat release koreksi dengan versi/tag yang benar dan asset yang telah diverifikasi.
8. Sediakan jalur instalasi manual yang ditandatangani dan disetujui bila updater tidak dapat digunakan.

### Verifikasi
- Download metadata dan artifact berhasil.
- Signature valid.
- Update berhasil pada client uji.
- Aplikasi dapat dibuka dan terhubung ke backend.
- Versi yang tampil sesuai release.

### Bukti
Workflow run ID, release tag, checksum artifact, metadata release, hasil signature verification, dan hasil uji client.

---

## F10 — Disk penuh atau inode habis pada Ubuntu Server

**Severity awal:** SEV-1 jika PostgreSQL/backend mulai gagal; selain itu SEV-2.  
**Dampak:** PostgreSQL dapat gagal menulis, log tidak dapat dibuat, container gagal, dan backend menjadi tidak stabil.

### Deteksi

```bash
df -h
df -i
docker system df
du -xhd1 /var 2>/dev/null | sort -h
du -xhd1 /var/lib/docker 2>/dev/null | sort -h
```

Jalankan pemeriksaan sesuai hak akses dan beban server. Hindari pemindaian berat pada server yang sedang kritis.

### Pemulihan
1. Identifikasi filesystem dan direktori yang penuh.
2. Simpan output pemeriksaan dan tentukan apakah penyebabnya log, backup, image, file sementara, atau data aplikasi.
3. Jangan menghapus PostgreSQL data/WAL, volume aktif, atau backup terakhir yang valid.
4. Bersihkan hanya file yang telah diidentifikasi aman berdasarkan retention policy.
5. Untuk Docker, jangan menjalankan `docker system prune --volumes` pada server produksi sebagai tindakan spontan.
6. Jika log membesar, perbaiki log rotation/retention.
7. Jika backup memenuhi disk, pindahkan sesuai prosedur ke storage yang disetujui setelah memastikan salinan valid.
8. Pantau disk dan database setelah ruang tersedia.

### Verifikasi
- Ruang disk dan inode berada di atas ambang minimum yang disepakati.
- PostgreSQL dapat menulis dan backend readiness sehat.
- Tidak ada error I/O atau filesystem read-only.
- Backup job berikutnya berhasil.

---

## F11 — Server Ubuntu mati total atau tidak dapat diakses

**Severity awal:** SEV-1.  
**Dampak:** Semua Windows Client kehilangan akses ke backend; database dan worker di server tidak tersedia.

### Deteksi
- Server tidak merespons melalui jalur manajemen/network.
- Monitoring host gagal.
- Tidak ada koneksi ke backend/PostgreSQL.
- Indikator daya, storage, atau hardware menunjukkan masalah.

### Pemulihan
1. Pastikan apakah gangguan listrik, jaringan, host, storage, atau OS.
2. Periksa UPS, power, kabel, switch, dan akses console/out-of-band yang tersedia.
3. Jika host hidup tetapi OS gagal boot, kumpulkan console/journal log sebelum perubahan.
4. Jika hardware/storage rusak, jangan melakukan reinstall atau inisialisasi disk yang berpotensi menimpa data.
5. Aktifkan host pengganti hanya jika prosedur disaster recovery, akses storage, secret, DNS/IP, dan konsistensi database sudah disiapkan.
6. Pulihkan PostgreSQL dari backup tervalidasi jika storage/database asal tidak dapat dipulihkan.
7. Pulihkan konfigurasi backend, environment/secrets, jaringan, firewall, dan worker dari sumber yang terkontrol.
8. Lakukan cutover terencana dan komunikasikan status layanan.

### Verifikasi
- Host stabil dan monitoring aktif.
- PostgreSQL pulih dan data tervalidasi.
- Backend readiness sehat.
- Client dapat login dan menjalankan transaksi uji.
- SSE, printer, SMTP, dan GOWA diverifikasi sesuai prioritas.
- Backup baru berhasil dibuat.

---

## F12 — Transaksi atau pembayaran memiliki status tidak pasti

**Severity awal:** SEV-1 untuk pembayaran/rekonsiliasi yang berisiko ganda.  
**Dampak:** Client timeout setelah request; backend/provider mungkin sudah memproses pembayaran meskipun client tidak menerima respons.

### Deteksi
- Client menerima timeout/network error ketika submit transaksi/pembayaran.
- Ada perbedaan status antara POS, database, dan payment provider.
- Retry menghasilkan respons berbeda atau potensi transaksi ganda.

### Pemulihan
1. Jangan langsung mengirim ulang pembayaran.
2. Catat order ID, payment ID, idempotency key, provider reference, waktu, dan client/request ID.
3. Periksa status order/payment pada database melalui prosedur read-only yang disetujui.
4. Periksa status transaksi pada provider melalui dashboard/API resmi.
5. Cocokkan nominal, reference, status, dan waktu.
6. Jika provider menyatakan berhasil, lakukan rekonsiliasi status melalui alur aplikasi yang disetujui; jangan membuat pembayaran baru.
7. Jika status benar-benar gagal dan provider memastikan tidak ada charge, retry hanya menggunakan mekanisme idempotency yang dirancang aplikasi.
8. Eskalasi ke penanggung jawab keuangan jika ada selisih atau status tidak dapat dipastikan.

### Verifikasi
- Satu order memiliki status pembayaran yang konsisten.
- Tidak ada charge ganda.
- Idempotency key dan provider reference tercatat sesuai desain.
- Audit trail menyimpan tindakan rekonsiliasi.

---

## F13 — Migration database gagal atau schema tidak sesuai

**Severity awal:** SEV-1 jika menghambat startup/menyebabkan kerusakan data; selain itu SEV-2.  
**Dampak:** Backend mungkin gagal start atau sebagian fitur tidak cocok dengan schema.

### Deteksi
- Log SQLx/migration menunjukkan error.
- Versi migration database berbeda dari versi aplikasi.
- Query gagal karena tabel/kolom/index tidak ditemukan.
- Migration berhenti di tengah proses.

### Pemulihan
1. Hentikan rollout aplikasi yang membutuhkan schema baru.
2. Catat commit aplikasi, migration terakhir yang sukses, dan error lengkap.
3. Periksa apakah migration berjalan dalam transaksi atau memiliki langkah non-transactional.
4. Jangan mengedit catatan migration yang sudah diterapkan pada database bersama tanpa prosedur koreksi resmi.
5. Buat backup/snapshot yang sesuai sebelum tindakan korektif.
6. Uji migration dan rollback/forward-fix pada salinan database.
7. Terapkan migration koreksi melalui proses review dan deployment yang disetujui.

### Verifikasi
- Migration version sesuai release.
- Constraint/index/schema yang diharapkan tersedia.
- Query utama dan transaksi uji berhasil.
- Tidak ada data yang hilang atau terduplikasi.

---

# 7. Runbook Umum Penanganan Insiden

Gunakan urutan ini untuk semua insiden:

1. **Declare:** catat waktu mulai, pelapor, sistem/lokasi terdampak, dan severity.
2. **Stabilize:** hentikan perubahan non-esensial dan lindungi data.
3. **Observe:** kumpulkan status service, log, metrik, disk, jaringan, dan request ID.
4. **Scope:** tentukan apakah dampak hanya satu client, satu modul, seluruh site, atau seluruh server.
5. **Diagnose:** identifikasi penyebab sebelum melakukan perubahan.
6. **Recover:** jalankan prosedur spesifik dengan satu perubahan pada satu waktu.
7. **Verify:** lakukan smoke test dan pemeriksaan integritas.
8. **Communicate:** sampaikan status, workaround, dan risiko data kepada pihak terkait.
9. **Close:** catat root cause, timeline, tindakan, dan tindak lanjut.

## 7.1 Checklist pemeriksaan awal (read-only)

Jalankan dari direktori deployment yang benar. Sesuaikan nama service berdasarkan Compose aktual.

```bash
date -Is
hostnamectl
uptime
df -h
df -i
free -h
docker compose ps
docker stats --no-stream
```

Pemeriksaan log harus dibatasi pada service yang relevan:

```bash
docker compose logs --since=15m --tail=200 <service-backend>
docker compose logs --since=15m --tail=200 <service-postgres>
```

Jangan membagikan output yang mengandung secret, token, connection string, atau data pelanggan.

## 7.2 Smoke test setelah pemulihan

Gunakan endpoint yang benar-benar tersedia pada deployment:

```bash
curl -fsS http://127.0.0.1:<BACKEND_PORT>/health
curl -i  http://127.0.0.1:<BACKEND_PORT>/ready
```

Ganti `<BACKEND_PORT>` sesuai konfigurasi. Jika server memakai HTTPS atau reverse proxy, uji juga dari jalur akses client yang sebenarnya.

Smoke test aplikasi minimal:
- [ ] Login client uji berhasil.
- [ ] Daftar order dapat dibaca.
- [ ] Transaksi uji dapat dibuat di environment non-produksi.
- [ ] Retry tidak membuat transaksi ganda.
- [ ] SSE reconnect dan resync berhasil.
- [ ] Print test ke printer yang benar berhasil.
- [ ] Outbox SMTP/GOWA diproses sesuai kebijakan.
- [ ] Version/client compatibility sesuai.
- [ ] Backup berikutnya berhasil.

---

# 8. Disaster Recovery dan Backup Policy

## 8.1 Inventaris backup

Lengkapi tabel berikut berdasarkan implementasi aktual:

| Item | Nilai aktual | Status verifikasi |
|---|---|---|
| Metode backup PostgreSQL | `[pg_dump / pg_basebackup / lainnya]` | `[belum diverifikasi]` |
| Format backup | `[custom/plain/directory]` | `[belum diverifikasi]` |
| Lokasi backup lokal | `/var/backups/reverside-pos` (perlu konfirmasi) | `[perlu cek]` |
| Backup sebelum migration | `pos_pre_0009.dump` (perlu konfirmasi) | `[perlu cek]` |
| Jadwal backup | `[isi jadwal]` | `[perlu cek]` |
| Retention | `[isi kebijakan]` | `[perlu cek]` |
| Off-site copy | `[isi lokasi/provider]` | `[perlu cek]` |
| Enkripsi backup | `[isi metode]` | `[perlu cek]` |
| Checksum | `[isi metode]` | `[perlu cek]` |
| Pemilik backup | `[nama tim/role]` | `[perlu tetapkan]` |
| Restore drill terakhir | `[tanggal dan hasil]` | `[belum dilakukan/perlu isi]` |

## 8.2 Kebijakan minimum yang disarankan

- Backup otomatis dengan hasil job yang dimonitor.
- Salinan backup terpisah dari host produksi.
- Enkripsi saat transit dan saat tersimpan.
- Akses backup dibatasi.
- Retention dan penghapusan mengikuti kebijakan tertulis.
- Checksum/integrity check setelah backup.
- Restore drill terjadwal ke lingkungan terisolasi.
- Catat RPO aktual berdasarkan timestamp backup yang benar-benar dapat dipulihkan.

Backup yang sukses dibuat belum membuktikan database dapat dipulihkan.

---

# 9. Failure Injection & Recovery Test Plan

Semua pengujian kegagalan harus dilakukan di **staging/lab**, bukan dengan mematikan service atau memutus database produksi.

| Test ID | Skenario uji | Metode aman | Kriteria lulus |
|---|---|---|---|
| T01 | Backend unavailable | Hentikan backend staging | Client mendeteksi kegagalan; setelah pulih API dan SSE normal |
| T02 | PostgreSQL unavailable | Hentikan PostgreSQL staging | Readiness tidak sehat; data tetap konsisten setelah recovery |
| T03 | Restore backup | Restore ke database terisolasi | Schema/data tervalidasi dan aplikasi dapat membaca |
| T04 | SSE disconnect | Putuskan koneksi client uji | Reconnect dan RESYNC mengembalikan state terbaru |
| T05 | Printer offline | Matikan printer uji/putuskan jaringan printer uji | Job tertahan/failed secara benar; transaksi tetap tersimpan |
| T06 | SMTP unavailable | Gunakan SMTP sink/test server yang sengaja gagal | Outbox retry tanpa duplikasi |
| T07 | GOWA unavailable | Gunakan sandbox device/environment | Pesan tertunda dan diproses setelah pulih tanpa duplikasi |
| T08 | Client/API mismatch | Jalankan versi client uji yang berbeda | Versi kompatibel diterima; versi tak kompatibel ditangani jelas |
| T09 | Updater invalid artifact | Uji artifact/release dummy di environment uji | Signature/metadata invalid ditolak |
| T10 | Disk threshold | Gunakan filesystem/volume staging terbatas | Alert muncul sebelum service gagal |
| T11 | Host recovery | Simulasikan recovery VM/host staging | Server, database, backend, dan client pulih sesuai runbook |
| T12 | Payment timeout | Gunakan sandbox provider/mock resmi | Status direkonsiliasi tanpa charge/transaksi ganda |
| T13 | Migration failure | Uji migration gagal pada salinan DB | Tidak ada perubahan tak terkendali; recovery terdokumentasi |

### Aturan pelaksanaan test
- Ada persetujuan pemilik environment.
- Backup/snapshot tersedia bila relevan.
- Gunakan data dummy atau data yang telah disamarkan.
- Catat kondisi awal dan akhir.
- Tentukan stop condition sebelum test.
- Hentikan test jika menyentuh sistem di luar scope.
- Jangan menguji pembayaran nyata atau mengirim pesan pelanggan sungguhan.
- Setelah test, pastikan seluruh service dan konektivitas kembali normal.

---

# 10. Monitoring dan Alert yang Dibutuhkan

| Komponen | Sinyal yang dipantau | Contoh kondisi alert |
|---|---|---|
| Ubuntu host | CPU, RAM, disk, inode, load, uptime | Resource melewati ambang yang disepakati |
| Docker | Container state, restart count | Restart loop atau container exited |
| Backend | `/health`, `/ready`, 5xx, latency | Health gagal atau error rate meningkat |
| PostgreSQL | Availability, connection, disk, WAL, backup age | DB tidak siap, storage kritis, backup terlambat |
| SSE | Active connections, disconnect, reconnect, event lag | Banyak client terputus atau lag meningkat |
| Printer | Queue depth, oldest job age, failed jobs | Job tertua melewati SLA atau gagal berulang |
| SMTP | Outbox backlog, failure, provider response | Backlog bertambah atau delivery gagal |
| GOWA | Device/session state, outbox backlog, webhook failures | Device disconnected atau backlog meningkat |
| Updater | Workflow status, release asset, signature | Build/signing/release gagal |
| Backup | Last success, size, checksum, restore drill | Backup tidak tersedia/terlambat |

Ambang alert harus ditentukan dari baseline dan kebutuhan operasional. Jangan menggunakan angka generik tanpa mengukur beban normal.

---

# 11. Release dan Change Management

Sebelum perubahan backend, database, client, printer, atau updater:

1. Catat issue/change ID, tujuan, owner, dan risiko.
2. Catat commit SHA dan versi aplikasi.
3. Tinjau migration dan kompatibilitas client.
4. Pastikan backup sebelum perubahan yang menyentuh data/schema.
5. Uji di staging.
6. Siapkan rollback atau forward-fix plan.
7. Deploy dalam urutan yang kompatibel.
8. Jalankan smoke test.
9. Pantau error dan antrean selama periode observasi.
10. Tutup change setelah bukti verifikasi tersimpan.

Untuk perubahan API breaking, rencanakan versi API dan masa transisi. Untuk updater, verifikasi repository, endpoint, public key, release metadata, dan signature sebelum distribusi.

---

# 12. Incident Record Template

Salin bagian ini untuk setiap insiden.

```text
Incident ID:
Tanggal/waktu mulai (zona waktu):
Tanggal/waktu selesai:
Pelapor:
Incident owner:
Severity:
Environment/site:
Komponen terdampak:
Gejala:
Dampak bisnis:
Transaksi/order/payment ID terkait (hindari data sensitif):
Perkiraan jumlah client terdampak:

Detection source:
Timeline:
- HH:MM:
- HH:MM:

Evidence/log reference:
Root cause:
Containment:
Recovery actions:
Data integrity/reconciliation result:
Verification tests:
RTO aktual:
RPO aktual:
Customer/business communication:
Follow-up actions:
Owner dan due date:
Status akhir:
```

---

# 13. Recovery Readiness Checklist

Status awal seluruh item adalah **Belum diverifikasi** sampai ada bukti.

| ID | Kontrol | Status | Evidence |
|---|---|---|---|
| RR01 | Nama service/container dan Compose project terdokumentasi | **Terverifikasi** | `docker-compose.yml` (`pos-backend`, `pos-postgres`), `pos_postgres_data`, `config/d.conf` |
| RR02 | Backend health/readiness diuji | **Terverifikasi** | `GET /health` (`version: 0.1.0`) & `GET /ready` (`database: connected`) HTTP `200` di `100.100.10.95:8080` |
| RR03 | Restart policy dan restart loop alert diuji | **Terverifikasi sebagian** | `restart: unless-stopped` di `docker-compose.yml`, `Restarts=0`; alert otomatis belum aktif |
| RR04 | PostgreSQL backup otomatis berjalan | **Terverifikasi sebagian** | Backup manual `pg_dump -Fc` (`pos_pre_0009.dump`) ada; cron `backup_postgres.sh` butuh `setup-prod.sh` |
| RR05 | Backup memiliki salinan off-site | **Belum diverifikasi** | Belum dikonfigurasi salinan ke luar server |
| RR06 | Restore drill berhasil | **Terverifikasi (DEV/Isolated)** | Uji restore `pos_pre_phase35.dump` (7s, `0` orphan) & `pos_pre_sec3.dump` (`pos_sec3_migtest`) |
| RR07 | RPO/RTO disetujui pemilik bisnis | **Belum diverifikasi** | Menunggu persetujuan target bisnis |
| RR08 | SSE reconnect/resync diuji | **Terverifikasi (Code + Unit)** | `RESYNC` di `useRealtime.ts`, `ws.rs`, `App.tsx`, `POSPage.tsx`; `tsc` & `19/19` Vitest PASS |
| RR09 | Printer retry/failover dan duplicate handling diuji | **Terverifikasi (Unit + Sandbox `d.conf`)** | `test_parse_and_render_dconf_roundtrip`, `sync-dconf` (`200`, `403`, `400`), worker terpisah `P9`; cetak LAN fisik menunggu perangkat |
| RR10 | SMTP outbox retry diuji | **Terverifikasi (Unit)** | `services::email::tests` (`5/5` PASS) & `GET /api/v1/settings/smtp` (`200`); kirim SMTP live belum |
| RR11 | GOWA outbox/webhook recovery diuji | **Terverifikasi (Sandbox Non-Invasive)** | HMAC webhook `401` invalid, Basic Auth `401`, UI QR pairing (`200`); pairing live & ack nyata belum |
| RR12 | Idempotency transaksi/pembayaran diuji | **Terverifikasi (DEV/SEC-1)** | `10x` concurrent CASH (`unique_pids=1`), `5x` DINE_IN table lock (`409`), `PAY-002` replay |
| RR13 | Client/backend compatibility matrix tersedia | **Terverifikasi sebagian** | `/health` mengembalikan `version`; `REVERSIDE_POS_KNOWLEDGE_GRAPH_REPORT.md` tersedia |
| RR14 | Tauri updater signature dan recovery diuji | **Terverifikasi sebagian** | `latest.json` space-to-dot fix (`P10`) & `UpdateBanner.test.tsx` (`3/3` PASS); download Release live belum |
| RR15 | Disk/inode alert diuji | **Belum diverifikasi** | Baru ada `scripts/soak_monitor.sh` manual |
| RR16 | Host disaster recovery diuji | **Belum diverifikasi** | Belum dilakukan simulasi rebuild host penuh |
| RR17 | Runbook dan akses darurat tersedia bagi operator | **Terverifikasi** | `docs/REVERSIDE_POS_SYSTEM_FAILURE_RECOVERY_MATRIX.md` & `docs/Reverside-POS-Ubuntu-Server-Client.md` |
| RR18 | Kontak eskalasi dan incident owner ditetapkan | **Belum diverifikasi** | Menunggu penetapan PIC operasional toko |

---

# 14. Kriteria Penutupan Insiden

Insiden hanya boleh ditutup apabila:

- Penyebab atau kondisi pemicu telah dipahami, atau risiko residual dinyatakan secara eksplisit.
- Layanan utama telah pulih dan stabil.
- Integritas transaksi dan database telah diverifikasi.
- Status pembayaran eksternal telah direkonsiliasi bila terdampak.
- Outbox dan print queue telah ditinjau.
- Tidak ada retry/duplikasi yang belum terselesaikan.
- Monitoring kembali normal.
- Bukti pemulihan tersimpan.
- Tindak lanjut memiliki owner dan target penyelesaian.
- Pihak operasional terkait menerima status akhir.

## 15. Riwayat Perubahan

| Versi | Tanggal | Perubahan | Status |
|---|---|---|---|
| 0.1 | 2026-12-26 | Draft awal Failure & Recovery Matrix untuk Ubuntu Server, Windows/Tauri Client, PostgreSQL, SSE, printer LAN, SMTP, GOWA, updater, dan disaster recovery | Draft — perlu validasi |

---

## Catatan Validasi Sebelum Produksi

Dokumen ini disusun dari arsitektur dan detail yang telah dijelaskan dalam percakapan/dokumentasi ringkas. Sebelum dipakai sebagai runbook produksi, lakukan validasi terhadap:

- `docker-compose.yml` / `compose.yaml` dan nama service aktual.
- `main.rs`, konfigurasi backend, serta implementasi worker/outbox.
- Endpoint `/health`, `/ready`, dan `/api/v1/events/stream`.
- Schema PostgreSQL, migration, dan implementasi idempotency.
- Implementasi `printing.rs`, status print job, dan `config/d.conf`.
- `useRealtime.ts`, `api.ts`, dan kontrak DTO/SSE.
- `tauri.conf.json` dan `.github/workflows/build-windows.yml`.
- Jadwal, format, lokasi, retensi, enkripsi, serta hasil restore backup.
- Prosedur operasional SMTP dan GOWA.

**Status akhir dokumen: DRAFT.** Jangan menganggap suatu prosedur telah teruji sampai pengujian dilakukan, hasilnya dicatat, dan pihak yang bertanggung jawab menyetujuinya.
