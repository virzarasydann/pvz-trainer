pub mod bypass;
pub mod plant_slider;
pub mod recharge;
pub mod sun;

use thiserror::Error;

use crate::patch::PatchError;
use crate::process::{MemoryBackend, ProcessError};
use crate::profile::{BuildProfile, ProfileError};

#[derive(Debug, Error)]
pub enum FeatureError {
    #[error("No matching build profile loaded")]
    MissingProfile,
    #[error("Missing required profile data: {0}")]
    MissingProfileData(&'static str),
    #[error("Build signature mismatch for {site} at 0x{address:08X}: expected {expected:02X?}, got {actual:02X?}")]
    BuildMismatch {
        site: &'static str,
        address: u32,
        expected: Vec<u8>,
        actual: Vec<u8>,
    },
    #[error("No active level board right now")]
    NoActiveBoard,
    #[error("No occupied seed packet found in seed bank")]
    NoActiveSeedSlot,
    #[error("Plant ID {0} is out of range (valid IDs: 0 to 52)")]
    InvalidPlantId(u8),
    #[error("Imitater (ID 48) is experimental and disabled until runtime planting test passes")]
    ImitaterDisabled,
    #[error(transparent)]
    Patch(#[from] PatchError),
    #[error(transparent)]
    Process(#[from] ProcessError),
    #[error(transparent)]
    Profile(#[from] ProfileError),
}

pub fn verify_bytes(
    backend: &impl MemoryBackend,
    site: &'static str,
    address: u32,
    expected: &[u8],
) -> Result<(), FeatureError> {
    let mut actual = vec![0u8; expected.len()];
    backend.read(address, &mut actual)?;
    if actual != expected {
        return Err(FeatureError::BuildMismatch {
            site,
            address,
            expected: expected.to_vec(),
            actual,
        });
    }
    Ok(())
}

pub fn read_board(backend: &impl MemoryBackend, profile: &BuildProfile) -> Result<Option<u32>, FeatureError> {
    let lawn = backend.read_u32(profile.board_chain.lawnapp_global)?;
    if lawn == 0 {
        return Ok(None);
    }
    let board = backend.read_u32(lawn.wrapping_add(profile.board_chain.board_offset))?;
    if board == 0 {
        return Ok(None);
    }
    Ok(Some(board))
}
