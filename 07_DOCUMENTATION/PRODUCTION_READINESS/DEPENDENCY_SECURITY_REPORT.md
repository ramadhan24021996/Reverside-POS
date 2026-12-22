# DEPENDENCY SECURITY REPORT (PHASE 4)

- **Objective:** Memverifikasi kerentanan runtime & devDependencies frontend tanpa merusak build.
- **Scope:** `frontend/package.json`, `frontend/package-lock.json` (`Node v22.22.1`, `npm 9.2.0`).
- **Commands Executed:** `npm audit --omit=dev`, `npm audit --json`, `npm audit fix --dry-run`.
- **Actual Result & Evidence:**
  - `npm audit --omit=dev` → **`found 0 vulnerabilities`** (runtime: `react`, `react-dom`, `lucide-react`, `qrcode.react`).
  - `devDependencies`: **`8` advisory** (`3 moderate`, `2 high`, `3 critical`) — seluruhnya hanya aktif saat dev/build/test, tidak masuk bundle statis Nginx:
    - `vite` (`<=6.4.5`, critical) & `esbuild` (`<=0.24.2`, moderate) → fix `vite@8.4.5` (major).
    - `vitest` (`<=4.1.10`, critical), `tinypool` (critical), `@vitest/mocker` (moderate), `vite-node` (moderate) → fix `vitest@5.1.2` (major).
    - `jsdom` (`20.0.0–27.0.0`, high) & `parse5` (high) → fix `jsdom@31.3.0` (major).
- **Status:** **`PASS WITH CONDITIONS`** (`0` runtime vuln; upgrade major devDeps ditunda tanpa `--force`).
- **Risk Level:** LOW (runtime) / MEDIUM (dev/CI).
- **Recommendation:** Lakukan upgrade bertahap `vite` → `vitest` → `jsdom` di branch terpisah, lalu ulangi `npm test`, `tsc`, `npm run build`, dan Tauri build.
