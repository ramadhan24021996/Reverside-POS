# GOWA Phase 2 --- Production Hardening Plan

## POS Cafe & Resto ↔ GOWA v10.7.0

**Dokumen:** `GOWA_PHASE2_HARDENING_PLAN.md`\
**Tanggal baseline:** 20 Desember 2026\
**Proyek:** POS Cafe & Resto\
**Working directory:** `/home/rama/Documents/POS`\
**Status baseline:** Phase 1 Complete --- Sandbox Verified\
**Status target:** Phase 2 Hardening --- Pending Execution\
**Lingkungan:** SANDBOX terlebih dahulu; Production tetap terkunci
sampai seluruh release gate disetujui.

------------------------------------------------------------------------

## 1. Tujuan Dokumen

Dokumen ini menjadi rencana kerja teknis dan acceptance criteria untuk
menyelesaikan hardening GOWA ↔ POS setelah Phase 1 berhasil di-deploy
dan diverifikasi di SANDBOX.

Tujuan Phase 2:

1.  Menutup temuan teknis P2/P3 yang tersisa.
2.  Memastikan identitas perangkat dan outlet tetap konsisten.
3.  Memastikan status receipt/ACK tidak mengalami regresi.
4.  Memastikan konfigurasi divalidasi sebelum digunakan.
5.  Memastikan worker berhenti dengan aman ketika proses menerima
    SIGTERM.
6.  Memperkuat keamanan container dan eksposur jaringan.
7.  Menyiapkan dasar yang dapat diaudit untuk WhatsApp Live E2E dan POS
    Transaction E2E.

Dokumen ini **bukan persetujuan Production**. Seluruh perubahan harus
dikerjakan dan diverifikasi di SANDBOX terlebih dahulu.

## 2. Baseline dan Bukti Phase 1

Berdasarkan
`GOWA Phase 1 — Sandbox Deployment & Integration Verification Report`
tanggal 20 Desember 2026:

  Area                                 Status baseline
  ------------------------------------ -------------------------
  Backup backend dan database          PASS
  Deploy backend saja                  PASS
  Backend `/health` dan `/ready`       PASS
  M-01 production fail-closed probes   PASS
  M-02 environment parity              PASS
  M-03 negative webhook matrix         PASS (10/10)
  Isolated integration tests           PASS (15/15 + recovery)
  Dua outlet / device identity         PASS
  Replay protection                    PASS
  ACK monotonicity                     PASS
  Retry / dead-letter                  PASS
  Stale-lock recovery                  PASS
  Database aktif sebelum/sesudah       Identik
  WhatsApp pairing dan live ACK        BLOCKED / belum diuji
  Transaksi POS sampai WhatsApp        BLOCKED / belum diuji
  P2/P3 hardening                      PENDING

Image Phase 1 yang dilaporkan aktif: `pos-backend:latest`, digest prefix
`sha256:b8394e4e621ac743...`.

**Aturan baseline:** jangan mengasumsikan image, container, atau
konfigurasi masih sama saat pekerjaan Phase 2 dimulai. Ambil ulang
status aktual sebelum perubahan.

## 3. Prinsip Wajib dan Batasan Perubahan

### 3.1 Prinsip engineering

-   Evidence First: setiap klaim PASS harus didukung output test, log,
    atau query yang relevan.
-   Never Guess: jangan menebak nama fungsi, schema, env, atau perilaku
    runtime; inspeksi source aktual terlebih dahulu.
-   Fail Closed: konfigurasi keamanan yang wajib tetapi kosong/lemah
    harus menyebabkan startup gagal secara aman.
-   Rollback First: buat backup sebelum perubahan yang dapat memengaruhi
    runtime atau data.
-   Safety Before Optimization: jangan mengorbankan keamanan atau
    integritas transaksi demi kemudahan.
-   Human Overrides AI: keputusan aktivasi Production tetap memerlukan
    persetujuan operator.

### 3.2 Batasan yang tidak boleh dilanggar

1.  Jangan menghapus atau mengganti fitur, menu, business logic, REST
    API, WebSocket, NATS, schema, environment variable, maupun nama
    Docker service tanpa justifikasi dan persetujuan.
2.  Jangan melakukan destructive refactor.
3.  Jangan menjalankan `docker compose down -v`, `docker system prune`,
    `--remove-orphans`, reset database, atau rollback migration.
4.  Jangan menghapus volume PostgreSQL atau data transaksi.
5.  Jangan menampilkan isi secret `.env.gowa`, token, password, HMAC
    key, atau kredensial lain ke log, laporan, maupun chat.
6.  Jangan melakukan pairing nomor WhatsApp, mengirim pesan nyata, atau
    menghubungi pelanggan selama Phase 2 tanpa persetujuan operator
    terpisah.
7.  Jangan menggunakan mock/stub/dummy/hardcoded/simulated data untuk
    menyatakan fitur Production Ready.
8.  Test fixture terisolasi hanya boleh dipakai untuk unit/integration
    test yang jelas diberi label dan tidak boleh dianggap bukti live
    production integration.
9.  Jangan mengubah konfigurasi Production pada host SANDBOX sebagai
    jalan pintas.
