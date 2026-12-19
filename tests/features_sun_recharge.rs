use std::collections::BTreeMap;
use std::path::Path;

use pvz_trainer::features::{recharge, sun, FeatureError};
use pvz_trainer::patch::PatchManager;
use pvz_trainer::process::{MemoryBackend, ProcessError};
use pvz_trainer::profile::BuildProfile;

struct FakeMemory {
    bytes: BTreeMap<u32, u8>,
}

impl FakeMemory {
    fn new() -> Self {
        Self {
            bytes: BTreeMap::new(),
        }
    }

    fn seed(&mut self, addr: u32, data: &[u8]) {
        for (i, b) in data.iter().enumerate() {
            self.bytes.insert(addr + i as u32, *b);
        }
    }

    fn seed_u32(&mut self, addr: u32, val: u32) {
        self.seed(addr, &val.to_le_bytes());
    }

    fn seed_i32(&mut self, addr: u32, val: i32) {
        self.seed(addr, &val.to_le_bytes());
    }

    fn get_i32(&self, addr: u32) -> i32 {
        let mut buf = [0u8; 4];
        for (i, slot) in buf.iter_mut().enumerate() {
            *slot = self.bytes[&(addr + i as u32)];
        }
        i32::from_le_bytes(buf)
    }

    fn get_u8(&self, addr: u32) -> u8 {
        self.bytes[&addr]
    }
}

impl MemoryBackend for FakeMemory {
    fn read(&self, addr: u32, buf: &mut [u8]) -> Result<(), ProcessError> {
        for (i, slot) in buf.iter_mut().enumerate() {
            let a = addr.checked_add(i as u32).ok_or(ProcessError::InvalidAddress(addr))?;
            *slot = *self.bytes.get(&a).ok_or(ProcessError::InvalidAddress(a))?;
        }
        Ok(())
    }

    fn write(&mut self, addr: u32, bytes: &[u8]) -> Result<(), ProcessError> {
        for (i, b) in bytes.iter().enumerate() {
            let a = addr.checked_add(i as u32).ok_or(ProcessError::InvalidAddress(addr))?;
            if !self.bytes.contains_key(&a) {
                return Err(ProcessError::InvalidAddress(a));
            }
            self.bytes.insert(a, *b);
        }
        Ok(())
    }
}

fn load_profile() -> BuildProfile {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("profile-5f650f52.toml");
    let raw = std::fs::read_to_string(path).unwrap();
    toml::from_str(&raw).unwrap()
}

fn seed_sun_signatures(mem: &mut FakeMemory) {
    mem.seed(0x41E6E0, &[0x01, 0x88, 0x78, 0x55, 0x00, 0x00]);
    mem.seed(0x41E846, &[0x89, 0xB7, 0x78, 0x55, 0x00, 0x00]);
}

fn seed_board_chain(mem: &mut FakeMemory, lawn: u32, board: u32) {
    mem.seed_u32(0x7296FC, lawn);
    if lawn != 0 {
        mem.seed_u32(lawn + 0x868, board);
    }
}

#[test]
fn sun_verify_rejects_mismatched_bytes() {
    let profile = load_profile();
    let mut mem = FakeMemory::new();
    mem.seed(0x41E6E0, &[0x90; 6]);
    mem.seed(0x41E846, &[0x89, 0xB7, 0x78, 0x55, 0x00, 0x00]);
    let mgr = PatchManager::new(mem);

    let err = sun::verify_profile(mgr.backend(), &profile).unwrap_err();
    assert!(matches!(err, FeatureError::BuildMismatch { .. }));
}

