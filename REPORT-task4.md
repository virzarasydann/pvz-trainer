# Report — Task 4: Placement Prerequisite and Full Terrain Bypass (rev 2)

Date: 2026-12-19. Executor: Antigravity (ThinkPad Linux, `virza-thinkpad-x240`).
Plan reference: `PLAN.md` Task 4 (amended 2026-12-19 for full terrain bypass).
Profile consumed: `profile-5f650f52.toml` (SHA-256 `87c8f7f08d049bc49b485b5baaba16dc4a298606c9cc0dc11954e5b67158e2aa`).
Disassembly checked: `evidence/canplantat.asm` + read-only PE scans of `PlantsVsZombies.exe` (`5f650f52`).
Prior Task 4 deploy: commit `7e2dfe6` (5-site patch; failed Cattail acceptance).

## Why `7e2dfe6` Failed Cattail Acceptance

User testing on `7e2dfe6` showed:
1. **Lily Pad on land:** Allowed to plant on land (expected under full terrain bypass scope). Exact runtime behavior (animation/visual placement/crash/function) was **not** reported in detail yet and stays explicitly open in the checklist below for honest recording.
2. **Cattail (`43` / `0x2B`) failure:** Cattail still required a Lily Pad on the lawn before appearing selectable/clickable.

### Root Cause Proven Statically
- `0x46B980` (`IsUpgrade`) only unlocked `CanPlantAt`'s upgrade check (plus `0x4947F6` in `SetType`). It did **not** touch `0x4205A0` (`HasUpgradePrereq`), which checks whether the prerequisite plant exists on the lawn for all 8 upgrade plants (`0x28`–`0x2F`):
  - `0x4205A0` prologue: `51 53 57` (`push ecx; push ebx; push edi`), epilogue `5F B0 01 5B 59 C3` (no `ret N` stack cleanup; register ABI: `eax = plant_type`, `edx = board`, returns `al = 0/1`).
  - Cattail branch (`0x420649`): `83 F8 2B 75 11 6A 10 E8 CB F7 FE FF` — pushes `0x10` (Lily Pad) and calls `0x40FE20` (lawn count check); returns `0` if none exist.
  - All **11** `.text` callers of `0x4205A0`:
    - `0x4122A7`, `0x4122D8`, `0x412309`, `0x41233A`, `0x41236B`, `0x41239C`, `0x4123CD`, `0x4123FA` (8 board advice checks)
    - `0x4930C7` (`SeedPacket::Draw`): dims packet grey (`mov esi, 0x80`) when `al == 0`
    - `0x4931AA` (`SeedPacket::CanPickUp`): returns `false` when `al == 0`
    - `0x4935EC` (`SeedPacket::MouseDown`): blocks clicking packet and branches to `0x4938EC` (`push 0x6F145C`, the **sole** `.text` reference to `[ADVICE_PLANT_NEEDS_LILYPAD]`) when `al == 0`
- Additionally, inside `CanPlantAt` (`evidence/canplantat.asm` `0x410E1C`–`0x410E32`), the special-mode branch (`*(byte*)(mApp + 0x934) != 0`) calls `is_pool` (`0x40F6F0`) for Cattail (`0x2B`) and rejects non-pool tiles at `0x410E30: 74 52` (`je 0x410E84`).
- `IsWaterPlant` (`0x46B960`) callers found in `.text`: `0x410A3A` (covered by `CanPlantAt` special check when `0x918 == 0x2B`), `0x5282C6`, and `0x5293F4`.

## Seven Patch Sites (All Fail-Closed)

