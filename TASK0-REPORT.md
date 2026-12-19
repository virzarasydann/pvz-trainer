# Task 0 Report — Plants vs. Zombies build identification

Date: 2026-12-19. Executor of this report: Muse, on the user's Windows
laptop (DESKTOP-PQ65FJS) plus static analysis of a copy of the exe.
Game state during work: profile Virza, Adventure level 4-9, continued and
paused in the in-game menu. Sun shown in game: 5.

## Build identity (proven)

- Path: `D:\file FROM C\Plant vs Zombie.PC.update\Plant vs Zombie\PlantsVsZombies.exe`
- Size: 3,518,336 bytes
- SHA-256: `5f650f52d12751e08b63e590edb0d9b9f09d087cea900baa0eb39e4af8eda251`
- PE32 GUI, Intel 80386, image base `0x400000`, entry RVA `0x29CC9A`,
  image size `0x415000`, DllCharacteristics `0x8000` (no DYNAMIC_BASE, so
  no ASLR; absolute addresses are stable).
- Sections: `.text` VA `0x401000`, `.rdata` VA `0x6CE000`,
  `.data` VA `0x717000`, `.rsrc` VA `0x7DE000`.
- Folder also contains `main.pak` (44,925,610 bytes), `steam_api.dll`,
  `bass.dll`, `PlantsVsZombies.dat`. This is a GOTY-era PC build, but not
  byte-identical to the documented GOTY exe in PLAN.md appendix
  (3,526,656 bytes, SHA-256 `1ff5a2dc...`): this exe is 8,320 bytes
  smaller and the hash differs. Treat appendix addresses as reference
  until matched below.

## Save backup (done)

- `C:\ProgramData\PopCap Games\PlantsVsZombies\userdata` (the live save,
  `game1_0.dat` and `user1.dat` modified 2026-12-19) copied to
  `D:\file FROM C\Plant vs Zombie.PC.update\Plant vs Zombie\userdata-programdata-backup-20261219`.
- The stale `userdata` folder inside the game folder (files from 2010-2011)
  also copied to `userdata-backup-20261219` in the same folder.

## Proven on this build (static analysis of the actual exe)

### Plant definition table — matches appendix exactly
- Table base `0x71E9F0`, entry size `0x24`, all 53 entries have
  type == index, name pointers resolve (PEASHOOTER, SUNFLOWER, ...,
  IMITATER, EXPLODE_O_NUT, GIANT_WALLNUT, REPEATER).
- Fields confirmed: `+0x10` sun cost, `+0x14` recharge, `+0x1C` fire rate /
  production interval. Examples: Peashooter cost 100 recharge 750 fire 150;
  Sunflower cost 50 recharge 750 interval 2500; Cherry Bomb cost 150
  recharge 5000; Jalapeno cost 125 recharge 5000; Gatling Pea cost 250;
  Cattail cost 225; Imitater cost 0 recharge 750.

### Sun field and functions
- Sun value lives at board `+0x5578`. Evidence in this exe:
  - AddSun at `0x41E6E0`: `01 88 78 55 00 00` (`add [eax+0x5578], ecx`),
    then caps at `0x2706` (9990) at `0x41E6F7`.
  - SpendSun at `0x41E830`: reads `[edi+0x5578]`, subtracts cost, stores
    back at `0x41E846` (`89 B7 78 55 00 00`); on insufficient sun sets
    board `+0x5590` to `0x46` and returns 0.
  - CanAfford at `0x41E880`: compares cost against sun at `+0x5578`.
  - Board initialisation writes starting sun at `0x40D902` (5000),
    `0x40D919`/`0x40D939` (150), `0x40D945` (50), matching level types.
  - Sun pickup caller at `0x4336C0` passes object `+0x04` as the board
    pointer into AddSun with amounts 25 / 15 / 50 by pickup type.
- Expected original bytes for patch verification:
  - `0x41E6E0`: `01 88 78 55 00 00`
  - `0x41E846`: `89 B7 78 55 00 00`

## Board pointer chain — proven at runtime 2026-12-19

- Chain: `[[0x7296FC] + 0x868] + 0x5578` is the sun value.
- Global derivation: static xref count found 90 references in game code
  loading `0x7296FC` from `.data` as an object pointer (examples
  `0x40237C`, `0x406483` where `+0x734` is then dereferenced); the
  runtime scan proved the board sits at `+0x868` from it.
- Cheat Engine Lua scan of lawn+0x0..0x1000 found exactly one candidate
  whose `+0x5578` read 5, matching the sun shown in game: lawn+0x868.
  The appendix-era offset `0x768` is wrong for this build.
- Validation write: sun read 5, written 1235 through the chain, read back
  1235, and the in-game sun counter displayed 1235 (screenshot checked).
  Global `0x7296FC` held `0x024CA748` and board was `0x15861010` in that
  session; both are heap pointers and will differ per run.
- Plant table also confirmed at runtime: Peashooter cost read 100 from
  `0x71E9F0+0x10`.
- Lua scripts used (read/write only the fields above, nothing else):
  `pvz-phase0.CT` scan and `pvz-phase0b.CT` validation in the game folder.
  The copy in `Documents\Cheat Engine\autorun` was removed after use.


## Remaining five items — proven static from this exe 2026-12-19

All addresses below are from disassembly of the user's own exe.
Confidence: proven = read directly from instructions and callers.
Runtime tests per feature are still required before enabling them.

