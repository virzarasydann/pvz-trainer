use std::collections::BTreeMap;
use std::path::Path;

use pvz_trainer::features::{plant_slider, FeatureError};
use pvz_trainer::patch::PatchManager;
use pvz_trainer::process::{HotkeyPoller, MemoryBackend, ProcessError};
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

fn seed_level(mem: &mut TrackingMemory, cursor_packet_idx: i32, cursor_mode: i32, types: &[i32]) {
    let lawn = 0x0200_0000;
    let board = 0x1500_0000;
    let bank = 0x1600_0000;
    let cursor = 0x1700_0000;

    mem.seed_u32(0x7296FC, lawn);
    mem.seed_u32(lawn + 0x868, board);
    mem.seed_u32(board + 0x15C, bank);
    mem.seed_u32(board + 0x150, cursor);

    mem.seed_i32(cursor + 0x24, cursor_packet_idx);
    mem.seed_i32(cursor + 0x28, 0);
    mem.seed_i32(cursor + 0x2C, -1);
    mem.seed_i32(cursor + 0x30, cursor_mode);

    for slot in 0..10u32 {
        let pkt = bank + 0x28 + slot * 0x50;
        let ty = types.get(slot as usize).copied().unwrap_or(-1);
        mem.seed_i32(pkt + 0x34, ty);
        mem.seed_i32(pkt + 0x38, 7);
    }
}

#[test]
fn rejects_plant_id_53_and_above_without_writing_memory() {
    let profile = load_profile();
    let mut mem = TrackingMemory::new();
    seed_level(&mut mem, 0, 1, &[0, 1, 2]);
    let mut mgr = PatchManager::new(mem);

    for bad_id in [53u8, 54, 128, 255] {
        let err = plant_slider::set_packet_plant(&mut mgr, &profile, bad_id, None, 0).unwrap_err();
        assert!(matches!(err, FeatureError::InvalidPlantId(id) if id == bad_id));
    }
    assert_eq!(mgr.backend().writes, 0);
}

#[test]
fn rejects_imitater_48_without_writing_memory_while_disabled() {
    let profile = load_profile();
    let mut mem = TrackingMemory::new();
    seed_level(&mut mem, 0, 1, &[0, 1, 2]);
    let mut mgr = PatchManager::new(mem);

    let err = plant_slider::set_packet_plant(&mut mgr, &profile, 48, None, 0).unwrap_err();
    assert!(matches!(err, FeatureError::ImitaterDisabled));
    assert_eq!(mgr.backend().writes, 0);
}

#[test]
fn writes_seed_bank_packet_in_safe_order_without_touching_cursor() {
    let profile = load_profile();
    let mut mem = TrackingMemory::new();
    seed_level(&mut mem, 2, 1, &[0, 1, 5, 6]);
    let mut mgr = PatchManager::new(mem);

    let slot = plant_slider::set_packet_plant(&mut mgr, &profile, 34, None, 0).unwrap();
    assert_eq!(slot, 2);

    let pkt2 = 0x1600_0000 + 0x28 + 2 * 0x50;
    assert_eq!(mgr.backend().get_i32(pkt2 + 0x38), -1);
    assert_eq!(mgr.backend().get_i32(pkt2 + 0x34), 34);
    assert_eq!(
        mgr.backend().write_log,
        vec![
            (pkt2 + 0x38, (-1i32).to_le_bytes().to_vec()),
            (pkt2 + 0x34, 34i32.to_le_bytes().to_vec()),
        ]
    );

    // Cursor untouched
    let cursor = 0x1700_0000;
    assert_eq!(mgr.backend().get_i32(cursor + 0x24), 2);
    assert_eq!(mgr.backend().get_i32(cursor + 0x28), 0);
    assert_eq!(mgr.backend().get_i32(cursor + 0x30), 1);

    // Explode-o-nut (49) and Giant Wall-nut (50) also work cleanly on seed packet
    assert_eq!(plant_slider::set_packet_plant(&mut mgr, &profile, 49, Some(2), 0).unwrap(), 2);
    assert_eq!(mgr.backend().get_i32(pkt2 + 0x34), 49);
    assert_eq!(plant_slider::set_packet_plant(&mut mgr, &profile, 50, Some(2), 0).unwrap(), 2);
    assert_eq!(mgr.backend().get_i32(pkt2 + 0x34), 50);
}

