use crate::features::{read_board, verify_bytes, FeatureError};
use crate::patch::PatchManager;
use crate::plants::MAX_PLANT_ID;
use crate::process::MemoryBackend;
use crate::profile::{parse_hex_bytes, BuildProfile};

pub const MAX_SEED_PACKETS: u32 = 10;

pub fn verify_profile(
    backend: &impl MemoryBackend,
    profile: &BuildProfile,
) -> Result<(), FeatureError> {
    let expected = parse_hex_bytes(&profile.seed_bank.recharge_increment_bytes)?;
    verify_bytes(
        backend,
        "SeedPacketUpdateIncrement",
        profile.seed_bank.recharge_increment_addr,
        &expected,
    )?;
    Ok(())
}

pub fn set_enabled(
    mgr: &mut PatchManager<impl MemoryBackend>,
    profile: &BuildProfile,
    enabled: bool,
) -> Result<(), FeatureError> {
    if enabled {
        verify_profile(mgr.backend(), profile)?;
        tick(mgr, profile)?;
    }
    Ok(())
}

pub fn tick(
    mgr: &mut PatchManager<impl MemoryBackend>,
    profile: &BuildProfile,
) -> Result<(), FeatureError> {
    let Some(board) = read_board(mgr.backend(), profile)? else {
        return Ok(());
    };
    let sb = &profile.seed_bank;
    let seed_bank = mgr.backend().read_u32(board.wrapping_add(sb.board_offset))?;
    if seed_bank == 0 {
        return Ok(());
    }
    let packets_base = seed_bank.wrapping_add(sb.packets_offset);
    for slot in 0..MAX_SEED_PACKETS {
        let pkt = packets_base.wrapping_add(slot * sb.packet_size);
        let plant_type = mgr.backend().read_i32(pkt.wrapping_add(sb.packet_type_offset))?;
        if !(0..=MAX_PLANT_ID as i32).contains(&plant_type) {
            continue;
        }
        mgr.backend_mut()
            .write_i32(pkt.wrapping_add(sb.packet_recharge_counter_offset), 0)?;
        mgr.backend_mut()
            .write_i32(pkt.wrapping_add(sb.packet_recharge_total_offset), 0)?;
        mgr.backend_mut()
            .write(pkt.wrapping_add(sb.packet_active_offset), &[1])?;
        mgr.backend_mut()
            .write(pkt.wrapping_add(sb.packet_refreshing_offset), &[0])?;
    }
    Ok(())
}
