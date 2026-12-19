# Plants vs. Zombies Trainer Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.
>
> Executor for this project is Antigravity on the user's machine. Muse is the planner and data source and reviews the Task 0 report before feature code is written. Executor must also load the `antislop` and `antislop-ui` skills from the user's machine before writing code or UI.
>
> Plan location: user directed `~/Project/Pvz-trainer/PLAN.md`, overriding the skill default path.

**Goal:** A small floating Rust desktop trainer for the user's local, unofficial, offline single-player Plants vs. Zombies copy, with five checklist features (unlimited sun, unlimited recharge, placement-prerequisite bypass, auto 5 Jalapeno/Cherry Bomb, one hit) and a left/right plant slider covering plant IDs 0-52 including Imitater, Explode-o-nut, and Giant Wall-nut.

**Architecture:** One Rust binary. An egui always-on-top window sends feature state changes over a channel to a worker thread that owns the game process handle and applies or restores runtime memory patches. Every patch verifies the original bytes for the identified game build before writing and restores them on uncheck or exit; nothing is written into the game `.exe` on disk.

**Tech Stack:** Rust, `eframe`/`egui` for the floating window, `windows` crate for Win32 process memory APIs, `serde` + `toml` for per-build profiles and settings. Cheat Engine for Task 0 address verification on the user's machine.

**Spec:** User requirements given 2026-12-19 (workflow, requirement list, skills, interaction rules), recorded in `NETHER-CONTEXT.md` in this folder. Reference data with sources is in the appendix of this plan.

## Global Constraints

- Runtime memory patching only. The game `.exe` file on disk is never modified.
- Fail closed: before any patch, read the bytes at the target and compare with the expected original bytes for the identified build. Mismatch disables that feature in the UI with the reason shown. Never patch blindly.
- Unchecking a feature or closing the trainer restores the original bytes.
- The user's game copy is unofficial; its build is unknown. Every address in the appendix is reference data from a documented GOTY build, not a promise about the user's build. Task 0 identifies the user's exact build first. Features locate code by signature scan where practical, with a per-build profile keyed by exe SHA-256 as fallback.
- Auto 5 means five total in the same column: the planted row plus four other rows. On a six-row pool/fog lawn, fill the player's row and the four nearest other rows. Skip a row whose tile cannot hold the plant; never replace an existing plant. No extra sun charged; the extra four must not retrigger Auto 5.
- One hit means one damaging hit kills any regular zombie, including Conehead, Buckethead, Football, and Gargantuar. Dr. Zomboss is out of scope for v1; if the same patch affects him, report it, do not special-case him. Zero-damage events (for example Magnet-shroom stealing a helmet) do not count as a hit.
- The plant slider transforms the plant type of the selected seed packet in the seed bank (amended 2026-12-19 per user clarification, replacing the earlier held-seed cursor write that crashed with Fatal Error when planting Kernel-pult without a matching packet). Target slot resolves from `cursor.packet_index` (only when `cursor.mode == 1`), then `last_clicked_slot`, then configured `target_seed_slot` (default 0). Slider range is plant IDs 0-52; IDs 53 and above are documented to crash the game and are excluded.
- Imitater (ID 48): writing the type alone is documented to crash the game when planted. The slider must either write the proper Imitater seed structure (imitated-plant field included, reverse engineered in Task 3) or mark Imitater experimental with a warning in the UI. A slider position that reliably crashes the game must not ship.
- Bypass keeps occupied-tile rules intact. It removes the prerequisite checks for Cattail, Gatling Pea, Twin Sunflower, Gloom-shroom, Winter Melon, and Flower Pot, and, per user decision 2026-12-19, the terrain checks entirely: every plant may be planted in the pool without a Lily Pad and on the roof without a Flower Pot. It is not plant-anywhere-on-occupied-tiles.
- UI: one small always-on-top window, about 300x420, draggable by its title area, minimize and close buttons, status line with attached process name and build hash prefix, five checkboxes, then the plant slider with previous/next buttons showing `ID: Name` (R-02 compliant). Visual spec: `DESIGN.md` (applied directly per user direction 2026-12-19). Disabled features are greyed out with the reason as a tooltip. No decoration, no marketing copy, no elements not in this plan or `DESIGN.md`.
- The game is a 32-bit process; all target pointers are 32-bit values even if the trainer is built as 64-bit. No admin requirement unless the game itself runs elevated; then show a clear message instead of failing silently.
- Worker loop features (for example freezing the sun value) run at about 10 Hz, never busy-spin. PageUp/PageDown move the plant slider while the game has focus.
- Non-goals for v1: online play, other games, downloading a ready-made trainer, unlocking shop content, Zen Garden edits.
- Machine split (confirmed 2026-12-19): the game and Cheat Engine run on the user's Windows laptop; Antigravity (`agy`) runs on the ThinkPad Linux in `~/Project/Pvz-trainer/`. The game is **not** installed on the ThinkPad. Executor must not search the ThinkPad for an installed game. Task 0 is split: the user collects exe identity, save backup, and runtime Cheat Engine proof on Windows (checklist in `TASK0-WINDOWS.md`); the executor does static analysis only if the user copies the game `.exe` alone into `game-copy/` in the project, and writes the profile/report from the user's Windows evidence. Code is written on the ThinkPad and cross-compiled or built for Windows; acceptance tests run on the Windows laptop.

