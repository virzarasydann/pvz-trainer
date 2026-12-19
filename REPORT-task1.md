# Report — Task 1: Rust Skeleton (revision 2, review defects fixed)

Date: 2026-12-19. Executor: Antigravity (ThinkPad Linux, `virza-thinkpad-x240`).
Plan reference: `PLAN.md` Task 1. Profile consumed: `profile-5f650f52.toml`.
Supersedes initial `REPORT-task1.md` after Muse review.

## Summary

Fixed all five minor defects flagged by Muse in Task 1 without starting Task 2 on `main` or modifying `src/ui.rs`. Re-ran the full test suite and rebuilt the 32-bit Windows release binary via `i686-pc-windows-gnu`.

Note on `DESIGN.md`: `DESIGN.md` is acknowledged as the Task 7 polish spec (`#0B0C0E` chrome, `#121316` pane, `rgba(255,255,255,.07)` hairlines, `#5E6AD2` indigo reserved for active/primary state, Inter 13px, tabular-nums, 32-36px rows, pill tags, kbd chips, 120ms transitions, reduced-motion, WCAG AA). `src/ui.rs` was not modified in this pass, so no UI changes conflict with it.

Note on local WIP: prior Tasks 2 to 4 commits and Task 5 draft written before the review message arrived are parked on local-only branch `wip/tasks-2-5` (not pushed to `origin`). `main` and `origin/main` stay at Task 1 until Muse approves this report.

## Defects Fixed (with evidence)

1. **10 Hz attach/profile error log spam (`src/worker.rs`)**
   - Problem: `Profile load failed` logged unconditionally on failure, and alternating attach errors could repeat at 10 Hz.
   - Fix: Added `ErrorLogGate` (`attach_error_gate` and `profile_error_gate`). Identical consecutive error strings are suppressed until the error text changes, the operation succeeds (`Ok(proc)` / `Ok(_)`), or the game exits.
   - Evidence: `tests/task1_defects.rs::error_log_gate_suppresses_repeated_identical_errors` (PASS) + code inspection of `apply_profile_lookup` and `run_worker`.

2. **Profile-load error without retry (`src/worker.rs`)**
   - Problem: On `load_profile_for_hash` error, `manager = Some(PatchManager::new(proc))` prevented re-running the profile lookup even after the user fixed or added `profile-*.toml`.
   - Fix: Added `ProfileRetryState` (`PROFILE_RETRY_INTERVAL = 2s`) and `apply_profile_lookup`. While attached with `active_profile.is_none()`, the worker retries `load_profile_for_hash` every 2 seconds without calling `OpenProcess` or re-hashing the `.exe` at 10 Hz. Resets cleanly on game exit.
   - Evidence: `tests/task1_defects.rs::profile_retry_waits_for_interval_and_resets_cleanly` (PASS) + code inspection of `run_worker`.

3. **`query_main_module` did not verify module name (`src/process.rs`)**
   - Problem: Returned the first `Module32FirstW` entry without checking that its name matched the target `.exe`.
   - Fix: Passed `exe_name` into `query_main_module(pid, exe_name)`, looped `Module32FirstW`/`Module32NextW`, checked exact case-insensitive match via `is_matching_module_name(&mod_name, exe_name)`, and returned `AttachError::Os("Main module '...' not found...")` if no match exists.
   - Evidence: `tests/task1_defects.rs::matches_exact_module_name_case_insensitively` (PASS) + `Module32NextW` signature verified against cached `windows-0.58.0` crate source + `i686-pc-windows-gnu` release build.

4. **`allocate_code_cave` leak when address exceeds `u32` (`src/process.rs`)**
   - Problem: On 64-bit Windows, returning `Err` from `u32::try_from(addr)` skipped `VirtualFreeEx`, leaking the remote allocation.
   - Fix: Calls `VirtualFreeEx(self.handle(), ptr, 0, MEM_RELEASE)` before returning `Err(ProcessError::Os("Allocated address ... exceeds 32-bit range; allocation freed"))`.
   - Evidence: Verified by code inspection and `i686-pc-windows-gnu` compile. Runtime triggering is unreachable on 32-bit `i686` targets and unexecuted on Linux.

5. **Inaccurate LIFO claim in `REPORT-task1.md`**
   - Problem: Revision 1 stated `restore`, `restore_all`, and `Drop` all restore LIFO.
   - Correction: In `src/patch.rs`, `restore(id)` removes the requested patch directly by ID (`self.applied.remove(idx)`, arbitrary order). Only `restore_all()` (and `Drop`, which calls `restore_all()`) pops patches in LIFO order.

## Files Changed in Revision 2
- `src/process.rs` (`is_matching_module_name`, `query_main_module` iteration + name check, `allocate_code_cave` free on overflow)
- `src/worker.rs` (`ErrorLogGate`, `ProfileRetryState`, `apply_profile_lookup`, clean reset on exit)
- `tests/task1_defects.rs` (3 unit tests written RED first, then GREEN)
- `REPORT-task1.md` (this file)

## Test & Build Evidence

- **TDD RED:** `cargo test --test task1_defects` failed before production edits (`E0432`: `is_matching_module_name`, `ErrorLogGate`, `ProfileRetryState` not found).
- **TDD GREEN + full host suite:** `cargo test` passed **16/16 tests, 0 failed, 0 warnings**:
  - `tests/patch_manager.rs`: 5 passed
  - `tests/plants_table.rs`: 4 passed
  - `tests/process_match.rs`: 2 passed
  - `tests/profile_parse.rs`: 2 passed
  - `tests/task1_defects.rs`: 3 passed
- **Windows cross-build (mingw):** `cargo build --release --target i686-pc-windows-gnu` exited 0 with 0 warnings; output `target/i686-pc-windows-gnu/release/pvz-trainer.exe` (14M).
- **R-02 check:** No UI copy changed; label `ID: Name` kept per review decision.

## Previously Verified (unchanged from revision 1 + `MANUAL-GATE-task1.md`)

- `MANUAL-GATE-task1.md` records Windows PC manual gate run from CI artifact (`6f4bd1b`): 300x420 undecorated window, attached to `PlantsVsZombies.exe` pid 9728, hash `5f650f52`, profile matched, screenshot `evidence/manual-gate-matched.jpg`, user attestation for float/minimize/close/restart checks.

## Not Yet Re-verified on Windows After Revision 2

- Live Windows smoke test of the revised `query_main_module` loop, `ErrorLogGate` under elevation/access-denied, and 2s `ProfileRetryState` recovery when fixing or dropping a `profile-*.toml` file while attached.
- Runtime triggering of `allocate_code_cave` overflow free path (64-bit-only edge case; CI and mingw target 32-bit `i686`).
- Tasks 2 to 6 are paused on `main` pending Muse approval of this report.
