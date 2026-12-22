# DEV PHASE 3 — BATCH C DEPENDENCY & SECURITY AUDIT REPORT

**Cakupan:** Audit lengkap `npm audit` pada `frontend/` (`241` paket terinstal) setelah pemasangan test runner Batch B.  
**Perubahan otomatis dilakukan:** **TIDAK** (sengaja tidak menjalankan `npm audit fix --force` untuk mencegah breaking change).

---

## 1. Ringkasan Eksekutif

- **Runtime `dependencies` (`react`, `react-dom`, `lucide-react`, `qrcode.react`):** **`0` vulnerability**.
- **`devDependencies` (hanya dipakai saat dev/build/test, TIDAK ikut masuk ke bundle statis Nginx production):** **`8` advisory** (`3 moderate`, `2 high`, `3 critical`).

---

## 2. Daftar Lengkap Advisory (`npm audit`)

| Paket | Range Terdampak | Severity | Direct? | Asal / Chain | Fix Tersedia |
|---|---|---|---|---|---|
| `vite` | `<=6.4.5` | **`critical`** | Ya | dev/build server | `vite@8.4.5` *(major)* |
| `esbuild` | `<=0.24.2` | `moderate` | Tidak | transitif dari `vite` | `vite@8.4.5` *(major)* |
| `vitest` | `<=4.1.10` | **`critical`** | Ya | test runner | `vitest@5.1.2` *(major)* |
| `tinypool` | `<=2.1.1` | **`critical`** | Tidak | transitif dari `vitest` | `vitest@5.1.2` *(major)* |
| `@vitest/mocker` | `<=4.1.11` | `moderate` | Tidak | transitif dari `vitest` | `vitest@5.1.2` *(major)* |
| `vite-node` | `<=2.2.0-beta.2` | `moderate` | Tidak | transitif dari `vitest` | `vitest@5.1.2` *(major)* |
| `jsdom` | `20.0.0 - 27.0.0` | `high` | Ya | test DOM environment | `jsdom@31.3.0` *(major)* |
| `parse5` | `7.0.0 - 8.1.0` | `high` | Tidak | transitif dari `jsdom` | `jsdom@31.3.0` *(major)* |

---

## 3. Penilaian Risiko & Rekomendasi Upgrade Terkontrol

1. **Dampak ke Production Runtime:** **RENDAH** — tidak satu pun paket di atas berjalan di container `pos-frontend` (Nginx hanya menyajikan file statis `dist/` hasil build).
2. **Dampak ke Lingkungan Development / CI:** **SEDANG–TINGGI** — terutama `vite` dev server dan `esbuild` jika dijalankan di jaringan tidak tepercaya atau terekspos keluar loopback.
3. **Rencana Upgrade Aman (Batch terpisah pada Git branch khusus):**
   - Pastikan seluruh kode lokal saat ini sudah di-commit sebagai checkpoint rollback.
   - Uji upgrade bertahap: `vite` + `@vitejs/plugin-react` → `vitest` → `jsdom`.
   - Setelah upgrade, wajib lulus kembali:
     1. `npm test` (`11/11 PASS`)
     2. `npx tsc --noEmit && npm run build`
     3. Smoke test UI (`pos-frontend` + Tauri build).
   - Tambahkan `cargo-audit` pada pipeline CI untuk memantau `backend/Cargo.lock` (`288` paket).

**Status Batch C:** **`COMPLETE (AUDIT ONLY — UPGRADE DEFERRED)`**
