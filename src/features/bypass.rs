use crate::features::{verify_bytes, FeatureError};
use crate::patch::{Patch, PatchManager};
use crate::process::MemoryBackend;
use crate::profile::{parse_hex_bytes, BuildProfile};

const PATCH_IDS: [&str; 5] = [
    "bypass_is_upgrade",
    "bypass_pool_check",
    "bypass_roof_check",
    "bypass_water_plant_gate",
    "bypass_spike_terrain",
];

pub fn build_patches(profile: &BuildProfile) -> Result<Vec<Patch>, FeatureError> {
    let p = &profile.placement;
    let terrain = p.terrain.as_ref().ok_or(FeatureError::MissingProfileData(
        "placement.terrain missing from profile",
    ))?;

    Ok(vec![
        Patch {
            id: PATCH_IDS[0],
            address: p.is_upgrade_fn,
            original: parse_hex_bytes(&p.is_upgrade_original_bytes)?,
            replacement: parse_hex_bytes(&p.is_upgrade_patch_bytes)?,
        },
        Patch {
            id: PATCH_IDS[1],
            address: terrain.pool_check_addr,
            original: parse_hex_bytes(&terrain.pool_check_original_bytes)?,
            replacement: parse_hex_bytes(&terrain.pool_check_patch_bytes)?,
        },
        Patch {
            id: PATCH_IDS[2],
            address: terrain.roof_check_addr,
            original: parse_hex_bytes(&terrain.roof_check_original_bytes)?,
            replacement: parse_hex_bytes(&terrain.roof_check_patch_bytes)?,
        },
        Patch {
            id: PATCH_IDS[3],
            address: terrain.water_plant_gate_addr,
            original: parse_hex_bytes(&terrain.water_plant_gate_original_bytes)?,
            replacement: parse_hex_bytes(&terrain.water_plant_gate_patch_bytes)?,
        },
        Patch {
            id: PATCH_IDS[4],
            address: terrain.spike_terrain_check_addr,
            original: parse_hex_bytes(&terrain.spike_terrain_check_original_bytes)?,
            replacement: parse_hex_bytes(&terrain.spike_terrain_check_patch_bytes)?,
        },
    ])
}

pub fn verify_profile(
    backend: &impl MemoryBackend,
    profile: &BuildProfile,
) -> Result<(), FeatureError> {
    let patches = build_patches(profile)?;
    for patch in &patches {
        verify_bytes(backend, patch.id, patch.address, &patch.original)?;
    }
    Ok(())
}

pub fn set_enabled(
    mgr: &mut PatchManager<impl MemoryBackend>,
    profile: &BuildProfile,
    enabled: bool,
) -> Result<(), FeatureError> {
    if enabled {
        let patches = build_patches(profile)?;
        for patch in &patches {
            verify_bytes(mgr.backend(), patch.id, patch.address, &patch.original)?;
        }
        let mut applied_now = Vec::new();
        for patch in patches {
            let id = patch.id;
            if let Err(err) = mgr.apply(patch) {
                for done_id in applied_now.into_iter().rev() {
                    let _ = mgr.restore(done_id);
                }
                return Err(err.into());
            }
            applied_now.push(id);
        }
    } else {
        for id in PATCH_IDS.into_iter().rev() {
            if mgr.is_applied(id) {
                mgr.restore(id)?;
            }
        }
    }
    Ok(())
}
