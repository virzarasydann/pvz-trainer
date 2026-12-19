# Report — Task 4: Placement Prerequisite and Full Terrain Bypass

Date: 2026-12-19. Executor: Antigravity (ThinkPad Linux, `virza-thinkpad-x240`).
Plan reference: `PLAN.md` Task 4 (amended 2026-12-19 for full terrain bypass).
Profile consumed: `profile-5f650f52.toml`. Disassembly checked: `evidence/canplantat.asm`.
Task 3 baseline: commit `cdaa64e` (`MANUAL-GATE-task3.md`).

## Summary

Implemented only Task 4 (placement prerequisite + full terrain bypass) on `main`, without merging `wip/tasks-2-5` (only `src/features/bypass.rs` and `tests/bypass.rs` were brought in from `3543113`, plus `PlacementTerrainSection` in `src/profile.rs` and wiring in `src/worker.rs`). `src/ui.rs` required no changes because the `Bypass prerequisites` row and `on`/`off`/`n/a` pill were already wired to worker availability.

Deployed the freshly compiled release binary directly to Windows (`DESKTOP-PQ65FJS`, `C:\Users\VirzaAbsyar\pvz-trainer\`) via SSH and verified its SHA-256 and startup log. Task 5 has **not** started.

## Five Corrected Patch Sites (`TASK0-REPORT.md` & `evidence/canplantat.asm`)

| Patch ID | Address | Original bytes | Patched bytes | Purpose |
|---|---|---|---|---|
| `bypass_is_upgrade` | `0x46B980` | `83 F8 28` | `32 C0 C3` | `IsUpgrade` returns 0 so upgrade plants (40-47) plant without prerequisites on empty tiles |
| `bypass_pool_check` | `0x410BDD` | `75 27` | `EB 27` | Skips return-11 pool rejection so ordinary plants place in pool without Lily Pad |
| `bypass_roof_check` | `0x410C45` | `75 0F` | `EB 0F` | Skips return-5 roof rejection so plants place on roof without Flower Pot |
| `bypass_water_plant_gate` | `0x410E4D` | `75 0F` | `EB 0F` | Corrected address (not `0x410E4B`); lets Lily Pad / Tangle Kelp / Sea-shroom plant on land and roof |
| `bypass_spike_terrain` | `0x410BB0` | `74 11` | `EB 20` | Single `jmp 0x410BD2`; skips pool and roof rejections while keeping the under-plant load (`edx`) at `0x410BD2` |

### Safety & Restore Guarantees
- **Fail closed (all-or-nothing):** `verify_profile` and `set_enabled(..., true)` verify **all five** original byte sequences before patching any site. If `placement.terrain` is missing or any single site mismatches, zero bytes are patched and the UI checkbox stays disabled (`n/a`) with the mismatch reason tooltip.
- **Rollback on partial write error:** If `PatchManager::apply` fails mid-batch, any sites already applied in that call are immediately restored in reverse order.
- **Restore on uncheck and close:** `set_enabled(..., false)` restores all applied sites in reverse order; closing the trainer invokes `PatchManager::drop` -> `restore_all()` (LIFO). If the game exits while bypass is active, the worker drops stale state via `discard_all()` without writing to a dead handle.
- **Occupied-tile rules intact:** The occupied-tile branch (`0x410D71` -> return `1` at `0x410E84`), forbidden tiles, and Pumpkin / Coffee Bean / Grave Buster paths are untouched.

### Static Disassembly Note (`evidence/canplantat.asm`)
- At `0x410E1C`..`0x410E30`, inside the special-mode branch reached when `*(byte*)(board + 0xA4 -> +0x934) != 0` (`0x410DDF`), Cattail (`0x2B`) still calls `is_pool` (`0x40F6F0`) and rejects land with return `1`. Normal Adventure levels take `0x410DE8` -> `0x410E32` (return `0`, OK). Leaving `0x410E1C` unpatched for v1; report if any special mode blocks Cattail on land.

## Files Added / Changed
- `src/features/bypass.rs` (5-site fail-closed verifier, atomic apply + rollback, reverse restore)
- `src/features/mod.rs` (export `bypass`)
- `src/profile.rs` (`PlacementTerrainSection`, `PlacementSection::terrain`)
- `src/worker.rs` (verify + toggle wiring for `BypassPrerequisites`)
- `tests/bypass.rs` (2 tests: applies/restores all 5 sites identically; fails closed with zero partial patch on 1-site mismatch)
- `NETHER-CONTEXT.md`, `REPORT-task4.md`

## Verification Evidence (ThinkPad Linux & Windows SSH)
- **Host tests:** `cargo test` passed **33 passed, 0 failed, 0 warnings**:
  - `tests/bypass.rs`: 2 passed
  - `tests/plant_slider.rs`: 8 passed
  - `tests/ui_design.rs`: 3 passed
  - `tests/features_sun_recharge.rs`: 4 passed
  - `tests/patch_manager.rs`: 5 passed
  - `tests/plants_table.rs`: 4 passed
  - `tests/process_match.rs`: 2 passed
  - `tests/profile_parse.rs`: 2 passed
  - `tests/task1_defects.rs`: 3 passed
- **Windows cross-build (mingw):** `cargo build --release --target i686-pc-windows-gnu` succeeded, 0 warnings.
  - SHA-256: `5b4681d8a698d6a547f0bfc04487158c79e7b2e2e13e764c857d0a485930edd9`
- **R-02 check:** `grep -rn "—" src/` returned 0 matches.
- **Windows SSH deploy (`DESKTOP-PQ65FJS`):**
  - Replaced `C:\Users\VirzaAbsyar\pvz-trainer\pvz-trainer.exe` via `scp` (no prior trainer process running); `certutil` SHA-256 matched `5b4681d8a698d6a547f0bfc04487158c79e7b2e2e13e764c857d0a485930edd9`.
  - Launched in interactive desktop (`Console`, Session 1) via temporary scheduled task (deleted immediately after launch); running as PID `16084` (`40.4 MB` RAM).
  - Log tail confirms clean startup (`INFO pvz_trainer: Starting PvZ Trainer v0.1.0`). Previous run log also confirmed `ErrorLogGate` suppressed duplicate transient `0x8007012B` module-snapshot warnings during game launch and attached cleanly 1 second later (`pid 15680, hash 5f650f52, profile matched: true`).

## Crashes
None observed in host tests, Windows cross-build, or trainer launch. No Windows gameplay test executed yet for Task 4.

## Windows Acceptance Checklist (required before Task 5)
1. **Ordinary land plant in pool without Lily Pad** (e.g. Peashooter / Sunflower / Cattail on empty water): places cleanly and **functions** (shoots / produces sun).
2. **Plant on roof without Flower Pot** (and Flower Pot on land/water): places cleanly and **functions** (supports a plant for Flower Pot; shoots normally on roof).
3. **Water plants on land/roof:** Lily Pad, Tangle Kelp, and Sea-shroom place on land without crashing; verify behavior (Sea-shroom shoots, etc., note any non-acting water plant honestly).
4. **Upgrade plants without prerequisites on empty tiles:** Gatling Pea (`40`), Twin Sunflower (`41`), Gloom-shroom (`42`, including daylight), Cattail (`43`, land and water), Winter Melon (`44`). Every plant must act, not merely spawn.
5. **Spikeweed / Spikerock regression and terrain checks:**
   - Spikeweed on a **Lily Pad** and on a **Flower Pot** still works (regression check for the `EB 20` -> `0x410BD2` fix).
   - Spikeweed / Spikerock on empty **land**, empty **pool**, and empty **roof** tiles without crashing.
6. **Occupied-tile rule intact:** Attempting to plant an ordinary plant on an already occupied tile is still rejected.
7. **Restore gate:** Uncheck Bypass mid-level and verify normal prerequisite/terrain restrictions return immediately; close trainer mid-level and verify game continues normally.
- **Carried open items:** Task 1 elevation error message (needs UAC); Task 2 unaffordable-packet dimming under recharge-only.
