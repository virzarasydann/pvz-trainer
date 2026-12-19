use std::fs;
use std::path::Path;

use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum ProfileError {
    #[error("Failed to read profile {path}: {source}")]
    Io {
        path: String,
        source: std::io::Error,
    },
    #[error("Failed to parse TOML in {path}: {source}")]
    Parse {
        path: String,
        source: toml::de::Error,
    },
    #[error("Invalid hex byte sequence '{0}'")]
    InvalidHex(String),
}

#[derive(Debug, Clone, Deserialize)]
pub struct BuildProfile {
    pub build: BuildSection,
    pub save_backup: Option<SaveBackupSection>,
    pub plant_table: PlantTableSection,
    pub sun: SunSection,
    pub board_chain: BoardChainSection,
    pub seed_bank: SeedBankSection,
    pub cursor: CursorSection,
    pub add_plant: AddPlantSection,
    pub placement: PlacementSection,
    pub zombie: ZombieSection,
}

impl BuildProfile {
    pub fn hash_prefix(&self) -> &str {
        let end = self.build.exe_sha256.len().min(8);
        &self.build.exe_sha256[..end]
    }
}

#[derive(Debug, Clone, Deserialize)]
pub struct BuildSection {
    pub exe_name: String,
    pub exe_path: Option<String>,
    pub exe_size: u64,
    pub exe_sha256: String,
    pub image_base: u32,
    pub image_size: u32,
    pub aslr: bool,
    pub kind: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct SaveBackupSection {
    pub live_userdata: Option<String>,
    pub backup: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct PlantTableSection {
    pub status: String,
    pub base: u32,
    pub entry_size: u32,
    pub count: u32,
    pub cost_offset: u32,
    pub recharge_offset: u32,
    pub fire_rate_offset: u32,
    pub name_ptr_offset: u32,
}

#[derive(Debug, Clone, Deserialize)]
pub struct SunSection {
    pub status: String,
    pub functions_status: Option<String>,
    pub board_offset: u32,
    pub add_sun_fn: u32,
    pub add_sun_bytes: String,
    pub spend_sun_fn: u32,
    pub spend_store_addr: u32,
    pub spend_store_bytes: String,
    pub can_afford_fn: u32,
    pub sun_cap: i32,
}

#[derive(Debug, Clone, Deserialize)]
pub struct BoardChainSection {
    pub status: String,
    pub lawnapp_global: u32,
    pub lawnapp_global_derivation: Option<String>,
    pub board_offset: u32,
    pub sun_chain: Option<String>,
    pub validation: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct SeedBankSection {
    pub status: String,
    pub board_offset: u32,
    pub packets_offset: u32,
    pub packet_size: u32,
    pub packet_type_offset: u32,
    pub packet_imitater_type_offset: u32,
    pub packet_recharge_counter_offset: u32,
    pub packet_recharge_total_offset: u32,
    pub packet_active_offset: u32,
    pub packet_refreshing_offset: u32,
    pub set_type_fn: u32,
    pub start_recharge_fn: u32,
    pub packet_update_fn: u32,
    pub recharge_increment_addr: u32,
    pub recharge_increment_bytes: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct CursorSection {
    pub status: String,
    pub board_offset: u32,
    pub packet_index_offset: u32,
    pub type_offset: u32,
    pub imitater_type_offset: u32,
    pub mode_offset: u32,
    pub mode_plant: u32,
}

#[derive(Debug, Clone, Deserialize)]
pub struct AddPlantSection {
    pub status: String,
    pub planting_wrapper_fn: u32,
    pub add_plant_fn: u32,
    pub plant_initialize_fn: u32,
    pub plant_pool_board_offset: u32,
}

#[derive(Debug, Clone, Deserialize)]
pub struct PlacementTerrainSection {
    pub status: String,
    pub scope: Option<String>,
    pub grid_board_offset: u32,
    pub grid_pool_value: u32,
    pub is_pool_fn: u32,
    pub is_roof_fn: u32,
    pub pool_check_addr: u32,
    pub pool_check_original_bytes: String,
    pub pool_check_patch_bytes: String,
    pub roof_check_addr: u32,
    pub roof_check_original_bytes: String,
    pub roof_check_patch_bytes: String,
    pub water_plant_gate_addr: u32,
    pub water_plant_gate_original_bytes: String,
    pub water_plant_gate_patch_bytes: String,
    pub cattail_pool_mode_addr: Option<u32>,
    pub cattail_pool_mode_original_bytes: Option<String>,
    pub cattail_pool_mode_patch_bytes: Option<String>,
    pub spike_terrain_check_addr: u32,
    pub spike_terrain_check_original_bytes: String,
    pub spike_terrain_check_patch_bytes: String,
    pub spike_note: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct PlacementSection {
    pub status: String,
    pub can_plant_at_fn: u32,
    pub is_upgrade_of_fn: u32,
    pub is_upgrade_fn: u32,
    pub is_upgrade_original_bytes: String,
    pub is_upgrade_patch_bytes: String,
    pub get_plants_on_lawn_fn: u32,
    pub has_upgrade_prereq_fn: Option<u32>,
    pub has_upgrade_prereq_original_bytes: Option<String>,
    pub has_upgrade_prereq_patch_bytes: Option<String>,
    pub terrain: Option<PlacementTerrainSection>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ZombieSection {
    pub status: String,
    pub pool_board_offset: u32,
    pub zombie_size: u32,
    pub health_offset: u32,
    pub shield1_health_offset: u32,
    pub shield2_health_offset: u32,
    pub extra_health_offset: u32,
    pub take_damage_fn: u32,
    pub take_damage_entry_bytes: String,
}

pub fn parse_hex_bytes(input: &str) -> Result<Vec<u8>, ProfileError> {
    let mut out = Vec::new();
    for token in input.split_whitespace() {
        let cleaned = token.strip_prefix("0x").or_else(|| token.strip_prefix("0X")).unwrap_or(token);
        if cleaned.len() != 2 {
            return Err(ProfileError::InvalidHex(input.to_string()));
        }
        let byte = u8::from_str_radix(cleaned, 16)
            .map_err(|_| ProfileError::InvalidHex(input.to_string()))?;
        out.push(byte);
    }
    if out.is_empty() {
        return Err(ProfileError::InvalidHex(input.to_string()));
    }
    Ok(out)
}

pub fn load_profile_for_hash(dir: &Path, exe_sha256: &str) -> Result<Option<BuildProfile>, ProfileError> {
    let entries = fs::read_dir(dir).map_err(|source| ProfileError::Io {
        path: dir.display().to_string(),
        source,
    })?;
    for entry in entries.flatten() {
        let path = entry.path();
        let file_name = match path.file_name().and_then(|s| s.to_str()) {
            Some(n) => n,
            None => continue,
        };
        if !file_name.starts_with("profile-") || !file_name.ends_with(".toml") {
            continue;
        }
        let raw = fs::read_to_string(&path).map_err(|source| ProfileError::Io {
            path: path.display().to_string(),
            source,
        })?;
        let profile: BuildProfile = toml::from_str(&raw).map_err(|source| ProfileError::Parse {
            path: path.display().to_string(),
            source,
        })?;
        if profile.build.exe_sha256.eq_ignore_ascii_case(exe_sha256) {
            return Ok(Some(profile));
        }
    }
    Ok(None)
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Settings {
    pub target_seed_slot: u8,
    pub selected_plant_id: u8,
    pub window_x: Option<f32>,
    pub window_y: Option<f32>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            target_seed_slot: 0,
            selected_plant_id: 0,
            window_x: None,
            window_y: None,
        }
    }
}

impl Settings {
    pub fn load(path: &Path) -> Self {
        match fs::read_to_string(path) {
            Ok(raw) => match toml::from_str::<Settings>(&raw) {
                Ok(mut s) => {
                    if s.selected_plant_id > crate::plants::MAX_PLANT_ID {
                        s.selected_plant_id = crate::plants::MAX_PLANT_ID;
                    }
                    s
                }
                Err(e) => {
                    log::warn!("Invalid settings file {}: {}", path.display(), e);
                    Self::default()
                }
            },
            Err(_) => Self::default(),
        }
    }

    pub fn save(&self, path: &Path) -> std::io::Result<()> {
        let raw = toml::to_string_pretty(self)
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;
        fs::write(path, raw)
    }
}
