# Multi IT Tool (MIT) — Workspace Working Rules

These rules apply **always** to every change made in this repository (`C:\MyApp\Multi-IT-Tool-(MIT)`).

---

## 1. Automatic Semantic Versioning Rule (`MAJOR.MINOR.PATCH`)

Every time code, features, tools, fixes, or UI text are modified or added, you **MUST** bump the app version and keep all version manifests strictly synchronized:

- **Slot 1 (`MAJOR`, currently `1`)**: Keep **fixed (`1`)** — **NEVER** change unless the user explicitly instructs a major version bump.
- **Slot 2 (`MINOR`)**: Increment by `+1` and reset `PATCH` to `0` (`1.<MINOR+1>.0`) whenever **a new system/feature is added or removed**, or when **catalog tools/datasets or major capabilities are updated**.
- **Slot 3 (`PATCH`)**: Increment by `+1` (`1.<MINOR>.<PATCH+1>`) whenever making **small fixes, bug fixes, minor UI refinements, or wording changes** within the current minor version.

### Files That Must Always Stay Synchronized on Every Bump
1. `package.json` (`"version"`)
2. `package-lock.json` (root package `"version"` fields at top of file)
3. `Cargo.toml` (`[workspace.package] version`) & `Cargo.lock`
4. `src-tauri/Cargo.toml` (`[package] version`)
5. `src-tauri/Cargo.lock` (`[[package]] name = "multi-it-tool" version`)
6. `src-tauri/tauri.conf.json` (`"version"`)

> **Mandatory follow-up on every bump**: Also perform **Section 3 (Automatic Old-Version Build Cleanup)** immediately after bumping/building the new version so stale Rust/Tauri build caches (~1.5 GB per version) do not accumulate.

