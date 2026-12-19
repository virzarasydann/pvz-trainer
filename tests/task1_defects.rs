use std::time::{Duration, Instant};

use pvz_trainer::process::is_matching_module_name;
use pvz_trainer::worker::{ErrorLogGate, ProfileRetryState};

#[test]
fn matches_exact_module_name_case_insensitively() {
    assert!(is_matching_module_name("PlantsVsZombies.exe", "plantsvszombies.exe"));
    assert!(is_matching_module_name("popcapgame1.exe", "PopCapGame1.exe"));
    assert!(!is_matching_module_name("ntdll.dll", "PlantsVsZombies.exe"));
    assert!(!is_matching_module_name("steam_api.dll", "PlantsVsZombies.exe"));
    assert!(!is_matching_module_name("PlantsVsZombies.exe.mui", "PlantsVsZombies.exe"));
}

#[test]
fn error_log_gate_suppresses_repeated_identical_errors() {
    let mut gate = ErrorLogGate::new();
    assert!(gate.should_log("Access denied"));
    assert!(!gate.should_log("Access denied"));
    assert!(!gate.should_log("Access denied"));
    assert!(gate.should_log("Profile parse error"));
    assert!(!gate.should_log("Profile parse error"));
    gate.clear();
    assert!(gate.should_log("Access denied"));
}

#[test]
fn profile_retry_waits_for_interval_and_resets_cleanly() {
    let interval = Duration::from_secs(2);
    let mut retry = ProfileRetryState::new(interval);
    let t0 = Instant::now();

    assert!(retry.should_attempt(t0));
    retry.mark_attempt(t0);

    assert!(!retry.should_attempt(t0 + Duration::from_millis(500)));
    assert!(!retry.should_attempt(t0 + Duration::from_millis(1999)));
    assert!(retry.should_attempt(t0 + Duration::from_secs(2)));

    retry.reset();
    assert!(retry.should_attempt(t0 + Duration::from_millis(10)));
}
