# Current status

Project page: https://mikeholp87.github.io/PS4-Studio/ (`site/` + Pages workflow).

Companion restore points (2026-11-26): optional snapshot (default on) of companion themes + `active_theme` before send; restore via Backups / companion dialog. Honest UI: companion themes only — not official PS4 home screen or system software. Spec/plan under `docs/superpowers/`.

All phases P0–P8 are implemented to the level the dev environment allows. **Release prep complete; not yet published, and nothing has been validated on real hardware.**

Works (simulator-verified): discovery, Remote Play launcher, diagnostics, Dashboard Studio (+ send to companion with restore points), File Manager (read-only default, plan/confirm/apply, backups before overwrite), Homebrew inventory/checksums/guarded copy, Backups (incl. companion snapshots), companion pairing + theme transfer, Console UI simulation, first-run welcome, notes.
Artifacts: `.deb` builds via `cd apps/desktop/src-tauri && cargo tauri build --bundles deb`.
Quality: 88 cargo tests, vitest 31+3, clippy/eslint/svelte-check clean (Playwright not re-run this pass).
Open items: see the P8 entry in docs/tasks.md ("NOT done / limits" and "Next").
Run e2e: `cd apps/desktop && PW_CHROMIUM=$HOME/.cache/ms-playwright/chromium-1254/chrome-linux64/chrome pnpm e2e`
