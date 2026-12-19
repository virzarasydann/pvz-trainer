use crate::features::{read_board, FeatureError};
use crate::patch::PatchManager;
use crate::plants::MAX_PLANT_ID;
use crate::process::MemoryBackend;
use crate::profile::BuildProfile;

pub const IMITATER_ID: u8 = 48;
pub const MAX_SEED_PACKETS: u8 = 10;

fn is_populated_slot(
    backend: &impl MemoryBackend,
    profile: &BuildProfile,
    seed_bank: u32,
    slot: u8,
) -> Result<bool, FeatureError> {
    if slot >= MAX_SEED_PACKETS {
        return Ok(false);
    }
    let sb = &profile.seed_bank;
    let pkt = seed_bank
        .wrapping_add(sb.packets_offset)
        .wrapping_add(slot as u32 * sb.packet_size);
    let current_type = backend.read_i32(pkt.wrapping_add(sb.packet_type_offset))?;
    Ok((0..=MAX_PLANT_ID as i32).contains(&current_type))
}

fn read_cursor_packet_index(
    backend: &impl MemoryBackend,
    profile: &BuildProfile,
    board: u32,
    require_plant_mode: bool,
) -> Result<Option<u8>, FeatureError> {
    let c = &profile.cursor;
    let cursor = backend.read_u32(board.wrapping_add(c.board_offset))?;
    if cursor == 0 {
        return Ok(None);
    }
    if require_plant_mode {
        let mode = backend.read_i32(cursor.wrapping_add(c.mode_offset))?;
        if mode != c.mode_plant as i32 {
            return Ok(None);
        }
    }
    let idx = backend.read_i32(cursor.wrapping_add(c.packet_index_offset))?;
    if (0..MAX_SEED_PACKETS as i32).contains(&idx) {
        Ok(Some(idx as u8))
    } else {
        Ok(None)
    }
}

pub fn read_selected_cursor_slot(
    backend: &impl MemoryBackend,
    profile: &BuildProfile,
    board: u32,
) -> Result<Option<u8>, FeatureError> {
    read_cursor_packet_index(backend, profile, board, true)
}

fn resolve_target_slot(
    backend: &impl MemoryBackend,
    profile: &BuildProfile,
    board: u32,
    seed_bank: u32,
    last_clicked_slot: Option<u8>,
    fallback_slot: u8,
) -> Result<u8, FeatureError> {
    if let Some(slot) = read_cursor_packet_index(backend, profile, board, false)? {
        if is_populated_slot(backend, profile, seed_bank, slot)? {
            return Ok(slot);
        }
    }
    if let Some(slot) = last_clicked_slot {
        if is_populated_slot(backend, profile, seed_bank, slot)? {
            return Ok(slot);
        }
    }
    if is_populated_slot(backend, profile, seed_bank, fallback_slot)? {
        return Ok(fallback_slot);
    }
    Err(FeatureError::NoActiveSeedSlot)
}

/// Replaces the plant type on the selected seed-bank packet (never writes cursor fields).
/// Write order: imitater type (+0x38 = -1) first, then plant type (+0x34).
pub fn set_packet_plant(
    mgr: &mut PatchManager<impl MemoryBackend>,
    profile: &BuildProfile,
    plant_id: u8,
    last_clicked_slot: Option<u8>,
    fallback_slot: u8,
) -> Result<u8, FeatureError> {
    if plant_id > MAX_PLANT_ID {
        return Err(FeatureError::InvalidPlantId(plant_id));
    }
    if plant_id == IMITATER_ID {
        return Err(FeatureError::ImitaterDisabled);
    }

    let Some(board) = read_board(mgr.backend(), profile)? else {
        return Err(FeatureError::NoActiveBoard);
    };

    let sb = &profile.seed_bank;
    let seed_bank = mgr.backend().read_u32(board.wrapping_add(sb.board_offset))?;
    if seed_bank == 0 {
        return Err(FeatureError::NoActiveBoard);
    }

    let slot = resolve_target_slot(
        mgr.backend(),
        profile,
        board,
        seed_bank,
        last_clicked_slot,
        fallback_slot,
    )?;

    let pkt = seed_bank
        .wrapping_add(sb.packets_offset)
        .wrapping_add(slot as u32 * sb.packet_size);
    mgr.backend_mut()
        .write_i32(pkt.wrapping_add(sb.packet_imitater_type_offset), -1)?;
    mgr.backend_mut()
        .write_i32(pkt.wrapping_add(sb.packet_type_offset), plant_id as i32)?;
    Ok(slot)
}