#[test]
fn resolves_slot_from_cursor_then_last_clicked_then_fallback() {
    let profile = load_profile();

    // 1. Cursor points to valid occupied slot 1 -> picks 1
    let mut mem = TrackingMemory::new();
    seed_level(&mut mem, 1, 1, &[0, 3, 4]);
    let mut mgr = PatchManager::new(mem);
    assert_eq!(plant_slider::set_packet_plant(&mut mgr, &profile, 34, Some(2), 0).unwrap(), 1);

    // 2. Cursor idle (-1), last clicked slot 2 occupied -> picks 2
    let mut mem2 = TrackingMemory::new();
    seed_level(&mut mem2, -1, 0, &[0, 3, 4]);
    let mut mgr2 = PatchManager::new(mem2);
    assert_eq!(plant_slider::set_packet_plant(&mut mgr2, &profile, 34, Some(2), 0).unwrap(), 2);

    // 3. Cursor idle, no last clicked -> falls back to slot 0
    let mut mem3 = TrackingMemory::new();
    seed_level(&mut mem3, -1, 0, &[0, 3, 4]);
    let mut mgr3 = PatchManager::new(mem3);
    assert_eq!(plant_slider::set_packet_plant(&mut mgr3, &profile, 34, None, 0).unwrap(), 0);
}

#[test]
fn ignores_stale_cursor_packet_index_when_not_in_plant_mode() {
    let profile = load_profile();
    // Stale packet_index = 1 while cursor mode = 0 (not holding a seed)
    let mut mem = TrackingMemory::new();
    seed_level(&mut mem, 1, 0, &[0, 3, 4]);
    let mut mgr = PatchManager::new(mem);

    let chosen = plant_slider::set_packet_plant(&mut mgr, &profile, 34, Some(2), 0).unwrap();
    assert_eq!(chosen, 2);
}

#[test]
fn rejects_empty_target_slots_without_writing_memory() {
    let profile = load_profile();
    let mut mem = TrackingMemory::new();
    seed_level(&mut mem, -1, 0, &[-1, -1, -1]);
    let mut mgr = PatchManager::new(mem);

    let err = plant_slider::set_packet_plant(&mut mgr, &profile, 34, Some(2), 0).unwrap_err();
    assert!(matches!(err, FeatureError::NoActiveSeedSlot));
    assert_eq!(mgr.backend().writes, 0);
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
fn hotkey_poller_catches_short_synthetic_tap_and_drains_when_unfocused() {
    let mut poller = HotkeyPoller::new();

    // Unfocused press (both down and latched 0x0001) must be ignored and drained
    assert_eq!(poller.step_from_raw_states(false, 0x8001, 0x0000), 0);
    // Refocus with no new press -> still 0 (no stale trigger)
    assert_eq!(poller.step_from_raw_states(true, 0x0000, 0x0000), 0);

    // Short synthetic PageUp tap completed between polls (only LSB 0x0001 set)
    assert_eq!(poller.step_from_raw_states(true, 0x0001, 0x0000), 1);
    assert_eq!(poller.step_from_raw_states(true, 0x0000, 0x0000), 0);

    // Held PageDown steps once, not repeatedly on consecutive polls
    assert_eq!(poller.step_from_raw_states(true, 0x0000, 0x8001), -1);
    assert_eq!(poller.step_from_raw_states(true, 0x0000, 0x8000), 0);
    assert_eq!(poller.step_from_raw_states(true, 0x0000, 0x0000), 0);
}
