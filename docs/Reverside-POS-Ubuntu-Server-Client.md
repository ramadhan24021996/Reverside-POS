# Reverside POS: 1 Server Ubuntu + Client Installer Tauri

Panduan lengkap dan daftar perbaikan. Tanggal: 26 Desember 2026.

## Daftar Isi

1. Ringkasan
2. Topologi
3. Daftar perbaikan
4. Menyiapkan server Ubuntu
5. Membuat installer client
6. Memasang client
7. Printer
8. Operasional server
9. Checklist uji
10. Pemecahan masalah

---

## 1. Ringkasan

| Mesin | Isi | Cara pasang |
|---|---|---|
| 1 server Ubuntu | `pos-backend` + PostgreSQL | Docker Compose |
| Semua PC Windows (kasir, waiter, dapur, bar, admin) | Aplikasi Reverside POS | Installer Tauri **client saja** |

Server Ubuntu **tidak** memakai installer Tauri. PC client **tidak** punya database; semua data ada di server.

**Status pemeriksaan:** dokumen ini disusun dari pembacaan kode kedua arsip. Di frontend, 19 tes lulus, pengecekan TypeScript bersih, dan build berhasil. Backend, Docker, installer Windows, printer, dan koneksi antar-PC **belum dijalankan**. Potongan kode perbaikan **belum dikompilasi atau diuji**.

---

## 2. Topologi

```mermaid
flowchart TB
    NET(("Internet")) --- R["Router / Switch<br/>192.168.1.1"]
    R --- S
    subgraph S["SERVER Ubuntu 192.168.1.10"]
        API["pos-backend :8080"] --> DB[("PostgreSQL<br/>tidak dibuka ke LAN")]
    end
    R --- K1["Kasir 1"]
    R --- K2["Kasir 2"]
    R --- W["Waiter (laptop)"]
    R --- KDS["Layar Dapur"]
    R --- BDS["Layar Bar"]
    R --- P1["Printer MASTER<br/>192.168.1.50"]
    R --- P2["Printer Dapur<br/>192.168.1.51"]
    R --- P3["Printer Bar<br/>192.168.1.52"]
```

### Alur order

```mermaid
sequenceDiagram
    participant K as Kasir
    participant S as Server
    participant D as Database
    participant P as Printer Dapur
    participant L as Layar Dapur
    L->>S: Minta tiket, lalu buka stream SSE
    K->>S: Kirim order
    S->>D: Simpan order, event, dan job cetak
    S-->>K: Berhasil
    S-->>L: Event order baru
    L->>S: Muat antrean dapur
    S->>P: Cetak ESC/POS
```

### Jaringan

| Dari | Ke | Port | Fungsi |
|---|---|---|---|
| Client | Server | TCP 8080 | API dan realtime |
| Server | Printer | TCP 9100–9102 | Cetak |
| Server | Internet | TCP 443, 587/465 | QRIS, email |
| Admin | Server | TCP 22 | SSH |

IP di dokumen ini hanya contoh. Server dan printer harus beralamat tetap.

---

## 3. Daftar Perbaikan

### 3.1 Ringkasan