10. Jangan menjalankan perubahan database yang tidak tercakup dalam
    migration plan dan backup.

### 3.3 Lingkungan dan lokasi kerja

``` text
POS project:
  /home/rama/Documents/POS

GOWA source:
  /home/rama/Documents/GOWA/go-whatsapp-web-multidevice-main

GOWA sandbox env:
  /home/rama/Documents/POS/.env.gowa

POS Compose:
  /home/rama/Documents/POS/docker-compose.yml

GOWA sandbox Compose:
  /home/rama/Documents/POS/docker-compose.gowa.sandbox.yml
```

Jalankan perintah Compose POS dari `/home/rama/Documents/POS`.

Jangan mencetak isi `.env.gowa`. Untuk pemeriksaan secret, tampilkan
hanya status cocok/tidak cocok, panjang yang diizinkan, atau boolean
keberadaan.

## 4. Phase 2 Scope dan Prioritas

  -----------------------------------------------------------------------------------
  ID                Prioritas         Pekerjaan               Status awal
  ----------------- ----------------- ----------------------- -----------------------
  H-01              P1                GOWA-014: ChatJID       PENDING
                                      mismatch pasca-eviction 

  H-02              P1                GOWA-015: empty         PENDING
                                      MessageIDs              

  H-03              P1                Mencegah regresi status PENDING
                                      `played` → `read`       

  H-04              P1                Validasi `device_id`    PENDING
                                      dan                     
                                      `low_stock_recipient`   
                                      di `update_config`      

  H-05              P1                Gunakan konfigurasi     PENDING
                                      `gowa_max_attempts`     
                                      dari Config di          
                                      `pos_hub.rs` dan        
                                      `inventory.rs`          

  H-06              P1                Graceful shutdown:      PENDING
                                      SIGTERM dan worker      
                                      JoinHandle              

  H-07              P1                Container hardening     PENDING

  H-08              P1                Review eksposur port    PENDING
                                      PostgreSQL              

  H-09              P2                Regression test dan     PENDING
                                      dokumentasi kontrak     

  H-10              P2                Persiapan WhatsApp Live BLOCKED --- perlu
                                      E2E                     persetujuan/perangkat

  H-11              P2                Persiapan POS           PENDING --- live GOWA
                                      Transaction E2E         belum diuji
  -----------------------------------------------------------------------------------

Prioritas P1 di atas adalah urutan pengerjaan yang direkomendasikan,
bukan klaim bahwa semua temuan memiliki tingkat risiko yang sama.
Lakukan triage ulang setelah inspeksi source.

------------------------------------------------------------------------

## 5. Rencana Detail dan Acceptance Criteria

### H-01 --- GOWA-014: ChatJID Mismatch setelah Eviction

**Tujuan:** memastikan proses pengiriman atau pemrosesan pesan tidak
menggunakan ChatJID yang salah setelah cache/session/device entry
mengalami eviction atau dibangun ulang.

**Langkah inspeksi:**

1.  Cari implementasi cache/session/device lookup yang terkait ChatJID.
2.  Telusuri jalur eviction, reconnect, device replacement, dan retry.
3.  Periksa apakah ChatJID berasal dari identitas device/outlet yang
    telah diverifikasi atau dari cache lama.
4.  Periksa sinkronisasi antara in-memory state dan data persisten.
5.  Pastikan fallback tidak memilih identitas device lain secara ambigu.

**Persyaratan implementasi:**

-   ChatJID harus terikat pada identitas device/outlet yang tervalidasi.
-   Cache miss/eviction tidak boleh menyebabkan fallback ke ChatJID
    milik device lain.
-   Jika identitas tidak dapat dipastikan, proses harus gagal secara
    aman dan tercatat tanpa membocorkan PII/secret.
-   Jangan mengubah kontrak API atau schema tanpa kebutuhan yang
    dibuktikan.

**Test minimum:**

-   ChatJID cocok sebelum eviction.
-   Eviction lalu lookup ulang menghasilkan identitas yang sama.
-   Device A tidak pernah menggunakan ChatJID Device B.
-   Cache miss dengan data persisten tersedia.
-   Cache miss dengan data persisten tidak tersedia.
-   Reconnect bersamaan dengan eviction.
-   Retry setelah lookup gagal.

**Acceptance criteria:**

-   [ ] Tidak ada cross-device/cross-outlet ChatJID.
-   [ ] Ambiguous identity ditolak secara fail-closed.
-   [ ] Audit/log tidak mencatat secret atau isi pesan sensitif.
-   [ ] Semua test baru lulus.
-   [ ] Regression test yang relevan tetap lulus.

### H-02 --- GOWA-015: Empty MessageIDs

**Tujuan:** mencegah receipt/ACK atau operasi pesan diproses tanpa
identitas message yang valid.

**Langkah inspeksi:**

1.  Temukan seluruh jalur pembentukan dan penerimaan `MessageIDs`.
2.  Identifikasi apakah slice kosong, elemen kosong, atau whitespace
    dapat lolos.
3.  Telusuri efeknya pada ACK, retry, deduplication, receipt update, dan
    persistence.
