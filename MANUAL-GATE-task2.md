# Manual gate Task 2 — acceptance evidence (2026-12-19)

Run by Muse on the user's Windows PC with permission, trainer build
commit 6e13806, game Level 4-9, profile matched.

- Unlimited sun + recharge checked: sun displayed 9990 in game.
  evidence/task2-pause-sun9990.jpg
- Six paid plantings (Cactus 125, Magnet-shroom 100): sun stayed 9990
  in every screenshot, packets relit immediately. Some plantings were
  in fog and not individually visible; at least 3 clearly planted.
- Same seed (Puff-shroom) planted 5 times in a row: packet stayed lit,
  no crash, no cooldown bar glitch, sun stayed 9990.
  evidence/task2-recharge.jpg
- Unlimited sun unchecked, recharge still on: planted Cactus 125, sun
  dropped exactly 9990 -> 9865, packet relit. Unaffordable-packet
  dimming NOT tested: sun was still high enough for every packet.
- Unlimited recharge unchecked: planted Jalapeno 125, sun 9865 ->
  9740, Jalapeno packet greyed into normal cooldown.
  evidence/task2-restore.jpg
- Trainer closed mid-level: game kept running normally, sun 9740,
  cooldown state preserved.

Conclusion: Task 2 acceptance passed, with unaffordable-packet dimming
under recharge-only still untested.
