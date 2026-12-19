# Report — Task 3: Plant Slider and Hotkeys (revision 2, review defects fixed)

Date: 2026-12-19. Executor: Antigravity (ThinkPad Linux, `virza-thinkpad-x240`).
Plan reference: `PLAN.md` Task 3. Profile consumed: `profile-5f650f52.toml`.
Task 2 baseline: commit `ade15a5` (accepted on Windows PC in `MANUAL-GATE-task2.md`).
Supersedes revision 1 (`d53b3b4`) after Muse code review.

## Summary

Fixed all four minor defects raised in Muse's review of `REPORT-task3.md` revision 1. **Imitater (ID 48) stays experimental and disabled** (zero memory writes), Explode-o-nut (`49`) and Giant Wall-nut (`50`) remain active on the slider, `PageUp`/`PageDown` remain edge-triggered only when PvZ is foreground (or trainer focused), and Task 4 has **not** started. `DESIGN.md` remains the Task 7 polish spec and `src/ui.rs` was not modified in revision 2.

## Review Defects Fixed (with evidence)

1. **Misleading `"Enter a level to apply held seed."` message (`src/worker.rs`)**
   - Problem: Moving the slider on the menu did not queue an apply on level entry, so the message implied behavior that did not happen.
   - Decision & Fix: Changed the message to `"No active level. Move slider or press PageUp/PageDown inside a level."` instead of auto-applying on level creation (avoids writing `cursor.mode = 1` prematurely during the Choose Your Seeds screen before the player finishes picking seeds).
   - Evidence: Code inspection of `apply_slider_plant` in `src/worker.rs`.

2. **`refresh_feature_availability` cleared `slider.reason` on attach (`src/worker.rs`)**
   - Problem: If `48: Imitater` was saved as `selected_plant_id` across restarts, `refresh_feature_availability` (and the matched branch in `apply_profile_lookup`) overwrote `slider.reason` with `None`, hiding the disabled reason until the slider moved.
   - Fix: Added `pub fn initial_slider_reason(plant_id: u8) -> Option<String>` sharing `IMITATER_DISABLED_REASON` and called it in both `apply_profile_lookup` and `refresh_feature_availability`.
   - Evidence: `tests/plant_slider.rs::initial_slider_reason_preserves_imitater_disabled_notice` (PASS).

3. **Stale warning text for ID 48 in `src/plants.rs`**
   - Problem: Still told readers it must write `+0x2C`, contradicting the current disabled design.
   - Fix: Updated to `"Experimental: disabled (no memory written) because writing type ID 48 alone crashes when planted. Stays disabled until runtime planting test passes."`
   - Evidence: `src/plants.rs` updated; `tests/plants_table.rs` still green (4/4).

4. **Safer cursor write order (`src/features/plant_slider.rs`)**
   - Problem: Wrote `type (+0x28)` before `imitater_type (+0x2C)`, leaving a brief window with the new type paired with a stale imitater field.
   - Fix: Now writes `imitater_type (+0x2C) = -1` first, then `type (+0x28) = plant_id`, and `mode (+0x30) = 1` last.
   - Evidence: `tests/plant_slider.rs::writes_normal_plant_to_held_cursor_object` asserts exact `write_log` order `[(cursor + 0x2C, -1), (cursor + 0x28, 43), (cursor + 0x30, 1)]` (PASS).

## Files Changed in Revision 2
- `src/features/plant_slider.rs` (write order: `+0x2C`, `+0x28`, `+0x30`)
- `src/plants.rs` (updated ID 48 warning text)
- `src/worker.rs` (`initial_slider_reason`, shared `IMITATER_DISABLED_REASON`, honest `NoActiveBoard` notice)
- `tests/plant_slider.rs` (write-order assertion + `initial_slider_reason` test)
- `REPORT-task3.md` (this file)

## Verification Evidence (ThinkPad Linux)
- **TDD RED:** `cargo test --test plant_slider` failed before production edits (`E0432`: `initial_slider_reason` not found).
- **TDD GREEN + full suite:** `cargo test` passed **26 passed, 0 failed, 0 warnings**:
  - `tests/plant_slider.rs`: 6 passed
  - `tests/features_sun_recharge.rs`: 4 passed
  - `tests/patch_manager.rs`: 5 passed
  - `tests/plants_table.rs`: 4 passed
  - `tests/process_match.rs`: 2 passed
  - `tests/profile_parse.rs`: 2 passed
  - `tests/task1_defects.rs`: 3 passed
- **Windows cross-build (mingw):** `cargo build --release --target i686-pc-windows-gnu` succeeded, 0 warnings (`target/i686-pc-windows-gnu/release/pvz-trainer.exe`, 15M).
- **R-02 check:** `grep -rn "—" src/` returned 0 matches.

## Crashes
None observed in host tests or Windows cross-build. No Windows game run executed yet on revision 2.

## Not Yet Verified (Windows acceptance required by Muse before Task 4)
- **Cursor pointer dereference `*[board + 0x150]`:** Still an inference from static offsets (`0x15C - 0x150 = 0x0C < 0x30`) until Windows acceptance proves the held seed renders on the cursor and plants correctly.
- Slide across `0..=52` with no crash (trainer or game).
- Held seed visibly updates on cursor; plant from slider after previously selecting a seed packet (verify whether untouched `cursor + 0x24` `packet_index` affects cooldown/sun).
- Plant `49: Explode-o-nut`, `50: Giant Wall-nut`, `51: Sprout`, and `52: Backwards Repeater`; record actual in-game behavior for Task 7 tooltips.
- Verify `48: Imitater` refuses to write memory and keeps its disabled reason visible when already selected at attach.
- Test `PageUp`/`PageDown` while PvZ has focus (and verify other apps ignore it).
- **Carried open items:**
  - Task 1 Step 5 (non-blocker): elevation error message untested (needs UAC approval).
  - Task 2: unaffordable-packet dimming under recharge-only untested (`MANUAL-GATE-task2.md`).