## Review Focus

- Game not running, or trainer started before the game: trainer shows "not attached" and attaches when the game appears; it must not crash or patch a wrong process with a similar name.
- Game closed or restarted while features are on: worker detects the dead handle, drops all patch state, and re-verifies bytes before patching the new process. Stale addresses from the old process are never reused.
- Build mismatch (exe hash not in any profile, signature not found, original bytes differ): affected features stay disabled with the reason in the UI; the rest still work.
- Slider moved to Imitater, Explode-o-nut, Giant Wall-nut, Sprout, or backwards Repeater and planted in a normal level: no crash; actual behaviour documented in the tooltip.
- Auto 5 planted next to occupied tiles on a six-row lawn: exactly the valid rows fill, existing plants untouched, no recursion, no extra sun charged.

---

## File Structure

Project root: `~/Project/Pvz-trainer/` on the user's machine. Executor creates a Cargo project there; `PLAN.md`, `PROMPT-ANTIGRAVITY.md`, and `NETHER-CONTEXT.md` already sit in the root.

- `Cargo.toml` — package, dependencies (`eframe`, `windows`, `serde`, `toml`).
- `src/main.rs` — entry point, logging to a file next to the executable.
- `src/ui.rs` — egui window: checklist, plant slider, status line, tooltips.
- `src/process.rs` — find the game process (`PlantsVsZombies.exe` or `popcapgame1.exe`), `OpenProcess`, module base/size, read/write memory, allocate code caves, restore on exit.
- `src/profile.rs` — per-build data: exe SHA-256, module size, signatures and offsets from Task 0, expected original bytes per patch site. Profiles stored as TOML next to the executable.
- `src/patch.rs` — patch manager: records address, original bytes, patched bytes; verifies originals before applying; restores on uncheck or drop; no patch applied twice.
- `src/plants.rs` — plant ID table from the appendix as a static array: name, ID, prerequisite, warning flags.
- `src/features/sun.rs` — unlimited sun.
- `src/features/recharge.rs` — unlimited recharge.
- `src/features/bypass.rs` — placement-prerequisite bypass.
- `src/features/auto_five.rs` — auto 5 Jalapeno/Cherry Bomb.
- `src/features/one_hit.rs` — one hit.
- `src/features/plant_slider.rs` — slider transforms the plant type of the selected seed packet in the seed bank.
- `tests/` — unit tests for pure logic (plant table bounds, auto-5 row selection, patch bookkeeping against a fake memory backend).

---

### Task 0: Identify the user's game build (no feature code)

**Files:**
- Create: `profile-<exe-sha256-prefix>.toml` in project root (filled profile)
- Create: `TASK0-REPORT.md` in project root

**Interfaces:**
- Consumes: appendix reference data in this plan.
- Produces: exe name, size, SHA-256, build type; proven sun field and board pointer chain; seed recharge behaviour; held-seed or seed-slot type field; add-plant function; placement validation function; zombie damage function. Later tasks consume these exact addresses/offsets and expected original bytes from the profile file, never from the appendix directly.

