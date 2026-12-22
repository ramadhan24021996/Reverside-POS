# ROLLBACK RUNBOOK

## 1. Rollback Aplikasi (Tanpa `DROP TABLE`)
1. Hentikan service yang terdampak: `docker compose stop backend frontend` *(jangan gunakan `down -v` atau `--remove-orphans`)*.
2. Kembalikan tag image stabil sebelumnya (`:pre-phase35` atau tag release terakhir).
3. **Catatan `sqlx` (Migrasi `0006`–`0007`):** Jika melakukan rollback ke binary lama yang belum memuat migrasi `6`/`7`, hapus **hanya** baris metadata `_sqlx_migrations` yang lebih tinggi (tabel & data tetap utuh tanpa `DROP TABLE`) lalu nyalakan backend lama.
4. Verifikasi `/health` (`200`), `/ready` (`200`), login, dan list order/payment.

## 2. Rollback Database (Hanya Bila Korup & Disetujui Operator)
1. Ambil dump kondisi saat ini terlebih dahulu untuk forensik.
2. Restore dari backup terverifikasi (`sha256sum -c SHA256SUMS.txt` OK) menggunakan `pg_restore --clean --if-exists`.
3. Verifikasi `orders`, `payments`, `sum(amount)`, `receipts`, dan `notification_outbox`.

## 3. Rollback Dependency Upgrade Frontend
1. Revert commit upgrade `frontend/package.json` + `frontend/package-lock.json`.
2. Jalankan `npm ci && npm test && npm run build`.
