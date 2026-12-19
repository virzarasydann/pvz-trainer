use std::collections::BTreeMap;
use std::path::Path;

use pvz_trainer::features::{plant_slider, FeatureError};
use pvz_trainer::patch::PatchManager;
use pvz_trainer::process::{MemoryBackend, ProcessError};
use pvz_trainer::profile::BuildProfile;

struct TrackingMemory {
    bytes: BTreeMap<u32, u8>,
    writes: usize,
    write_log: Vec<(u32, Vec<u8>)>,
}

impl TrackingMemory {
    fn new() -> Self {
        Self {
            bytes: BTreeMap::new(),
            writes: 0,
            write_log: Vec::new(),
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
}

impl MemoryBackend for TrackingMemory {
    fn read(&self, addr: u32, buf: &mut [u8]) -> Result<(), ProcessError> {
        for (i, slot) in buf.iter_mut().enumerate() {
            let a = addr.checked_add(i as u32).ok_or(ProcessError::InvalidAddress(addr))?;
            *slot = *self.bytes.get(&a).ok_or(ProcessError::InvalidAddress(a))?;
        }
        Ok(())
    }

    fn write(&mut self, addr: u32, bytes: &[u8]) -> Result<(), ProcessError> {
        self.writes += 1;
        self.write_log.push((addr, bytes.to_vec()));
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

fn seed_cursor(mem: &mut TrackingMemory, lawn: u32, board: u32, cursor: u32) {
    mem.seed_u32(0x7296FC, lawn);
    mem.seed_u32(lawn + 0x868, board);
    mem.seed_u32(board + 0x150, cursor);
    if cursor != 0 {
        mem.seed_i32(cursor + 0x28, -1);
        mem.seed_i32(cursor + 0x2C, -1);
        mem.seed_i32(cursor + 0x30, 0);
    }
}

#[test]
fn rejects_plant_id_53_and_above_without_writing_memory() {
    let profile = load_profile();
    let mut mem = TrackingMemory::new();
    seed_cursor(&mut mem, 0x0200_0000, 0x1500_0000, 0x1700_0000);
    let mut mgr = PatchManager::new(mem);

    for bad_id in [53u8, 54, 128, 255] {
        let err = plant_slider::set_plant(&mut mgr, &profile, bad_id).unwrap_err();
        assert!(matches!(err, FeatureError::InvalidPlantId(id) if id == bad_id));
    }
    assert_eq!(mgr.backend().writes, 0);
}

#[test]
fn writes_normal_plant_to_held_cursor_object() {
    let profile = load_profile();
    let mut mem = TrackingMemory::new();
    let cursor = 0x1700_0000;
    seed_cursor(&mut mem, 0x0200_0000, 0x1500_0000, cursor);
    let mut mgr = PatchManager::new(mem);

    plant_slider::set_plant(&mut mgr, &profile, 43).unwrap();
    assert_eq!(mgr.backend().get_i32(cursor + 0x28), 43);
    assert_eq!(mgr.backend().get_i32(cursor + 0x2C), -1);
    assert_eq!(mgr.backend().get_i32(cursor + 0x30), 1);
    assert_eq!(
        mgr.backend().write_log,
        vec![
            (cursor + 0x2C, (-1i32).to_le_bytes().to_vec()),
            (cursor + 0x28, 43i32.to_le_bytes().to_vec()),
            (cursor + 0x30, 1i32.to_le_bytes().to_vec()),
        ]
    );
}

#[test]
fn initial_slider_reason_preserves_imitater_disabled_notice() {
    use pvz_trainer::worker::initial_slider_reason;
    let reason = initial_slider_reason(48).expect("ID 48 must keep disabled reason");
    assert!(reason.contains("disabled"));
    assert!(initial_slider_reason(0).is_none());
    assert!(initial_slider_reason(49).is_none());
}

#[test]
fn writes_explode_o_nut_and_giant_wall_nut() {
    let profile = load_profile();
    let mut mem = TrackingMemory::new();
    let cursor = 0x1700_0000;
    seed_cursor(&mut mem, 0x0200_0000, 0x1500_0000, cursor);
    let mut mgr = PatchManager::new(mem);

    for special_id in [49u8, 50u8] {
        plant_slider::set_plant(&mut mgr, &profile, special_id).unwrap();
        assert_eq!(mgr.backend().get_i32(cursor + 0x28), special_id as i32);
        assert_eq!(mgr.backend().get_i32(cursor + 0x2C), -1);
        assert_eq!(mgr.backend().get_i32(cursor + 0x30), 1);
    }
}

#[test]
fn rejects_imitater_48_without_writing_memory_while_disabled() {
    let profile = load_profile();
    let mut mem = TrackingMemory::new();
    let cursor = 0x1700_0000;
    seed_cursor(&mut mem, 0x0200_0000, 0x1500_0000, cursor);
    let mut mgr = PatchManager::new(mem);

    let err = plant_slider::set_plant(&mut mgr, &profile, 48).unwrap_err();
    assert!(matches!(err, FeatureError::ImitaterDisabled));
    assert_eq!(mgr.backend().writes, 0);
    assert_eq!(mgr.backend().get_i32(cursor + 0x28), -1);
    assert_eq!(mgr.backend().get_i32(cursor + 0x2C), -1);
    assert_eq!(mgr.backend().get_i32(cursor + 0x30), 0);
}

#[test]
fn returns_no_active_board_when_cursor_pointer_is_null() {
    let profile = load_profile();
    let mut mem = TrackingMemory::new();
    seed_cursor(&mut mem, 0x0200_0000, 0x1500_0000, 0);
    let mut mgr = PatchManager::new(mem);

    let err = plant_slider::set_plant(&mut mgr, &profile, 0).unwrap_err();
    assert!(matches!(err, FeatureError::NoActiveBoard));
    assert_eq!(mgr.backend().writes, 0);
}
