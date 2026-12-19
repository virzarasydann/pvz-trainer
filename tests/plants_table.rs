use pvz_trainer::plants::{get_plant, MAX_PLANT_ID, PLANTS};

#[test]
fn plant_table_has_53_entries_in_order() {
    assert_eq!(MAX_PLANT_ID, 52);
    assert_eq!(PLANTS.len(), 53);
    for (idx, plant) in PLANTS.iter().enumerate() {
        assert_eq!(plant.id as usize, idx, "plant at index {idx} has mismatched id {}", plant.id);
        assert!(!plant.name.is_empty(), "plant {idx} has empty name");
    }
}

#[test]
fn plant_table_matches_key_reference_names() {
    assert_eq!(get_plant(0).unwrap().name, "Peashooter");
    assert_eq!(get_plant(2).unwrap().name, "Cherry Bomb");
    assert_eq!(get_plant(20).unwrap().name, "Jalapeno");
    assert_eq!(get_plant(33).unwrap().name, "Flower Pot");
    assert_eq!(get_plant(40).unwrap().name, "Gatling Pea");
    assert_eq!(get_plant(41).unwrap().name, "Twin Sunflower");
    assert_eq!(get_plant(42).unwrap().name, "Gloom-shroom");
    assert_eq!(get_plant(43).unwrap().name, "Cattail");
    assert_eq!(get_plant(44).unwrap().name, "Winter Melon");
    assert_eq!(get_plant(48).unwrap().name, "Imitater");
    assert_eq!(get_plant(49).unwrap().name, "Explode-o-nut");
    assert_eq!(get_plant(50).unwrap().name, "Giant Wall-nut");
    assert_eq!(get_plant(51).unwrap().name, "Sprout");
    assert_eq!(get_plant(52).unwrap().name, "Backwards Repeater");
    assert!(get_plant(53).is_none());
}

#[test]
fn risky_special_plants_are_flagged() {
    let imitater = get_plant(48).unwrap();
    assert!(imitater.experimental);
    assert!(imitater.warning.is_some());

    let explode_o_nut = get_plant(49).unwrap();
    assert!(explode_o_nut.warning.is_some());

    let giant_wall_nut = get_plant(50).unwrap();
    assert!(giant_wall_nut.warning.is_some());

    let sprout = get_plant(51).unwrap();
    assert!(sprout.warning.is_some());

    let backwards_repeater = get_plant(52).unwrap();
    assert!(backwards_repeater.warning.is_some());
}

#[test]
fn upgrade_prerequisites_match_reference() {
    assert_eq!(get_plant(40).unwrap().prerequisite_id, Some(7));
    assert_eq!(get_plant(41).unwrap().prerequisite_id, Some(1));
    assert_eq!(get_plant(42).unwrap().prerequisite_id, Some(10));
    assert_eq!(get_plant(43).unwrap().prerequisite_id, Some(16));
    assert_eq!(get_plant(44).unwrap().prerequisite_id, Some(39));
    assert_eq!(get_plant(45).unwrap().prerequisite_id, Some(31));
    assert_eq!(get_plant(46).unwrap().prerequisite_id, Some(21));
    assert_eq!(get_plant(47).unwrap().prerequisite_id, Some(34));
    assert!(get_plant(33).unwrap().prerequisite_note.is_some());
}
