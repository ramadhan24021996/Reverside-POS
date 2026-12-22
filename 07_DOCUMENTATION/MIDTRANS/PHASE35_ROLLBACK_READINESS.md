# PHASE 3.5 — ROLLBACK READINESS REPORT

**Tujuan:** Memastikan seluruh artefak rollback tersedia dan prosedur pemulihan terdokumentasi tanpa menjalankan rollback pada stack sandbox aktif.

---

## 1. Inventaris Artefak Rollback

| Artefak | Status | Detail / Lokasi |
|---|---|---|
| Previous backend image | **AVAILABLE** | `pos-backend:pre-phase35` (`sha256:c014e1ffb5e70e028526a02b91b35634b32abf5dc2908c2bc84b6d162a8ba8e4`) |
| Previous frontend image | **AVAILABLE** | `pos-frontend:pre-phase35` (`sha256:4f7205db981293fb9b5e7b72870858249636560c83028e3783cbff673f0ebf65`) |
| PostgreSQL custom dump | **AVAILABLE** | `/home/rama/backups/pos-phase3-deployment/20261220_184920/pos_pre_phase35.dump` (`169K`, `334` TOC entries, SHA-256 `8d81ba29cf546c4e1bb8092589861e5cf01f0c59c8b6f709eb03c24a1ce2ba19`) |
| Compose & Source snapshot | **AVAILABLE** | `/home/rama/backups/pos-phase3-deployment/20261220_184920/files/` |

---

## 2. Verifikasi Kompatibilitas Rollback (Factual Test)

Dilakukan uji coba terisolasi menjalankan `pos-backend:pre-phase35` terhadap salinan database berskema v6 (`0006_midtrans_qris.sql` + record `_sqlx_migrations` version `6`):
- **Hasil uji:** Container `pos-backend:pre-phase35` keluar dengan `ExitCode=101` dan error:
  `Migrate(VersionMissing(6))` pada `src/main.rs:48:10`.
- **Analisis:**
  1. Skema SQL v6 (`payments` + kolom aditif, `payment_webhook_events`, `payment_reconciliation_logs`) **tidak** merusak query lama dan tidak memerlukan `DROP TABLE`.
  2. Namun `sqlx::migrate!()` pada binary `pos-backend:pre-phase35` hanya memiliki migrasi `1..5` dan secara default menolak startup bila `_sqlx_migrations` mencatat `version = 6`.

---

## 3. Prosedur Rollback Terkendali (Hanya Jika Disetujui Operator)

1. **Opsi A — Rollback aplikasi sambil mempertahankan tabel & data `0006` (tanpa `DROP TABLE`):**
   - Hentikan `pos-backend` dan `pos-frontend`.
   - Hapus **hanya** baris metadata migrasi 6 di `_sqlx_migrations` (`DELETE FROM _sqlx_migrations WHERE version = 6;`) — tabel `payment_webhook_events`, `payment_reconciliation_logs`, dan seluruh kolom/data baru pada `payments` tetap dipertahankan.
   - Re-tag `pos-backend:pre-phase35` → `pos-backend:latest` dan `pos-frontend:pre-phase35` → `pos-frontend:latest`, lalu jalankan `docker compose -f docker-compose.yml up -d --no-deps --no-build backend frontend`.
2. **Opsi B — Rollback penuh aplikasi + database ke snapshot pra-Phase 3.5:**
   - Hentikan `pos-backend` dan `pos-frontend`, lakukan `pg_restore --clean --if-exists` dari `pos_pre_phase35.dump`, lalu jalankan image `:pre-phase35`.

> Rollback **tidak** dijalankan dalam fase ini karena seluruh validasi deployment dan regresi sandbox lulus.
