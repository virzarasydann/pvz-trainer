# Report — Task 3: Seed-Bank Plant Slider, Hotkeys, and DESIGN.md UI (revision 4)

Date: 2026-12-19. Executor: Antigravity (ThinkPad Linux, `virza-thinkpad-x240`).
Plan reference: `PLAN.md` Task 3 (amended in this commit to seed-bank packet-transform design).
Profile consumed: `profile-5f650f52.toml`.
Supersedes revision 3 (`b3ce19d`). Task 4 has **not** started.

## Summary

1. Amended `PLAN.md` Task 3 and Global Constraints so the plan and reports agree on the **seed-bank packet-transform** design (no longer held-seed cursor writes).
2. Fixed Tier 1 slot resolution so `cursor.packet_index` is only trusted when `cursor.mode == 1` (`mode_plant`), preventing stale `packet_index` values from silently overriding `last_clicked_slot`.
3. Documented the revision 2 Fatal Error root cause explicitly as a **probable hypothesis** (no stack trace captured).
4. Applied **`DESIGN.md`** directly to `src/ui.rs` (user requested applying it now instead of waiting for Task 7), with three captured Linux screenshots attached in `evidence/`.
5. Left the repository tree completely clean with zero untracked leftover files.

## Revision 2 Crash Root Cause (Hypothesis)

- **Observed on Windows (rev 2):** `*[board + 0x150]` worked (Plantern `25` rendered on cursor and planted) and Imitater `48` was rejected. When the user started a level without Kernel-pult, slid to `34: Kernel-pult`, and planted directly from the cursor, the game crashed with **Fatal Error**.
- **Probable hypothesis (NOT proven fact; no stack trace captured):** Writing `cursor` (`+0x2C`, `+0x28`, `+0x30`) without updating `cursor + 0x24` (`packet_index`) or matching a seed-bank packet left cursor/packet state inconsistent during planting completion.

## Fixes in Revision 4

1. **`PLAN.md` amended to packet-transform:** Updated Global Constraints, File Structure, Task 3 steps/interfaces/acceptance, and `ID: Name` / `DESIGN.md` UI note.
2. **Tier 1 slot resolution gated on `cursor.mode == 1` (`src/features/plant_slider.rs`):**
   - `resolve_target_slot` now calls `read_selected_cursor_slot` (`require_plant_mode = true`) instead of passing `false`.
   - TDD RED: `ignores_stale_cursor_packet_index_when_not_in_plant_mode` failed with `left: 1, right: 2`.
   - TDD GREEN: with `mode == 0` and stale `packet_index == 1`, resolver skips tier 1 and selects `last_clicked_slot = Some(2)`.
3. **`DESIGN.md` applied immediately (`src/ui.rs`, `examples/ui_preview.rs`, `tests/ui_design.rs`):**
   - See full visual details and screenshots in the `DESIGN.md` section below.
4. **Two Windows test workflows documented below.**

## Design Summary (Seed-Bank Packet Transform)

- **Slot resolution (populated slot `type` in `0..=52` only):**
  1. `cursor.packet_index` (`*[board+0x150]+0x24`), **only when `cursor.mode == 1`**
  2. `last_clicked_slot` (recorded by 10 Hz worker when `cursor.mode == 1` and `idx` in `0..10`; cleared on exit / `board == 0`)
  3. `settings.target_seed_slot` (default `0`)
  - If none populated: `FeatureError::NoActiveSeedSlot` with zero writes.
- **Direct packet write vs `SetType` (`0x494760`):** Writes `imitater_type (+0x38) = -1`, then `type (+0x34) = plant_id` directly to `*[board+0x15C]+0x28+slot*0x50`. Never touches cursor fields or packet cooldown fields. `SetType 0x494760` is not called yet because its disassembly, prologue bytes, and calling convention are not in `profile-5f650f52.toml` (fail-closed).
- **Imitater (48) & bounds:** `>= 53` rejected (`InvalidPlantId`, 0 writes); `48` stays experimental and disabled (`ImitaterDisabled`, 0 writes); `49..=52` stay active.
- **Hotkey polling (`src/process.rs`):** Always calls `GetAsyncKeyState` even unfocused (drains stale `0x0001`), triggering on rising `0x8000` or short tap `(!down && 0x0001)`. Caveat: `0x0001` can be cleared by other processes, and UIPI can block synthetic input across integrity levels.

## `DESIGN.md` Visual Implementation & Screenshots

