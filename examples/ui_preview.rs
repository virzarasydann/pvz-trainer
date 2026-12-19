use eframe::egui;
use pvz_trainer::ui::{TrainerApp, WINDOW_HEIGHT, WINDOW_WIDTH};
use pvz_trainer::worker::{ConnectionState, FeatureKind, FeatureStatus, SliderStatus, WorkerSnapshot};

fn main() -> eframe::Result<()> {
    let imitater_mode = std::env::args().any(|a| a == "--imitater");
    let snapshot = WorkerSnapshot {
        connection: ConnectionState::Attached {
            exe_name: "PlantsVsZombies.exe".to_string(),
            pid: 9728,
            hash_prefix: "5f650f52".to_string(),
            profile_matched: true,
        },
        features: [
            FeatureStatus {
                kind: FeatureKind::UnlimitedSun,
                enabled: true,
                available: true,
                reason: None,
            },
            FeatureStatus {
                kind: FeatureKind::UnlimitedRecharge,
                enabled: false,
                available: true,
                reason: None,
            },
            FeatureStatus::disabled_skeleton(FeatureKind::BypassPrerequisites),
            FeatureStatus::disabled_skeleton(FeatureKind::AutoFive),
            FeatureStatus::disabled_skeleton(FeatureKind::OneHit),
        ],
        slider: if imitater_mode {
            SliderStatus {
                plant_id: 48,
                available: true,
                reason: Some(
                    "Experimental: ID 48 disabled (no memory written) until runtime test passes."
                        .to_string(),
                ),
            }
        } else {
            SliderStatus {
                plant_id: 34,
                available: true,
                reason: Some("Slot 1 set to 34: Kernel-pult. Click packet to plant.".to_string()),
            }
        },
    };

    let viewport = egui::ViewportBuilder::default()
        .with_title("PvZ Trainer Preview")
        .with_inner_size([WINDOW_WIDTH, WINDOW_HEIGHT])
        .with_resizable(false)
        .with_decorations(false);
    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };
    eframe::run_native(
        "PvZ Trainer Preview",
        options,
        Box::new(move |_cc| Ok(Box::new(TrainerApp::from_snapshot(snapshot)))),
    )
}