| No | Prioritas | Perbaikan | File | Status Repo (`4b7cbfa`) | Kapan |
|---|---|---|---|---|---|
| P1 | Kritis | CSP memblokir server LAN (`http://192.168.*:*` / `http://100.*:*`) | `frontend/src-tauri/tauri.conf.json` | **DONE** | Sebelum build client |
| P2 | Kritis | Secret di dalam arsip (jangan salin `.env` lama; pakai `setup-prod.sh`) | `.env`, `.env.gowa`, `.env.midtrans` | **CEK ARSIP** | Segera |
| P3 | Kritis bila pakai USB | Antrean printer USB tidak diproses (`QUEUED` saja) | `backend/src/services/printing.rs`, `src-tauri` | **OPEN (Pakai LAN)** | Hindari dengan printer LAN |
| P4 | Tinggi | Updater masih ke repositori asal (`ramadhan24021996/Reverside-POS`) | `frontend/src-tauri/tauri.conf.json` | **SKIPPED (Milik sendiri)** | Sebelum build client |
| P5 | Tinggi | Rate limit login keliru (`x-real-ip`/`x-forwarded-for` tanpa `ConnectInfo`) | `backend/src/main.rs` | **DONE** | Sebelum dipakai |
| P6 | Tinggi | Data realtime bisa terlewat (`RESYNC` & `POSPage` `refreshSignal` belum ada) | `useRealtime.ts`, `ws.rs`, `App.tsx`, `POSPage.tsx` | **DONE** | Sebelum dipakai |
| P7 | Tinggi | Koneksi HTTP tidak terenkripsi di LAN | Konfigurasi jaringan / Caddy | **DISARANKAN** | Disarankan |
| P8 | Sedang | Akhir baris file migrasi tidak konsisten (`.gitattributes` belum ada) | `.gitattributes` | **DONE** | Sebelum dipakai |
| P9 | Sedang | Printer mati memperlambat notifikasi (`dispatch_pending_lan_print_jobs` 1 loop) | `backend/src/services/audit.rs`, `main.rs` | **DONE** | Setelah jalan |
| P10 | Sedang | URL pembaruan kemungkinan salah (spasi vs titik di aset GitHub Release) | `.github/workflows/build-windows.yml` | **DONE** | Bila pakai auto-update |
| P11 | Rendah | Versi client dan server tidak dicek di `/health` | `backend/src/routes/mod.rs` | **DONE** | Setelah jalan |
| P12 | Sedang | Sinkronisasi migrasi baru (`0009_smtp_settings.sql`) & `docker-compose.yml` tanpa container web | `backend/migrations/0009_smtp_settings.sql`, `docker-compose.yml` | **BARU (`4b7cbfa`)** | Sebelum start server |

Masalah "server mati saat aplikasi ditutup" **tidak berlaku** untuk rancangan ini, karena server berjalan di Ubuntu.

### P12. Sinkronisasi migrasi baru & Docker Compose (`4b7cbfa`)

Pada commit `4b7cbfa`, repositori menambahkan migrasi `0009_smtp_settings.sql` dan fitur email SMTP (`routes/email.rs`, `services/email.rs`), serta memindahkan frontend ke desktop Tauri (`BACKEND_BIND` di `docker-compose.yml`). Sebelum menguji server Ubuntu:

- Jalankan migrasi database sampai `0009` dan rebuild image `pos-backend`.
- Pastikan `BACKEND_BIND=0.0.0.0` (atau IP LAN server) di `.env` saat melayani PC client.

### P1. CSP memblokir server LAN

**Masalah:** `connect-src` berisi `http://192.168.*:*` dan `http://100.*:*`. Tanda `*` seperti itu tidak sah dalam CSP, sehingga diabaikan. Client diperkirakan tidak bisa menghubungi `http://192.168.1.10:8080`.

**Perbaikan:** ganti bagian `connect-src` pada baris `csp` menjadi:

```
connect-src 'self' ipc: http://ipc.localhost http: https:;
```

Ini mengizinkan client menghubungi alamat HTTP mana pun. Perlu build ulang installer.

### P2. Secret di dalam arsip

**Masalah:** `Reverside-POS-main.zip` memuat file `.env` berisi password database dan secret. Arsip itu juga membawa folder `node_modules`, `dist`, `target`, dan `graphify-out`, serta foldernya bertingkat dua.

**Perbaikan:**

- Jangan bagikan arsip itu. Bila sudah, ganti password database, webhook secret, kredensial GOWA, dan key Midtrans.
- Jangan salin `.env` lama ke server. Biarkan `setup-prod.sh` membuat yang baru.
- Pakai repositori Git sebagai sumber, bukan arsip.

### P3. Printer USB

**Masalah:** server hanya memproses job printer `LAN`. Job `USB` berstatus `QUEUED`, dan saya tidak menemukan kode client yang mengambilnya.

**Solusi sekarang:** pakai printer LAN.

**Bila tetap butuh USB,** perlu fitur baru:

1. Endpoint server untuk mengambil dan menandai job (`claim`, `done`, `failed`).
2. Perintah Tauri yang mengirim byte ESC/POS ke printer Windows.
3. Pengaturan per PC: printer mana yang ditangani PC tersebut, agar tidak tercetak ganda.

### P4. Updater masih ke repositori asal

