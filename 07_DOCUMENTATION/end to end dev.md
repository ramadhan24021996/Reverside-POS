# MASTER EXECUTION
# END-TO-END DEV HARDENING & QUALITY ASSURANCE

Project:
`/home/rama/Documents/POS`

Branch:
`main`

Baseline HEAD:
`c95c674ac27a23545500a085f9243a760ad49e62`

## OBJECTIVE

Execute the complete remaining DEV hardening workflow in one coordinated execution to minimize repeated instructions and token consumption.

Scope:

1. Git checkpoint.
2. Dependency security remediation.
3. Frontend automated testing.
4. Backend regression.
5. Database validation.
6. Security validation.
7. Stability and crash audit.
8. Performance testing.
9. Final DEV readiness assessment.

Do not stop between successful tasks merely to request approval again. Continue automatically while all safety gates pass.

## PHASE A — GIT CHECKPOINT

Execute the seven structured commits documented in:

`07_DOCUMENTATION/DEV/DEV_PHASE3_5_GIT_CHECKPOINT_AUDIT.md`

Rules:
- Never use `git add .` or `git add -A`.
- Stage files explicitly.
- Exclude:
  - `docker-compose.yml.backup-gowa`
  - `docker-compose.gowa.sandbox.yml.backup`
  - `go-whatsapp-web-multidevice-main.zip`
- Inspect `install.sh` before deciding whether to commit.
- Never commit secrets, `.env*`, private keys, database dumps, or build artifacts.
- Inspect staged changes before every commit.
- Record all seven commit hashes.
- Stop if unexpected sensitive files