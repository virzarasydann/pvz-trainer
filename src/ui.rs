use eframe::egui::{
    self, Align, Color32, CursorIcon, FontId, Layout, Margin, RichText, Stroke, Vec2,
    ViewportCommand,
};

use crate::plants::{get_plant, MAX_PLANT_ID};
use crate::worker::{ConnectionState, UiCommand, WorkerHandle, WorkerSnapshot};

pub const WINDOW_WIDTH: f32 = 300.0;
pub const WINDOW_HEIGHT: f32 = 420.0;

const BG_BASE: Color32 = Color32::from_rgb(0x18, 0x1B, 0x18);
const BG_SURFACE: Color32 = Color32::from_rgb(0x23, 0x27, 0x23);
const BORDER: Color32 = Color32::from_rgb(0x36, 0x3D, 0x36);
const TEXT_PRIMARY: Color32 = Color32::from_rgb(0xEC, 0xEF, 0xE9);
const TEXT_SECONDARY: Color32 = Color32::from_rgb(0xB7, 0xBF, 0xB4);
const TEXT_DISABLED: Color32 = Color32::from_rgb(0x8E, 0x97, 0x8B);
const ACCENT: Color32 = Color32::from_rgb(0x6B, 0xBF, 0x59);
const TEXT_ERROR: Color32 = Color32::from_rgb(0xF0, 0x8A, 0x7A);
const TEXT_WARNING: Color32 = Color32::from_rgb(0xE6, 0xC2, 0x6E);

pub fn format_plant_label(id: u8) -> String {
    match get_plant(id) {
        Some(plant) => format!("{}: {}", plant.id, plant.name),
        None => format!("{id}: Unknown"),
    }
}

pub struct TrainerApp {
    worker: Option<WorkerHandle>,
    snapshot: WorkerSnapshot,
    theme_applied: bool,
}

impl TrainerApp {
    pub fn new(worker: WorkerHandle, initial_plant_id: u8) -> Self {
        Self {
            worker: Some(worker),
            snapshot: WorkerSnapshot::initial(initial_plant_id),
            theme_applied: false,
        }
    }

