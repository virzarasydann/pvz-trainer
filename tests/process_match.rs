use pvz_trainer::process::is_candidate_exe;
use pvz_trainer::ui::format_plant_label;

#[test]
fn matches_exact_game_exe_names_only() {
    assert!(is_candidate_exe("PlantsVsZombies.exe"));
    assert!(is_candidate_exe("plantsvszombies.exe"));
    assert!(is_candidate_exe("popcapgame1.exe"));
    assert!(is_candidate_exe("PopCapGame1.exe"));

    assert!(!is_candidate_exe("PlantsVsZombiesTrainer.exe"));
    assert!(!is_candidate_exe("PlantsVsZombies.exe.bak"));
    assert!(!is_candidate_exe("popcapgame1.exe.tmp"));
    assert!(!is_candidate_exe("pvz-trainer.exe"));
}

#[test]
fn formats_plant_label_without_em_dash() {
    assert_eq!(format_plant_label(0), "0: Peashooter");
    assert_eq!(format_plant_label(48), "48: Imitater");
    assert_eq!(format_plant_label(52), "52: Backwards Repeater");
    assert!(!format_plant_label(43).contains('—'));
}