### Recorded Version Baseline
- `1.0.0` — Initial Electron + React/Vite app (52 tools)
- `1.1.0` — Migrated Desktop Backend from Electron to Rust (Tauri v2)
- `1.2.0` — Split paired tools into 63 standalone entries + OS filtering
- `1.3.0` — Added `DownloadsView`, live percentage progress parsing, and `OSMismatchConfirmModal`
- `1.4.0` — Added native `อัปเดต` support (`winget upgrade` / `brew upgrade` / `wsl --update`)
- `1.5.0` — Added read-only update check on launch/focus (`mit_check_available_updates`) showing `อัปเดต` only when updates exist
- `1.6.0` — Added sequential FIFO install/update queue (`installQueue.ts`) so multiple clicks queue safely one process at a time
- `1.7.0` — Added protected uninstall & residue cleanup (`uninstaller.rs`, `UninstallConfirmModal`) strictly inside three-dot (`...`) menus
- `1.7.1` — Wording adjustment (`ถอนราก` -> `ถอนการติดตั้ง`)
- `1.8.0` — Added `Arduino IDE` and `MariaDB Server` (65 tools) + Windows NSIS clean-uninstall hooks
- `1.9.0` — Added `VMware Workstation Pro` (66 tools: 56 native installable + 10 manual ISO/portal)
- `1.9.1` — Removed `obsidian` from `year1-essentials` Starter Pack ("ชุดนักศึกษา IT ปี 1")
- `1.10.0` — Added `Rust (rustup & Cargo)`, `R (Statistical Computing)`, `RStudio Desktop`, `PHP (Standalone CLI)`, and `Bun (JS/TS Runtime)` (71 tools: 61 native installable + 10 manual ISO/portal)
- `1.10.1` — Tuned default desktop window to centered `1160x720` (`minHeight: 640`, `center: true`) and refined sidebar/header vertical density so all 10 categories fit cleanly
- `1.11.0` — Migrated entire Frontend UI and business logic to Full-Stack Rust (`crates/mit-core` + `crates/mit-ui` Leptos 0.7 CSR WebAssembly), pruned JS runtime dependencies, tuned Cargo release profiles, and moved dev/preview port from `3000` to `1420`
- `1.11.1` — Hardened Full-Rust app (P0–P2): isolated Tauri identifier (`com.mit.multiittool.rust`), local-timezone Thai scan timestamps, strict System Check parser (no prose false positives), backend cancel race guard + overall timeout + cancellable `winget list`, streaming multi-byte UTF-8 & UTF-16LE decoding, non-destructive update-check errors & accurate error progress, version normalization, fine-grained `<For>`/Memo reactivity, modal focus trap/restore, keyboard/menu A11y, zero-FOUC theme init, opt-in VS Code/Cursor deep-clean warning, and 0 clippy warnings
- `1.11.2` — Disk cache, WASM & asset size optimization: tuned root `[profile.release]` (`opt-level = "z"`, keeping `strip = false` for `wasm-bindgen` `target_features` compatibility), disabled incremental caching on release builds (`CARGO_INCREMENTAL=0`), added optional `wasm-opt -Oz` hook & `sourcemap: false` guard, and optimized `public/icons/devicons/linux.svg` from 189.4 KB (712 paths) to 14.0 KB (60 paths)
- `1.12.0` — Phase 1 hardening & Phase 2 features: synced all 61 catalog CLI commands with `INSTALL_SPECS` (`ProjectJupyter.JupyterLab`, Python 3.13, PostgreSQL 17, Kali WSL) + strict parity test; fixed scanner false positives (`winver.exe`, `ServerManager.exe`, WindowsApps Python stub, macOS Apple stubs, Miniconda/Anaconda collision, Kali UTM, Visual Studio Pro/Enterprise) + Windows Registry PATH refresh; improved `winget upgrade --source winget` (35s timeout), reboot-required success (`3010`/`0x8A150011`), Thai exit-code messages, Unix process-group cancellation, Uninstall retry fix, update-error banner, live relative timestamps, repo cleanup & `README.md`; added Catalog status/OS filters, Thai/English search aliases, category-scoped search, expandable Starter Packs (replace/append), `.mitpack.json` Custom Pack export/import, Read-Only Environment Doctor (`mit_run_env_doctor`), app version badge, Toast feedback, and GitHub Actions CI
- `1.12.1` — Disk-bloat & build-cache hardening: set `[profile.dev]` `debug = "line-tables-only"` and third-party/`mit-ui`/`wasm-dev` `debug = 0` in workspace & `src-tauri` `Cargo.toml`, scoped `npm test` & CI to `cargo test -p mit-core` (eliminating multi-GB native `libmit_ui.rlib` artifacts), added `CARGO_TARGET_DIR` support in `scripts/build-wasm.mjs`, expanded Section 3 cache pruning to root `target/` build/incremental folders, and cleaned stale `target/` & `src-tauri/target/` caches
- `1.13.0` — Added Microsoft Store MSIX packaging pipeline (`packaging/msix/AppxManifest.template.xml`, `scripts/build-msix.mjs`, `npm run desktop:msix`) with `runFullTrust` capability, Thai/English resources, exact Store icon assets, Partner Center identity env/secrets support, and automated `.msix` build in `.github/workflows/release.yml`
- `1.14.0` — Added opt-in native Windows Desktop shortcut button (`สร้างทางลัดบน Desktop`) in the sidebar using `IShellLinkW` + `IPersistFile` COM APIs (zero shell execution, supports both MSIX `shell:AppsFolder\<PFN>!App` and standalone Win32 `.exe`) with status detection and Toast feedback
- `1.15.0` — Added one-time Desktop shortcut prompt modal (`DesktopShortcutPromptModal`) on Windows when no Desktop shortcut exists yet, with `สร้างทางลัด` and `ไม่ต้องถามอีก` actions persisted in `localStorage` (`mit_desktop_shortcut_prompt_dismissed`)

---

## 2. Mandatory Security, Privacy & Compliance Audit (Check Every Request)

Before finalizing **any** edit, explicitly audit and confirm in your response that the change does **NOT** conflict with any of the project's rules:

1. **No Arbitrary Shell Execution**: Never spawn `cmd`, `powershell`, `sh`, or `bash` (`-Command`, `/c`) in Rust commands. All OS package operations (`winget`, `brew`, `wsl`) execute directly via `Command::new(bin)` with fixed arguments.
2. **Strict Catalog Allowlist**: All native install, update, uninstall, and scan IPC inputs must validate `tool_id` against `^[a-z0-9][a-z0-9-]{0,63}$` and match hardcoded `INSTALL_SPECS` (or read-only `TOOL_PROBES` / `CLEANUP_SPECS`). Never accept arbitrary paths, URLs, or CLI strings from the frontend.
3. **Explicit User Consent & Legal Compliance (พ.ร.บ. คอมพิวเตอร์ฯ)**:
   - Installs/updates must always go through `InstallConsentModal` (including mandatory checkbox for Cybersecurity tools: `wireshark`, `nmap`, `burpsuite`, `kali-linux`).
   - Uninstalls must remain **only** inside `...` (`MoreHorizontal`) overflow menus and require explicit confirmation in `UninstallConfirmModal`.
   - Protected tools (`windows-terminal`, `wsl-ubuntu`, Windows `kali-linux`, and all 10 manual ISO/portal tools) and user data (`.ssh`, `.gnupg`, `.gitconfig`, `Documents`, `Desktop`, `Downloads`, `VirtualBox VMs`, `htdocs`, `www`, `.ollama/models`, databases, sibling JetBrains IDEs) must never be deleted by automated cleanup.
4. **Single OS Process Mutual Exclusion**: `InstallerState.is_running` (`AtomicBool`) + FIFO sequential queue must ensure at most one OS install/update/uninstall process runs at any moment.
5. **Tauri v2 Least-Privilege Hardening & PDPA Offline-First**: Keep `tauri.conf.json` (`withGlobalTauri: false`, `dragDropEnabled: false`, strict CSP) and `capabilities/default.json` (`core:default`, `main` window only) locked down; never send user or scan telemetry to external servers.

---

## 3. Automatic Old-Version Build Artifact Cleanup on Every Version Bump

Every time the app version is bumped (`Cargo.toml` / `tauri.conf.json`), Cargo generates a brand-new crate hash in `src-tauri/target/` (~1.5 GB per version) and leaves previous versions behind forever. Therefore, on **every version bump** (right after building/verifying the new version, or right after updating the manifests if no build is run), you **MUST** delete all stale artifacts from older versions:

1. **Prune old `multi-it-tool`, `mit-core`, and `mit-ui` Cargo build directories**:
   - In `src-tauri/target/debug/build/multi-it-tool/`, `src-tauri/target/release/build/multi-it-tool/`, `target/debug/build/mit-ui/`, and `target/debug/build/mit-core/` (when present), remove all hash subdirectories from previous versions, keeping **only** the newest build set for the current version.
2. **Prune old Rust incremental compilation caches**:
   - In `src-tauri/target/debug/incremental/`, `target/debug/incremental/`, and `target/wasm-dev/incremental/` (and `release/incremental/` if present), remove all older `multi_it_tool_lib-*`, `multi_it_tool-*`, `build_script_build-*`, `mit_core-*`, and `mit_ui-*` folders from previous versions, keeping **only** the latest active set for the current version.
3. **Remove old installer bundles**:
   - In `src-tauri/target/debug/bundle/` and `src-tauri/target/release/bundle/` (e.g., `nsis/`, `msi/`), delete any built installers (`.exe`, `.msi`, etc.) whose version is older than the newly bumped version (and delete outdated `debug/bundle/` & `debug/nsis/` leftovers).
4. **Safety & Speed Guardrails**:
   - **Keep third-party crate caches**: Do **NOT** delete dependency crate folders (`tauri`, `windows`, `tokio`, etc.) under `src-tauri/target/<profile>/build/` so incremental rebuilds remain fast (unless the user explicitly asks for a full `cargo clean`).
   - **Do not kill an active dev session unexpectedly**: If `multi-it-tool.exe` is currently running, prune only stale older-version folders by timestamp/hash instead of forcibly terminating the app or wiping the active binary. When no `multi-it-tool` process is running, pruning old hashes (or running `cargo clean -p multi-it-tool` before building the new version) is safe.
   - **Never touch project sources or dependencies**: Never delete `src/`, `src-tauri/src/`, `node_modules/`, `.git/`, or any files outside build/temp directories (`src-tauri/target/`, `dist/`, `.aistudio/`).