4.  Periksa perilaku upstream GOWA agar validasi tidak merusak kontrak
    event yang sah.

**Persyaratan implementasi:**

-   Tolak input kosong atau tidak valid sesuai kontrak event.
-   Jangan membuat ID sintetis untuk menyamarkan MessageID yang hilang.
-   Jangan mengaitkan ACK tanpa MessageID ke pesan lain.
-   Error harus dapat ditelusuri melalui audit metadata yang aman.

**Test minimum:**

-   `MessageIDs` nil.
-   `MessageIDs` empty slice.
-   Satu elemen empty string.
-   Satu elemen whitespace.
-   Daftar dengan satu ID valid.
-   Daftar dengan kombinasi valid dan invalid.
-   ACK tanpa ID untuk device yang benar.
-   ACK dengan ID yang tidak dimiliki outlet/device pengirim.

**Acceptance criteria:**

-   [ ] Input tanpa MessageID valid ditolak atau diabaikan sesuai
    kontrak yang terdokumentasi.
-   [ ] Tidak ada update status pesan yang salah.
-   [ ] Tidak ada cross-outlet ACK.
-   [ ] Tidak ada ID dummy/hardcoded.
-   [ ] Semua test baru dan regression test lulus.

### H-03 --- Receipt Status Monotonicity: `played` → `read`

**Tujuan:** mencegah status receipt yang lebih rendah menimpa status
yang lebih tinggi.

**Langkah inspeksi:**

1.  Temukan enum/status receipt yang didukung.
2.  Petakan urutan status resmi berdasarkan kontrak upstream dan
    implementasi saat ini.
3.  Telusuri seluruh handler ACK dan query update database.
4.  Identifikasi apakah update menggunakan urutan status, conditional
    update, atau overwrite biasa.

**Persyaratan implementasi:**

-   Definisikan urutan status secara eksplisit berdasarkan kontrak yang
    benar.
-   Status yang lebih rendah tidak boleh menimpa status yang lebih
    tinggi.
-   Event duplikat harus idempotent.
-   Timestamp status yang lebih tinggi tidak boleh dihapus oleh event
    terlambat.
-   Jangan mengasumsikan `played` setara dengan `read`; verifikasi
    semantik upstream terlebih dahulu.

**Test minimum:**

-   `delivered` lalu `read`.
-   `read` lalu `delivered` terlambat.
-   `played` lalu `read`.
-   `read` lalu `played` terlambat.
-   Event status sama berulang.
-   Event datang tidak berurutan.
-   ACK untuk message/outlet yang tidak cocok.

**Acceptance criteria:**

-   [ ] Tidak ada status regression.
-   [ ] Timestamp status tertinggi tetap konsisten.
-   [ ] Perilaku setiap status terdokumentasi.
-   [ ] Test membuktikan event terlambat tidak menurunkan status.
-   [ ] Query database tidak mengubah record milik outlet lain.

### H-04 --- Validasi `device_id` dan `low_stock_recipient` di `update_config`

**Tujuan:** memastikan konfigurasi integrasi yang disimpan melalui jalur
update memiliki validasi yang setara dengan validasi saat startup dan
saat webhook diproses.

**Langkah inspeksi:**

1.  Temukan route, handler, service, dan model untuk `update_config`.
2.  Petakan field yang dapat diubah dan validasi yang sudah tersedia.
3.  Bandingkan aturan `device_id` dengan `validate_device_id` yang
    digunakan oleh webhook.
4.  Periksa format penerima `low_stock_recipient` sesuai kontrak GOWA
    yang benar.
5.  Periksa authorization/RBAC dan audit trail untuk perubahan
    konfigurasi.

**Persyaratan implementasi:**

-   Terapkan satu aturan validasi kanonis untuk `device_id`; hindari
    implementasi aturan yang berbeda di beberapa tempat.
-   Tolak traversal, slash, whitespace yang tidak diizinkan, string
    kosong, dan panjang di luar batas kontrak.
-   Validasi `low_stock_recipient` berdasarkan format resmi yang
    didukung GOWA; jangan menebak format JID/nomor.
-   Validasi dilakukan di server, bukan hanya frontend.
-   Perubahan konfigurasi harus melewati authorization dan audit yang
    sesuai.
-   Secret tidak boleh dikembalikan dalam response konfigurasi.

**Test minimum:**

-   Device ID valid.
-   Device ID kosong.
-   Device ID terlalu panjang.
-   Device ID dengan slash/traversal.
-   Device ID dengan whitespace/karakter ilegal.
-   Recipient valid sesuai kontrak.
-   Recipient kosong bila wajib.
-   Recipient malformed.
-   User tanpa izin mengubah konfigurasi.
-   Response update tidak memuat secret.

**Acceptance criteria:**

-   [ ] Input invalid ditolak dengan error yang konsisten.
-   [ ] Validasi frontend tidak menjadi satu-satunya kontrol.
-   [ ] RBAC tetap berlaku.
-   [ ] Tidak ada secret di response/log.
-   [ ] Test valid dan invalid lulus.

### H-05 --- Konsistensi `gowa_max_attempts`

**Tujuan:** memastikan semua worker memakai satu sumber konfigurasi
retry.

