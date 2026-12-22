# BACKEND SECURITY REPORT (PHASE 8)

- **Objective:** Audit keamanan backend Rust, `unwrap()`, `unsafe`, RBAC, dan isolasi outlet.
- **Commands Executed:** `grep -rn "\.unwrap()" backend/src/routes/`, `grep -rn 'unsafe ' backend/src/`, `grep -rn '\.expect(' backend/src/routes/`.
- **Actual Result & Evidence:**
  - `UNSAFE_COUNT=0` (tidak ada blok `unsafe` di seluruh `backend/src/`).
  - `PANIC_COUNT_IN_ROUTES=0`, `TODO_COUNT_IN_SRC=0`.
  - `EXPECT_COUNT_IN_ROUTES=2`.
  - **4 lokasi `.unwrap()` pada `backend/src/routes/payments.rs`:**
    1. Baris `664`: `let next_st = prov_status.internal_status.unwrap().as_str();` (berisiko panic jika guarded `is_some()` suatu saat terlepas pada refactor).
    2. Baris `811`: `.unwrap();` (header/serialization context).
    3. Baris `815`: `headers.insert("x-signature", sig.parse().unwrap());` (berisiko panic jika string signature mengandung karakter non-ASCII header).
    4. Baris `1055`: `let next_st = ev.internal_status.unwrap().as_str();` (risiko serupa baris `664`).
  - **Security Controls Terverifikasi:** Auth `401`, RBAC 8 role (`403`), isolasi lintas outlet (`404`), CORS `tauri://localhost`, SQLi parameterized, invalid Midtrans signature `401`, fail-closed config production (`config::tests` `13/13 PASS`).
- **Status:** **`PASS WITH CONDITIONS`**
- **Risk Level:** LOW–MEDIUM (4 `.unwrap()` di `payments.rs` belum terbukti reachable dari input normal, namun wajib diganti error handling `ok_or_else`/`map_err` sebelum Production).