**Masalah:** `endpoints` dan `pubkey` menunjuk rilis `ramadhan24021996/Reverside-POS`. Bila repositori itu bukan milik Anda, client dapat ditawari pembaruan asli yang menimpa perbaikan Anda.

**Pilihan A, tanpa auto-update (paling sederhana):** hapus `<UpdateBanner />` dan baris `import`-nya di `frontend/src/components/templates/index.tsx`.

**Pilihan B, auto-update dari repositori sendiri:**

```bash
cd frontend
npx @tauri-apps/cli@2 signer generate -w ~/.tauri/reverside.key
```

- Isi `pubkey` di `tauri.conf.json` dengan public key yang dihasilkan.
- Ganti URL `endpoints` ke repositori Anda.
- Simpan private key dan password-nya sebagai GitHub Secrets `TAURI_SIGNING_PRIVATE_KEY` dan `TAURI_SIGNING_PRIVATE_KEY_PASSWORD`.
- Naikkan `version` di `tauri.conf.json` pada setiap rilis.
- Rilis harus dapat diunduh tanpa login (repositori publik).

### P5. Rate limit login

**Masalah:** IP client dibaca dari header. Tanpa reverse proxy, semua client terbaca `unknown`, dan header bisa dipalsukan.

**Perbaikan** di `backend/src/main.rs`. Tambahkan:

```rust
use axum::{extract::{ConnectInfo, Request}, middleware::Next, response::Response};

async fn set_client_ip(
    ConnectInfo(peer): ConnectInfo<SocketAddr>,
    mut req: Request,
    next: Next,
) -> Response {
    req.headers_mut().remove("x-forwarded-for");
    if let Ok(ip) = HeaderValue::from_str(&peer.ip().to_string()) {
        req.headers_mut().insert("x-real-ip", ip);
    }
    next.run(req).await
}
```

Lalu ubah router dan `serve`:

```rust
let app = routes::build_router(state)
    .layer(axum::middleware::from_fn(set_client_ip))
    .layer(cors)
    .layer(TraceLayer::new_for_http());

axum::serve(listener, app.into_make_service_with_connect_info::<SocketAddr>())
    // .with_graceful_shutdown(...) tetap seperti semula
```

Kode ini khusus untuk rancangan tanpa Caddy. Bila kelak memakai Caddy, header dari Caddy harus dipercaya.

### P6. Data realtime terlewat

**Masalah:** event yang menumpuk dibuang, data tidak dimuat ulang setelah tersambung kembali, dan halaman POS tidak menerima sinyal refresh.

`frontend/src/hooks/useRealtime.ts`:

```ts
es.onopen = () => {
  setConnected(true);
  handlerRef.current({ id: 'resync', event_type: 'RESYNC', payload: null,
                       timestamp: new Date().toISOString() });
};
```

`backend/src/routes/ws.rs`, ganti `Err(_) => None,` dengan:

```rust
Err(_) => Some(Ok(Event::default().event("pos")
    .data(r#"{"event_type":"RESYNC","payload":null}"#))),
```

`frontend/src/App.tsx`:

```tsx
case 'pos': return <POSPage refreshSignal={refreshSignal} />;
```

Di `POSPage.tsx`, terima prop `refreshSignal` dan muat ulang menu serta meja saat nilainya berubah, **tanpa mengosongkan keranjang**.

### P7. Koneksi tidak terenkripsi

**Masalah:** dengan `http://`, password dan token bisa disadap dari jaringan yang sama.

**Minimal:** pisahkan Wi-Fi tamu dari jaringan POS. **Lebih baik:** gunakan HTTPS (domain + Caddy bawaan proyek) atau VPN. Port 8080 jangan di-*forward* ke internet.

### P8. Akhir baris file migrasi

**Masalah:** di arsip `git`, file migrasi memakai akhir baris Windows (CRLF), sedangkan yang tersimpan di Git memakai LF. SQLx menghitung *checksum* tiap file. Database yang dibuat dari satu versi dapat menolak backend yang di-build dari versi lain.

**Perbaikan:** buat file `.gitattributes` di akar repositori:

```
*.sql text eol=lf
*.sh  text eol=lf
```

Build server selalu dari `git clone` di Ubuntu. Terapkan ini sebelum database dibuat.