**Lokasi yang dilaporkan perlu diperiksa:**

-   `pos_hub.rs`
-   `inventory.rs`
-   konfigurasi `Config` dan pemuatan environment terkait.

**Langkah inspeksi:**

1.  Cari semua pemakaian `gowa_max_attempts`.
2.  Identifikasi literal/default yang mungkin tersebar.
3.  Pastikan parsing, default, batas minimum/maksimum, dan validasi
    konfigurasi terpusat.
4.  Telusuri apakah worker membaca nilai konfigurasi saat startup atau
    setiap eksekusi.
5.  Pastikan retry count dan dead-letter memakai definisi yang sama.

**Persyaratan implementasi:**

-   `Config` menjadi sumber konfigurasi kanonis.
-   Jangan menambahkan angka hardcoded yang berbeda pada masing-masing
    worker.
-   Default harus terdokumentasi dan kompatibel dengan perilaku yang
    disetujui.
-   Nilai invalid harus ditolak atau dinormalisasi hanya jika kebijakan
    tersebut eksplisit.
-   Jangan mengubah retry/backoff existing tanpa test dan justifikasi.

**Test minimum:**

-   Default konfigurasi.
-   Nilai valid khusus.
-   Nilai nol/negatif jika tipe memungkinkan.
-   Nilai di atas batas.
-   Konsistensi nilai antara worker POS Hub dan Inventory.
-   Dead-letter terjadi pada batas attempt yang dikonfigurasi.

**Acceptance criteria:**

-   [ ] Semua worker memakai konfigurasi kanonis.
-   [ ] Tidak ada duplikasi konstanta retry yang bertentangan.
-   [ ] Batas attempt terbukti konsisten.
-   [ ] Existing retry/backoff behavior tidak mengalami regresi.

### H-06 --- Graceful Shutdown: SIGTERM dan Worker JoinHandle

**Tujuan:** memastikan backend berhenti dengan tertib dan tidak
meninggalkan pekerjaan dalam keadaan tidak konsisten saat container
dihentikan atau direstart.

**Langkah inspeksi:**

1.  Periksa `main.rs` dan seluruh worker yang dibuat saat startup.
2.  Inventarisasi task/thread dan `JoinHandle`.
3.  Periksa cancellation token/channel yang sudah digunakan.
4.  Periksa urutan shutdown HTTP server, worker, koneksi database, dan
    resource lain.
5.  Periksa Docker `stop_grace_period` dan signal yang dikirim.

**Persyaratan implementasi:**

-   Tangani SIGTERM dan SIGINT sesuai platform.
-   Hentikan penerimaan pekerjaan baru sebelum menutup resource.
-   Beri kesempatan pekerjaan aktif menyelesaikan operasi aman dalam
    batas waktu.
-   Await seluruh worker `JoinHandle` yang dikelola.
-   Jika timeout tercapai, lakukan cancellation yang aman dan catat
    hasilnya.
-   Jangan menganggap task selesai hanya karena handle dibuang.
-   Pastikan operasi outbox/inbox tetap dapat dipulihkan setelah
    restart.
-   Jangan mengubah semantik transaksi atau menghapus pekerjaan pending.

**Test minimum:**

-   SIGTERM saat idle.
-   SIGTERM saat worker sedang memproses outbox.
-   SIGTERM saat worker sedang memproses inbox.
-   Shutdown saat GOWA tidak tersedia.
-   Shutdown ketika database lambat/tidak tersedia.
-   Timeout shutdown.
-   Restart setelah graceful shutdown.
-   Verifikasi tidak ada record yang hilang atau diproses ganda secara
    tidak idempotent.

**Acceptance criteria:**

-   [ ] Proses menerima SIGTERM dan menjalankan shutdown path.
-   [ ] Worker yang dikelola ditunggu atau dibatalkan dengan mekanisme
    eksplisit.
-   [ ] Tidak ada deadlock shutdown.
-   [ ] Pekerjaan yang belum selesai dapat dipulihkan.
-   [ ] Log shutdown menunjukkan hasil yang dapat diaudit.
-   [ ] Restart dan recovery test lulus.

### H-07 --- Container Hardening

**Tujuan:** mengurangi privilege container backend dan memperkecil
dampak jika proses terkompromi.

**Kontrol yang harus dinilai:**

-   `cap_drop: [ALL]` atau daftar capability minimum yang benar-benar
    diperlukan.
-   `security_opt: [no-new-privileges:true]`.
-   `pids_limit` dengan nilai yang ditentukan dari pengamatan kebutuhan
    runtime.
-   `read_only: true` hanya jika aplikasi dan seluruh kebutuhan runtime
    mendukungnya.
-   Filesystem writable dibatasi melalui tmpfs atau volume yang memang
    dibutuhkan.
-   Jalankan sebagai non-root jika image dan volume permissions
    mendukung.
-   Hindari `privileged: true`.
-   Hindari mount Docker socket ke backend.
-   Pertahankan healthcheck.
-   Pertahankan restart policy dan batas resource yang sesuai kapasitas
    host.

**Langkah inspeksi:**

