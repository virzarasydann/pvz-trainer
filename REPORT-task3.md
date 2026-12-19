# Report — Task 3: Plant Slider and Hotkeys (Imitater 48 disabled)

Date: 2026-12-19. Executor: Antigravity (ThinkPad Linux, `virza-thinkpad-x240`).
Plan reference: `PLAN.md` Task 3. Profile consumed: `profile-5f650f52.toml`.
Task 2 baseline: commit `ade15a5` (accepted on Windows PC in `MANUAL-GATE-task2.md`).

## Summary

Implemented only Task 3 (plant slider IDs `0..=52`, `ID: Name` label, `<`/`>` buttons, `PageUp`/`PageDown` hotkeys) on `main`, without merging `wip/tasks-2-5`. Per user instruction, **Imitater (ID 48) stays experimental and disabled** (returns `FeatureError::ImitaterDisabled` with zero memory writes) until runtime planting testing passes. Explode-o-nut (49), Giant Wall-nut (50), Sprout (51), and Backwards Repeater (52) remain selectable and active on the slider.

UI changes in `src/ui.rs` are minimal and functional only (PageUp/PageDown input, active reason text line, hotkey footnote); `DESIGN.md` remains the Task 7 polish spec and nothing conflicts with it.

## Implementation Details

### 1. Held seed writer (`src/features/plant_slider.rs`)
- Validates `plant_id <= 52` first, returning `FeatureError::InvalidPlantId(id)` with zero memory reads or writes for `53..=255`.
- Rejects `plant_id == 48` (Imitater) with `FeatureError::ImitaterDisabled` and zero memory reads or writes while experimental/disabled.
- Reads `board` via `[[0x7296FC] + 0x868]`, then **dereferences** `cursor = read_u32(board + 0x150)` (`CursorObject*`; arithmetic check: `0x15C - 0x150 = 0x0C < 0x30`, so `board + 0x150` is a pointer, not an inline struct).
- Returns `FeatureError::NoActiveBoard` with zero writes if `board == 0` or `cursor == 0`.
- Writes to `cursor` on change only (not every 100 ms, so normal seed-packet picking still works):
  - `+0x28` (`type`, `i32`) = `plant_id as i32`
  - `+0x2C` (`imitater_type`, `i32`) = `-1`
  - `+0x30` (`mode`, `i32`) = `1` (`mode_plant`)
- `+0x24` (`packet_index`) is left untouched (matches `TASK0-REPORT.md`); flagged below for Windows runtime verification.

### 2. Hotkeys (`src/process.rs`, `src/worker.rs`, `src/ui.rs`)
- Added `Win32_UI_Input_KeyboardAndMouse` and `Win32_UI_WindowsAndMessaging` features in `Cargo.toml`.
- `GameProcess::is_foreground()` checks `GetForegroundWindow()` + `GetWindowThreadProcessId()` equals the attached PvZ PID.
- `HotkeyPoller` polls edge-triggered `VK_PRIOR` (`PageUp`, `+1`) and `VK_NEXT` (`PageDown`, `-1`) at 10 Hz only while the game window has focus, so keys typed in other apps do not step the slider. `prev_page_up` / `prev_page_down` are gated with `#[cfg(windows)]` for 0 Linux warnings.
- `src/ui.rs` also handles `egui::Key::PageUp` / `PageDown` when the trainer window itself has focus.
- Stepping across `47 -> 48 -> 49` still works so Explode-o-nut (`49`) and Giant Wall-nut (`50`) stay reachable while `48` writes no memory and shows the experimental warning.

### 3. Worker & Fail-Closed Behavior (`src/worker.rs`)
- Slider activates when attached with a matched profile (and disables on exit/unmatched profile).
- Preserves Task 1 revision 2 `ErrorLogGate` and `ProfileRetryState` (added `slider_error_gate` for unexpected memory errors; `ImitaterDisabled` and `NoActiveBoard` update the UI notice without log spam).
- Bypass, Auto 5, and One hit remain disabled in Task 3.

## Files Added / Changed
- `Cargo.toml` (two Win32 UI features under `cfg(windows)`)
- `src/features/mod.rs` (export `plant_slider`, replace `InvalidImitatedPlantId` with `ImitaterDisabled`)
- `src/features/plant_slider.rs`
- `src/process.rs` (`is_foreground`, `HotkeyPoller`)
- `src/worker.rs` (`apply_slider_plant`, `slider_error_gate`, `HotkeyPoller` polling)
- `src/ui.rs` (`PageUp`/`PageDown` when focused, active slider notice line, hotkey footnote)
- `tests/plant_slider.rs` (5 tests: rejects `53+` with 0 writes, writes normal plant `43`, writes `49` and `50`, rejects `48` with 0 writes, returns `NoActiveBoard` on null cursor with 0 writes)
- `NETHER-CONTEXT.md` (updated status and locked choices)
- `REPORT-task3.md` (this file)

## Verification Evidence (ThinkPad Linux)
- `cargo test`: **25 passed, 0 failed, 0 warnings**:
  - `tests/plant_slider.rs`: 5 passed
  - `tests/features_sun_recharge.rs`: 4 passed
  - `tests/patch_manager.rs`: 5 passed
  - `tests/plants_table.rs`: 4 passed
  - `tests/process_match.rs`: 2 passed
  - `tests/profile_parse.rs`: 2 passed
  - `tests/task1_defects.rs`: 3 passed
- `cargo build --release --target i686-pc-windows-gnu`: succeeded, 0 warnings (`target/i686-pc-windows-gnu/release/pvz-trainer.exe`, 15M).
- R-02 check: `grep -rn "—" src/` returned 0 matches.

## Crashes
None observed in host tests or Windows cross-build. No Windows game run executed yet for Task 3.

## Not Yet Verified (required on Windows before Task 4)
- **Cursor dereference check:** Confirm at runtime that `*[board + 0x150]` gives the live `CursorObject` pointer and shows the held seed on screen immediately.
- **Stale `cursor + 0x24` (`packet_index`) check:** Verify planting from the slider after previously selecting a seed packet does not accidentally trigger cooldown or charge the wrong slot.
- **In-game acceptance (Level 4-9 or normal level):**
  - Slide through the entire `0..=52` range with no crash (both trainer and game).
  - Test `PageUp` / `PageDown` while game has focus (and confirm other apps ignore it).
  - Confirm `48: Imitater` shows the experimental warning and writes nothing to cursor memory.
  - Plant Explode-o-nut (`49`), Giant Wall-nut (`50`), Sprout (`51`), and Backwards Repeater (`52`) without crashing; document actual in-game behavior for tooltip updates in Task 7.
  - Note: planting Cattail directly on land waits for Task 4 Bypass.
- **Carried open items:**
  - Task 1 Step 5 (non-blocker): elevation error message untested (needs UAC approval).
  - Task 2: unaffordable-packet dimming under recharge-only untested (sun remained high in `MANUAL-GATE-task2.md`).
