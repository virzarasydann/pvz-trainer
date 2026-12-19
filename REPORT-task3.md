# Report — Task 3: Seed-Bank Plant Slider and Hotkeys (revision 3, redesign)

Date: 2026-12-19. Executor: Antigravity (ThinkPad Linux, `virza-thinkpad-x240`).
Plan reference: `PLAN.md` Task 3 (amended by user clarification 2026-12-19).
Profile consumed: `profile-5f650f52.toml`.
Supersedes revision 2 (`d244ced`). Task 4 has **not** started.

## Why Revision 2 Was Redesigned (Crash Root Cause)

- **Observed on Windows (rev 2):** Dereferencing `*[board + 0x150]` worked (Plantern `25` appeared on cursor and planted) and Imitater `48` was properly rejected. However, when the user started a level without Kernel-pult, slid to `34: Kernel-pult`, and planted directly from the cursor, the game crashed with **Fatal Error**.
- **Probable cause (no stack trace captured yet):** Writing `cursor` (`+0x2C`, `+0x28`, `+0x30`) without updating `cursor + 0x24` (`packet_index`) or matching a packet in the seed bank left `packet_index` stale/inconsistent when the game ran planting completion and seed-bank cooldown bookkeeping.
- **User-clarified design:** The slider must change the **plant type of the selected seed packet in the seed bank** (IDs `0..=52`), NOT write held-seed fields on the cursor. The player picks a packet, slides the slider to transform that packet, then clicks the packet and plants normally through the game's own code path.

## New Design (`src/features/plant_slider.rs`, `src/worker.rs`)

### 1. Target slot resolution
`set_packet_plant` targets the first **populated** (`type` in `0..=52`) slot (`0..10`) from:
1. `cursor.packet_index` (`*[board + 0x150] + 0x24`), if `cursor != 0` and in `0..10`.
2. `last_clicked_slot` tracked by the 10 Hz worker whenever `cursor.mode == 1` and `cursor.packet_index` is in `0..10` (cleared on game exit or `board == 0`).
3. `settings.target_seed_slot` (default `0`, first packet in the seed bank).
If none is populated, returns `FeatureError::NoActiveSeedSlot` with zero memory writes.

### 2. Direct packet write vs `SetType` (`0x494760`)
- **Decision:** Write directly to `seed_bank` packet memory (`*[board + 0x15C] + 0x28 + slot * 0x50`) in safe order:
  1. `+0x38` (`imitater_type`, `i32`) = `-1`
  2. `+0x34` (`type`, `i32`) = `plant_id as i32`