1.  Baca Dockerfile dan Compose final hasil render.
2.  Inventarisasi filesystem write path, temporary directory,
    certificate, log, dan kebutuhan runtime.
3.  Periksa port binding dan network attachment.
4.  Terapkan kontrol satu per satu di SANDBOX.
5.  Jalankan health, readiness, POS API, webhook, worker, dan restart
    tests setelah setiap perubahan.

**Acceptance criteria:**

-   [ ] Backend berjalan tanpa privilege yang tidak diperlukan.
-   [ ] `no-new-privileges` aktif.
-   [ ] Capability minimum telah ditentukan dan diuji.
-   [ ] `pids_limit` tidak menyebabkan worker gagal.
-   [ ] Filesystem read-only hanya diterapkan bila seluruh write path
    telah diverifikasi.
-   [ ] Health/readiness dan fungsi bisnis tetap berjalan.
-   [ ] Tidak ada perubahan nama service, network, volume, atau kontrak
    API yang tidak disetujui.

### H-08 --- Review Eksposur Port PostgreSQL

**Tujuan:** memastikan PostgreSQL tidak dipublikasikan ke host/jaringan
jika tidak dibutuhkan oleh workflow operasional.

**Langkah inspeksi:**

1.  Periksa `ports`, `expose`, network, dan kebutuhan akses host.
2.  Pastikan backend dapat mencapai PostgreSQL melalui network internal.
3.  Identifikasi kebutuhan pgAdmin, backup, monitoring, dan
    administrasi.
4.  Jika port host tidak diperlukan, hapus publikasi port pada Compose
    SANDBOX terlebih dahulu.
5.  Jangan menghapus service PostgreSQL atau volume.
6.  Jangan memutus akses administrasi yang memang diperlukan tanpa
    menyediakan jalur aman yang disetujui.

**Acceptance criteria:**

-   [ ] Backend tetap dapat terhubung ke PostgreSQL.
-   [ ] PostgreSQL tidak dapat diakses dari interface host yang tidak
    diperlukan.
-   [ ] Backup/restore dan administrasi tetap memiliki jalur aman.
-   [ ] Tidak ada kehilangan data atau perubahan schema.
-   [ ] Tidak ada publikasi port yang tidak memiliki alasan operasional.

### H-09 --- Regression Test dan Dokumentasi

Setelah H-01 sampai H-08:

1.  Jalankan Rust unit test yang relevan.
2.  Jalankan Go test package yang relevan.
3.  Jalankan seluruh test suite yang tersedia.
4.  Jalankan Compose config validation.
5.  Jalankan integration test dua outlet.
6.  Jalankan replay, ACK, retry, dead-letter, dan stale-lock recovery
    test.
7.  Jalankan health/readiness check.
8.  Bandingkan database baseline sebelum/sesudah.
9.  Dokumentasikan test yang tidak dapat dijalankan dan alasannya.

**Acceptance criteria:**

-   [ ] Tidak ada test regression.
-   [ ] Semua test baru memiliki hasil yang dapat direproduksi.
-   [ ] Tidak ada test yang dinyatakan PASS tanpa output bukti.
-   [ ] Database aktif tidak berubah di luar transaksi test yang memang
    direncanakan.
-   [ ] Laporan Phase 2 mencantumkan commit, image digest, konfigurasi
    non-secret, hasil test, dan sisa risiko.

------------------------------------------------------------------------

## 6. Strategi Backup dan Rollback

### 6.1 Sebelum setiap perubahan deployment

1.  Catat Git commit dan working tree status.
2.  Catat image ID/digest backend yang sedang berjalan.
3.  Simpan binary backend aktif dan file konfigurasi/migration yang
    relevan.
4.  Buat PostgreSQL custom-format dump.
5.  Verifikasi exit code dan ukuran dump.
6.  Verifikasi dump dapat dibaca oleh `pg_restore -l`.
7.  Pastikan backup disimpan di direktori dengan permission terbatas.
8.  Jangan menaruh secret di backup laporan atau output terminal.

Contoh direktori backup:

``` bash
mkdir -p /home/rama/backups/pos-phase2
chmod 700 /home/rama/backups/pos-phase2
```

Contoh backup database (sesuaikan user/database berdasarkan konfigurasi
aktual yang telah diverifikasi):

``` bash
set -o pipefail
docker exec pos-postgres pg_dump -U pos_user -d pos_cafe_resto -Fc \
  > /home/rama/backups/pos-phase2/pos_pre_phase2.dump
rc=$?
echo "pg_dump_exit=$rc"
test "$rc" -eq 0 && test -s /home/rama/backups/pos-phase2/pos_pre_phase2.dump \
  && echo "BACKUP_OK"
```

Jangan lanjut jika exit code bukan `0`, file kosong, atau dump tidak
dapat dibaca.

### 6.2 Rollback

Rollback harus menggunakan artefak yang benar-benar tersedia dan telah
diverifikasi. Jangan mengasumsikan tag image lama masih ada.

-   Jika rollback aplikasi diperlukan, gunakan binary/image backup yang
    sudah diverifikasi.
-   Jika rollback database diperlukan, lakukan hanya dengan persetujuan
    operator dan prosedur restore yang telah direview.
