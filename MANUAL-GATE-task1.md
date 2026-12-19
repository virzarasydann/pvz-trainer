# Manual gate Task 1 — evidence (2026-12-19)

Run by user on Windows PC from GitHub artifact, checked by Muse.

- Trainer window 300x420, undecorated, minimize/close buttons present.
- Attached to PlantsVsZombies.exe pid 9728 automatically.
- Build hash read as 5f650f52, profile matched after profile file was
  placed beside the exe (artifact nesting fixed in CI d528c26).
- Log: "Attached to PlantsVsZombies.exe (pid 9728, hash 5f650f52,
  profile matched: true)"; previous run "Worker shutting down cleanly".
- All five feature checkboxes and plant slider disabled (Task 1 scope).
- Screenshot: evidence/manual-gate-matched.jpg
- User confirmed 2026-12-19 19:28 +07 that the remaining manual gate
  checks all passed on his PC: float above game, minimize/restore,
  game closed and reopened while attached, close/reopen with settings.
  (User attestation; Muse did not independently observe these steps.)
- Revision 2 binary (commit 0eead6b) retested 2026-12-19 19:47 +07:
  trainer started before the game showing "Not attached", game then
  opened (pid 8120), trainer attached by itself, "Build 5f650f52
  matched". Observed directly by Muse on the Windows PC.
  Still not explicitly recorded: 10x clean attach/detach, elevation
  message.
- Attach/detach 10 cycles on revision 2 binary, run by Muse on the
  Windows PC 2026-12-19 19:49-19:53 +07 with user permission: 10/10
  clean. Each game close showed trainer "Not attached", each relaunch
  attached by itself with "Build 5f650f52 matched", trainer pid 10628
  never restarted, no crashes or dialogs. Game pids cycled
  8120 -> 15332 -> 11060 -> 1828 -> 9156 -> 3964 -> 15012 -> 10064 ->
  11188 -> 9028 -> 12508.
  Remaining Step 5 item: elevation message, untested because it needs
  a UAC approval from the user.