- **Why not call `SetType` (`0x494760`) yet:** `profile-5f650f52.toml` records only the address `0x494760`, with no disassembly, prologue bytes, or verified calling convention. Invoking it blindly via remote thread/code cave would violate the fail-closed rule and risk crashing.
- **Cursor untouched:** Never writes `cursor + 0x24/+0x28/+0x2C/+0x30`, so normal packet-click and planting paths always keep cursor and seed-bank state consistent.
- **Imitater / bounds:** Rejects `plant_id >= 53` (`InvalidPlantId`) and `plant_id == 48` (`ImitaterDisabled`) **before any memory read or write**. Explode-o-nut (`49`), Giant Wall-nut (`50`), Sprout (`51`), and Backwards Repeater (`52`) remain active on the slider.
- **Cooldown untouched:** Does not reset `+0x24/+0x28/+0x48/+0x49` (Task 2's Unlimited recharge handles that when checked).
- **UI feedback (no `src/ui.rs` changes, keeps `DESIGN.md` clean for Task 7):** Existing slider reason line shows `"Slot N set to ID: Name. Click packet to plant."` on success, `IMITATER_DISABLED_REASON` on ID 48 (including at attach via `initial_slider_reason`), and honest notices for `NoActiveBoard` / `NoActiveSeedSlot`.
- **Fallback if Windows runtime test shows stale icon/state:** Dump disassembly of `SetType` (`0x494760`) and `SeedPacket` render/click callers so we can switch to a verified hook/call in a follow-up patch.

### 3. Hotkey polling fix (`src/process.rs`)
- **Problem found:** `poll_step` only checked `GetAsyncKeyState(...) & 0x8000` every 100 ms. A short key tap or synthetic keypress (`SendInput`) finishing between two 100 ms polls returned `0` on both polls and was dropped completely.
- **Fix:**
  - Always calls `GetAsyncKeyState(VK_PRIOR)` and `GetAsyncKeyState(VK_NEXT)` (even while unfocused) so latched `0x0001` bits from other apps are drained before PvZ regains focus.
  - Extracted pure `HotkeyPoller::step_from_raw_states(game_focused, up_state, dn_state)`: triggers on rising down edge (`0x8000 && !prev`) **or** short tap completed between polls (`!down && 0x0001`). Held keys step once only.
- **Caveat (not assumed):** `0x0001` can be cleared if another process polls `GetAsyncKeyState`, and Windows UIPI blocks synthetic input across differing integrity levels. Re-test on Windows with both physical and synthetic keys.

## Files Changed in Revision 3
- `src/features/mod.rs` (added `FeatureError::NoActiveSeedSlot`)
- `src/features/plant_slider.rs` (redesigned from cursor write to seed-bank packet write + slot resolution)
- `src/process.rs` (`HotkeyPoller::step_from_raw_states` catching `0x0001` + draining while unfocused)
- `src/worker.rs` (tracks `last_clicked_slot`, calls `set_packet_plant`, updated status notice)
- `tests/plant_slider.rs` (7 tests covering bounds, Imitater 48 disabled, write order, cursor untouched, 49/50, slot resolution, empty slot rejection, `initial_slider_reason`, `HotkeyPoller` synthetic tap + unfocused drain)
- `NETHER-CONTEXT.md` (updated status and locked decision)
- `REPORT-task3.md` (this file)

## Verification Evidence (ThinkPad Linux)
- **TDD RED:** `cargo test --test plant_slider` failed before production edits (`E0425` missing `set_packet_plant`, `E0599` missing `NoActiveSeedSlot` and `step_from_raw_states`).
- **TDD GREEN + full suite:** `cargo test` passed **27 passed, 0 failed, 0 warnings**:
  - `tests/plant_slider.rs`: 7 passed
  - `tests/features_sun_recharge.rs`: 4 passed
  - `tests/patch_manager.rs`: 5 passed
  - `tests/plants_table.rs`: 4 passed
  - `tests/process_match.rs`: 2 passed
  - `tests/profile_parse.rs`: 2 passed
  - `tests/task1_defects.rs`: 3 passed
- **Windows cross-build (mingw):** `cargo build --release --target i686-pc-windows-gnu` succeeded, 0 warnings (`target/i686-pc-windows-gnu/release/pvz-trainer.exe`, 15M).
- **R-02 check:** `grep -rn "—" src/` returned 0 matches.

## Crashes
- Revision 2 crashed on Windows with Fatal Error when planting `34: Kernel-pult` from cursor (see root cause above).
- Revision 3: none observed in host tests or Windows cross-build; Windows game re-test pending.

## Not Yet Verified (Windows acceptance required by Muse before Task 4)
- Start level without Kernel-pult, select a packet, slide to `34: Kernel-pult`, confirm packet visibly updates (check sprite, cost, clickability), click packet and plant normally: **no crash**, planted plant is Kernel-pult.
- Repeat after clicking a non-first slot (e.g. slot 3) to prove `cursor.packet_index` / `last_clicked_slot` targets the clicked slot (not always slot 1).
- Slide through `0..=52` without crash; test `49: Explode-o-nut`, `50: Giant Wall-nut`, `51: Sprout`, `52: Backwards Repeater` and note actual behavior for Task 7 tooltips.
- Verify `48: Imitater` refuses to write memory and keeps its disabled notice visible (including at attach).
- Re-test `PageUp`/`PageDown` while PvZ has focus with both real and synthetic keys (and verify unfocused apps drain without firing on refocus).
- Confirm whether direct packet writes leave any stale packet icon/cost/recharge state (if so, dump `SetType 0x494760` disassembly).
- **Carried open items:**
  - Task 1 Step 5 (non-blocker): elevation error message untested (needs UAC approval).
  - Task 2: unaffordable-packet dimming under recharge-only untested (`MANUAL-GATE-task2.md`).
