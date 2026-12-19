use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use crate::features::{bypass, plant_slider, read_board, recharge, sun, FeatureError};
use crate::patch::PatchManager;
use crate::plants::{get_plant, MAX_PLANT_ID};
use crate::process::{attach, AttachError, GameProcess, HotkeyPoller, ProcessInfo};
use crate::profile::{load_profile_for_hash, BuildProfile, Settings};

pub const TICK_INTERVAL: Duration = Duration::from_millis(100);
pub const PROFILE_RETRY_INTERVAL: Duration = Duration::from_secs(2);
pub const FEATURE_COUNT: usize = 5;
const IMITATER_DISABLED_REASON: &str =
    "Experimental: ID 48 disabled (no memory written) until runtime planting test passes.";

pub fn initial_slider_reason(plant_id: u8) -> Option<String> {
    if plant_id == plant_slider::IMITATER_ID {
        Some(IMITATER_DISABLED_REASON.to_string())
    } else {
        None
    }
}

#[derive(Debug, Default)]
pub struct ErrorLogGate {
    last_message: Option<String>,
}

impl ErrorLogGate {
    pub fn new() -> Self {
        Self { last_message: None }
    }

    pub fn should_log(&mut self, msg: &str) -> bool {
        if self.last_message.as_deref() == Some(msg) {
            return false;
        }
        self.last_message = Some(msg.to_string());
        true
    }

    pub fn clear(&mut self) {
        self.last_message = None;
    }
}

#[derive(Debug)]
pub struct ProfileRetryState {
    interval: Duration,
    last_attempt: Option<Instant>,
}

impl ProfileRetryState {
    pub fn new(interval: Duration) -> Self {
        Self {
            interval,
            last_attempt: None,
        }
    }

    pub fn should_attempt(&self, now: Instant) -> bool {
        match self.last_attempt {
            None => true,
            Some(prev) => now.saturating_duration_since(prev) >= self.interval,
        }
    }

    pub fn mark_attempt(&mut self, now: Instant) {
        self.last_attempt = Some(now);
    }