- [ ] **Step 1 (user, Windows laptop): Locate the game folder and record exe name, size, SHA-256** using `TASK0-WINDOWS.md`. Determine whether it is the GOTY build, the older PC build, a Steam/Origin build, or a fan-modified build. Compare against the documented GOTY exe in the appendix. Optionally copy the `.exe` alone (not the whole game folder) to `~/Project/Pvz-trainer/game-copy/` on the ThinkPad for static analysis.
- [ ] **Step 2 (user, Windows laptop): Back up the save folder** before touching anything. Record the backup path in the report.
- [ ] **Step 3 (user, Windows laptop): With Cheat Engine, prove each item on this build:** sun field and board pointer chain, seed packet recharge behaviour, held-seed or seed-slot plant type field, add-plant function, placement validation function, zombie damage function. For each, record address/offset, original bytes, and how it was proven (what changed in game when the value was edited).
- [ ] **Step 4 (executor, ThinkPad): Write `TASK0-REPORT.md` and the profile TOML** from the user's Windows evidence plus any static analysis of `game-copy/`: which reference addresses matched, which moved, which were not found. Do not invent runtime addresses that Windows evidence does not support; mark them not found.
- [ ] **Step 5: Stop. Send the report to Muse for review.** No feature code is written against these addresses until Muse approves the profile.

### Task 1: Rust skeleton — floating window, attach/detach

**Files:**
- Create: `Cargo.toml`, `src/main.rs`, `src/ui.rs`, `src/process.rs`, `src/profile.rs`, `src/patch.rs`, `src/plants.rs`
- Test: `tests/plants_table.rs`, `tests/patch_manager.rs`

**Interfaces:**
- Consumes: profile TOML shape from Task 0.
- Produces: `process::attach() -> Result<GameProcess, AttachError>`; `GameProcess::read(addr, buf)`, `GameProcess::write(addr, bytes)`; `patch::PatchManager::apply(patch) -> Result<(), PatchError>` verifying originals, `PatchManager::restore_all()`; `plants::PLANTS: &[PlantDef]` with IDs 0-52. Feature tasks consume these signatures.

- [ ] **Step 1: Write failing tests:** plant table has exactly 53 entries, IDs 0-52 in order, Imitater/Explode-o-nut/Giant Wall-nut flagged; patch manager against a fake memory backend refuses to apply when original bytes mismatch and restores originals on drop.
- [ ] **Step 2: Run `cargo test`. Expected: FAIL (modules not defined).**
- [ ] **Step 3: Implement the skeleton:** egui window always-on-top about 300x420, checklist and slider rendered with all features disabled, status line, settings saved to TOML, logging. Worker thread owns the process handle; UI sends state changes over a channel.
- [ ] **Step 4: Run `cargo test`. Expected: PASS.**
- [ ] **Step 5: Manual gate:** window floats over the game, attaches and detaches cleanly ten times in a row, including starting the trainer before the game and closing the game while attached.
- [ ] **Step 6: Commit** `feat: trainer skeleton with attach/detach and patch manager`.

### Task 2: Unlimited sun and unlimited recharge

**Files:**
- Create: `src/features/sun.rs`, `src/features/recharge.rs`
- Modify: `src/ui.rs` (enable the two checkboxes when their profile data verifies)

**Interfaces:**
- Consumes: sun field/board chain and recharge site from the Task 0 profile; `PatchManager` from Task 1.
- Produces: `features::sun::set_enabled(&mut GameProcess, &mut PatchManager, bool) -> Result<(), FeatureError>` and the same shape for `recharge`. Later feature tasks copy this shape.

- [ ] **Step 1: Unlimited sun.** Preferred: freeze the sun field at 9999 from the worker thread at about 10 Hz. Fallback if the field cannot be held: patch the spend instruction so planting does not deduct sun. Executor picks based on Task 0 evidence and records the choice in `NETHER-CONTEXT.md`.
- [ ] **Step 2: Unlimited recharge.** Either patch the cooldown validation jump, or zero the recharge field (+0x14) in every plant definition table entry; test whether already-selected packets pick up the table change. Record the choice.
- [ ] **Step 3: Acceptance in game:** plant ten expensive plants in a row, sun never drops below the frozen value; plant the same seed five times in five seconds with no greyed packet. Screenshot both.
- [ ] **Step 4: Restore gate:** uncheck both mid-level and confirm normal sun/recharge behaviour returns; close the trainer mid-level and confirm the game keeps running normally.
- [ ] **Step 5: Commit** `feat: unlimited sun and unlimited recharge`.

