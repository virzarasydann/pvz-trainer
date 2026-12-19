use pvz_trainer::ui::{format_plant_label, gtk_disables_animations, transition_duration};

#[test]
fn transition_duration_respects_reduced_motion() {
    assert_eq!(transition_duration(false), 0.12_f32);
    assert_eq!(transition_duration(true), 0.0_f32);
}

#[test]
fn gtk_ini_parser_detects_disabled_animations() {
    assert!(gtk_disables_animations("[Settings]\ngtk-enable-animations=0\n"));
    assert!(gtk_disables_animations("[Settings]\ngtk-enable-animations = false\n"));
    assert!(!gtk_disables_animations("[Settings]\ngtk-enable-animations=1\n"));
    assert!(!gtk_disables_animations("[Settings]\ngtk-theme-name=Dark\n"));
}

#[test]
fn plant_labels_preserve_id_colon_name_format() {
    assert_eq!(format_plant_label(0), "0: Peashooter");
    assert_eq!(format_plant_label(34), "34: Kernel-pult");
    assert_eq!(format_plant_label(48), "48: Imitater");
}
