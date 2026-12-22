# PERFORMANCE & LOAD REPORT (PHASE 10)

- **Environment:** Container terisolasi (`pos-p10-be` + `pos-p10-pg`, DB `pos_dev_test`, loopback `127.0.0.1:18085`).
- **Staged Load Levels:** `c=1, 5, 10, 20` concurrent workers (`0` error di seluruh level).

## Hasil Pengukuran

| Endpoint | Concurrency | Requests | RPS | p50 | p95 | p99 | Errors |
|---|---:|---:|---:|---:|---:|---:|---:|
| `/health` | 1 | 10 | `1498.0` | `0.5ms` | `0.7ms` | `0.7ms` | `0` |
| `/health` | 5 | 25 | `2751.6` | `1.7ms` | `1.8ms` | `1.8ms` | `0` |
| `/health` | 10 | 50 | `2984.1` | `2.7ms` | `3.6ms` | `3.8ms` | `0` |
| `/health` | 20 | 60 | `2724.2` | `5.0ms` | `7.1ms` | `7.1ms` | `0` |
| `/api/v1/products` | 1 | 10 | `195.9` | `4.7ms` | `8.8ms` | `8.8ms` | `0` |
| `/api/v1/products` | 5 | 25 | `77.9` | `69.1ms` | `135.2ms` | `138.5ms` | `0` |
| `/api/v1/products` | 10 | 50 | `99.5` | `107.4ms` | `141.9ms` | `148.4ms` | `0` |
| `/api/v1/products` | 20 | 60 | `87.4` | `128.1ms` | `426.9ms` | `668.1ms` | `0` |
| `/api/v1/reports/dashboard` | 1 | 5 | `27.7` | `13.2ms` | `129.0ms` | `129.0ms` | `0` |
| `/api/v1/reports/dashboard` | 5 | 15 | `594.6` | `6.6ms` | `13.0ms` | `13.0ms` | `0` |
| `/api/v1/reports/dashboard` | 10 | 20 | `77.3` | `123.7ms` | `132.1ms` | `132.1ms` | `0` |
| `/api/v1/reports/dashboard` | 20 | 20 | `169.8` | `8.5ms` | `115.8ms` | `115.8ms` | `0` |

- **Database connections observed:** `PG_CONNS=16` (sesuai `max_connections=15` SQLx pool + 1 koneksi psql probe).
- **Integritas bisnis di bawah concurrency (Batch A):** `0` double-charge (`10x` CASH same key), `0` double-booking (`5x` DINE_IN same table).
- **Status:** **`PASS`** *(catatan: pada skala >20 concurrent users, pertimbangkan menaikkan pool `max_connections` & menambahkan index/cache menu jika diperlukan).*