### P9. Printer mati memperlambat notifikasi

**Masalah:** pengiriman event dan cetak LAN berjalan bergantian dalam satu loop.

**Perbaikan:** jalankan `dispatch_pending_lan_print_jobs` sebagai `tokio::spawn` terpisah dengan loop dan sinyal *shutdown* sendiri.

### P10. URL pembaruan

**Masalah:** workflow menulis nama file installer apa adanya ke `latest.json`. Nama itu mengandung spasi, sedangkan GitHub biasanya mengganti spasi menjadi titik saat diunggah, sehingga unduhan pembaruan dapat gagal.

**Perbaikan:**

```powershell
$assetName = $exeFile.Name -replace ' ', '.'
$url = "https://github.com/${{ github.repository }}/releases/download/$tag/$assetName"
```

Cocokkan dengan nama aset di halaman Releases.

### P11. Pengecekan versi

Tambahkan versi pada respons `/health`, lalu tampilkan peringatan di client bila berbeda.

---

## 4. Menyiapkan Server Ubuntu

### 4.1 Siapkan repositori

1. *Fork* `ramadhan24021996/Reverside-POS` ke akun GitHub Anda.
2. Terapkan perbaikan P1, P4, P5, P6, dan P8 di *fork* tersebut, lalu *commit*.

### 4.2 Pasang paket

```bash
sudo apt update && sudo apt upgrade -y
sudo apt install -y docker.io docker-compose-v2 git curl cron
sudo systemctl enable --now docker cron
sudo usermod -aG docker $USER
```

Logout lalu login lagi. Anggota grup `docker` setara dengan root, jadi batasi akunnya.

```bash
sudo timedatectl set-timezone Asia/Jakarta
sudo mkdir -p /var/backups/reverside-pos
sudo chown $USER:$USER /var/backups/reverside-pos
```

### 4.3 IP tetap

```bash
hostname -I
ip link
```

Buat DHCP reservation di router memakai alamat MAC server.

### 4.4 Jalankan

```bash
git clone https://github.com/AKUN-ANDA/Reverside-POS.git
cd Reverside-POS
cp reverside.conf.example reverside.conf
nano reverside.conf     # DOMAIN= dibiarkan kosong
bash setup-prod.sh
```

Dengan `DOMAIN` kosong, skrip mengatur mode produksi, akun demo mati, secret acak, port 8080 terbuka ke LAN, dan cron backup.

### 4.5 Verifikasi

```bash
docker compose ps
curl http://localhost:8080/ready
```

Dari PC lain, buka `http://192.168.1.10:8080/ready`. Harus muncul `"status":"ready"`.

Port yang dipublikasikan Docker dapat melewati `ufw`. Jangan memberi server ini IP publik.

---

## 5. Membuat Installer Client

1. Di *fork*, buka **Actions → Build Windows Desktop (Tauri) → Run workflow**.
2. Isi:

| Parameter | Nilai |
|---|---|
| `bundle_local_server` | **`false`** |
| `api_base_url` | `http://192.168.1.10:8080` |
| `release_tag` | Kosong, kecuali memakai auto-update (misalnya `v1.0.1`) |

3. Setelah selesai, unduh artefak `reverside-pos-windows-installers`.
4. Pakai **satu** jenis saja: `.exe` atau `.msi`.

Nilai bawaan `bundle_local_server` adalah `true`, jadi pastikan diubah. Bila IP server berubah, alamat bisa diganti lewat **Pengaturan Server** tanpa build ulang.

---

## 6. Memasang Client

Ulangi di setiap PC:

1. Jalankan installer. Windows dapat menampilkan peringatan karena workflow tidak memasang sertifikat *code signing*.
2. Buka **Pengaturan Server** di layar login. Pastikan alamatnya `http://192.168.1.10:8080`.
3. Klik **Tes Koneksi**, lalu **Simpan**.

Di client **pertama**, selesaikan **Setup Awal**: nama outlet, alamat, dan akun `SUPER_ADMIN`.

### Akun dan peran

| Perangkat | Role |
|---|---|
| Admin | `SUPER_ADMIN`, `OWNER`, `MANAGER` |
| Kasir | `CASHIER` |
| Waiter | `WAITER` |
| Layar dapur | `KITCHEN` |
| Layar bar | `BAR` |
| Gudang | `INVENTORY` |

