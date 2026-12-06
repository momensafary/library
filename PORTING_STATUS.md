# Porting status — read before installing

This repository is the first native Kindle WAF/KPM integration scaffold, based on the supplied kpod architecture. It is **not yet a feature-complete Z-Library port**. The original KOReader plugin is preserved under `reference/zlibrary.koplugin/` for module-by-module migration.

## Current implementation
- Kindle WAF app registration and Home-screen launcher scriptlet.
- KPM manifest, install/uninstall lifecycle and persistent `/mnt/us/zlibrary` layout.
- Separate Rust LIPC daemon process, status polling and command transport.
- WAF screens for Search, Browse, Favorites, Downloads and Settings.
- GitHub Actions cross-build workflow for `kindlehf` and KPM packaging.

## Not implemented yet (do not mistake UI placeholders for working features)
- Z-Library domain/mirror discovery and challenge handling.
- Authentication/session persistence and account validation.
- Search, pagination, categories, booklists, recommendations and metadata extraction.
- Book details, cover retrieval/cache, favorites persistence and history.
- Download queue, retry/resume, integrity checks, author folders and file-manager refresh.
- Plugin preferences, localization, cache policy, OTA/update notices and diagnostics.

The daemon currently accepts commands and records their names; it deliberately reports that the engine is pending rather than pretending to perform network operations. The full port requires translating the Lua modules in `reference/zlibrary.koplugin/zlibrary/` into Rust and adding contract tests for each public plugin operation. Keep credentials out of logs and store secrets with mode 0600.

## Next engineering milestones
1. Port `api_transport.lua`, `api_core.lua`, `api_shared.lua`, `api_mirrors.lua`, `discovery.lua` and `api_login.lua`; implement bounded HTTP, redirects, cookies and challenge states.
2. Port `api_books.lua`, `api_downloads.lua`, `plugin_search.lua`, `plugin_browse.lua` and `ui_categories.lua`; add JSON command/result schemas.
3. Port details, favorites, history, cache, cover cache and download integrity/resume.
4. Connect WAF result rendering and detail screens to daemon status/events; add device-side tests on Oasis 3.
5. Verify firmware compatibility, KPM install/upgrade/uninstall, sleep/wake and downloads continuing with WAF closed.

## Build
Run `./tools/setup-toolchain.sh`, then `./tools/pkg-build.sh`. GitHub Actions runs the same build and uploads a `.kpkg` artifact. A successful CI build proves compilation/package creation, **not** runtime compatibility or feature completeness.
