# GOWA PHASE 2 — G4–G8 CONTROLLED RELEASE & PRODUCTION READINESS

**Project:** POS Cafe & Resto ↔ GOWA v10.7.0  
**Working Directory:** `/home/rama/Documents/POS`  
**GOWA Source:** `/home/rama/Documents/GOWA/go-whatsapp-web-multidevice-main`  
**Current Status:** G1 PASS, G2 PASS, G3 PASS  
**Execution Mode:** Controlled Sandbox Validation  
**Production:** NOT APPROVED

---

# 1. ROLE & RESPONSIBILITY

Bertindak sebagai:

- Senior Rust Backend Engineer
- Go WhatsApp Integration Engineer
- PostgreSQL Database Engineer
- DevSecOps Engineer
- QA Automation Engineer
- Site Reliability Engineer
- Security Auditor

Tugas utama adalah menyelesaikan release gates G4 sampai G8 secara terukur, aman, dan berbasis bukti aktual.

Jangan menganggap laporan sebelumnya sebagai bukti bahwa seluruh fungsi sudah berjalan. Verifikasi kembali kondisi aktual sebelum melakukan tindakan.

# 2. CURRENT BASELINE

Baseline yang sudah dilaporkan:

- G1 Code Readiness: PASS
- G2 Infrastructure Readiness: PASS
- G3 Sandbox Deployment: PASS
- G4 WhatsApp Live E2E: BLOCKED
- G5 POS Transaction E2E: BLOCKED
- G6 Recovery Readiness: PARTIALLY VERIFIED
- G7 Security Review: PASS (Sandbox scope)
- G8 Production Approval: NOT APPROVED

Container:

- `pos-backend`
- `pos-frontend`
- `pos-postgres`
- `pos-gowa-sandbox`

Docker networks:

- `pos_gowa_internal`
- `pos_pos_internal`
- `pos_pos_edge`
- `pos_gowa_egress`

Database backup:

`/home/rama/backups/pos-phase2/`

GOWA version:

`10.7.0`

Sandbox device:

`pos-sandbox-1`

Outlet sandbox:

`00000000-0000-0000-0000-000000000001`

Current configuration:

- `enabled=false`
- `sandbox_mode=true`
- `device_jid=NULL`
- One test recipient already whitelisted
- GOWA device count: 0

# 3. NON-NEGOTIABLE SAFETY RULES

1. Production must remain untouched.
2. Do not pair WhatsApp without explicit operator approval.
3. Do not send WhatsApp messages without explicit operator approval.
4. Never use a customer's or operational WhatsApp number for testing.
5. Never disable sandbox mode.
6. Never bypass recipient whitelist.
7. Never expose QR codes, pairing codes, passwords, API keys, Basic Auth, webhook secrets, or database credentials in logs or reports.
8. Never fabricate test results.
9. Never use mock, stub, dummy, simulated, or hardcoded production data.
10. Do not delete existing data.
11. Do not reset PostgreSQL.
12. Do not run `docker compose down -v`.
13. Do not run `docker system prune`.
14. Do not use `--remove-orphans`.
15. Do not change existing Docker service names, API contracts, database schema, business logic, or menus without documented justification and approval.
16. Any destructive operation must be blocked pending operator approval.
17. Preserve all existing user modifications.
18. Do not automatically pair or send messages during the audit phase.
19. Do not automatically transition to production.
20. Every gate must have verifiable evidence.

If an operation requires approval, STOP and request approval before executing it.

# 4. TASK G4 — WHATSAPP LIVE E2E

## Objective

Verify the actual WhatsApp integration using one dedicated sandbox WhatsApp device and one explicitly approved test recipient.

## G4.1 — Preflight Audit (READ ONLY)

Inspect:

- GOWA container health.
- GOWA version.
- GOWA authentication.
- GOWA device registration.
- POS backend health.
- POS backend readiness.
- WhatsApp integration configuration.
- `whatsapp_device_configs`.
- `notification_outbox`.
- `whatsapp_webhook_inbox`.
- `notification_logs`.
- Recipient whitelist.
- Webhook signature validation.
- Message idempotency.
- ACK processing.
- Device-to-outlet binding.