### Recharge
- Seed bank pointer at board+0x15C; packets at seedbank+0x28, stride
  0x50, max 10. Packet: +0x24 recharge counter, +0x28 recharge total,
  +0x34 type (-1 empty), +0x38 imitater type, +0x48 active byte,
  +0x49 refreshing byte.
- SetType 0x494760; start recharge 0x493AF0 (total copied from plant
  table +0x14, imitater-aware); update 0x491E10, increment at 0x491E4C
  bytes ff 47 24. Editing table recharge only affects the next recharge,
  not a packet already cooling down. Clean unlimited recharge: trainer
  periodically writes counter=0, total=0, active=1, refreshing=0.

### Held seed / cursor (slider)
- Cursor object at board+0x150: +0x24 packet index, +0x28 selected
  type, +0x2C imitater type, +0x30 mode (1 = plant).
- Slider writes type 0-52, mode=1, imitater=-1; Imitater writes
  type=48 plus imitater type, the same structure the game itself
  builds, avoiding the documented type-only crash. Runtime test still
  required. Types >= 53 forbidden.

### Add-plant
- Planting wrapper 0x40FA10: eax=row, stack board, column, type,
  imitater type, ret 0x10. Raw AddPlant 0x40F710: eax=board, stack
  column, row, type, imitater type. PlantInitialize 0x461480.
  Auto 5 calling these needs in-process execution (injection/code
  cave), a Task 5 design decision.

### Placement validation (bypass)
- CanPlantAt 0x410990: eax=row, stack column, board, type; 0 = ok,
  8 = prerequisite missing, 3 = needs water, 5 = needs Flower Pot.
- IsUpgradeOf 0x466E80 holds each prerequisite check (Gatling 40 on 7,
  Winter Melon 44 on 39, Twin Sunflower 41 on 1, Gloom 42 on 10,
  Cattail 43 on Lily Pad 16, Gold Magnet 45 on 31, Spikerock 46 on 21,
  Cob Cannon 47 on 34).
- IsUpgrade 0x46B980 (types 40-47), original bytes 83 f8 28. Proposed
  patch 32 c0 c3 (xor al,al; ret): upgrades plantable on empty tiles,
  Cattail on land or water without Lily Pad, occupied-tile rule stays.
  Side effect: upgrade packets lose special initial cooldown in some
  modes. Runtime test per plant required.
- Flower Pot scope DECIDED by user 2026-12-19: bypass it fully. All
  plants may be planted in the pool without a Lily Pad and on the roof
  without a Flower Pot.
- Return codes clarified: 3 is the water-plant-on-land rejection
  (Lily Pad/Tangle Kelp/Sea-shroom outside the pool, at 0x410E4F);
  11 is the pool-tile-blocked rejection for ordinary plants without a
  Lily Pad. Different paths, both real.
- Provenance: terrain grid at board+0x180 with pool value 3 comes from
  helper 0x40F6F0 comparing the same cell against 3; roof detection
  0x41EE90 reads background board+0x5564 (4 or 5 = roof). Full
  CanPlantAt disassembly dump: evidence/canplantat.asm.
- Terrain patch sites proven static in CanPlantAt (original bytes
  verified from the exe file): pool check 0x410BDD `75 27` -> `EB 27`
  skips the return-11 pool rejection; roof check 0x410C45 `75 0F` ->
  `EB 0F` skips return 5; water-plant gate 0x410E4D `75 0F` -> `EB 0F` (corrected from 0x410E4B, which holds `84 C0`)
  lets Lily Pad/Tangle Kelp/Sea-shroom plant on land and roof;
  Spikeweed/Spikerock: single jump at 0x410BB0 `74 11` -> `EB 20`
  (jmp 0x410BD2), skipping both terrain rejections while still loading
  the under-plant slot into edx at 0x410BD2. Jumping to 0x410BD6 would
  skip that load and risk a null dereference on empty tiles. An
  earlier two-NOP design was also wrong: it made spike on a Lily Pad
  or Flower Pot fall into return 12, breaking normal placement. Occupied-tile rejection (branch at 0x410D71 to return 1 at 0x410E84) stays intact, as do forbidden grid tiles and the Pumpkin,
  Coffee Bean, and Grave Buster paths. Runtime behaviour of plants in
  unnatural terrain still needs per-case testing.

### Zombie damage (one hit)
- Zombie pool board+0xA8, element 0x168: +0xC8 body health, +0xD0
  shield 1 health, +0xDC shield 2 health, +0xE4 extra layer.
- TakeDamage 0x542180: ecx=zombie, eax=flags, stack=damage; entry
  bytes 53 55 8b 6c 24 0c 56 57. Damage flows through layers; damage
  <= 0 does nothing. One-hit hook: at entry, if damage > 0 raise it
  (for example 100000), zero stays zero. Single-layer patch is not
  enough for shielded zombies. Dr. Zomboss out of scope for v1.

## Not yet proven
- Runtime behaviour of the five static items above (slider Imitater,
  bypass patch per plant, TakeDamage hook, recharge field writes).
- Board chain re-test after full game restart / level restart.

## Runtime step status

Done for sun and the board chain, with the user approving the Cheat
Engine UAC and Lua prompts (Cheat Engine runs as administrator, so Muse
cannot click it). One Cheat Engine instance remains open on the PC.

All six Task 0 items now have addresses proven on this build (sun and
board chain at runtime, the other five static from this exe). Runtime
tests per feature remain before enabling them in the trainer.