    pub fn reset(&mut self) {
        self.last_attempt = None;
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FeatureKind {
    UnlimitedSun,
    UnlimitedRecharge,
    BypassPrerequisites,
    AutoFive,
    OneHit,
}

impl FeatureKind {
    pub const ALL: [FeatureKind; FEATURE_COUNT] = [
        FeatureKind::UnlimitedSun,
        FeatureKind::UnlimitedRecharge,
        FeatureKind::BypassPrerequisites,
        FeatureKind::AutoFive,
        FeatureKind::OneHit,
    ];

    pub fn index(self) -> usize {
        match self {
            FeatureKind::UnlimitedSun => 0,
            FeatureKind::UnlimitedRecharge => 1,
            FeatureKind::BypassPrerequisites => 2,
            FeatureKind::AutoFive => 3,
            FeatureKind::OneHit => 4,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            FeatureKind::UnlimitedSun => "Unlimited sun",
            FeatureKind::UnlimitedRecharge => "Unlimited recharge",
            FeatureKind::BypassPrerequisites => "Bypass placement prerequisites",
            FeatureKind::AutoFive => "Auto 5 Jalapeno / Cherry Bomb",
            FeatureKind::OneHit => "One hit",
        }
    }

    pub fn skeleton_disabled_reason(self) -> &'static str {
        match self {
            FeatureKind::UnlimitedSun => "Waiting for game process and matching profile.",
            FeatureKind::UnlimitedRecharge => "Waiting for game process and matching profile.",
            FeatureKind::BypassPrerequisites => "Waiting for game process and matching profile.",
            FeatureKind::AutoFive => "Disabled until Task 5.",
            FeatureKind::OneHit => "Disabled until Task 6.",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FeatureStatus {
    pub kind: FeatureKind,
    pub enabled: bool,
    pub available: bool,
    pub reason: Option<String>,
}

impl FeatureStatus {
    pub fn disabled_skeleton(kind: FeatureKind) -> Self {
        Self {
            kind,
            enabled: false,
            available: false,
            reason: Some(kind.skeleton_disabled_reason().to_string()),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ConnectionState {
    Searching,
    NotRunning,
    Attached {
        exe_name: String,
        pid: u32,
        hash_prefix: String,
        profile_matched: bool,
    },
    Error(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SliderStatus {
    pub plant_id: u8,
    pub available: bool,
    pub reason: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorkerSnapshot {
    pub connection: ConnectionState,
    pub features: [FeatureStatus; FEATURE_COUNT],
    pub slider: SliderStatus,
}

impl WorkerSnapshot {
    pub fn initial(selected_plant_id: u8) -> Self {
        Self {
            connection: ConnectionState::Searching,
            features: FeatureKind::ALL.map(FeatureStatus::disabled_skeleton),
            slider: SliderStatus {
                plant_id: selected_plant_id.min(MAX_PLANT_ID),
                available: false,
                reason: Some("Waiting for game process and matching profile.".to_string()),
            },
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UiCommand {
    SetFeature(FeatureKind, bool),
    SetPlant(u8),
    Shutdown,
}

pub struct WorkerHandle {
    cmd_tx: Sender<UiCommand>,
    snap_rx: Receiver<WorkerSnapshot>,
    join: Option<JoinHandle<()>>,
}

impl WorkerHandle {
    pub fn spawn(profile_dir: PathBuf, settings_path: PathBuf, initial_settings: Settings) -> Self {
        let (cmd_tx, cmd_rx) = mpsc::channel();
        let (snap_tx, snap_rx) = mpsc::channel();
        let join = thread::Builder::new()
            .name("pvz-worker".to_string())
            .spawn(move || run_worker(profile_dir, settings_path, initial_settings, cmd_rx, snap_tx))
            .expect("failed to spawn worker thread");

        Self {
            cmd_tx,
            snap_rx,
            join: Some(join),
        }
    }

    pub fn send(&self, cmd: UiCommand) {
        let _ = self.cmd_tx.send(cmd);
    }

    pub fn poll_snapshot(&self) -> Option<WorkerSnapshot> {
        let mut latest = None;
        while let Ok(snap) = self.snap_rx.try_recv() {
            latest = Some(snap);
        }
        latest
    }

    pub fn shutdown(mut self) {
        let _ = self.cmd_tx.send(UiCommand::Shutdown);
        if let Some(join) = self.join.take() {
            let _ = join.join();
        }
    }
}

impl Drop for WorkerHandle {
    fn drop(&mut self) {
        let _ = self.cmd_tx.send(UiCommand::Shutdown);
        if let Some(join) = self.join.take() {
            let _ = join.join();
        }
    }
}

fn apply_profile_lookup(
    profile_dir: &Path,
    info: &ProcessInfo,
    snapshot: &mut WorkerSnapshot,
    active_profile: &mut Option<BuildProfile>,
    profile_error_gate: &mut ErrorLogGate,
    profile_retry: &mut ProfileRetryState,
    now: Instant,
) -> bool {
    profile_retry.mark_attempt(now);
    match load_profile_for_hash(profile_dir, &info.exe_sha256) {
        Ok(profile) => {
            profile_error_gate.clear();
            let matched = profile.is_some();
            let hash_prefix = info.hash_prefix().to_string();
            let next_conn = ConnectionState::Attached {
                exe_name: info.exe_name.clone(),
                pid: info.pid,
                hash_prefix: hash_prefix.clone(),
                profile_matched: matched,
            };
            let changed = snapshot.connection != next_conn;
            if changed {
                log::info!(
                    "Attached to {} (pid {}, hash {}, profile matched: {})",
                    info.exe_name,
                    info.pid,
                    hash_prefix,
                    matched
                );
            }
            snapshot.connection = next_conn;
            if !matched {
                let msg = format!(
                    "No profile found for build {hash_prefix}. Add profile-{hash_prefix}.toml."
                );
                for status in &mut snapshot.features {
                    status.available = false;
                    status.enabled = false;
                    status.reason = Some(msg.clone());
                }
                snapshot.slider.available = false;
                snapshot.slider.reason = Some(msg);
            } else {
                snapshot.features = FeatureKind::ALL.map(FeatureStatus::disabled_skeleton);
                snapshot.slider.available = true;
                snapshot.slider.reason = initial_slider_reason(snapshot.slider.plant_id);
            }
            *active_profile = profile;
            changed
        }
        Err(e) => {
            let msg = e.to_string();
            if profile_error_gate.should_log(&msg) {
                log::error!("Profile load failed: {}", msg);
            }
            let next = ConnectionState::Error(msg);
            let changed = snapshot.connection != next;
            if changed {
                snapshot.connection = next;
            }
            *active_profile = None;
            changed
        }
    }
}

fn apply_slider_plant(
    manager: &mut Option<PatchManager<GameProcess>>,
    profile: Option<&BuildProfile>,
    settings: &mut Settings,
    last_clicked_slot: &mut Option<u8>,
    snapshot: &mut WorkerSnapshot,
    slider_error_gate: &mut ErrorLogGate,
    requested_id: u8,
) {
    let clamped = requested_id.min(MAX_PLANT_ID);
    settings.selected_plant_id = clamped;
    snapshot.slider.plant_id = clamped;
    if let (Some(mgr), Some(prof)) = (manager.as_mut(), profile) {
        match plant_slider::set_packet_plant(
            mgr,
            prof,
            clamped,
            *last_clicked_slot,
            settings.target_seed_slot,
        ) {
            Ok(slot) => {
                *last_clicked_slot = Some(slot);
                slider_error_gate.clear();
                let name = get_plant(clamped).map(|p| p.name).unwrap_or("Unknown");
                snapshot.slider.reason = Some(format!(
                    "Slot {} set to {}: {}. Click packet to plant.",
                    slot + 1,
                    clamped,
                    name
                ));
                log::info!("Seed packet slot {} set to ID {}", slot + 1, clamped);
            }
            Err(FeatureError::ImitaterDisabled) => {
                slider_error_gate.clear();
                snapshot.slider.reason = Some(IMITATER_DISABLED_REASON.to_string());
            }
            Err(FeatureError::NoActiveBoard) => {
                slider_error_gate.clear();
                snapshot.slider.reason = Some(
                    "No active level. Move slider or press PageUp/PageDown inside a level."
                        .to_string(),
                );
            }
            Err(FeatureError::NoActiveSeedSlot) => {
                slider_error_gate.clear();
                snapshot.slider.reason = Some(
                    "No occupied seed packet found. Pick a packet first.".to_string(),
                );
            }
            Err(e) => {
                let msg = e.to_string();
                if slider_error_gate.should_log(&msg) {
                    log::warn!("Plant slider error for ID {}: {}", clamped, msg);
                }
                snapshot.slider.reason = Some(msg);
            }
        }
    }
}

fn refresh_feature_availability(
    mgr: &PatchManager<GameProcess>,
    profile: &BuildProfile,
    snapshot: &mut WorkerSnapshot,
) {
    snapshot.features = FeatureKind::ALL.map(FeatureStatus::disabled_skeleton);
    snapshot.slider.available = true;
    snapshot.slider.reason = initial_slider_reason(snapshot.slider.plant_id);

    match sun::verify_profile(mgr.backend(), profile) {
        Ok(()) => {
            let s = &mut snapshot.features[FeatureKind::UnlimitedSun.index()];
            s.available = true;
            s.reason = None;
        }
        Err(e) => {
            let s = &mut snapshot.features[FeatureKind::UnlimitedSun.index()];
            s.available = false;
            s.enabled = false;
            s.reason = Some(e.to_string());
        }
    }

    match recharge::verify_profile(mgr.backend(), profile) {
        Ok(()) => {
            let s = &mut snapshot.features[FeatureKind::UnlimitedRecharge.index()];
            s.available = true;
            s.reason = None;
        }
        Err(e) => {
            let s = &mut snapshot.features[FeatureKind::UnlimitedRecharge.index()];
            s.available = false;
            s.enabled = false;
            s.reason = Some(e.to_string());
        }
    }

    match bypass::verify_profile(mgr.backend(), profile) {
        Ok(()) => {
            let s = &mut snapshot.features[FeatureKind::BypassPrerequisites.index()];
            s.available = true;
            s.reason = None;
        }
        Err(e) => {
            let s = &mut snapshot.features[FeatureKind::BypassPrerequisites.index()];
            s.available = false;
            s.enabled = false;
            s.reason = Some(e.to_string());
        }
    }
}

fn run_worker(
    profile_dir: PathBuf,
    settings_path: PathBuf,
    mut settings: Settings,
    cmd_rx: Receiver<UiCommand>,
    snap_tx: Sender<WorkerSnapshot>,
) {
    let mut manager: Option<PatchManager<GameProcess>> = None;
    let mut active_profile: Option<BuildProfile> = None;
    let mut attach_error_gate = ErrorLogGate::new();
    let mut profile_error_gate = ErrorLogGate::new();
    let mut sun_tick_error_gate = ErrorLogGate::new();
    let mut recharge_tick_error_gate = ErrorLogGate::new();
    let mut slider_error_gate = ErrorLogGate::new();
    let mut last_clicked_slot: Option<u8> = None;
    let mut hotkeys = HotkeyPoller::new();
    let mut profile_retry = ProfileRetryState::new(PROFILE_RETRY_INTERVAL);
    let mut snapshot = WorkerSnapshot::initial(settings.selected_plant_id);
    let _ = snap_tx.send(snapshot.clone());

    loop {
        match cmd_rx.recv_timeout(TICK_INTERVAL) {
            Ok(UiCommand::Shutdown) | Err(RecvTimeoutError::Disconnected) => {
                if let Some(mut mgr) = manager.take() {
                    let _ = mgr.restore_all();
                }
                let _ = settings.save(&settings_path);
                log::info!("Worker shutting down cleanly");
                break;
            }
            Ok(UiCommand::SetFeature(kind, requested)) => {
                let mut changed_toggle = false;
                if let (Some(mgr), Some(profile)) = (manager.as_mut(), active_profile.as_ref()) {
                    let res = match kind {
                        FeatureKind::UnlimitedSun => sun::set_enabled(mgr, profile, requested),
                        FeatureKind::UnlimitedRecharge => {
                            recharge::set_enabled(mgr, profile, requested)
                        }
                        FeatureKind::BypassPrerequisites => {
                            bypass::set_enabled(mgr, profile, requested)
                        }
                        _ => {
                            log::info!("Feature toggle not yet enabled: {:?} -> {}", kind, requested);
                            Ok(())
                        }
                    };
                    let slot = &mut snapshot.features[kind.index()];
                    match res {
                        Ok(()) => {
                            if slot.available {
                                slot.enabled = requested;
                                slot.reason = None;
                                if kind == FeatureKind::UnlimitedSun {
                                    sun_tick_error_gate.clear();
                                } else if kind == FeatureKind::UnlimitedRecharge {
                                    recharge_tick_error_gate.clear();
                                }
                                log::info!("Feature {:?} set to {}", kind, requested);
                                changed_toggle = true;
                            }
                        }
                        Err(e) => {
                            log::warn!("Feature {:?} failed: {}", kind, e);
                            slot.enabled = false;
                            slot.available = false;
                            slot.reason = Some(e.to_string());
                            changed_toggle = true;
                        }
                    }
                }
                if changed_toggle {
                    let _ = snap_tx.send(snapshot.clone());
                }
            }
            Ok(UiCommand::SetPlant(id)) => {
                apply_slider_plant(
                    &mut manager,
                    active_profile.as_ref(),
                    &mut settings,
                    &mut last_clicked_slot,
                    &mut snapshot,
                    &mut slider_error_gate,
                    id,
                );
                let _ = snap_tx.send(snapshot.clone());
            }
            Err(RecvTimeoutError::Timeout) => {}
        }

        let mut changed = false;
        let now = Instant::now();

        if let Some(mgr) = manager.as_mut() {
            if !mgr.backend().is_alive() {
                log::info!("Game process exited; dropping stale patch state");
                mgr.discard_all();
                manager = None;
                active_profile = None;
                profile_error_gate.clear();
                sun_tick_error_gate.clear();
                recharge_tick_error_gate.clear();
                slider_error_gate.clear();
                last_clicked_slot = None;
                profile_retry.reset();
                snapshot.connection = ConnectionState::NotRunning;
                snapshot.features = FeatureKind::ALL.map(FeatureStatus::disabled_skeleton);
                snapshot.slider.available = false;
                snapshot.slider.reason =
                    Some("Waiting for game process and matching profile.".to_string());
                changed = true;
            } else if active_profile.is_none() && profile_retry.should_attempt(now) {
                let info = mgr.backend().info().clone();
                let updated = apply_profile_lookup(
                    &profile_dir,
                    &info,
                    &mut snapshot,
                    &mut active_profile,
                    &mut profile_error_gate,
                    &mut profile_retry,
                    now,
                );
                if updated {
                    if let Some(prof) = active_profile.as_ref() {
                        refresh_feature_availability(mgr, prof, &mut snapshot);
                    }
                    changed = true;
                }
            }
        }

        if manager.is_none() {
            match attach() {
                Ok(proc) => {
                    attach_error_gate.clear();
                    let info = proc.info().clone();
                    profile_retry.reset();
                    changed |= apply_profile_lookup(
                        &profile_dir,
                        &info,
                        &mut snapshot,
                        &mut active_profile,
                        &mut profile_error_gate,
                        &mut profile_retry,
                        now,
                    );
                    let mgr = PatchManager::new(proc);
                    if let Some(prof) = active_profile.as_ref() {
                        refresh_feature_availability(&mgr, prof, &mut snapshot);
                    }
                    manager = Some(mgr);
                }
                Err(AttachError::NotRunning) => {
                    if snapshot.connection != ConnectionState::NotRunning {
                        snapshot.connection = ConnectionState::NotRunning;
                        changed = true;
                    }
                }
                Err(AttachError::UnsupportedPlatform) => {
                    let msg = "Windows process attach unavailable on this OS. Preview mode only."
                        .to_string();
                    let next = ConnectionState::Error(msg);
                    if snapshot.connection != next {
                        snapshot.connection = next;
                        changed = true;
                    }
                }
                Err(e) => {
                    let msg = e.to_string();
                    if attach_error_gate.should_log(&msg) {
                        log::warn!("Attach error: {}", msg);
                    }
                    let next = ConnectionState::Error(msg);
                    if snapshot.connection != next {
                        snapshot.connection = next;
                        changed = true;
                    }
                }
            }
        }

        if let (Some(mgr), Some(profile)) = (manager.as_mut(), active_profile.as_ref()) {
            if snapshot.features[FeatureKind::UnlimitedSun.index()].enabled {
                match sun::tick(mgr, profile) {
                    Ok(()) => sun_tick_error_gate.clear(),
                    Err(e) => {
                        let msg = e.to_string();
                        if sun_tick_error_gate.should_log(&msg) {
                            log::warn!("Sun tick error: {}", msg);
                        }
                    }
                }
            }
            if snapshot.features[FeatureKind::UnlimitedRecharge.index()].enabled {
                match recharge::tick(mgr, profile) {
                    Ok(()) => recharge_tick_error_gate.clear(),
                    Err(e) => {
                        let msg = e.to_string();
                        if recharge_tick_error_gate.should_log(&msg) {
                            log::warn!("Recharge tick error: {}", msg);
                        }
                    }
                }
            }
            match read_board(mgr.backend(), profile) {
                Ok(Some(board)) => {
                    if let Ok(Some(slot)) =
                        plant_slider::read_selected_cursor_slot(mgr.backend(), profile, board)
                    {
                        last_clicked_slot = Some(slot);
                    }
                }
                Ok(None) => {
                    last_clicked_slot = None;
                }
                Err(_) => {}
            }
            let step = hotkeys.poll_step(mgr.backend().is_foreground());
            if step != 0 {
                let next = (settings.selected_plant_id as i16 + step as i16)
                    .clamp(0, MAX_PLANT_ID as i16) as u8;
                if next != settings.selected_plant_id {
                    apply_slider_plant(
                        &mut manager,
                        active_profile.as_ref(),
                        &mut settings,
                        &mut last_clicked_slot,
                        &mut snapshot,
                        &mut slider_error_gate,
                        next,
                    );
                    changed = true;
                }
            }
        }

        if changed {
            let _ = snap_tx.send(snapshot.clone());
        }
    }
}