-   Jangan melakukan restore database secara otomatis sebagai bagian
    dari rollback aplikasi.
-   Jangan pernah menghapus volume database untuk mempercepat rollback.
-   Catat waktu, alasan, operator, image yang dipulihkan, dan hasil
    health check.

------------------------------------------------------------------------

## 7. Urutan Eksekusi yang Disarankan

  ------------------------------------------------------------------------
                 Urutan ID               Aktivitas        Output wajib
  --------------------- ---------------- ---------------- ----------------
                      1 PRE-01           Read-only audit  Baseline Phase 2
                                         source, Git,     
                                         container,       
                                         Compose, config  

                      2 PRE-02           Backup           Backup verified
                                         source/binary    
                                         dan database     

                      3 H-01             GOWA-014 ChatJID Code + tests
                                         mismatch         

                      4 H-02             GOWA-015 empty   Code + tests
                                         MessageIDs       

                      5 H-03             Receipt          Code + tests
                                         monotonicity     

                      6 H-04             update_config    Code + tests
                                         validation       

                      7 H-05             Central retry    Code + tests
                                         configuration    

                      8 H-06             Graceful         Code + shutdown
                                         shutdown         tests

                      9 H-07             Container        Compose/image
                                         hardening        verification

                     10 H-08             PostgreSQL port  Network
                                         exposure         verification

                     11 H-09             Full regression  Test report
                                         and integration  
                                         suite            

                     12 DEPLOY-SBX       Deploy           Runtime
                                         backend-only ke  verification
                                         SANDBOX          

                     13 REVIEW           Phase 2          Signed-off
                                         readiness review report
  ------------------------------------------------------------------------

Setiap pekerjaan harus berupa perubahan kecil yang dapat direview.
Jangan menggabungkan refactor besar yang tidak berkaitan dengan temuan.

## 8. Aturan Deployment SANDBOX

Sebelum deploy:

-   [ ] Backup source/binary tersedia.
-   [ ] Backup database valid.
-   [ ] Git diff sudah direview.
-   [ ] Compose config valid.
-   [ ] Tidak ada secret yang tercetak.
-   [ ] Test suite lulus.
-   [ ] Rollback artefact tersedia.
-   [ ] Operator menyetujui deployment SANDBOX.

Jalankan dari direktori POS dan targetkan backend saja:

``` bash
cd /home/rama/Documents/POS

docker compose \
  -f docker-compose.yml \
  up -d --no-deps --build backend
```

Jangan menjalankan `docker compose down`, `down -v`, `--remove-orphans`,
atau deployment seluruh stack tanpa kebutuhan dan persetujuan
tersendiri.

Setelah deploy, verifikasi:

``` bash
docker inspect pos-backend \
  --format 'Status={{.State.Status}} Health={{.State.Health.Status}} Restarts={{.RestartCount}} Image={{.Image}}'
```

``` bash
docker logs pos-backend --since 3m | tail -n 80
```

Periksa endpoint dari network yang benar:

``` bash
docker run --rm --network pos_gowa_internal \
  curlimages/curl:latest -fsS --max-time 5 \
  http://pos-backend:8080/health
```

``` bash
docker run --rm --network pos_gowa_internal \
  curlimages/curl:latest -fsS --max-time 5 \
  http://pos-backend:8080/ready
```

Pastikan PostgreSQL, frontend, dan GOWA tidak ikut direstart tanpa
alasan yang disetujui.

------------------------------------------------------------------------

## 9. WhatsApp Live E2E --- Gate Terpisah

Tahap ini **tidak boleh dilakukan otomatis** sebagai bagian dari
hardening.

Prasyarat:

-   [ ] H-01 sampai H-09 selesai.
-   [ ] Nomor WhatsApp khusus test telah disediakan.
-   [ ] Operator menyetujui pairing.
-   [ ] Device slot `pos-sandbox-1` telah dipastikan milik lingkungan
    sandbox.
-   [ ] Tujuan penerima pesan test telah disetujui.
-   [ ] Tidak ada nomor pelanggan yang digunakan.
-   [ ] Rencana cleanup/unpair dan recovery disetujui.

Skenario live:

1.  Pairing nomor test ke `pos-sandbox-1`.
2.  Verifikasi device registration dan `device_jid`.
3.  Kirim tepat satu pesan uji yang telah disetujui.
4.  Simpan `message_id` dan correlation ID tanpa menyimpan isi pesan
    sensitif.
5.  Verifikasi webhook ACK asli.
6.  Verifikasi status `delivered` dan `read` jika platform mengirim
    keduanya.
7.  Restart GOWA sandbox dengan persetujuan operator.
8.  Verifikasi reconnect dan konsistensi device identity.
9.  Pastikan tidak ada pesan tambahan yang terkirim akibat retry.

**Acceptance criteria:**

-   [ ] Pairing berhasil.
-   [ ] Device identity terikat ke outlet yang benar.
-   [ ] Satu pesan uji terkirim sesuai izin.
-   [ ] ACK berasal dari event aktual, bukan fixture.
-   [ ] Tidak ada duplikasi pesan.
-   [ ] Reconnect tidak mengubah identitas outlet/device.
-   [ ] Hasil dan bukti disimpan dalam laporan.

