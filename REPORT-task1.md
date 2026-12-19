# Report — Task 1: Rust Skeleton (floating window, attach/detach, patch manager)

Date: 2026-12-19. Executor: Antigravity (ThinkPad Linux, `virza-thinkpad-x240`).
Plan reference: `PLAN.md` Task 1. Profile consumed: `profile-5f650f52.toml`.

## Summary

Created the Cargo project, initialized Git on `main`, and implemented the Task 1 skeleton with strict TDD (failing tests watched first, then minimal implementation, then green suite and clean build). All five checklist features and the plant slider render disabled with plain-language reason tooltips, matching `PLAN.md` Task 1 Step 3.

### Files Created
- `.gitignore`, `Cargo.toml`, `Cargo.lock`
- `src/lib.rs`
- `src/main.rs` (viewport `300x420`, always-on-top, undecorated custom title bar, clean worker shutdown on exit, log + settings next to executable)
- `src/logging.rs` (minimal file logger next to binary, filtered to `pvz_trainer` INFO and external crate WARN+)
- `src/plants.rs` (`PLANTS: &[PlantDef]` with 53 entries IDs `0..=52`, upgrade prerequisites, warning flags on Sunflower/Marigold/Imitater/Explode-o-nut/Giant Wall-nut/Sprout/Backwards Repeater; Imitater marked `experimental: true`)
- `src/process.rs` (`MemoryBackend` trait using 32-bit `u32` target addresses, exact case-insensitive matching for `PlantsVsZombies.exe` and `popcapgame1.exe` only, SHA-256 disk hashing, Win32 backend under `#[cfg(windows)]` with `TH32CS_SNAPMODULE32`, `VirtualProtectEx`, `FlushInstructionCache`, `VirtualAllocEx`/`VirtualFreeEx`, and non-Windows stub returning `AttachError::UnsupportedPlatform`)
- `src/patch.rs` (`PatchManager<B: MemoryBackend>` verifying original bytes before write, rejecting empty/mismatched/duplicate/overlapping patches, restoring LIFO on `restore`, `restore_all`, and `Drop`)
- `src/profile.rs` (serde/toml structs matching every section of `profile-5f650f52.toml`, hex parser, hash-matched loader, `Settings` load/save)
- `src/worker.rs` (10 Hz worker loop over channel, owns `PatchManager<GameProcess>`, detects exited game handles via `is_alive()` and calls `discard_all()` without writing to stale handles, re-attaches and re-hashes fresh)
- `src/ui.rs` (egui floating window with custom draggable title bar, minimize/close buttons, connection state block with empty/searching/attached/error states, 5 checkboxes, plant slider with prev/next buttons and warnings)
- `tests/plants_table.rs`, `tests/patch_manager.rs`, `tests/profile_parse.rs`, `tests/process_match.rs`

## Verified (ThinkPad Linux)

1. **TDD RED:** Ran `cargo test` before creating `src/`. Failed as expected with `E0433: cannot find module or crate pvz_trainer` across `plants_table`, `patch_manager`, and `profile_parse`.
2. **TDD GREEN + full suite:** `cargo test` passed 13/13 tests with 0 warnings:
   - `tests/patch_manager.rs`: 5 passed (refuses mismatch, applies/restores on uncheck, restores on drop, rejects duplicate/overlap, rejects length mismatch/empty).
   - `tests/plants_table.rs`: 4 passed (53 entries in order, key names, risky plant flags, upgrade prerequisites).
   - `tests/profile_parse.rs`: 2 passed (parses actual `profile-5f650f52.toml`, case-insensitive full SHA-256 match/miss).
   - `tests/process_match.rs`: 2 passed (exact exe matching only, plant label format without em dash).
3. **Build:** `cargo build` succeeded cleanly (0 warnings, dev profile).
4. **R-02 check:** `grep -rn "—" src/ tests/` returned 0 matches.
5. **Contrast check (WCAG AA):** Computed luminance ratios via Python for all UI color pairs. Lowest ratio: `#8E978B` disabled text on `#232723` surface = `5.01:1` (PASS >= 4.5:1). Primary text `#ECEFE9` on `#181B18` = `14.97:1`.
6. **Linux X11 smoke launch:** `DISPLAY=:0.0 timeout -s INT 2 ./target/debug/pvz-trainer` started with no panic and produced clean filtered `pvz-trainer.log`:
   - `INFO pvz_trainer: Starting PvZ Trainer v0.1.0`
   - `WARN winit::platform_impl::linux::x11::window: To avoid a WM bug, disabling resizing has no effect on Xfwm4`
7. **Windows API signature check:** Manually checked cached `windows-0.58.0` crate source for `STILL_ACTIVE`, `ERROR_ACCESS_DENIED`, `WIN32_ERROR::to_hresult`, `CreateToolhelp32Snapshot`, `Process32FirstW`, `Module32FirstW`, `QueryFullProcessImageNameW`, `ReadProcessMemory`, `WriteProcessMemory`, `FlushInstructionCache`, `VirtualProtectEx`, `VirtualAllocEx`, `VirtualFreeEx`.

## Crashes

None observed in unit tests or Linux X11 smoke launch. No Windows game run has occurred yet.

## Not Yet Verified (requires Windows laptop / Muse)