### Task 3: Plant slider (seed-bank packet transform), Imitater kept disabled

**Files:**
- Create: `src/features/plant_slider.rs`
- Modify: `src/ui.rs` (slider, previous/next buttons, `ID: Name` label, PageUp/PageDown hotkeys)

**Interfaces:**
- Consumes: seed bank (`*[board+0x15C]+0x28`, stride `0x50`, `+0x34` type, `+0x38` imitater) and cursor (`*[board+0x150]`, `+0x24` packet_index, `+0x30` mode) from Task 0 profile; `plants::PLANTS` from Task 1.
- Produces: `features::plant_slider::set_packet_plant(&mut PatchManager<impl MemoryBackend>, &BuildProfile, plant_id: u8, last_clicked_slot: Option<u8>, fallback_slot: u8) -> Result<u8, FeatureError>`, rejecting IDs above 52 and disabled Imitater (48) without writing memory.

- [ ] **Step 1: Write failing tests:** `set_packet_plant` rejects ID 53+ and disabled Imitater 48 without writing memory; writes `imitater_type (+0x38 = -1)` then `type (+0x34 = plant_id)` to seed bank without touching cursor; resolves slot from `cursor.packet_index` (only when `cursor.mode == 1`) -> `last_clicked_slot` -> `fallback_slot`; ignores stale `cursor.packet_index` when `mode != 1`; catches short synthetic `PageUp`/`PageDown` taps (`0x0001`) and drains unfocused state.
- [ ] **Step 2: Run `cargo test`. Expected: FAIL. Implement, run again. Expected: PASS.**
- [ ] **Step 3: Wire slider and hotkeys** to transform the selected seed packet (not the cursor). User clicks the transformed packet and plants normally through the game's own path.
- [ ] **Step 4: Imitater 48 safety:** keep Imitater (ID 48) experimental and disabled (zero memory writes) until a dedicated runtime planting test proves the full seed structure (`+0x38` / `+0x2C`) does not crash.
- [ ] **Step 5: Acceptance in game (Windows, both workflows):**
  - Kernel-pult scenario without crashing (select packet without Kernel-pult, slide to 34, plant, verify Kernel-pult spawns).
  - Non-first slot targeted correctly (e.g. click slot 3, verify slot 3 transforms).
  - Workflow A: click packet -> slide -> cancel (right-click) -> click packet again -> plant (new type plants cleanly).
  - Workflow B: click packet -> slide -> plant directly while cursor still holds old type (check no crash/Fatal Error and verify packet now shows new type for next click).
  - Slide through entire 0-52 range without crashing; plant 49 (Explode-o-nut), 50 (Giant Wall-nut), 51 (Sprout), 52 (Backwards Repeater) and document actual behavior; confirm 48 writes nothing and keeps disabled warning.
  - Check icon, sun cost, and transforming a packet currently on cooldown (if direct writes leave stale icon/cost/state, dump `SetType 0x494760` disassembly).
  - Test `PageUp`/`PageDown` while PvZ has focus (physical and synthetic keys) and confirm unfocused apps drain cleanly.
- [ ] **Step 6: Commit** `feat: seed-bank plant slider with hotkeys`.

### Task 4: Bypass placement prerequisites

**Files:**
- Create: `src/features/bypass.rs`
- Modify: `src/ui.rs` (enable Bypass checkbox)

**Interfaces:**
- Consumes: placement validation function from Task 0 profile; `PatchManager`.
- Produces: `features::bypass::set_enabled(...)` in the Task 2 shape.

