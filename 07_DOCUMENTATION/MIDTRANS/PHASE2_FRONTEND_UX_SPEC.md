# PHASE 2 — Frontend QRIS UX Specification

**Target Utama:** [POSPage.tsx](file:///home/rama/Documents/POS/frontend/src/components/pages/POSPage.tsx) (serta konsistensi di [OrdersPage.tsx](file:///home/rama/Documents/POS/frontend/src/components/pages/OrdersPage.tsx) & [PaymentsPage.tsx](file:///home/rama/Documents/POS/frontend/src/components/pages/PaymentsPage.tsx)), mempertahankan Atomic Design (`atoms` / `molecules` / `organisms`) dan layout menu existing.

---

## 1. Elemen Tampilan Modal Pembayaran QRIS

Saat kasir memilih metode `QRIS` dan menekan `Buat Tagihan QRIS`:
1. **Header:** Nomor Order (`ORD-...`), Nama Outlet, dan Total Pembayaran (`CurrencyText`, diambil dari backend).
2. **QR Visual (`fade + scale` halus):**
   - Jika `provider === 'midtrans'`: render QR dari `qr_string` (komponen QR SVG lokal ringan, mis. `qrcode.react` atau render `qr_code_url` tervalidasi dari backend). **Bukan** string `SANDBOX-QRIS:...` bila provider adalah Midtrans.
   - Tampilkan label provider (`Midtrans QRIS · Sandbox` atau `Midtrans QRIS · Production`).
3. **Countdown Masa Berlaku:** Hitung mundur dari `expires_at` (hanya sebagai indikator UX; bila `00:00`, UI otomatis memanggil `POST /payments/:id/check` ke backend, **bukan** menandai `EXPIRED`/`SUCCEEDED` sendiri).
4. **Status & Aksi per State:**
   - `CREATING`: loading spinner halus.
   - `PENDING` (Waiting): badge `Menunggu Pembayaran`, instruksi scan pelanggan, tombol **`Periksa Status`** (`POST /payments/:id/check`), dan tombol **`Batalkan QR`** (`POST /payments/:id/expire`).
   - `SUCCEEDED`: konfirmasi terverifikasi dari backend → otomatis muat dan buka `ReceiptPreviewModal` (1x).
   - `EXPIRED`: badge `Kedaluwarsa`, instruksi buat tagihan baru.
   - `FAILED` / `PROVIDER_UNAVAILABLE`: pesan error ramah kasir (tanpa stack trace atau error mentah PSP).

## 2. Larangan Keamanan UI
- **Dilarang** menampilkan `Server Key`, `signature_key`, header `Authorization`, raw webhook payload, atau tombol "Simulasi Webhook Sukses" ketika `provider === 'midtrans'`.
- **Dilarang** mengubah status pembayaran menjadi sukses hanya dari timer atau aksi klik frontend.