Jika nomor test atau persetujuan belum tersedia, status tetap `BLOCKED`,
bukan PASS.

------------------------------------------------------------------------

## 10. POS Transaction E2E --- Gate Terpisah

Skenario bisnis harus dijalankan di SANDBOX dengan data uji yang jelas
ditandai dan tidak memengaruhi transaksi produksi.

Alur target:

``` text
Cashier
  |
  v
ORDER_CREATED
  |
  v
ORDER_READY
  |
  v
PAYMENT_SUCCESS
  |
  v
RECEIPT_ISSUED
  |
  v
Outbox
  |
  v
GOWA
  |
  v
WhatsApp test recipient
  |
  v
Webhook ACK
  |
  v
DELIVERED / READ
```

Skenario tambahan:

-   `LOW_STOCK` sesuai konfigurasi penerima yang sah.
-   GOWA tidak tersedia ketika event dibuat.
-   GOWA pulih setelah retry/dead-letter sesuai kebijakan.
-   Pesan tidak terkirim ke outlet yang salah.
-   Tidak ada pesan duplikat untuk event yang sama.
-   Tidak ada status pembayaran yang berubah karena kegagalan
    notifikasi.
-   Notifikasi yang gagal tidak membatalkan transaksi kasir yang sudah
    commit, kecuali business contract secara eksplisit menyatakan
    sebaliknya.

**Acceptance criteria:**

-   [ ] Transaksi POS tetap konsisten.
-   [ ] Outbox mencatat status yang benar.
-   [ ] Pesan diteruskan hanya ke device/outlet yang tepat.
-   [ ] ACK mengacu pada message yang benar.
-   [ ] Retry tidak menyebabkan duplikasi yang tidak diinginkan.
-   [ ] Kegagalan GOWA tidak merusak transaksi POS.
-   [ ] Seluruh hasil memiliki correlation ID dan bukti audit.

------------------------------------------------------------------------

## 11. Production Readiness Gates

Production hanya dapat dipertimbangkan setelah semua gate berikut
berstatus PASS.

  -----------------------------------------------------------------------
  Gate                    Nama                    Kriteria
  ----------------------- ----------------------- -----------------------
  G1                      Code Readiness          H-01 sampai H-06
                                                  selesai, test lulus,
                                                  review kode selesai

  G2                      Infrastructure          H-07/H-08 selesai,
                          Readiness               secret dan network
                                                  diverifikasi

  G3                      Sandbox Deployment      Image Phase 2 aktif,
                                                  health/readiness sehat,
                                                  rollback tersedia

  G4                      WhatsApp Live E2E       Pairing, satu pesan
                                                  uji, ACK aktual,
                                                  reconnect lulus

  G5                      POS Transaction E2E     Alur transaksi dan
                                                  notifikasi berhasil

  G6                      Recovery Readiness      Retry, dead-letter,
                                                  shutdown, restart,
                                                  rollback tervalidasi

  G7                      Security Review         Temuan kritis/tinggi
                                                  ditutup atau memiliki
                                                  risk acceptance
                                                  tertulis

  G8                      Operator Approval       Persetujuan eksplisit
                                                  untuk Production
                                                  deployment
  -----------------------------------------------------------------------

**Aturan:** satu gate BLOCKED atau FAIL berarti Production belum boleh
diaktifkan.

## 12. Checklist Go / No-Go Production

### GO hanya jika:

-   [ ] Semua release gate G1--G8 PASS.
-   [ ] Tidak ada temuan Critical/High yang belum ditangani tanpa risk
    acceptance resmi.
-   [ ] Backup database dan artefak aplikasi telah diverifikasi.
-   [ ] Secret Production baru, kuat, dan tidak digunakan ulang dari
    sandbox.
-   [ ] `APP_ENV=production`.
-   [ ] `ENABLE_DEV_SEED=false`.
-   [ ] `COOKIE_SECURE=true` jika deployment menggunakan HTTPS dan
    konfigurasi cookie mendukungnya.
-   [ ] GOWA endpoint dan webhook secret Production benar.
-   [ ] Tidak ada port/database exposure yang tidak diperlukan.
-   [ ] Monitoring dan alerting tersedia.
-   [ ] Runbook incident, rollback, dan recovery tersedia.
-   [ ] Operator menyetujui jendela deployment dan rencana komunikasi.

### NO-GO jika:

-   Ada test wajib yang gagal atau belum dijalankan.
-   WhatsApp Live E2E masih BLOCKED.
-   POS Transaction E2E belum terbukti.
-   Secret Production kosong, lemah, atau berasal dari sandbox.
-   Backup tidak valid.
-   Rollback belum diuji atau artefaknya tidak tersedia.
-   Database migration belum direview.
-   Ada perubahan yang belum direview pada business logic atau schema.
-   Operator belum memberikan persetujuan eksplisit.

------------------------------------------------------------------------

## 13. Format Laporan Setiap Task

Gunakan format berikut untuk setiap task:

``` text
Task ID:
Tanggal:
Operator:
Git commit sebelum:
Git commit sesudah:
File yang diperiksa:
File yang diubah:
Ringkasan perubahan:
Alasan perubahan:
Backup artefact:
Test yang dijalankan:
Expected result:
Actual result:
Database impact:
API/schema/env impact:
Security impact:
Rollback procedure:
Status: PASS / FAIL / BLOCKED
Evidence:
Known limitation:
Reviewer:
```

Jangan mencantumkan nilai secret, password, token, nomor pribadi, atau
isi pesan pelanggan dalam laporan.

## 14. Status Tracking

  ---------------------------------------------------------------------------
  ID                      Status                  Evidence / catatan
  ----------------------- ----------------------- ---------------------------
  PRE-01 Baseline audit   PENDING                 Ambil kondisi aktual saat
                                                  mulai

  PRE-02 Backup verified  PENDING                 Verifikasi artefak sebelum
                                                  perubahan

  H-01 GOWA-014           PENDING                 ChatJID mismatch
                                                  pasca-eviction

  H-02 GOWA-015           PENDING                 Empty MessageIDs

  H-03 Receipt            PENDING                 `played` / `read`
  monotonicity                                    

  H-04 Config validation  PENDING                 `device_id`,
                                                  `low_stock_recipient`

  H-05 Retry config       PENDING                 `gowa_max_attempts`

  H-06 Graceful shutdown  PENDING                 SIGTERM, JoinHandle,
                                                  recovery

  H-07 Container          PENDING                 Capabilities,
  hardening                                       no-new-privileges, pids

  H-08 PostgreSQL         PENDING                 Port binding dan network
  exposure                                        

  H-09 Regression suite   PENDING                 Full test evidence

  DEPLOY-SBX              PENDING                 Backend-only deployment

  G3 Sandbox verification PENDING                 Health/readiness dan
                                                  runtime

  G4 WhatsApp Live E2E    BLOCKED                 Menunggu nomor test dan
                                                  persetujuan

  G5 POS Transaction E2E  BLOCKED                 Menunggu GOWA live test

  G6 Recovery readiness   PENDING                 Shutdown/restart/rollback

  G7 Security review      PENDING                 Review akhir

  G8 Operator approval    BLOCKED                 Belum ada persetujuan
                                                  Production
  ---------------------------------------------------------------------------

Status pada tabel ini adalah template awal Phase 2. Perbarui hanya
berdasarkan bukti aktual.

## 15. Keputusan dan Status Akhir

Status resmi saat dokumen ini dibuat:

``` text
PHASE 1:
  COMPLETE
  SANDBOX DEPLOYED
  SANDBOX VERIFIED

PHASE 2:
  HARDENING PLANNED
  EXECUTION NOT YET VERIFIED

WHATSAPP LIVE E2E:
  BLOCKED — OPERATOR APPROVAL / TEST DEVICE REQUIRED

POS TRANSACTION E2E:
  BLOCKED — LIVE GOWA INTEGRATION REQUIRED

PRODUCTION:
  NOT APPROVED
```

**Keputusan:** lanjutkan Phase 2 Hardening di SANDBOX. Jangan
mengaktifkan Production, pairing WhatsApp, atau pengiriman pesan nyata
sebagai bagian otomatis dari dokumen ini. Setiap tindakan live
memerlukan persetujuan operator yang terpisah.

------------------------------------------------------------------------

## 16. Instruksi untuk Pelaksana / AI Coding Agent

Gunakan instruksi ini ketika menjalankan pekerjaan Phase 2:

1.  Mulai dengan read-only audit; jangan langsung mengedit.
2.  Baca source dan dokumentasi aktual sebelum menyimpulkan lokasi
    fungsi.
3.  Buat daftar file/fungsi yang relevan dan jelaskan rencana perubahan
    sebelum implementasi.
4.  Kerjakan satu task ID pada satu waktu.
5.  Pertahankan fitur POS, menu, business logic, REST/WebSocket
    contract, NATS subjects, schema, environment variable, dan Docker
    service names.
6.  Jangan membuat data mock/stub/hardcoded/dummy/simulation untuk
    menggantikan integrasi Production.
7.  Test fixture hanya untuk automated test terisolasi dan harus diberi
    label jelas.
8.  Jangan menampilkan secret atau PII.
9.  Buat backup sebelum perubahan yang berisiko.
10. Jangan melakukan destructive command atau migration rollback.
11. Jalankan test yang relevan dan laporkan output nyata.
12. Jika test membutuhkan perangkat/nomor/izin operator, tandai BLOCKED;
    jangan mengarang hasil.
13. Jangan melakukan pairing, mengirim WhatsApp, atau mengubah
    Production tanpa persetujuan eksplisit.
14. Setelah task selesai, laporkan file berubah, risiko, test, hasil,
    dan rollback.
15. Berhenti jika ditemukan perubahan schema/API yang tidak
    direncanakan, data corruption, secret exposure, atau perilaku
    lintas-outlet yang tidak aman.

**Urutan kerja wajib:** PRE-01 → PRE-02 → H-01 sampai H-08 → H-09 →
DEPLOY-SBX → G3 → G4/G5 → G6/G7 → G8.

**Akhir dokumen.**
