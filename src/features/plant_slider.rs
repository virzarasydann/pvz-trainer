use crate::features::{read_board, FeatureError};
use crate::patch::PatchManager;
use crate::plants::MAX_PLANT_ID;
use crate::process::MemoryBackend;
use crate::profile::BuildProfile;

pub const IMITATER_ID: u8 = 48;

pub fn set_plant(
    mgr: &mut PatchManager<impl MemoryBackend>,
    profile: &BuildProfile,
    plant_id: u8,
) -> Result<(), FeatureError> {
    if plant_id > MAX_PLANT_ID {
        return Err(FeatureError::InvalidPlantId(plant_id));
    }
    if plant_id == IMITATER_ID {
        return Err(FeatureError::ImitaterDisabled);
    }

    let Some(board) = read_board(mgr.backend(), profile)? else {
        return Err(FeatureError::NoActiveBoard);
    };

    let c = &profile.cursor;
    let cursor = mgr.backend().read_u32(board.wrapping_add(c.board_offset))?;
    if cursor == 0 {
        return Err(FeatureError::NoActiveBoard);
    }

    mgr.backend_mut()
        .write_i32(cursor.wrapping_add(c.imitater_type_offset), -1)?;
    mgr.backend_mut()
        .write_i32(cursor.wrapping_add(c.type_offset), plant_id as i32)?;
    mgr.backend_mut()
        .write_i32(cursor.wrapping_add(c.mode_offset), c.mode_plant as i32)?;
    Ok(())
}
