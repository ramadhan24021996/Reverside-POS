# PHASE 15 — MIDTRANS OFFICIAL SANDBOX

- **Status:** **`BLOCKED`**
- **Temuan:** `MIDTRANS_SANDBOX_SERVER_KEY` di `.env.midtrans` masih kosong (`MIDTRANS_SANDBOX_SERVER_KEY_SET=false`), dan tunnel HTTPS (`cloudflared`/`ngrok`) belum aktif.
- **Integritas Internal yang Sudah PASS:** Unit test SHA-512 constant-time (`3/3`), negative probe webhook invalid signature (`401`), `SANDBOX_ADAPTER` QRIS E2E (`PENDING → SUCCEEDED`, 1 receipt).
- **STOP Condition:** Tidak membuat key palsu, tidak memanggil Midtrans Production, tidak melakukan transaksi nyata.
- **Tindak Lanjut:** Operator mengisi `MIDTRANS_SANDBOX_SERVER_KEY` secara lokal di `.env.midtrans` dan menyetujui Cloudflare Quick Tunnel untuk uji resmi Sandbox.