| Patch ID | Address | Original bytes | Patched bytes | Purpose |
|---|---|---|---|---|
| `bypass_is_upgrade` | `0x46B980` | `83 F8 28` | `32 C0 C3` | `IsUpgrade` returns 0 so upgrade plants (`40`–`47`) plant on empty tiles |
| `bypass_has_upgrade_prereq` | `0x4205A0` | `51 53 57` | `B0 01 C3` | `HasUpgradePrereq` returns 1 so all 8 upgrade packets (`40`–`47`) are bright, selectable, and clickable with no prerequisite on lawn (incl. Cattail without Lily Pad) |
| `bypass_pool_check` | `0x410BDD` | `75 27` | `EB 27` | Skips return-11 pool rejection so ordinary plants place in pool without Lily Pad |
| `bypass_roof_check` | `0x410C45` | `75 0F` | `EB 0F` | Skips return-5 roof rejection so plants place on roof without Flower Pot |
| `bypass_water_plant_gate` | `0x410E4D` | `75 0F` | `EB 0F` | Corrected address (not `0x410E4B`); lets Lily Pad / Tangle Kelp / Sea-shroom plant on land and roof |
| `bypass_cattail_pool_mode` | `0x410E30` | `74 52` | `90 90` | Removes Cattail non-pool rejection inside `CanPlantAt` special-mode branch (`+0x934 != 0`) |
| `bypass_spike_terrain` | `0x410BB0` | `74 11` | `EB 20` | Single `jmp 0x410BD2`; skips pool and roof rejections while keeping the under-plant load (`edx`) at `0x410BD2` |

### Note on Cob Cannon (`47` / `0x2F`)
- `0x4205A0` covers `0x2F` (`0x420607` calls `0x40FFB0` for adjacent Kernel-pults), so patching `0x4205A0` makes the Cob Cannon packet selectable/clickable without Kernel-pults.
- Inside `CanPlantAt` (`+0x934 != 0`), `0x410DFB` calls `0x40FF40` (checks two adjacent Kernel-pults). Normal mode (`+0x934 == 0`) takes `0x410DE3` (`IsUpgrade` -> patched `0`) -> `0x410E32` (OK). Leaving `0x410E06`/`0x410E0D` unpatched unless Cob Cannon two-tile testing shows a block.

### Safety & Restore Guarantees
- **Fail closed (all-or-nothing):** `verify_profile` and `set_enabled(..., true)` require all optional fields (`placement.has_upgrade_prereq_*`, `placement.terrain`, `placement.terrain.cattail_pool_mode_*`) and verify **all seven** original byte sequences before patching any site. Any missing field or single-site mismatch leaves zero bytes patched and disables the checkbox (`n/a`) with reason.
- **Rollback on partial write error:** If `PatchManager::apply` fails mid-batch, any sites already applied in that call are immediately restored in reverse order.
- **Restore on uncheck and close:** `set_enabled(..., false)` restores all applied sites in reverse order; closing the trainer invokes `PatchManager::drop` -> `restore_all()` (LIFO). If the game exits while bypass is active, the worker drops stale state via `discard_all()`.
- **Occupied-tile rules intact:** The occupied-tile branch (`0x410D71` -> return `1` at `0x410E84`), forbidden tiles, and Pumpkin / Coffee Bean / Grave Buster paths remain untouched.

## Files Changed in rev 2
- `profile-5f650f52.toml`: added `has_upgrade_prereq_*` (`0x4205A0`) under `[placement]` and `cattail_pool_mode_*` (`0x410E30`) under `[placement.terrain]`
- `src/profile.rs`: added optional fields on `PlacementSection` and `PlacementTerrainSection`
- `src/features/bypass.rs`: expanded `PATCH_IDS` to 7 sites, fail-closed on missing profile fields or mismatch
- `tests/bypass.rs`: updated to 7 sites (apply/restore + fail-closed corruption test on `0x410E30`)
- `REPORT-task4.md`, `NETHER-CONTEXT.md`