- **Colors:** Chrome `#0B0C0E`, pane `#121316`, hover `#1A1B20`, hairline `rgba(255,255,255,.07)`, unchecked checkbox border `#3F4452`, indigo `#5E6AD2` strictly for attached dot, checked checkbox fill, `on` pill dot, slider active fill, and keyboard focus ring. All text/UI pairs verified WCAG AA (lowest normal text `#858B97` on `#121316` = `5.43:1`; white check on `#5E6AD2` = `4.70:1`; `#5E6AD2` non-text on `#121316` = `3.95:1`).
- **Type:** Runtime lookup for `Inter` (`Inter-Regular.ttf` / `Inter-Medium.ttf` / `Inter.ttf`) beside exe or OS fonts, falling back safely to `Segoe UI` (Windows) / `LiberationSans` / `DejaVuSans` (Linux) / bundled egui font. Monospace reserved for tabular-nums build hash prefix and plant ID (`0:`, `34:`, `48:`).
- **Density & layout (300x420, always-on-top, undecorated):** 36px draggable header (monochrome leaf mark, `PvZ Trainer`, `−`/`×` line icons), 38px status row, five 34px selectable rows (checkbox + label + hairline pill `on`/`off`/`n/a` with dot), slider section (`Plant seed`, conditional amber `experimental` pill for ID 48, `PgUp`/`PgDn` kbd chips, `<` / `>` chevrons, centered `ID: Name`, slim flat range track), quiet footer row with ellipsis + tooltip.
- **Motion:** 120ms (`0.12s`) hover/checkbox/dot transitions; disabled (`0.0s`) when `prefers-reduced-motion` is detected (`SPI_GETCLIENTAREAANIMATION` on Windows, `gtk-enable-animations` on Linux, or `PREFERS_REDUCED_MOTION=1` / `NO_ANIMATION=1`).
- **Screenshots (captured on Linux X11):**
  - Real running binary (`Attach error` / `n/a` state): `evidence/ui-design-preview.png`
  - Exact `TrainerApp` rendered with attached/active sample (`on`, `off`, `n/a`, `5f650f52`, `34: Kernel-pult`): `evidence/ui-design-active.png`
  - Exact `TrainerApp` rendered with `48: Imitater` (`experimental` pill + amber footer warning): `evidence/ui-design-imitater.png`
- Visual fixes caught from inspecting the initial captures: fixed premultiplied `CHIP_BORDER` blending on unchecked checkbox (`#3F4452`) and restored `max_width` inside `LayoutJob.wrap` so long footer messages elide cleanly with `…`.

## Verification Evidence (ThinkPad Linux)
- **TDD RED:** `tests/plant_slider.rs::ignores_stale_cursor_packet_index_when_not_in_plant_mode` failed (`left: 1, right: 2`); `tests/ui_design.rs` failed (`E0432`) before `src/ui.rs` changes.
- **TDD GREEN + full suite:** `cargo test` passed **31 passed, 0 failed, 0 warnings** (re-run verified below before commit).
- **Windows cross-build (mingw):** `cargo build --release --target i686-pc-windows-gnu` succeeded, 0 warnings.
- **R-02 check:** `grep -rn "—" src/` returned 0 matches.
- **Windows SSH deploy & startup check (`DESKTOP-PQ65FJS`):**
  - Deployed via `scp` to `C:\Users\VirzaAbsyar\pvz-trainer\`.
  - SHA-256 verified matching ThinkPad via `certutil`:
    - `pvz-trainer.exe` (`14,753,374` bytes): `b771aec906559e96aafe0f6174a9a8c2bd8cfef24afcc89dab92bc070f77b6d0`
    - `profile-5f650f52.toml` (`3,548` bytes): `e4ff55a1a7273ae685bfe37d7ca8eb0d4399744797dff71926061307348beccb`
  - Launched in interactive desktop (`Console`, Session 1) via temporary scheduled task (task deleted right after launch).
  - Running as PID `15100` (`48.3 MB` RAM); `C:\Users\VirzaAbsyar\pvz-trainer\pvz-trainer.log` shows: `INFO pvz_trainer: Starting PvZ Trainer v0.1.0` with no errors or warnings. (`PlantsVsZombies.exe` was not running at check time.)

## Windows Acceptance Checklist for Muse (rev 3/4 build)
1. **Kernel-pult without crash:** Start level without Kernel-pult, pick a packet, slide to `34: Kernel-pult`, plant -> no crash, Kernel-pult spawns.
2. **Non-first slot:** Click e.g. slot 3, transform via slider -> slot 3 changes, not slot 1.
3. **Workflow A (cancel then re-click):** Click packet -> slide -> right-click cancel -> click packet again -> plant -> plants new type cleanly.
4. **Workflow B (plant directly while holding old type):** Click packet -> slide -> plant immediately from cursor still holding old type -> confirm no crash/Fatal Error and verify packet holds new type for next click.
5. **Range & special plants:** Slide `0..=52` without crash; plant `49: Explode-o-nut`, `50: Giant Wall-nut`, `51: Sprout`, `52: Backwards Repeater` and document behavior; confirm `48: Imitater` writes nothing and keeps disabled warning (including at attach).
6. **Packet visuals & cooldown:** Transform a packet currently on cooldown; inspect sprite icon, sun cost, and clickability (if stale, dump `SetType 0x494760` disassembly).
7. **Hotkeys:** `PageUp`/`PageDown` while PvZ focused (physical and synthetic keys) and confirm unfocused apps drain cleanly.
8. **Visual check on Windows:** Verify `DESIGN.md` window renders cleanly at 100% / 125% / 150% DPI with `Segoe UI` (or `Inter` if installed), hover/toggle transitions smooth, and `prefers-reduced-motion` instant.
- **Carried open items:** Task 1 elevation error message (needs UAC); Task 2 unaffordable-packet dimming under recharge-only.
