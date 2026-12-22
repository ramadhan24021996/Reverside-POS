# PHASE 32 — MIDTRANS SANDBOX CLOSURE (`PROD-B01`)

- **Status:** **`BLOCKED`**
- **Audit `.env.midtrans` (tanpa nilai secret):**
  - Mode: **`600`** (`-rw-------`, `172 bytes`), **gitignored** (`.gitignore:4:.env.midtrans`).
  - `PAYMENT_ENV=sandbox`, `PAYMENT_PROVIDER=midtrans`.
  - `MIDTRANS_SANDBOX_SERVER_KEY_SET=false`, `MIDTRANS_SANDBOX_CLIENT_KEY_SET=false`.
- **STOP Condition:** Tidak membuat secret palsu, tidak menjalankan tunnel HTTPS atau transaksi eksternal tanpa key & persetujuan operator.
- **Prosedur Aktivasi Saat Key Siap:**
  1. Isi langsung di `.env.midtrans` lokal (`chmod 600`): `MIDTRANS_SANDBOX_SERVER_KEY=SB-Mid-server-...`
  2. Setujui Cloudflare Quick Tunnel (`cloudflared tunnel --url http://127.0.0.1:8080`) tanpa sertifikat SSL sendiri.
  3. Set Notification URL di Midtrans Sandbox Dashboard → `https://<subdomain>.trycloudflare.com/api/v1/webhooks/midtrans`.
  4. Uji penuh: `PENDING → SETTLEMENT → EXPIRE → REFUND`, duplicate callback, invalid signature, reconciliation.
- **Rollback:** Kembalikan `PAYMENT_PROVIDER=sandbox`, matikan proses `cloudflared`, hapus URL tunnel di dashboard Midtrans.
