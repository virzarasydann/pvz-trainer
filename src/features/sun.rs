use crate::features::{read_board, verify_bytes, FeatureError};
use crate::patch::PatchManager;
use crate::process::MemoryBackend;
use crate::profile::{parse_hex_bytes, BuildProfile};

pub fn verify_profile(
    backend: &impl MemoryBackend,
    profile: &BuildProfile,
) -> Result<(), FeatureError> {
    let add_expected = parse_hex_bytes(&profile.sun.add_sun_bytes)?;
    verify_bytes(backend, "AddSun", profile.sun.add_sun_fn, &add_expected)?;

    let spend_expected = parse_hex_bytes(&profile.sun.spend_store_bytes)?;
    verify_bytes(backend, "SpendSun", profile.sun.spend_store_addr, &spend_expected)?;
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
    let sun_addr = board.wrapping_add(profile.sun.board_offset);
    mgr.backend_mut().write_i32(sun_addr, profile.sun.sun_cap)?;
    Ok(())
}
