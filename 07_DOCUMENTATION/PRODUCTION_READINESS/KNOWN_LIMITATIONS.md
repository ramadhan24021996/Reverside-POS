# KNOWN LIMITATIONS

1. **Midtrans Official Sandbox** belum diuji end-to-end karena `MIDTRANS_SANDBOX_SERVER_KEY` dan tunnel HTTPS belum disediakan.
2. **GOWA WhatsApp** belum diuji pairing/messaging live (`pos-gowa-sandbox` berstatus `Exited (0)`).
3. **Playwright Browser E2E** belum terpasang di host (`vitest` unit/component tests sudah aktif: `11/11 PASS`).
4. **Long-running soak test (`24h`/`72h`)** belum selesai (`INCOMPLETE`).
5. **DevDependencies** (`vite`, `vitest`, `jsdom`) memiliki 8 advisory dev/build-time yang membutuhkan upgrade major (runtime dependencies: `0` vulnerability).
6. **Concurrency IDEMPOTENCY UX:** Pada `10x` request `CASH` paralel dengan `Idempotency-Key` yang sama, 0 double-charge terjamin (`unique_pids=1`), namun sebagian request yang balapan menerima `409` alih-alih replay `200`.
7. **Tauri Desktop Auto-Updater:** `pubkey` sudah terpasang di `tauri.conf.json`, namun URL `latest.json` masih placeholder dan signing `.sig` menunggu password private key operator.
8. **Static Rust Note:** Terdapat `4` `.unwrap()` pada `backend/src/routes/payments.rs` (baris `664`, `811`, `815`, `1055`).