## Verification Evidence (ThinkPad Linux & Windows SSH)
- **TDD RED:** Verified `cargo test --test bypass` failed before adding `0x410E30` (`left: [116, 82], right: [144, 144]`, and `unwrap_err()` panicked on `Ok(())`).
- **Host tests:** `cargo test` passed **33 passed, 0 failed, 0 warnings** (`tests/bypass.rs`: 2 passed, `tests/plant_slider.rs`: 8, `tests/ui_design.rs`: 3, `tests/features_sun_recharge.rs`: 4, `tests/patch_manager.rs`: 5, `tests/plants_table.rs`: 4, `tests/process_match.rs`: 2, `tests/profile_parse.rs`: 2, `tests/task1_defects.rs`: 3).
- **Windows cross-build (mingw):** `cargo build --release --target i686-pc-windows-gnu` succeeded, 0 warnings.
  - `pvz-trainer.exe` SHA-256: `c018a71187e70bc284c92c2a1a41699f225891c06aab279cab180e8423ad3457`
  - `profile-5f650f52.toml` SHA-256: `87c8f7f08d049bc49b485b5baaba16dc4a298606c9cc0dc11954e5b67158e2aa`
- **R-02 check:** `! grep -rn "—" src/` passed (0 matches).
- **Windows SSH deploy (`DESKTOP-PQ65FJS`):**
  - Replaced both `C:\Users\VirzaAbsyar\pvz-trainer\pvz-trainer.exe` and `C:\Users\VirzaAbsyar\pvz-trainer\profile-5f650f52.toml` via `scp` (no prior trainer process running); `certutil` SHA-256 matched both hashes exactly.
  - Launched in interactive desktop (`Console`, Session 1) via temporary scheduled task (`PvzTrainerLaunch`, deleted immediately); running as PID `16188` (`39.7 MB` RAM).
  - Log confirmed immediate clean attach to running `PlantsVsZombies.exe` PID `6372` with `profile matched: true` and no `BuildMismatch` warning on live verification of all 7 sites.
- **Note on prior `7e2dfe6` log:** Confirmed `BypassPrerequisites set to true` toggled off/on cleanly, `Seed packet slot 7 set to ID 43` (Cattail), and worker cleanly dropped stale state when game exited.

## Crashes
None observed in host tests, Windows cross-build, or trainer launch/attach. Gameplay re-test on rev 2 pending user/Muse execution. Task 5 has **not** started.

## Windows Acceptance Checklist (required before Task 5)
1. **Cattail (`43`) without Lily Pad ever on lawn:** Packet appears bright/clickable (no "Needs Lily Pad" advice), selects cleanly, plants on **empty land** AND **empty water**, and **functions** (fires spikes). Also test Cattail on roof if desired.
2. **Ordinary land plant in pool without Lily Pad** (e.g. Peashooter / Sunflower on empty water): places cleanly and **functions**.
3. **Plant on roof without Flower Pot** (and Flower Pot on land/water): places cleanly and **functions**.
4. **Water plants on land/roof (`Lily Pad`, `Tangle Kelp`, `Sea-shroom`):** Places without crash; **record exact behavior honestly** for each (especially Lily Pad on land: does it function as a platform, float/offset visually, behave normally, or crash?).
5. **All other upgrade plants without prerequisites on empty tiles:**
   - Gatling Pea (`40`), Twin Sunflower (`41`), Gloom-shroom (`42`, including daylight), Winter Melon (`44`)
   - **Gold Magnet (`45`)**: selectable/bright without Magnet-shroom, plants cleanly, collects coins
   - Spikerock (`46`): selectable/bright without Spikeweed, plants on empty land/pool/roof
   - **Cob Cannon (`47`) — explicit two-tile test:** selectable/bright without Kernel-pults, record exact placement footprint (1 tile vs 2 tiles, right-adjacent occupancy check), whether launching a cob works, and whether planting/firing crashes
6. **Spikeweed (`21`) regression and terrain checks:**
   - Spikeweed on a **Lily Pad** and on a **Flower Pot** still works (`EB 20` -> `0x410BD2` fix).
   - Spikeweed on empty **land**, empty **pool**, and empty **roof** tiles without crashing.
7. **Occupied-tile rule intact:** Attempting to plant an ordinary plant on an already occupied tile is still rejected.
8. **Restore gate:** Uncheck Bypass mid-level and verify normal prerequisite/terrain restrictions return immediately (including Cattail packet dimming/advice without Lily Pad); close trainer mid-level and verify game continues normally.
- **Carried open items:** Task 1 elevation error message (needs UAC); Task 2 unaffordable-packet dimming under recharge-only.
