# ZLibrary Kindle (WAF + Rust daemon)

Standalone Kindle Home-screen app using the kpod-style WAF/KPM architecture. It does not require KOReader or KUAL at runtime. Target: jailbroken Kindle Oasis 3 / `kindlehf`.

**Important:** this is an integration scaffold, not a completed feature-parity port. Read [PORTING_STATUS.md](PORTING_STATUS.md) before building or installing. The supplied Z-Library KOReader plugin source is retained under `reference/` as the migration reference.

## Build on GitHub
1. Create a GitHub repository and upload this folder's contents.
2. Open **Actions → Build ZLibrary for Kindle → Run workflow**.
3. Download the `zlibrary-kindle-kpkg` artifact.

## Local build
`./tools/setup-toolchain.sh && ./tools/pkg-build.sh`

The generated KPM package installs a launcher scriptlet in Kindle Documents and registers a WAF app on Home. Background daemon is a separate process.