- **Windows compilation:** `#[cfg(windows)]` module in `src/process.rs` has not been compiled with a Windows target (ThinkPad only has `x86_64-unknown-linux-gnu`; no `mingw-w64` or MSVC).
- **Task 1 Step 5 manual gate:** Floating always-on-top window over PvZ on Windows, 10x attach/detach cycle, starting trainer before game, closing/restarting game while attached, elevation error message check, and interactive click-through of Minimize and Close buttons on Windows.
- **Settings persistence on normal close:** Not exercised in `SIGINT` timeout smoke run; requires clicking Close button on GUI.
- **Feature runtime behavior (Tasks 2 to 6):** All five features and the plant slider remain disabled in Task 1.

## Rulings & Decisions Flagged for Muse / User

1. **`PatchManager<B: MemoryBackend>` owns `B`:** Guarantees `Drop` restores original bytes automatically (Task 1 Step 1). Task 2 to 6 feature functions should accept `&mut PatchManager<GameProcess>` (using `backend()` / `backend_mut()`). Cost if changed: small signature refactor when Task 2 starts.
2. **UI label separator (`ID: Name` vs `ID — Name`):** `PLAN.md` writes `ID — Name`, while `antislop` R-02 forbids em dash (`—`) in UI text. Implemented `ID: Name` (`0: Peashooter`). Confirm whether to keep `:` or grant an explicit R-02 override for `—`.
3. **Log filtering:** Restricted `pvz-trainer.log` to `pvz_trainer` INFO and external crate WARN+ because `zbus`/`tracing` INFO spam filled the log on Linux.
4. **Open Task 4 scope question (carried from `TASK0-REPORT.md`):** Flower Pot in pool and plants on roof without pot: a single simple patch opens terrain for every plant, not just Flower Pot. Decide scope before Task 4.

## antislop Delivery Gate (Task 1, mode: during)

Design Read: *compact floating desktop utility trainer for an offline single-player PvZ PC player, in a high-contrast utilitarian tool language, dial ENERGY 1 / RHYTHM 1 / MOTION 1.*

- **Block 1 (Hard Gate):**
  - R-02 PASS: 0 em dashes in `src/` and `tests/` (verified via grep); `PLAN.md` conflict flagged above.
  - R-03 N/A: fixed 300x420 Windows desktop utility window (no mobile breakpoints in spec).
  - R-17/R-18/R-36/R-38 PASS: no invented stats, testimonials, claims, or filler content; status shows real process/hash or honest waiting/error text.
  - R-23 PASS: no invented logos, avatars, or assets; text-only title `PvZ Trainer`.
  - R-24/R-28 PASS: no navbar and no FAQ.
  - R-25 PASS: all color pairs verified >= 5.01:1 via Python luminance calculation.
  - R-26 PASS: Minimize and Close buttons wired to `ViewportCommand`; unimplemented Task 2 to 6 controls are visibly disabled with explicit tooltips explaining which task enables them.
  - R-27 PASS: explicit Searching, NotRunning, Attached (matched/unmatched profile), and Error states with next-action text.
  - R-32 PASS: native egui focus order with visible `#6BBF59` focus/active stroke (`Stroke::new(1.5_f32, ACCENT)`). Full keyboard click-through on Windows remains pending.
  - R-33 PASS: built directly in Rust source, no external patching scripts.
  - R-34 PASS: single fixed dark utility theme (reason: floats over bright PvZ lawn without distracting glare).
  - R-35 PARTIAL (honest gap): unit tests, build, and X11 startup ran cleanly; interactive click-through of Minimize/Close and Windows attach/detach require Windows manual gate (Task 1 Step 5).
  - R-37 PASS: direction taken from `PLAN.md` UI constraint and declared in Design Read above.
  - R-39 PASS: distinct enabled/hovered/active/disabled visuals, `PointingHand` on enabled buttons and `NotAllowed` on disabled controls, no continuous motion.
  - R-40 N/A: native egui desktop binary (no HTML media/scripts/Lighthouse claims).
- **Block 2 (Purpose-Gate):**
  - R-01 PASS: flat colors only, zero gradients/glows.
  - R-04 PASS: no Lucide icons or emojis; plain glyphs `×`, `_`, `<`, `>` for standard window/stepper controls.
  - R-06 PASS: default proportional sans for UI labels; monospace reserved for build hash prefix and `ID: Name` readout to avoid horizontal jitter.
  - R-07/R-08/R-09/R-10/R-12/R-13/R-14/R-19/R-22 PASS: no background grid, button arrows, promo badges, glassmorphism, shadows, glow, cards, animations, or illustrations.
- **Block 3 (Liveliness):**
  - Dials `ENERGY 1 / RHYTHM 1 / MOTION 1` declared and matched; single focal area is the plant seed selector separated from the checklist; structural spacing between title bar, status block, features, and seed selector; single muted pea-green accent (`#6BBF59`) reserved for matched-attach dot and active/focus stroke; flat matte lawn-dark utility identity.
- **Block 4 (Craftsmanship & Quality Locks):**
  - C-1..C-5 PASS: every element traces directly to `PLAN.md`; disabled controls explicitly labeled with task numbers; zero fluff; explicit error/empty states; honest unverified gaps listed.
  - R-05/R-11/R-15/R-16/R-20/R-21/R-29/R-30/R-31 PASS: compact utility stack (not a template), tight 3-4px radii, no buzzwords, dark theme justified by bright game overlay, 1 accent + neutrals + functional warning/error colors, original utilitarian layout.
