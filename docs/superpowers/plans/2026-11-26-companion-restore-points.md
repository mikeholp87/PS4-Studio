# Companion Restore Points Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Before sending a theme to the companion, snapshot all companion themes + `active_theme` into a local checksummed backup, then allow one-click restore — without claiming OS / official home-screen backup.

**Architecture:** Add protocol command `get_theme`; snapshot via list→get→config into `backups` with new `CompanionTheme` category; gate `companion_send_theme` on optional restore point (default on); restore puts themes, sets config, deletes extras.

**Tech Stack:** Rust (`companion_proto`, `console-adapters`, `backups`, Tauri), C host protocol allowlist, Svelte 5 UI, mock-console simulator.

**Spec:** `docs/superpowers/specs/2026-11-26-companion-restore-points-design.md`

## Global Constraints

- Protocol stays **v1**; additive `get_theme` only.
- Honesty copy required on send/restore: companion themes only, not official PS4 home screen or system software.
- If restore point is requested and snapshot fails → **abort send**.
- Empty companion → valid snapshot; restore deletes themes not in snapshot.
- No FTP sweep; no OS image; no Sony backup automation.

## File map

| File | Role |
|---|---|
| `crates/core/src/companion_proto.rs` | Allowlist `get_theme` |
| `apps/ps4-companion/src/proto.c` + host tests | C allowlist parity |
| `simulator/mock-console/src/companion.rs` | `get_theme` handler |
| `crates/console-adapters/src/companion.rs` | `list_themes`, `get_theme`, `get_config`, `set_config`, `delete_theme` helpers |
| `crates/console-adapters/tests/companion_sim.rs` | Snapshot/restore integration tests |
| `crates/backups/src/lib.rs` | `Category::CompanionTheme` |
| `apps/desktop/src-tauri/src/files.rs` | Snapshot + send + restore commands |
| `apps/desktop/src-tauri/src/backups_cmd.rs` | Detect companion backups; wire restore entry |
| `apps/desktop/src-tauri/src/lib.rs` + `build.rs` + capabilities | Register commands |
| `apps/desktop/src/lib/api.ts` | IPC wrappers |
| `apps/desktop/src/lib/components/CompanionDialog.svelte` | Checkbox + restore shortcut |
| `apps/desktop/src/routes/Backups.svelte` | Restore companion snapshot |
| `docs/security.md`, tasks, current-status | Honesty + handoff |

---

### Task 1: Protocol `get_theme` (Rust + C + mock)

**Files:**
- Modify: `crates/core/src/companion_proto.rs`
- Modify: `apps/ps4-companion/src/proto.c`, `apps/ps4-companion/tests/test_proto.c`
- Modify: `simulator/mock-console/src/companion.rs`
- Modify: `crates/console-adapters/src/companion.rs`
- Test: `crates/console-adapters/tests/companion_sim.rs`

**Interfaces:**
- Produces: `Client::get_theme(&mut self, id: &str) -> Result<String, CompanionError>` (JSON text)
- Produces: `Client::list_themes`, `get_config`, `set_config`, `delete_theme` thin wrappers if missing

- [ ] **Step 1:** Add failing companion_sim test: `put_theme` then `get_theme` returns same JSON; unknown id errors.
- [ ] **Step 2:** Add `get_theme` to `COMMANDS` / C allowlist / mock `handle`.
- [ ] **Step 3:** Implement adapter helpers; make tests pass.
- [ ] **Step 4:** `cargo test -p ps4studio-console-adapters --test companion_sim` and `make -C apps/ps4-companion host-test`.
- [ ] **Step 5:** Commit.

---

### Task 2: Backup category + snapshot/restore library helpers

**Files:**
- Modify: `crates/backups/src/lib.rs` (+ unit tests in same crate)
- Create or modify helpers in `apps/desktop/src-tauri/src/files.rs` (or small module `companion_backup.rs` under src-tauri)

**Interfaces:**
- Produces: `Category::CompanionTheme`
- Produces: `snapshot_companion(client, root, label, now) -> Result<Manifest, String>`
- Produces: `restore_companion(client, root, backup_id) -> Result<String, String>`

- [ ] **Step 1:** Add category; ensure serde round-trip in backups tests.
- [ ] **Step 2:** Implement snapshot: list → get each → config:active_theme item with `original = "config:active_theme"`.
- [ ] **Step 3:** Implement restore: verify → put all themes → set_config → delete extras.
- [ ] **Step 4:** companion_sim test: seed two themes → snapshot → put third → restore → match seed.
- [ ] **Step 5:** Commit.

---

### Task 3: Tauri commands + IPC registration

**Files:**
- Modify: `files.rs` (`companion_send_theme` gains `create_restore_point: bool`, returns backup id)
- Add: `companion_restore_backup(backup_id)`
- Modify: `build.rs`, `lib.rs`, `capabilities/default.json`
- Modify: `api.ts`
- Test: extend `ipc_tests` in `lib.rs` if feasible

- [ ] **Step 1:** Wire commands; default restore point true from UI.
- [ ] **Step 2:** Abort send when restore point requested and snapshot fails.
- [ ] **Step 3:** Audit `companion_snapshot` / `companion_send_theme` / `companion_restore`.
- [ ] **Step 4:** `cargo test -p ps4-studio` (or workspace) for ipc_tests.
- [ ] **Step 5:** Commit.

---

### Task 4: UI (Companion dialog + Backups)

**Files:**
- Modify: `CompanionDialog.svelte`
- Modify: `Backups.svelte`
- Copy strings per spec

- [ ] **Step 1:** Checkbox “Create a restore point first (recommended)” default on; honesty note.
- [ ] **Step 2:** Pass flag to `companionSendTheme`; show backup id on success.
- [ ] **Step 3:** Backups: restore companion snapshot action + confirm copy.
- [ ] **Step 4:** Optional “Restore last companion snapshot…” in dialog.
- [ ] **Step 5:** `pnpm -r check && pnpm -r lint`.
- [ ] **Step 6:** Commit.

---

### Task 5: Docs + gates

**Files:**
- Modify: `docs/security.md`, `docs/tasks.md`, `docs/current-status.md`, `README.md` (one honesty line)

- [ ] **Step 1:** Document companion restore points; restate non-OS scope.
- [ ] **Step 2:** Full gates: `cargo test --workspace`, clippy, `pnpm -r check/lint/test`, `make host-test`.
- [ ] **Step 3:** Commit + push to main if requested.

---

## Done when

- Simulator: snapshot → overwrite → restore restores prior companion theme set and active theme.
- Send with restore point on cannot proceed if `get_theme` fails.
- UI never claims official home screen / OS backup.
- All listed gates green.