#[test]
fn sun_freezes_value_at_cap_and_skips_null_board() {
    let profile = load_profile();
    let mut mem = FakeMemory::new();
    seed_sun_signatures(&mut mem);
    seed_board_chain(&mut mem, 0x0200_0000, 0);
    let mut mgr = PatchManager::new(mem);

    sun::tick(&mut mgr, &profile).unwrap();

    mgr.backend_mut().seed_u32(0x0200_0000 + 0x868, 0x1500_0000);
    mgr.backend_mut().seed_i32(0x1500_0000 + 0x5578, 50);

    sun::tick(&mut mgr, &profile).unwrap();
    assert_eq!(mgr.backend().get_i32(0x1500_0000 + 0x5578), 9990);
}

#[test]
fn recharge_verify_rejects_mismatched_bytes() {
    let profile = load_profile();
    let mut mem = FakeMemory::new();
    mem.seed(0x491E4C, &[0x90, 0x90, 0x90]);
    let mgr = PatchManager::new(mem);

    let err = recharge::verify_profile(mgr.backend(), &profile).unwrap_err();
    assert!(matches!(err, FeatureError::BuildMismatch { .. }));
}

#[test]
fn recharge_resets_only_occupied_seed_packets() {
    let profile = load_profile();
    let mut mem = FakeMemory::new();
    mem.seed(0x491E4C, &[0xFF, 0x47, 0x24]);
    let lawn = 0x0200_0000;
    let board = 0x1500_0000;
    let bank = 0x1600_0000;
    seed_board_chain(&mut mem, lawn, board);
    mem.seed_u32(board + 0x15C, bank);

    let pkt0 = bank + 0x28;
    mem.seed_i32(pkt0 + 0x24, 120);
    mem.seed_i32(pkt0 + 0x28, 750);
    mem.seed_i32(pkt0 + 0x34, 2); // Cherry Bomb
    mem.seed(pkt0 + 0x48, &[0]);
    mem.seed(pkt0 + 0x49, &[1]);

    let pkt1 = bank + 0x28 + 0x50;
    mem.seed_i32(pkt1 + 0x24, 99);
    mem.seed_i32(pkt1 + 0x28, 500);
    mem.seed_i32(pkt1 + 0x34, -1); // Empty slot
    mem.seed(pkt1 + 0x48, &[0]);
    mem.seed(pkt1 + 0x49, &[1]);

    for slot in 2..10u32 {
        let p = bank + 0x28 + slot * 0x50;
        mem.seed_i32(p + 0x34, -1);
    }
    let pkt9 = bank + 0x28 + 9 * 0x50;
    mem.seed_i32(pkt9 + 0x24, 55);
    mem.seed_i32(pkt9 + 0x28, 300);
    mem.seed_i32(pkt9 + 0x34, 99); // Out-of-range garbage value
    mem.seed(pkt9 + 0x48, &[0]);
    mem.seed(pkt9 + 0x49, &[1]);

    let mut mgr = PatchManager::new(mem);
    recharge::tick(&mut mgr, &profile).unwrap();

    assert_eq!(mgr.backend().get_i32(pkt0 + 0x24), 0);
    assert_eq!(mgr.backend().get_i32(pkt0 + 0x28), 0);
    assert_eq!(mgr.backend().get_u8(pkt0 + 0x48), 1);
    assert_eq!(mgr.backend().get_u8(pkt0 + 0x49), 0);

    // Empty packet left untouched
    assert_eq!(mgr.backend().get_i32(pkt1 + 0x24), 99);
    assert_eq!(mgr.backend().get_i32(pkt1 + 0x28), 500);
    assert_eq!(mgr.backend().get_u8(pkt1 + 0x48), 0);
    assert_eq!(mgr.backend().get_u8(pkt1 + 0x49), 1);

    // Out-of-range packet left untouched
    assert_eq!(mgr.backend().get_i32(pkt9 + 0x24), 55);
    assert_eq!(mgr.backend().get_i32(pkt9 + 0x28), 300);
    assert_eq!(mgr.backend().get_u8(pkt9 + 0x48), 0);
    assert_eq!(mgr.backend().get_u8(pkt9 + 0x49), 1);
}
