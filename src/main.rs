#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::path::PathBuf;

use eframe::egui;
use pvz_trainer::logging;
use pvz_trainer::profile::Settings;
use pvz_trainer::ui::{TrainerApp, WINDOW_HEIGHT, WINDOW_WIDTH};
use pvz_trainer::worker::WorkerHandle;

fn exe_dir() -> PathBuf {
    std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(PathBuf::from))
        .unwrap_or_else(|| PathBuf::from("."))
}

fn find_profile_dir(exe_dir: &PathBuf) -> PathBuf {
    let has_profile = |dir: &PathBuf| {
        std::fs::read_dir(dir)
            .ok()
            .map(|entries| {
                entries.flatten().any(|e| {
                    e.file_name()
                        .to_str()
                        .map(|n| n.starts_with("profile-") && n.ends_with(".toml"))
                        .unwrap_or(false)
                })
            })
            .unwrap_or(false)
    };
    if has_profile(exe_dir) {
        return exe_dir.clone();
    }
    let cwd = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    if has_profile(&cwd) {
        return cwd;
    }
    exe_dir.clone()
}

fn main() -> eframe::Result<()> {
    let base_dir = exe_dir();
    logging::init(&base_dir.join("pvz-trainer.log"));
    log::info!("Starting PvZ Trainer v{}", env!("CARGO_PKG_VERSION"));

    let profile_dir = find_profile_dir(&base_dir);
    let settings_path = base_dir.join("settings.toml");
    let settings = Settings::load(&settings_path);
    let initial_plant_id = settings.selected_plant_id;

    let worker = WorkerHandle::spawn(profile_dir, settings_path, settings);

    let viewport = egui::ViewportBuilder::default()
        .with_title("PvZ Trainer")
        .with_inner_size([WINDOW_WIDTH, WINDOW_HEIGHT])
        .with_min_inner_size([WINDOW_WIDTH, WINDOW_HEIGHT])
        .with_max_inner_size([WINDOW_WIDTH, WINDOW_HEIGHT])
        .with_resizable(false)
        .with_decorations(false)
        .with_always_on_top();

    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };

    eframe::run_native(
        "PvZ Trainer",
        options,
        Box::new(move |_cc| Ok(Box::new(TrainerApp::new(worker, initial_plant_id)))),
    )
}
