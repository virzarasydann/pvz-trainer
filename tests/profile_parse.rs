use std::path::Path;

use pvz_trainer::profile::{load_profile_for_hash, parse_hex_bytes, BuildProfile};

#[test]
fn parses_task0_profile_toml() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("profile-5f650f52.toml");
    let raw = std::fs::read_to_string(&path).expect("task0 profile file must exist");
    let profile: BuildProfile = toml::from_str(&raw).expect("profile must parse");

    assert_eq!(profile.build.exe_name, "PlantsVsZombies.exe");
    assert_eq!(profile.build.exe_size, 3_518_336);
    assert_eq!(profile.hash_prefix(), "5f650f52");
    assert_eq!(profile.board_chain.lawnapp_global, 0x7296FC);
    assert_eq!(profile.board_chain.board_offset, 0x868);
    assert_eq!(profile.sun.board_offset, 0x5578);
    assert_eq!(
        parse_hex_bytes(&profile.placement.is_upgrade_original_bytes).unwrap(),
        vec![0x83, 0xF8, 0x28]
    );
    assert_eq!(
        parse_hex_bytes(&profile.zombie.take_damage_entry_bytes).unwrap(),
        vec![0x53, 0x55, 0x8B, 0x6C, 0x24, 0x0C, 0x56, 0x57]
    );
}

#[test]
fn matches_profile_by_full_sha256_case_insensitively() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR"));
    let hit = load_profile_for_hash(
        dir,
        "5F650F52D12751E08B63E590EDB0D9B9F09D087CEA900BAA0EB39E4AF8EDA251",
    )
    .unwrap();
    assert!(hit.is_some());

    let miss = load_profile_for_hash(dir, "0000000000000000000000000000000000000000000000000000000000000000").unwrap();
    assert!(miss.is_none());
}