    fn apply_theme(ctx: &egui::Context) {
        let mut visuals = egui::Visuals::dark();
        visuals.panel_fill = BG_BASE;
        visuals.window_fill = BG_BASE;
        visuals.extreme_bg_color = BG_SURFACE;
        visuals.override_text_color = Some(TEXT_PRIMARY);
        visuals.selection.bg_fill = ACCENT;
        visuals.selection.stroke = Stroke::new(1.5_f32, ACCENT);
        visuals.widgets.noninteractive.bg_fill = BG_SURFACE;
        visuals.widgets.noninteractive.weak_bg_fill = BG_SURFACE;
        visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, BORDER);
        visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, TEXT_PRIMARY);

        visuals.widgets.inactive.bg_fill = BG_SURFACE;
        visuals.widgets.inactive.weak_bg_fill = BG_SURFACE;
        visuals.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, BORDER);
        visuals.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, TEXT_PRIMARY);

        visuals.widgets.hovered.bg_fill = Color32::from_rgb(0x2D, 0x33, 0x2D);
        visuals.widgets.hovered.weak_bg_fill = Color32::from_rgb(0x2D, 0x33, 0x2D);
        visuals.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, ACCENT);
        visuals.widgets.hovered.fg_stroke = Stroke::new(1.0_f32, TEXT_PRIMARY);

        visuals.widgets.active.bg_fill = Color32::from_rgb(0x35, 0x3D, 0x35);
        visuals.widgets.active.bg_stroke = Stroke::new(1.5_f32, ACCENT);
        visuals.widgets.active.fg_stroke = Stroke::new(1.5_f32, TEXT_PRIMARY);

        visuals.widgets.open.bg_stroke = Stroke::new(1.5_f32, ACCENT);
        visuals.window_corner_radius = egui::CornerRadius::same(4);
        visuals.widgets.noninteractive.corner_radius = egui::CornerRadius::same(3);
        visuals.widgets.inactive.corner_radius = egui::CornerRadius::same(3);
        visuals.widgets.hovered.corner_radius = egui::CornerRadius::same(3);
        visuals.widgets.active.corner_radius = egui::CornerRadius::same(3);

        ctx.set_visuals(visuals);
    }

    fn render_title_bar(&self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let bar_height = 34.0;
        let (rect, response) =
            ui.allocate_exact_size(Vec2::new(ui.available_width(), bar_height), egui::Sense::click_and_drag());
        ui.painter().rect_filled(rect, 0.0, BG_SURFACE);
        ui.painter().line_segment(
            [rect.left_bottom(), rect.right_bottom()],
            Stroke::new(1.0_f32, BORDER),
        );

        let title_pos = egui::pos2(rect.left() + 12.0, rect.center().y);
        ui.painter().text(
            title_pos,
            egui::Align2::LEFT_CENTER,
            "PvZ Trainer",
            FontId::proportional(13.5),
            TEXT_PRIMARY,
        );

        let btn_size = Vec2::new(30.0, bar_height - 2.0);
        let close_rect = egui::Rect::from_min_size(
            egui::pos2(rect.right() - btn_size.x, rect.top() + 1.0),
            btn_size,
        );
        let min_rect = egui::Rect::from_min_size(
            egui::pos2(close_rect.left() - btn_size.x, rect.top() + 1.0),
            btn_size,
        );

        let close_resp = ui.put(
            close_rect,
            egui::Button::new(RichText::new("×").size(15.0).color(TEXT_PRIMARY))
                .frame(false)
                .min_size(btn_size),
        );
        if close_resp.hovered() {
            ui.painter().rect_filled(close_rect, 0.0, Color32::from_rgb(0x4A, 0x26, 0x24));
            ui.painter().text(
                close_rect.center(),
                egui::Align2::CENTER_CENTER,
                "×",
                FontId::proportional(15.0),
                TEXT_PRIMARY,
            );
            ctx.set_cursor_icon(CursorIcon::PointingHand);
        }
        if close_resp.on_hover_text("Close trainer and restore original bytes").clicked() {
            ctx.send_viewport_cmd(ViewportCommand::Close);
        }

        let min_resp = ui.put(
            min_rect,
            egui::Button::new(RichText::new("_").size(13.0).color(TEXT_SECONDARY))
                .frame(false)
                .min_size(btn_size),
        );
        if min_resp.hovered() {
            ui.painter().rect_filled(min_rect, 0.0, Color32::from_rgb(0x2F, 0x35, 0x2F));
            ui.painter().text(
                min_rect.center(),
                egui::Align2::CENTER_CENTER,
                "_",
                FontId::proportional(13.0),
                TEXT_PRIMARY,
            );
            ctx.set_cursor_icon(CursorIcon::PointingHand);
        }
        if min_resp.on_hover_text("Minimize window").clicked() {
            ctx.send_viewport_cmd(ViewportCommand::Minimized(true));
        }

        if response.drag_started_by(egui::PointerButton::Primary) {
            ctx.send_viewport_cmd(ViewportCommand::StartDrag);
        }
    }

    fn render_status(&self, ui: &mut egui::Ui) {
        let (dot_color, headline, detail, detail_color) = match &self.snapshot.connection {
            ConnectionState::Searching => (
                TEXT_SECONDARY,
                "Checking process".to_string(),
                "Scanning for PlantsVsZombies.exe or popcapgame1.exe.".to_string(),
                TEXT_SECONDARY,
            ),
            ConnectionState::NotRunning => (
                TEXT_SECONDARY,
                "Not attached".to_string(),
                "Start PlantsVsZombies.exe or popcapgame1.exe to attach.".to_string(),
                TEXT_SECONDARY,
            ),
            ConnectionState::Attached {
                exe_name,
                pid,
                hash_prefix,
                profile_matched,
            } => {
                if *profile_matched {
                    (
                        ACCENT,
                        format!("{exe_name} ({pid})"),
                        format!("Build {hash_prefix} matched"),
                        TEXT_PRIMARY,
                    )
                } else {
                    (
                        TEXT_WARNING,
                        format!("{exe_name} ({pid})"),
                        format!("Build {hash_prefix}: no profile"),
                        TEXT_WARNING,
                    )
                }
            }
            ConnectionState::Error(msg) => (
                TEXT_ERROR,
                "Attach unavailable".to_string(),
                msg.clone(),
                TEXT_ERROR,
            ),
        };

        egui::Frame::NONE
            .fill(BG_SURFACE)
            .stroke(Stroke::new(1.0_f32, BORDER))
            .corner_radius(3)
            .inner_margin(Margin::symmetric(10, 8))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    let (dot_rect, _) = ui.allocate_exact_size(Vec2::splat(8.0), egui::Sense::hover());
                    ui.painter().circle_filled(dot_rect.center(), 4.0, dot_color);
                    ui.add_space(4.0);
                    ui.label(RichText::new(headline).size(12.5).strong().color(TEXT_PRIMARY));
                });
                ui.add_space(2.0);
                ui.label(
                    RichText::new(detail)
                        .size(11.5)
                        .monospace()
                        .color(detail_color),
                );
            });
    }

    fn render_features(&mut self, ui: &mut egui::Ui) {
        ui.label(RichText::new("Features").size(11.5).color(TEXT_SECONDARY));
        ui.add_space(4.0);

        for feature in &self.snapshot.features {
            let mut checked = feature.enabled;
            let text_color = if feature.available {
                TEXT_PRIMARY
            } else {
                TEXT_DISABLED
            };
            let reason = feature.reason.as_deref().unwrap_or("");
            let resp = ui.add_enabled(
                feature.available,
                egui::Checkbox::new(&mut checked, RichText::new(feature.kind.label()).size(12.5).color(text_color)),
            );
            if feature.available {
                if resp.hovered() {
                    ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                }
                if resp.changed() {
                    if let Some(worker) = &self.worker {
                        worker.send(UiCommand::SetFeature(feature.kind, checked));
                    }
                }
            } else {
                let hover_resp = if !reason.is_empty() {
                    resp.on_disabled_hover_text(reason)
                } else {
                    resp
                };
                if hover_resp.hovered() {
                    ui.ctx().set_cursor_icon(CursorIcon::NotAllowed);
                }
            }
            ui.add_space(4.0);
        }
    }

    fn render_plant_slider(&mut self, ui: &mut egui::Ui) {
        let slider = &self.snapshot.slider;
        let current_id = slider.plant_id.min(MAX_PLANT_ID);
        let available = slider.available;
        let reason = slider.reason.as_deref().unwrap_or("");
        let label_text = format_plant_label(current_id);
        let text_color = if available { TEXT_PRIMARY } else { TEXT_DISABLED };

        ui.label(RichText::new("Plant seed").size(11.5).color(TEXT_SECONDARY));
        ui.add_space(4.0);

        egui::Frame::NONE
            .fill(BG_SURFACE)
            .stroke(Stroke::new(1.0_f32, BORDER))
            .corner_radius(3)
            .inner_margin(Margin::symmetric(10, 10))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(RichText::new(label_text).size(13.0).monospace().color(text_color));
                ui.add_space(6.0);

                ui.horizontal(|ui| {
                    let prev_enabled = available && current_id > 0;
                    let prev = ui.add_enabled(
                        prev_enabled,
                        egui::Button::new(RichText::new("<").color(if prev_enabled {
                            TEXT_PRIMARY
                        } else {
                            TEXT_DISABLED
                        }))
                        .min_size(Vec2::new(28.0, 26.0)),
                    );
                    if prev_enabled && prev.clicked() {
                        if let Some(worker) = &self.worker {
                            worker.send(UiCommand::SetPlant(current_id.saturating_sub(1)));
                        }
                    } else if !available && prev.on_disabled_hover_text(reason).hovered() {
                        ui.ctx().set_cursor_icon(CursorIcon::NotAllowed);
                    }

                    let mut val = current_id;
                    let track = ui.add_enabled(
                        available,
                        egui::Slider::new(&mut val, 0..=MAX_PLANT_ID).show_value(false),
                    );
                    if available && track.changed() {
                        if let Some(worker) = &self.worker {
                            worker.send(UiCommand::SetPlant(val));
                        }
                    } else if !available && track.on_disabled_hover_text(reason).hovered() {
                        ui.ctx().set_cursor_icon(CursorIcon::NotAllowed);
                    }

                    let next_enabled = available && current_id < MAX_PLANT_ID;
                    let next = ui.add_enabled(
                        next_enabled,
                        egui::Button::new(RichText::new(">").color(if next_enabled {
                            TEXT_PRIMARY
                        } else {
                            TEXT_DISABLED
                        }))
                        .min_size(Vec2::new(28.0, 26.0)),
                    );
                    if next_enabled && next.clicked() {
                        if let Some(worker) = &self.worker {
                            worker.send(UiCommand::SetPlant((current_id + 1).min(MAX_PLANT_ID)));
                        }
                    } else if !available && next.on_disabled_hover_text(reason).hovered() {
                        ui.ctx().set_cursor_icon(CursorIcon::NotAllowed);
                    }
                });

                if let Some(plant) = get_plant(current_id) {
                    if let Some(warn) = plant.warning {
                        ui.add_space(6.0);
                        ui.label(RichText::new(warn).size(11.0).color(TEXT_WARNING));
                    }
                }
                if available && !reason.is_empty() {
                    ui.add_space(4.0);
                    ui.label(RichText::new(reason).size(10.5).color(TEXT_SECONDARY));
                }
            });

        ui.add_space(4.0);
        ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
            ui.label(
                RichText::new("IDs 0 to 52 only. PageUp/PageDown step plant.")
                    .size(10.5)
                    .color(TEXT_SECONDARY),
            );
        });
    }
}

