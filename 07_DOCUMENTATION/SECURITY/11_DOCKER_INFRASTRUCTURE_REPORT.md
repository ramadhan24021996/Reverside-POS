# 11 — DOCKER INFRASTRUCTURE REPORT (SEC-1, READ-ONLY)

| Container | User | Privileged | ReadOnly | CapDrop | SecurityOpt | Pids | Ports | Docker Socket |
|---|---|---|---|---|---|---|---|---|
| `pos-backend` | `appuser` | `false` | `true` | `[ALL]` | `[no-new-privileges:true]` | `128` | `127.0.0.1:8080` | None |
| `pos-frontend` | default | `false` | `false` | `[]` | `[]` | `<nil>` | `127.0.0.1:3000` | None |
| `pos-postgres` | default | `false` | `false` | `[]` | `[]` | `<nil>` | None (`5432` closed) | None |
| `pos-gowa-sandbox` | `root` | `false` | `false` | `[]` | `[]` | `<nil>` | None | None |

- **Temuan Positif:** `0` container `privileged`, `0` Docker socket mount, `pos-backend` ter-hardening penuh, `pos-postgres` & `pos-gowa-sandbox` tidak memiliki port host.
- **Hardening Gaps:** `POS-SEC-002` (`pos-gowa-sandbox`) dan `POS-SEC-004` (`pos-frontend`).
