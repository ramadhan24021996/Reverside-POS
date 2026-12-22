# GOWA Audit 05 — Go Unit Test Report

**Tanggal Audit:** 2026-12-20  
**Direktori:** `/home/rama/Documents/GOWA/go-whatsapp-web-multidevice-main`  
**Perintah Aktual:**
```bash
docker run --rm -v "$PWD/src:/src:ro" -w /src golang:1.27.5-alpine3.25 \
  sh -c 'apk add --no-cache gcc musl-dev >/dev/null 2>&1 && CGO_ENABLED=1 go test -count=1 ./...'
```
*(Source di-mount `:ro` untuk menjamin audit strictly read-only terhadap kode GOWA.)*

## 1. Ringkasan Hasil

| Metrik | Nilai |
|---|---|
| Total Packages | **37** |
| **PASS (`ok`)** | **21** |
| **FAIL** | **1** (`pkg/utils` — *environmental failure*) |
| **No Test Files (`?`)** *(tidak dihitung PASS)* | **15** |
| Error Kompilasi | **0** |
| Error SQLite / CGO | **0** |
| Total Durasi | **673s (11m 13s)** |
| Exit Code | `1` (hanya karena `pkg/utils` `:ro` filesystem) |

## 2. Rincian Package

### PASS (21 Packages)
| Package | Durasi |
|---|---:|
| `cmd` | `116.507s` |
| `config` | `0.005s` |
| `infrastructure/chatstorage` | `582.120s` |
| `infrastructure/chatwoot` | `7.408s` |
| `infrastructure/chatwoot/pgimport` | `0.018s` |
| `infrastructure/uiasset` | `0.210s` |
| `infrastructure/voip` | `0.722s` |
| `infrastructure/voip/wire` | `0.004s` |
| `infrastructure/whatsapp` | `308.618s` |
| `pkg/mediastore` | `0.616s` |
| `pkg/metrics` | `0.003s` |
| `pkg/sqlite` | `0.427s` |
| `pkg/sysmetrics` | `0.004s` |
| `ui/mcp` | `0.318s` |
| `ui/mcp/oauth` | `33.076s` |
| `ui/rest` | `449.020s` |
| `ui/rest/helpers` | `0.003s` |
| `ui/rest/middleware` | `0.067s` |
| `ui/websocket` | `0.032s` |
| `usecase` | `139.225s` |
| `validations` | `0.160s` |

### FAIL (1 Package — Environmental Failure)
- `pkg/utils` (`23.745s`):
  - `TestUtilsTestSuite/TestCreateFolder` → `mkdir testdir: read-only file system` (`general_test.go:76`)
  - `TestUtilsTestSuite/TestCreateFolderEdgeCases` → `mkdir test: read-only file system` (`general_test.go:353`)
  - **Root cause:** Bind mount `:ro` yang disengaja untuk keamanan audit read-only; bukan bug source code GOWA.
  - **Rekomendasi:** Pada pipeline CI/retest terkontrol, salin `src` ke direktori kerja writable container (mis. `/tmp/src`) lalu jalankan `go test ./pkg/utils` tanpa mengubah repository.

### No Test Files (15 Packages)
- Root `github.com/aldinokemal/go-whatsapp-web-multidevice`
- `domains/{app,call,chat,chatstorage,device,group,message,newsletter,pagination,send,user}` (11 packages)
- `infrastructure/voip/cmd/bundle`, `pkg/error`, `pkg/pgtest`

## 3. Evaluasi Cakupan Khusus Temuan Patch
- **`GOWA-014` (`src/usecase/send_idempotency.go:150`):** Seluruh package `usecase` **PASS** (139.225s) — patch tidak merusak test existing. **Gap:** `send_idempotency_test.go` belum memiliki test khusus penolakan `ChatJID` berbeda setelah cache eviction / restart.
- **`GOWA-015` (`src/infrastructure/whatsapp/event_handler.go:392-396`):** Seluruh package `infrastructure/whatsapp` **PASS** (308.618s) — patch tidak merusak test existing. **Gap:** belum ada unit test khusus `handleReceipt` dengan `evt.MessageIDs` kosong.
- **Catatan:** Warning SSRF guard pada `pkg/utils` (`refusing to fetch non-public address 169.254.169.254` / `10.2.3.4`) adalah perilaku test yang diharapkan (positif keamanan).