impl eframe::App for TrainerApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if !self.theme_applied {
            Self::apply_theme(ctx);
            self.theme_applied = true;
        }

        if let Some(worker) = &self.worker {
            if let Some(snap) = worker.poll_snapshot() {
                self.snapshot = snap;
            }
            if self.snapshot.slider.available {
                let mut delta: i8 = 0;
                ctx.input(|i| {
                    if i.key_pressed(egui::Key::PageUp) {
                        delta += 1;
                    }
                    if i.key_pressed(egui::Key::PageDown) {
                        delta -= 1;
                    }
                });
                if delta != 0 {
                    let cur = self.snapshot.slider.plant_id.min(MAX_PLANT_ID);
                    let next = (cur as i16 + delta as i16).clamp(0, MAX_PLANT_ID as i16) as u8;
                    if next != cur {
                        worker.send(UiCommand::SetPlant(next));
                    }
                }
            }
        }

        egui::CentralPanel::default()
            .frame(egui::Frame::NONE.fill(BG_BASE).stroke(Stroke::new(1.0_f32, BORDER)))
            .show(ctx, |ui| {
                self.render_title_bar(ui, ctx);
                egui::Frame::NONE
                    .inner_margin(Margin::symmetric(12, 12))
                    .show(ui, |ui| {
                        self.render_status(ui);
                        ui.add_space(14.0);
                        self.render_features(ui);
                        ui.add_space(14.0);
                        ui.separator();
                        ui.add_space(10.0);
                        self.render_plant_slider(ui);
                    });
            });

        ctx.request_repaint_after(std::time::Duration::from_millis(100));
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        if let Some(worker) = self.worker.take() {
            worker.shutdown();
        }
    }
}
