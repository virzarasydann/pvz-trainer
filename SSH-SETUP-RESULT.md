# SSH Setup Result (2026-12-19)

- whoami: desktop-pq65fjs\virzaabsyar, member of BUILTIN\Administrators.
- ThinkPad public key antigravity-thinkpad-pvz installed in
  C:\ProgramData\ssh\administrators_authorized_keys, ACL locked to
  Administrators:F and SYSTEM:F, inheritance removed.
- Firewall rule "OpenSSH Tailscale only": RemoteAddress
  100.64.0.0/255.192.0.0 (Tailscale 100.64.0.0/10). Default allow-any
  rule removed earlier by install script.
- sshd: Running, StartType Automatic. PasswordAuthentication no,
  key-only login (Muse key login proven before ThinkPad key added).
- Verified from ThinkPad: ssh -i ~/.ssh/id_ed25519_pvz
  VirzaAbsyar@100.64.203.49 -> DESKTOP-PQ65FJS,
  desktop-pq65fjs\virzaabsyar.
- Windows toolchain: rustc 1.84.1, cargo 1.84.1 present. MSVC Build
  Tools not checked. PlantsVsZombies.exe not running at check time.
- REPORT-task1.md questions already answered: label ID: Name kept,
  Flower Pot scope full terrain bypass, recorded in PLAN.md.