Buat akun terpisah per orang di **User & Role**. Sesi berlaku 12 jam secara bawaan.

Untuk PC yang sebelumnya memakai installer lengkap, pilih mode **Klien (Server Lain)**. Data lama di PC itu **tidak** berpindah otomatis ke server.

---

## 7. Printer

1. Beri setiap printer IP tetap.
2. Di **Printer Hub**, tambah satu `MASTER` (kasir), koneksi **LAN**, port `9100`.
3. Tambah `SLAVE` untuk `KITCHEN` dan `BAR`, aktifkan **Fallback ke Master**.
4. Klik **Test Print**. Status harus `SENT`.

Yang mencetak adalah **server**, jadi printer harus terjangkau dari Ubuntu:

```bash
nc -zv 192.168.1.50 9100
```

---

## 8. Operasional Server

Jalankan di folder `Reverside-POS`.

| Keperluan | Perintah |
|---|---|
| Status | `docker compose ps` |
| Log | `docker compose logs -f backend` |
| Restart | `docker compose restart` |
| Backup sekarang | `bash scripts/backup_postgres.sh` |

**Jangan jalankan `docker compose down -v`.** Opsi `-v` menghapus database.

### Backup

Bawaan: setiap pukul 02.00, disimpan 14 hari di `/var/backups/reverside-pos`. Server harus menyala pada jam itu; bila server dimatikan malam hari, ubah `BACKUP_SCHEDULE`. Salin backup secara rutin ke perangkat lain.

### Restore

Perintah ini **menghapus database yang sedang aktif**. Backup dulu, dan latih di mesin uji.

```bash
docker compose stop backend
docker exec pos-postgres dropdb -U pos_user pos_cafe_resto
docker exec pos-postgres createdb -U pos_user pos_cafe_resto
gunzip -c /var/backups/reverside-pos/NAMA_FILE.sql.gz \
  | docker exec -i pos-postgres psql -U pos_user -d pos_cafe_resto -v ON_ERROR_STOP=1
docker compose start backend
```

### Update server

```bash
bash scripts/backup_postgres.sh
git pull
bash setup-prod.sh
```

`setup-prod.sh` menulis ulang `.env` (versi lama disimpan sebagai `.env.prev`). Password database dan webhook secret dipertahankan, tetapi tambahan manual seperti `SMTP_*` perlu dimasukkan lagi. Pengaturan SMTP lewat UI tersimpan terpisah dari `.env`.

---

## 9. Checklist Uji

- [ ] `/ready` terbuka dari PC client.
- [ ] Login berhasil dari minimal dua PC.
- [ ] Order kasir muncul di layar dapur dan bar tanpa klik Refresh.
- [ ] Tiket keluar di printer yang benar.
- [ ] Printer dapur dimatikan: tiket pindah ke `MASTER`.
- [ ] Kabel client dicabut lalu dipasang: data tersinkron.
- [ ] Server di-*reboot*: layanan hidup sendiri.
- [ ] Salah password berkali-kali di satu PC tidak mengunci PC lain.
- [ ] Buka shift, transaksi tunai, tutup shift, laporan cocok.
- [ ] Backup berhasil di-restore di mesin uji.
- [ ] Akun demo tidak ada.

---

## 10. Pemecahan Masalah

| Gejala | Periksa |
|---|---|
| Tes Koneksi gagal | P1 sudah masuk build? `/ready` terbuka di browser? Satu jaringan? |
| `/ready` hanya bisa dari server | `BACKEND_BIND` di `.env` harus `0.0.0.0` |
| Backend terus *restart* | `docker compose logs backend` |
| Layar dapur tidak otomatis berubah | Indikator koneksi di aplikasi, lalu log backend |
| Job cetak `FAILED` | IP, port, dan `nc -zv` dari server |
| Job cetak `QUEUED` terus | Jenis koneksi printer bukan LAN (P3) |
| Semua client gagal | Server menyala? Kabel dan switch? IP server berubah? |

Bila server atau jaringan lokal mati, client tidak bisa bertransaksi karena belum ada mode offline.
