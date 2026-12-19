use std::collections::BTreeMap;
use std::path::Path;

use pvz_trainer::features::{bypass, FeatureError};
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

    fn read_vec(&self, addr: u32, len: usize) -> Vec<u8> {
        (0..len).map(|i| self.bytes[&(addr + i as u32)]).collect()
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

fn seed_all_bypass_sites(mem: &mut FakeMemory) {
    mem.seed(0x46B980, &[0x83, 0xF8, 0x28]);
    mem.seed(0x4205A0, &[0x51, 0x53, 0x57]);
    mem.seed(0x410BDD, &[0x75, 0x27]);
    mem.seed(0x410C45, &[0x75, 0x0F]);
    mem.seed(0x410E4D, &[0x75, 0x0F]);
    mem.seed(0x410E30, &[0x74, 0x52]);
    mem.seed(0x410BB0, &[0x74, 0x11]);
}

#[test]
fn applies_and_restores_all_seven_bypass_patches() {
    let profile = load_profile();
    let mut mem = FakeMemory::new();
    seed_all_bypass_sites(&mut mem);
    let mut mgr = PatchManager::new(mem);

    bypass::set_enabled(&mut mgr, &profile, true).unwrap();
    assert_eq!(mgr.backend().read_vec(0x46B980, 3), vec![0x32, 0xC0, 0xC3]);
    assert_eq!(mgr.backend().read_vec(0x4205A0, 3), vec![0xB0, 0x01, 0xC3]);
    assert_eq!(mgr.backend().read_vec(0x410BDD, 2), vec![0xEB, 0x27]);
    assert_eq!(mgr.backend().read_vec(0x410C45, 2), vec![0xEB, 0x0F]);
    assert_eq!(mgr.backend().read_vec(0x410E4D, 2), vec![0xEB, 0x0F]);
    assert_eq!(mgr.backend().read_vec(0x410E30, 2), vec![0x90, 0x90]);
    assert_eq!(mgr.backend().read_vec(0x410BB0, 2), vec![0xEB, 0x20]);

    bypass::set_enabled(&mut mgr, &profile, false).unwrap();
    assert_eq!(mgr.backend().read_vec(0x46B980, 3), vec![0x83, 0xF8, 0x28]);
    assert_eq!(mgr.backend().read_vec(0x4205A0, 3), vec![0x51, 0x53, 0x57]);
    assert_eq!(mgr.backend().read_vec(0x410BDD, 2), vec![0x75, 0x27]);
    assert_eq!(mgr.backend().read_vec(0x410C45, 2), vec![0x75, 0x0F]);
    assert_eq!(mgr.backend().read_vec(0x410E4D, 2), vec![0x75, 0x0F]);
    assert_eq!(mgr.backend().read_vec(0x410E30, 2), vec![0x74, 0x52]);
    assert_eq!(mgr.backend().read_vec(0x410BB0, 2), vec![0x74, 0x11]);
}

#[test]
fn fails_closed_without_partial_patch_when_one_site_mismatches() {
    let profile = load_profile();
    let mut mem = FakeMemory::new();
    seed_all_bypass_sites(&mut mem);
    mem.seed(0x410E30, &[0x90, 0x90]); // corrupt Cattail special-mode land gate
    let mut mgr = PatchManager::new(mem);

    let err = bypass::set_enabled(&mut mgr, &profile, true).unwrap_err();
    assert!(matches!(err, FeatureError::BuildMismatch { .. }));

    // None of the other six sites were patched
    assert_eq!(mgr.backend().read_vec(0x46B980, 3), vec![0x83, 0xF8, 0x28]);
    assert_eq!(mgr.backend().read_vec(0x4205A0, 3), vec![0x51, 0x53, 0x57]);
    assert_eq!(mgr.backend().read_vec(0x410BDD, 2), vec![0x75, 0x27]);
    assert_eq!(mgr.backend().read_vec(0x410C45, 2), vec![0x75, 0x0F]);
    assert_eq!(mgr.backend().read_vec(0x410E4D, 2), vec![0x75, 0x0F]);
    assert_eq!(mgr.backend().read_vec(0x410E30, 2), vec![0x90, 0x90]);
    assert_eq!(mgr.backend().read_vec(0x410BB0, 2), vec![0x74, 0x11]);
    assert!(mgr.applied_ids().is_empty());
}