- [ ] **Step 1: Patch only the prerequisite/terrain checks** in the placement validation function for Cattail (43, without Lily Pad 16, land and water), Gatling Pea (40, without Repeater 7), Twin Sunflower (41, without Sunflower 1), Gloom-shroom (42, without Fume-shroom 10), Winter Melon (44, without Melon-pult 39), Flower Pot (33, outside the roof), plus the terrain checks so every plant works in the pool without a Lily Pad and on the roof without a Flower Pot (user decision 2026-12-19). Occupied-tile rules stay intact.
- [ ] **Step 2: Fallback only if the validation patch proves impractical:** call the internal add-plant function directly for the chosen tile, with calling convention reverse engineered and a code cave or remote thread. Report to Muse before switching to this mechanism; it is higher risk.
- [ ] **Step 3: Acceptance in game:** each of the six plants placed directly on an empty land tile; Cattail and Flower Pot also on an empty water tile; each behaves normally afterwards (shoots, produces, or supports a plant for Flower Pot). Explicitly test Cattail on land, Flower Pot on water, a land plant in the pool without a Lily Pad, a plant on the roof without a Flower Pot, an occupied tile still rejecting placement, Lily Pad/Tangle Kelp/Sea-shroom on land (water-plant gate patch), Spikeweed on a Lily Pad and on a Flower Pot still working (regression), Spikeweed/Spikerock on empty land, empty pool, and empty roof tiles without crashing, Gloom-shroom in daylight. A plant that spawns but cannot act is a failed test.
- [ ] **Step 4: Commit** `feat: placement prerequisite bypass`.

### Task 5: Auto 5 Jalapeno / Cherry Bomb

**Files:**
- Create: `src/features/auto_five.rs`
- Test: `tests/auto_five_rows.rs`

**Interfaces:**
- Consumes: add-plant function from Task 0 profile.
- Produces: `features::auto_five::target_rows(planted_row: u8, row_count: u8, occupied: &[bool]) -> Vec<u8>` (pure, unit-tested) and `set_enabled(...)` in the Task 2 shape.

- [ ] **Step 1: Write failing tests for `target_rows`:** five-row lawn returns the other four rows; six-row lawn returns planted row plus four nearest others; occupied rows are skipped, never replaced; result never exceeds five total including the planted row.
- [ ] **Step 2: Run `cargo test`. Expected: FAIL. Implement `target_rows`, run again. Expected: PASS.**
- [ ] **Step 3: Hook the add-plant path.** When planted type is Jalapeno (20) or Cherry Bomb (2) and the feature is on, call add-plant for the same column in the `target_rows` rows, with a re-entrancy guard so the extra four do not retrigger. About 50 ms between spawns. No mouse-click simulation.
- [ ] **Step 4: Acceptance in game:** one Jalapeno on a five-row lawn produces five in that column and the whole column burns; same for Cherry Bomb; repeat on a six-row pool lawn with some tiles occupied and confirm exactly the valid rows fill and no plant is overwritten.
- [ ] **Step 5: Commit** `feat: auto 5 jalapeno and cherry bomb`.

### Task 6: One hit

**Files:**
- Create: `src/features/one_hit.rs`
- Modify: `src/ui.rs` (enable One hit checkbox)

**Interfaces:**
- Consumes: zombie damage function from Task 0 profile; `PatchManager`.
- Produces: `features::one_hit::set_enabled(...)` in the Task 2 shape.

- [ ] **Step 1: Patch the zombie damage function** so any positive damage sets health to zero (or subtracts a huge amount). Preferred over projectile-damage values because Chomper, Squash, Spikeweed, and lawn mowers do not go through projectile damage. Zero-damage events must not kill.
- [ ] **Step 2: Acceptance in game:** one pea kills a Buckethead; one Fume-shroom puff kills a Gargantuar; a Magnet-shroom stealing a helmet does not kill the zombie. Note in the report whether Dr. Zomboss is affected.
- [ ] **Step 3: Commit** `feat: one hit kills`.

### Task 7: Polish and final test pass

**Files:**
- Modify: `src/ui.rs` (tooltips with warnings, plain-language error messages)
- Create: `README.md` (build/run instructions, feature list, known warnings)

- [ ] **Step 1: Hotkeys, tooltips, and error messages** in plain language. Antivirus flagging a process-memory trainer is expected; build from source on the user's machine, code readable, no packers.
- [ ] **Step 2: Final test pass:** every acceptance test from Tasks 2-6 in one sitting on Adventure level 4-9 (fog/pool), which exercises water, fog, and six rows at once. Screenshots or short clips as evidence.
- [ ] **Step 3: Update `NETHER-CONTEXT.md`** with final status, proven addresses, and known warnings.
- [ ] **Step 4: Commit** `docs: readme and final test pass`.

Every task ends with the executor reporting: what was verified on the actual game, what crashed, and what remains unverified. Screenshots or short clips of each acceptance test are the evidence, not just a claim that it works.

---