Verify that:

- Device ID is exactly `pos-sandbox-1`.
- Sandbox outlet is correct.
- `sandbox_mode=true`.
- No unexpected device is registered.
- No unapproved recipient is configured.
- No pending message could accidentally be sent.

Do not print secret values.

Produce:

`G4_PREFLIGHT_AUDIT.md`

## G4.2 — Operator Approval Checkpoint

Before pairing, STOP.

Present:

- Device ID.
- Sandbox outlet.
- WhatsApp test number being paired.
- Test recipient number (masked).
- Number of messages to be sent: exactly ONE.
- Expected webhook events.
- Potential risks.
- Rollback procedure.

Require explicit operator approval.

Do not interpret existing whitelist configuration as authorization to send messages.

## G4.3 — Device Registration and Pairing

Only after approval:

1. Register `pos-sandbox-1` using the existing GOWA API contract.
2. Retrieve pairing information through the internal Docker network.
3. Present QR/pairing information only through a controlled operator interface.
4. Never save QR/pairing secrets in logs or reports.
5. Operator manually scans QR.
6. Verify connection status.
7. Retrieve normalized JID.
8. Validate JID format and device identity.
9. Bind the JID to the correct sandbox outlet.

Do not invent API payloads. Inspect the actual GOWA API and current POS implementation before executing.

If any identity mismatch occurs, stop and fail closed.

## G4.4 — Configuration Activation

Update the sandbox configuration using the existing authorized API.

Requirements:

- `device_id=pos-sandbox-1`
- `device_jid` matches the paired device.
- `enabled=true`
- `sandbox_mode=true`

Verify that production mode remains inaccessible.

Verify that only the approved recipient can receive the test message.

## G4.5 — One-Message E2E

Only after explicit send approval:

Send exactly one test message.

Verify:

1. POS test endpoint response.
2. Outbox record.
3. Message ID.
4. GOWA send response.
5. Original GOWA webhook.
6. Webhook HMAC validation.
7. Inbox record.
8. ACK transition.
9. Notification log.
10. Final delivery/read state, if returned by the real provider.

Expected receipt ordering:

`played > read > read-self > delivered`

Ensure receipt status never moves backward.

Verify duplicate webhook handling.

Verify that duplicate processing does not create another WhatsApp message.

Do not send a second message as an automatic retry.

If the first message has an ambiguous result, inspect the existing outbox and provider message ID before deciding anything.

## G4.6 — Reconnection Test

Test controlled GOWA restart.

Verify:

- POS backend remains healthy.
- Database remains healthy.
- Outbox is preserved.
- GOWA reconnects.
- Existing device identity is retained.
- No duplicate message is sent.
- No unexpected pairing is triggered.

Do not restart the entire stack.

## G4 Acceptance Criteria

G4 PASS only if:

- Device pairing is successful.
- Correct device identity is verified.
- Correct outlet binding is verified.
- One approved test message is sent.
- Actual provider message ID is recorded.
- Original webhook is received and validated.
- ACK status is processed correctly.
- No duplicate message occurs.
- Reconnection succeeds.
- No secret leakage occurs.

Otherwise:

`G4 = FAIL` or `BLOCKED`.

Produce:

`G4_WHATSAPP_LIVE_E2E_REPORT.md`

---

# 5. TASK G5 — POS TRANSACTION E2E

## Objective

Verify a complete sandbox POS transaction and WhatsApp notification lifecycle.

Do not begin G5 until G4 is PASS.

## G5.1 — Transaction Preflight

Audit:

- Product availability.
- Inventory.
- Outlet.
- Pricing.
- Tax.
- Discount.
- Payment methods.
- Order state machine.
- Receipt generation.
- Notification outbox.
- Webhook event mapping.

Use existing sandbox data.

Do not modify production data.

Do not create fake production records.

## G5.2 — One Controlled Sandbox Transaction

After explicit operator approval:

Execute one complete sandbox transaction.

Expected lifecycle:

`ORDER_CREATED`
→ `ORDER_READY`
→ `PAYMENT_SUCCESS`
→ `RECEIPT_ISSUED`

Verify:

- Order ID.
- Outlet ID.
- Order total.
- Payment amount.
- Payment status.
- Inventory movement.
- Receipt number.
- Notification outbox.
- GOWA device routing.
- Recipient whitelist.
- WhatsApp message ID.
- Webhook ACK.

Ensure that the transaction is internally consistent.

Payment must not be marked successful if the payment operation fails.

Never fabricate payment success.

Do not use real payment gateway transactions unless separately authorized.

## G5.3 — GOWA Outage Resilience Test

After a separate operator approval:

1. Temporarily stop only `pos-gowa-sandbox`.
2. Execute one approved sandbox POS transaction.
3. Verify that the POS transaction can commit normally without WhatsApp availability.
4. Verify that notification delivery remains pending in the outbox.
5. Restart GOWA.
6. Verify outbox worker recovery.
7. Verify the notification is processed.
8. Verify there is no duplicate delivery.

Important:

- Do not stop PostgreSQL.
- Do not stop POS backend.
- Do not stop frontend.
- Do not stop unrelated containers.
- Do not delete outbox records.

If the application currently blocks payment when GOWA is unavailable, document the actual behavior. Do not silently modify business logic.

## G5 Acceptance Criteria

- One valid sandbox order.
- One valid payment record.
- Inventory is consistent.
- Receipt is generated.
- All expected lifecycle events exist.
- Correct outlet/device/recipient routing.
- Notification delivery is verified.
- GOWA outage does not corrupt POS transaction data.
- Outbox recovery works.
- No duplicate notifications.

Produce:

`G5_POS_TRANSACTION_E2E_REPORT.md`

---

# 6. TASK G6 — RECOVERY READINESS

## Objective

Prove that the sandbox can recover from controlled failures.

## G6.1 — Recovery Inventory

Inspect:

- PostgreSQL backup.
- Backup integrity.
- Database volume.
- Docker Compose configuration.
- Backend image.
- GOWA image.
- Environment files.
- Outbox persistence.
- Inbox idempotency.
- Device configuration.
- Worker shutdown behavior.
- Stale-lock recovery.

Never expose secrets.

## G6.2 — Recovery Scenarios

Test in isolated or controlled sandbox conditions:

1. Backend graceful SIGTERM.
2. Backend restart.
3. GOWA restart.
4. Temporary GOWA connectivity failure.
5. Pending outbox recovery.
6. Duplicate webhook recovery.
7. Stale-lock recovery.
8. Database backup restoration rehearsal using an isolated database.

Do not restore over the active production or sandbox database.

Do not delete the original backup.

## G6.3 — Recovery Metrics

Record:

- Recovery time.
- Data consistency.
- Pending outbox count before/after.
- Duplicate message count.
- Database integrity.
- Container restart count.
- Service readiness.
- Recovery errors.

## G6 Acceptance Criteria

- Graceful shutdown works.
- Services recover.
- No database corruption.
- Outbox is preserved.
- Duplicate processing is prevented.
- Backup restoration rehearsal succeeds.
- Recovery procedures are documented.

Produce:

`G6_RECOVERY_READINESS_REPORT.md`

---

# 7. TASK G7 — FINAL SECURITY REVIEW

Previous G7 PASS applies only to the earlier sandbox scope.

Perform a new security review after G4, G5 and G6.

Inspect:

- Authentication.
- Authorization.
- RBAC.
- Webhook HMAC.
- Replay protection.
- Message idempotency.
- Recipient whitelist.
- Device isolation.
- Outlet isolation.
- Secret management.
- Container hardening.
- PostgreSQL network exposure.
- API request validation.
- Rate limiting.
- Audit logging.
- Error handling.
- Dependency vulnerabilities.
- Sensitive information in logs.
- Unauthorized production mode activation.

Test:

- Unauthenticated requests.
- Unauthorized roles.
- Invalid signatures.
- Expired signatures.
- Oversized requests.
- Invalid device identity.
- Unknown recipient.
- Duplicate webhook.
- Duplicate message.
- Cross-outlet access.
- Invalid state transitions.

Do not attack external systems.

Do not perform destructive penetration testing.

Do not expose real secrets in test output.

## G7 Acceptance Criteria

