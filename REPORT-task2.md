# Report — Task 2: Unlimited Sun and Unlimited Recharge

Date: 2026-12-19. Executor: Antigravity (ThinkPad Linux, `virza-thinkpad-x240`).
Plan reference: `PLAN.md` Task 2. Profile consumed: `profile-5f650f52.toml`.
Task 1 baseline: commit `a7910b4` (revision 2 passed Muse review; 10/10 attach/detach cycles recorded in `MANUAL-GATE-task1.md`).

## Summary

Implemented only Task 2 (Unlimited sun and Unlimited recharge) on `main`, without merging `wip/tasks-2-5`. Kept `src/ui.rs` untouched so nothing conflicts with `DESIGN.md` (reserved for Task 7 polish). Both features fail closed against the verified Task 0 signatures before enabling, and tick errors are gated by `ErrorLogGate` to prevent 10 Hz log spam.

## Implementation Choices (against `PLAN.md` and `TASK0-REPORT.md`)

### 1. Unlimited sun (`src/features/sun.rs`)
- Mechanism: Periodic write at ~10 Hz through the runtime-proven board chain `[[0x7296FC] + 0x868] + 0x5578`, skipping cleanly when `lawn == 0` or `board == 0`.
- Frozen value: `profile.sun.sun_cap` = **`9990`** (`0x2706`), matching `AddSun` (`0x41E6E0`) cap in `TASK0-REPORT.md`, **not** `9999` (avoids wrap/clamp mismatch when collecting a sun orb).
- Fail-closed verification: Before enabling, `verify_profile` reads and compares `AddSun` (`0x41E6E0`: `01 88 78 55 00 00`) and `SpendSun` store (`0x41E846`: `89 B7 78 55 00 00`). Any mismatch keeps the checkbox disabled with the exact reason tooltip.
- Uncheck / close: Stops writing immediately; no executable code bytes are modified, so normal sun spend/pickup resumes on the next action.

### 2. Unlimited recharge (`src/features/recharge.rs`)
- Mechanism: Periodic reset at ~10 Hz over `board + 0x15C` (`seed_bank`), packets at `seed_bank + 0x28`, stride `0x50`, max `10` slots.
- Slot safety guard: Reads `type` (`i32` at `+0x34`) and skips any slot outside `0..=52` (`MAX_PLANT_ID`), leaving empty slots (`-1`) and invalid/unloading values untouched.
- Fields written on occupied slots:
  - `+0x24` (`recharge_counter`, `i32`) = `0`
  - `+0x28` (`recharge_total`, `i32`) = `0`
  - `+0x48` (`active`, `u8`) = `1`
  - `+0x49` (`refreshing`, `u8`) = `0`
- Fail-closed verification: Before enabling, `verify_profile` verifies `0x491E4C` bytes match `ff 47 24`.
- Uncheck / close: Stops resetting packets. The plant definition table (`0x71E9F0 + 0x14`) is never modified, so subsequent placements start normal cooldowns.
- Runtime risk to verify on Windows (not assumed): setting `total = 0` and `active = 1` every 100 ms must be tested in game for (a) cooldown progress bar rendering without divide-by-zero when `refreshing == 0`, (b) packets that the player cannot afford when Unlimited sun is off, and (c) Imitater / upgrade / Cob Cannon packets.

### 3. Worker integration (`src/worker.rs`)
- Preserved Task 1 revision 2 fixes (`ErrorLogGate`, `ProfileRetryState`, `apply_profile_lookup`).
- When a 2-second profile retry succeeds with `Some(profile)`, `refresh_feature_availability` runs so Sun and Recharge unlock without restarting the trainer or game.
- Added `sun_tick_error_gate` and `recharge_tick_error_gate` so transient tick errors log once per distinct message instead of at 10 Hz.
- Bypass, Auto 5, One hit, and the plant slider remain disabled in Task 2.

## Files Added / Changed
- `src/features/mod.rs` (`FeatureError`, `verify_bytes`, `read_board`)
- `src/features/sun.rs`
- `src/features/recharge.rs`
- `src/lib.rs` (export `pub mod features;`)
- `src/worker.rs` (verification, toggle handling, 10 Hz ticks, tick error gates)
- `tests/features_sun_recharge.rs` (4 tests covering sun mismatch, sun freeze + null board, recharge mismatch, recharge occupied vs empty vs out-of-range slots)
- `NETHER-CONTEXT.md` (updated status and locked choices)
- `REPORT-task2.md` (this file)

## Self-Review Against `PLAN.md` Task 2 and `TASK0-REPORT.md`
- Addresses match `profile-5f650f52.toml` and `TASK0-REPORT.md` verbatim (`0x7296FC`, `+0x868`, `+0x5578`, `0x41E6E0`, `0x41E846`, `9990`, `0x15C`, `+0x28`, stride `0x50`, `+0x24`, `+0x28`, `+0x34`, `+0x48`, `+0x49`, `0x491E4C`).
- Note on API shape: per Task 1 ruling (`PatchManager<B: MemoryBackend>` owns `B`), `set_enabled` takes `(&mut PatchManager<impl MemoryBackend>, &BuildProfile, bool)` instead of separate `(&mut GameProcess, &mut PatchManager, bool)`.
- `wip/tasks-2-5` was **not** merged; only the Task 2 feature/test files were brought in, plus the `0..=52` packet guard and tick error gates.
- `src/ui.rs` untouched (no conflict with `DESIGN.md`).

## Verification Evidence (ThinkPad Linux)
- `cargo test`: **20 passed, 0 failed, 0 warnings**:
  - `tests/features_sun_recharge.rs`: 4 passed
  - `tests/patch_manager.rs`: 5 passed
  - `tests/plants_table.rs`: 4 passed
  - `tests/process_match.rs`: 2 passed
  - `tests/profile_parse.rs`: 2 passed
  - `tests/task1_defects.rs`: 3 passed
- `cargo build --release --target i686-pc-windows-gnu`: succeeded, 0 warnings (`target/i686-pc-windows-gnu/release/pvz-trainer.exe`, 15M).

## Crashes
None observed in host tests or Windows cross-build. No Windows game run executed yet for Task 2.

## Not Yet Verified (required on Windows before Task 3)
- **Task 2 Step 3 (in-game acceptance):** Plant ten expensive plants in a row with Unlimited sun on and confirm sun stays at `9990` (capture screenshot); plant the same seed five times in five seconds with Unlimited recharge on and confirm no greyed packet, no crash, and no bar rendering glitch (capture screenshot). Also test Unlimited recharge **without** Unlimited sun to confirm `active = 1` does not allow spending below 0 or break unaffordable packet dimming.
- **Task 2 Step 4 (restore gate):** Uncheck both mid-level and verify normal sun deduction and normal recharge cooldown return; close the trainer mid-level and verify the game continues normally.
- **Open Task 1 Step 5 item (non-blocker):** Elevation error message untested because it requires UAC approval from the user.
