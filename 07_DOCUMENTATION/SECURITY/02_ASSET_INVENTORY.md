# 02 — ASSET INVENTORY (SEC-0 BASELINE)

| Asset | Image ID / Version | Status | Host Ports | Hardening Metadata |
|---|---|---|---|---|
| `pos-backend` | `sha256:43d7532214c6...` | `running (healthy)`, `Restarts=0` | `127.0.0.1:8080->8080` | `User=appuser`, `ReadOnly=true`, `CapDrop=[ALL]`, `Pids=128` |
| `pos-frontend` | `sha256:b13877b10519...` | `running (healthy)`, `Restarts=0` | `127.0.0.1:3000->80` | Nginx (`server_tokens off`, CSP, `X-Frame-Options: DENY`), `CapDrop=[]`, `ReadOnly=false` |
| `pos-postgres` | `postgres:16-alpine` (`sha256:38fc304aa5b1...`) | `running (healthy)`, `Restarts=0` | None (`5432/tcp` internal only) | `pos_cafe_resto`, `MAX_MIG=8`, `TABLES=58` |
| `pos-gowa-sandbox` | `sha256:ad575af148e0...` | `running (healthy)`, `Restarts=0` | None (internal only) | `User=root`, `ReadOnly=false`, `CapDrop=[]`, `Pids=<nil>` |

## Docker Networks
- `pos_pos_internal` (`Internal=true`)
- `pos_gowa_internal` (`Internal=true`)
- `pos_pos_edge` (`Internal=false`)
- `pos_gowa_egress` (`Internal=false`)
- `pos_default` (`Internal=false`)

## PostgreSQL Roles (Read-Only)
- Database / User: `pos_cafe_resto` / `pos_user`
- Role flags: `super=true | createrole=true | createdb=true | login=true` *(lihat `POS-SEC-001`)*
