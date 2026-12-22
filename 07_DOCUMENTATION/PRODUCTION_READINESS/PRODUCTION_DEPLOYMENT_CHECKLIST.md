# PRODUCTION DEPLOYMENT CHECKLIST

- [ ] Seluruh blocker `CRITICAL` dan `HIGH` pada `PRODUCTION_BLOCKER_REGISTER.md` berstatus **CLOSED**.
- [ ] `APP_ENV=production`, `ENABLE_DEV_SEED=false`, `COOKIE_SECURE=true`.
- [ ] Seluruh secret (`DATABASE_URL`, `MIDTRANS_PRODUCTION_SERVER_KEY`, `GOWA_BASIC_AUTH`, `GOWA_WEBHOOK_SECRET`, `PAYMENT_WEBHOOK_SECRET`) disuntik dari secret manager (tidak ada file `.env` di Git).
- [ ] Password seluruh akun default (`demo1234`) diganti dengan password kuat / akun dev dinonaktifkan.
- [ ] Database Production terpisah dari DEV & Sandbox; port `5432` tertutup dari jaringan publik.
- [ ] Reverse proxy HTTPS/TLS aktif untuk domain POS & endpoint webhook Midtrans.
- [ ] Jadwal backup PostgreSQL otomatis + offsite terenkripsi aktif; restore drill terakhir `< 30 hari`.
- [ ] Monitoring health (`/health`, `/ready`), CPU/RAM, disk, restart count, dan alert error rate aktif.
- [ ] Rollback tag image sebelumnya & backup pre-deploy terverifikasi sebelum rollout.