## Appendix: Original data (reference, verify in Task 0)

### Plant IDs
Documented PC plant type IDs. Peashooter is 0 and the list follows almanac order. IDs 53 and above crash the game.

0 Peashooter, 1 Sunflower, 2 Cherry Bomb, 3 Wall-nut, 4 Potato Mine,
5 Snow Pea, 6 Chomper, 7 Repeater, 8 Puff-shroom, 9 Sun-shroom,
10 Fume-shroom, 11 Grave Buster, 12 Hypno-shroom, 13 Scaredy-shroom,
14 Ice-shroom, 15 Doom-shroom, 16 Lily Pad, 17 Squash, 18 Threepeater,
19 Tangle Kelp, 20 Jalapeno, 21 Spikeweed, 22 Torchwood, 23 Tall-nut,
24 Sea-shroom, 25 Plantern, 26 Cactus, 27 Blover, 28 Split Pea, 29 Starfruit,
30 Pumpkin, 31 Magnet-shroom, 32 Cabbage-pult, 33 Flower Pot, 34 Kernel-pult,
35 Coffee Bean, 36 Garlic, 37 Umbrella Leaf, 38 Marigold, 39 Melon-pult,
40 Gatling Pea, 41 Twin Sunflower, 42 Gloom-shroom, 43 Cattail,
44 Winter Melon, 45 Gold Magnet, 46 Spikerock, 47 Cob Cannon, 48 Imitater,
49 Explode-o-nut, 50 Giant Wall-nut, 51 Sprout, 52 backwards Repeater.

Upgrade prerequisites: Gatling Pea on Repeater, Twin Sunflower on Sunflower,
Gloom-shroom on Fume-shroom, Cattail on Lily Pad, Winter Melon on Melon-pult,
Gold Magnet on Magnet-shroom, Spikerock on Spikeweed, Cob Cannon on two
adjacent Kernel-pults. Flower Pot is the roof platform plant.

### Plant definition table (documented GOTY build)
One 0x24-byte entry per plant type, table base 0x71E9F0 in the documented
build (exe size 3,526,656 bytes, SHA-256
1ff5a2dcf009b453b8866783a68e8d04bd0d066abda3f8196d75a677366b2dff,
image base 0x400000, no ASLR). Entry address = base + type * 0x24.
Fields: +0x00 plant type, +0x10 sun cost, +0x14 seed recharge time,
+0x18 subclass, +0x1C fire rate (or sun production interval for Sunflower),
+0x20 pointer to name. Example: Peashooter cost 100, recharge 750, fire rate
150. Sunflower cost 50, recharge 750, production interval 2500.
Note: fire rate is copied into the plant at creation, so editing the table
only affects plants planted afterwards.

### Plant object fields (documented GOTY build)
+0x00 game object pointer, +0x04 board pointer, +0x1C row, +0x24 type,
+0x28 column, +0x40 health, +0x48 subclass, +0x58 fire counter,
+0x5C fire rate, +0x90 shooting animation counter.

### Sun and recharge (documented builds, addresses vary)
Sun value at board + 0x5578 in documented builds. Known instruction sites
differ between the old PC build and GOTY, and Steam/Origin builds differ
again, which is why Task 0 identifies the user's build before anything is
patched. Zero-recharge patches in the literature NOP a conditional jump in the
cooldown validation; the exact site must be found by signature on the user's
build.

### Known crash warnings
Writing Imitater type 48 alone crashes on planting. Transforming a plant into
Sunflower or Marigold can crash. Giant Wall-nut in some mini-games can crash.
Changing a plant's type keeps the original sprite and animations, so a
transformed plant may shoot the new projectile with the old look, or not shoot
at all if the original had no shooting animation. The slider avoids most of
this by changing the seed before planting, not a plant already on the lawn.

### Sources for the reference data
- Plant IDs and transformation warnings:
  https://plantsvszombies.fandom.com/wiki/Plant_transformations
- Upgrade plants and prerequisites:
  https://plantsvszombies.fandom.com/wiki/Upgrade_plants
- Hacking guide, sun and zero recharge methods per build:
  https://plantsvszombies.fandom.com/wiki/Hacking_guide?page=2
- Plant definition table and plant object fields, GOTY build analysis:
  https://gamemodlab.com/posts/peashooter-machine-gun/