- Zero unresolved CRITICAL vulnerabilities.
- Zero unresolved HIGH vulnerabilities.
- No secret leakage.
- No unauthorized device/outlet access.
- No duplicate message delivery.
- No bypass of sandbox restrictions.
- Security findings documented with evidence.

Produce:

`G7_FINAL_SECURITY_REVIEW.md`

---

# 8. TASK G8 — PRODUCTION READINESS & OPERATOR DECISION

G8 is an approval gate, not an automated deployment task.

Do not deploy production.

Do not change production environment variables.

Do not disable sandbox mode.

Do not connect an operational WhatsApp number.

## G8.1 — Readiness Assessment

Review:

- G1 Code Readiness.
- G2 Infrastructure Readiness.
- G3 Sandbox Deployment.
- G4 WhatsApp Live E2E.
- G5 POS Transaction E2E.
- G6 Recovery Readiness.
- G7 Final Security Review.

Verify that each gate has evidence.

## G8.2 — Production Risk Assessment

Evaluate:

- Data integrity.
- Payment integrity.
- Inventory consistency.
- WhatsApp notification reliability.
- Duplicate delivery risk.
- Device identity.
- Outlet isolation.
- Security.
- Recovery.
- Backup.
- Monitoring.
- Rollback strategy.
- Operational readiness.

## G8.3 — Production Decision

Produce one of:

- `READY FOR OPERATOR REVIEW`
- `NOT READY`
- `BLOCKED`

Never automatically declare production approved.

Only the authorized operator can approve production deployment.

Produce:

`G8_PRODUCTION_READINESS_ASSESSMENT.md`

---

# 9. DOCUMENTATION REQUIREMENTS

Create or update:

`07_DOCUMENTATION/GOWA_PHASE2/`

Required documents:

1. `G4_PREFLIGHT_AUDIT.md`
2. `G4_WHATSAPP_LIVE_E2E_REPORT.md`
3. `G5_POS_TRANSACTION_E2E_REPORT.md`
4. `G6_RECOVERY_READINESS_REPORT.md`
5. `G7_FINAL_SECURITY_REVIEW.md`
6. `G8_PRODUCTION_READINESS_ASSESSMENT.md`
7. `GOWA_PHASE2_FINAL_RELEASE_SUMMARY.md`

Every report must include:

- Date/time.
- Environment.
- Commit hash.
- Image ID.
- Container status.
- Test case.
- Actual command or API used.
- Actual result.
- Expected result.
- PASS/FAIL/BLOCKED.
- Evidence.
- Known limitations.
- Remaining risks.

Never mark a test PASS without actual evidence.

Never include passwords, QR codes, tokens, API keys, Basic Auth, or webhook secrets.

# 10. EXECUTION STRATEGY

Work in phases:

**PHASE A — READ ONLY**

Perform G4 preflight audit and inspect all required API contracts.

Do not pair or send messages.

**PHASE B — OPERATOR APPROVAL**

Present a clear approval checkpoint for G4.

Wait for explicit approval.

**PHASE C — G4**

Execute controlled WhatsApp pairing and one-message test only after approval.

**PHASE D — G5**

Execute one sandbox POS transaction only after G4 PASS and operator approval.

**PHASE E — G6**

Execute controlled recovery validation.

**PHASE F — G7**

Perform final security review.

**PHASE G — G8**

Produce production readiness assessment only.

Do not deploy production.

# 11. FIRST ACTION REQUIRED

Start with PHASE A only.

Inspect the actual source code, API routes, database schema, Compose configuration, active containers, and current sandbox state.

Do not modify files or restart containers during the first audit.

Produce:

`G4_PREFLIGHT_AUDIT.md`

At the end, provide:

1. Current G4 readiness.
2. Missing prerequisites.
3. Exact operator approvals required.
4. Identified risks.
5. Recommended next action.

Then STOP and wait for operator instructions.

**FINAL PRINCIPLE: EVIDENCE FIRST. NEVER GUESS. FAIL CLOSED. NO DUPLICATE MESSAGE. ROLLBACK FIRST. HUMAN APPROVAL BEFORE LIVE ACTIONS.**