# Architecture & Tech Stack Assessment

## 1. Arsitektur Logis
```text
[Waiter / Cashier / Kitchen / Bar / Management UI]
                      |
      React 18 + TypeScript + Vite + Tailwind
          Atomic Design Component Library
                      |
          API Client (Bearer Token + Idempotency-Key)
                      |
              Nginx Reverse Proxy (/api -> backend)
                      |
           Rust + Axum + Tokio Backend API
                      |
          POS Hub (Application Orchestrator)
   +---------+--------+---------+---------+---------+
   |         |        |         |         |         |
 Orders   Payments Inventory Kitchen     Bar     Loyalty
   |         |        |         |         |         |
   +---------+--------+---------+---------+---------+
                      |
         SQLx (Parameterized Queries, Transactions)
                      |
               PostgreSQL 16 Database
       (Single Source of Truth + Outbox + Audit Log)
```

## 2. Tech Stack Terpilih
| Layer | Teknologi | Justifikasi |
|---|---|---|
| Frontend | React 18, TypeScript, Vite | Ringan, type-safe, sesuai proposal PRD |
| Styling | Tailwind CSS | Utility-first, token warna konsisten, satu sistem styling |
| Component Pattern | Atomic Design | Atoms → Molecules → Organisms → Templates → Pages |
| Icons | `lucide-react` | Konsisten, aksesibel, ringan |
| Backend | Rust, Axum 0.7, Tokio | Performa tinggi, type-safe, concurrency aman, sesuai PRD |
| DB Access | SQLx 0.8 (Postgres) | Query terparameterisasi (anti-SQLi), transaksi ACID |
| Money Precision | `rust_decimal` (`NUMERIC(14,2)`/`(14,4)`) | Tidak memakai floating-point untuk uang & stok |
| Password Hash | Argon2id (`argon2`) | Modern & aman sesuai SEC-002 |
| Session/Auth | Token acak / JWT + tabel `sessions` di DB | Dapat di-invalidate saat logout & user nonaktif |
| Real-time | Server-Sent Events (SSE) + resync API | Ringan, bekerja lewat Nginx proxy, aman untuk reconnect |
| Database | PostgreSQL 16 (`postgres:16-alpine`) | Integritas referensial, JSONB audit, constraints unik |
| Deployment | Docker Compose | Reproducible build tanpa menginstal toolchain di host |

## 3. Prinsip Keamanan & Integritas
1. **Backend Authoritative**: Harga, pajak, service charge, diskon, hak akses, status pembayaran, poin, dan stok selalu dihitung & divalidasi di backend.
2. **Separate State Machines**: `orders.status`, `preparation_items.status`, dan `payments.status` dikelola secara terpisah dengan validasi transisi.
3. **Idempotency**: Header `Idempotency-Key` + tabel `idempotency_keys` + unique constraint pada `inventory_movements`, `points_ledger`, `payments`, dan `receipts`.
4. **Atomic Writes**: Perubahan terkait (order + items + station tickets + table status + audit + outbox) dieksekusi dalam satu transaksi PostgreSQL.
5. **Payment Boundary**: Metode QRIS/Debit/Kredit berjalan melalui **Sandbox Provider Adapter** dengan verifikasi HMAC-SHA256 webhook signature; ditandai eksplisit sebagai non-live.
6. **Audit Trail Immutable**: Aksi sensitif dicatat ke `audit_logs` tanpa endpoint edit/delete.
7. **Multi-outlet Ready**: Seluruh tabel utama memiliki `outlet_id` dengan satu outlet default (`outlet-main`).
