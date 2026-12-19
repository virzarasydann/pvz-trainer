use std::path::PathBuf;
use std::sync::Arc;

use eframe::egui::{
    self, Align2, Color32, CornerRadius, CursorIcon, FontData, FontDefinitions, FontFamily, FontId,
    Key, Pos2, Rect, Sense, Stroke, StrokeKind, Vec2, ViewportCommand,
};

use crate::plants::{get_plant, MAX_PLANT_ID};
use crate::worker::{ConnectionState, FeatureKind, FeatureStatus, UiCommand, WorkerHandle, WorkerSnapshot};

pub const WINDOW_WIDTH: f32 = 300.0;
pub const WINDOW_HEIGHT: f32 = 420.0;

// DESIGN.md color system (LCH-derived calm near-black ladder).
// Hairline: rgba(255, 255, 255, 0.07) -> alpha 18/255.
const CHROME_BG: Color32 = Color32::from_rgb(0x0B, 0x0C, 0x0E);
const PANE_BG: Color32 = Color32::from_rgb(0x12, 0x13, 0x16);
const ROW_HOVER_BG: Color32 = Color32::from_rgb(0x1A, 0x1B, 0x20);
const CHIP_BG: Color32 = Color32::from_rgb(0x1C, 0x1E, 0x23);
const TRACK_BG: Color32 = Color32::from_rgb(0x23, 0x26, 0x2E);
const HAIRLINE: Color32 = Color32::from_rgba_premultiplied(18, 18, 18, 18);
const CHIP_BORDER: Color32 = Color32::from_rgba_premultiplied(36, 36, 36, 36);
const CHECKBOX_BORDER: Color32 = Color32::from_rgb(0x3F, 0x44, 0x52);
const INDIGO: Color32 = Color32::from_rgb(0x5E, 0x6A, 0xD2);
const TEXT_PRIMARY: Color32 = Color32::from_rgb(0xED, 0xED, 0xEF);
const TEXT_SECONDARY: Color32 = Color32::from_rgb(0x9C, 0xA2, 0xAE);
const TEXT_DISABLED: Color32 = Color32::from_rgb(0x85, 0x8B, 0x97);
const DOT_NEUTRAL: Color32 = Color32::from_rgb(0x8A, 0x91, 0x9E);
const AMBER: Color32 = Color32::from_rgb(0xE0, 0xB3, 0x5A);
const ERROR_RED: Color32 = Color32::from_rgb(0xE9, 0x80, 0x74);
const WHITE: Color32 = Color32::from_rgb(0xFF, 0xFF, 0xFF);

const HEADER_HEIGHT: f32 = 36.0;
const STATUS_HEIGHT: f32 = 38.0;
const ROW_HEIGHT: f32 = 34.0;
const ROW_GAP: f32 = 2.0;
const WINDOW_PAD_X: f32 = 12.0;

pub fn format_plant_label(id: u8) -> String {
    match get_plant(id) {
        Some(plant) => format!("{}: {}", plant.id, plant.name),
        None => format!("{id}: Unknown"),
    }
}

pub fn transition_duration(reduced_motion: bool) -> f32 {
    if reduced_motion {
        0.0_f32
    } else {
        0.12_f32
    }
}

pub fn gtk_disables_animations(ini_contents: &str) -> bool {
    for line in ini_contents.lines() {
        let trimmed = line.trim();
        if let Some((key, val)) = trimmed.split_once('=') {
            if key.trim().eq_ignore_ascii_case("gtk-enable-animations") {
                let v = val.trim();
                return v == "0" || v.eq_ignore_ascii_case("false");
            }
        }
    }
    false
}

fn detect_reduced_motion() -> bool {
    if let Ok(val) = std::env::var("PREFERS_REDUCED_MOTION") {
        if val == "1" || val.eq_ignore_ascii_case("true") {
            return true;
        }
    }
    if let Ok(val) = std::env::var("NO_ANIMATION") {
        if val == "1" || val.eq_ignore_ascii_case("true") {
            return true;
        }
    }
    #[cfg(windows)]
    {
        use std::ffi::c_void;
        use windows::Win32::Foundation::BOOL;
        use windows::Win32::UI::WindowsAndMessaging::{
            SystemParametersInfoW, SPI_GETCLIENTAREAANIMATION, SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS,
        };
        let mut enabled = BOOL(1);
        let ok = unsafe {
            SystemParametersInfoW(
                SPI_GETCLIENTAREAANIMATION,
                0,
                Some(&mut enabled as *mut BOOL as *mut c_void),
                SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0),
            )
        }
        .is_ok();
        if ok && !enabled.as_bool() {
            return true;
        }
    }
    #[cfg(not(windows))]
    {
        if let Ok(home) = std::env::var("HOME") {
            let gtk3 = PathBuf::from(home).join(".config/gtk-3.0/settings.ini");
            if let Ok(contents) = std::fs::read_to_string(gtk3) {
                if gtk_disables_animations(&contents) {
                    return true;
                }
            }
        }
    }
    false
}

fn load_ui_fonts(ctx: &egui::Context) {
    let mut candidates: Vec<PathBuf> = Vec::new();
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            for name in ["Inter-Regular.ttf", "Inter-Medium.ttf", "Inter.ttf"] {
                candidates.push(dir.join(name));
                candidates.push(dir.join("fonts").join(name));
            }
        }
    }
    #[cfg(windows)]
    {
        candidates.push(PathBuf::from(r"C:\Windows\Fonts\Inter-Regular.ttf"));
        candidates.push(PathBuf::from(r"C:\Windows\Fonts\Inter.ttf"));
        candidates.push(PathBuf::from(r"C:\Windows\Fonts\segoeui.ttf"));
    }
    #[cfg(not(windows))]
    {
        candidates.push(PathBuf::from("/usr/share/fonts/truetype/inter/Inter-Regular.ttf"));
        candidates.push(PathBuf::from("/usr/share/fonts/opentype/inter/Inter-Regular.otf"));
        candidates.push(PathBuf::from(
            "/usr/share/fonts/truetype/liberation/LiberationSans-Regular.ttf",
        ));
        candidates.push(PathBuf::from("/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"));
    }

    let Some(path) = candidates.into_iter().find(|p| p.is_file()) else {
        return;
    };
    let Ok(bytes) = std::fs::read(&path) else {
        return;
    };

    let mut fonts = FontDefinitions::default();
    fonts
        .font_data
        .insert("ui_sans".to_string(), Arc::new(FontData::from_owned(bytes)));
    fonts
        .families
        .entry(FontFamily::Proportional)
        .or_default()
        .insert(0, "ui_sans".to_string());
    ctx.set_fonts(fonts);
}

fn lerp_color(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let mix = |x: u8, y: u8| -> u8 { (x as f32 + (y as f32 - x as f32) * t).round() as u8 };
    Color32::from_rgba_unmultiplied(
        mix(a.r(), b.r()),
        mix(a.g(), b.g()),
        mix(a.b(), b.b()),
        mix(a.a(), b.a()),
    )
}

fn display_row_label(kind: FeatureKind) -> &'static str {
    match kind {
        FeatureKind::UnlimitedSun => "Unlimited sun",
        FeatureKind::UnlimitedRecharge => "Unlimited recharge",
        FeatureKind::BypassPrerequisites => "Bypass prerequisites",
        FeatureKind::AutoFive => "Auto 5 Jalapeno / Cherry",
        FeatureKind::OneHit => "One hit",
    }
}

fn feature_detail_tooltip(feature: &FeatureStatus) -> String {
    if !feature.available {
        return feature
            .reason
            .clone()
            .unwrap_or_else(|| "Unavailable on this build.".to_string());
    }
    match feature.kind {
        FeatureKind::UnlimitedSun => "Freezes sun at 9990 (AddSun cap).".to_string(),
        FeatureKind::UnlimitedRecharge => {
            "Resets active seed packet cooldowns at 10 Hz.".to_string()
        }
        FeatureKind::BypassPrerequisites => {
            "Removes upgrade and terrain checks (keeps occupied-tile rule).".to_string()
        }
        FeatureKind::AutoFive => {
            "Spawns up to 5 total Jalapeno or Cherry Bomb in one column.".to_string()
        }
        FeatureKind::OneHit => {
            "Positive zombie damage kills in one hit; zero damage ignored.".to_string()
        }
    }
}

fn truncate_text(
    painter: &egui::Painter,
    text: &str,
    font: &FontId,
    color: Color32,
    max_width: f32,
) -> (egui::Galley, bool) {
    let mut job = egui::text::LayoutJob::simple(text.to_string(), font.clone(), color, max_width);
    job.wrap = egui::text::TextWrapping {
        max_width,
        max_rows: 1,
        break_anywhere: true,
        overflow_character: Some('…'),
    };
    let galley = painter.layout_job(job);
    let truncated = galley.elided;
    (galley.as_ref().clone(), truncated)
}

pub struct TrainerApp {
    worker: Option<WorkerHandle>,
    snapshot: WorkerSnapshot,
    theme_applied: bool,
    reduced_motion: bool,
}

impl TrainerApp {
    pub fn new(worker: WorkerHandle, initial_plant_id: u8) -> Self {
        Self {
            worker: Some(worker),
            snapshot: WorkerSnapshot::initial(initial_plant_id),
            theme_applied: false,
            reduced_motion: detect_reduced_motion(),
        }
    }

    pub fn from_snapshot(snapshot: WorkerSnapshot) -> Self {
        Self {
            worker: None,
            snapshot,
            theme_applied: false,
            reduced_motion: true,
        }
    }

    fn apply_theme(ctx: &egui::Context) {
        load_ui_fonts(ctx);
        let mut visuals = egui::Visuals::dark();
        visuals.panel_fill = PANE_BG;
        visuals.window_fill = CHROME_BG;
        visuals.extreme_bg_color = CHROME_BG;
        visuals.override_text_color = Some(TEXT_PRIMARY);
        visuals.selection.bg_fill = INDIGO;
        visuals.selection.stroke = Stroke::new(1.0_f32, INDIGO);
        visuals.window_shadow = egui::Shadow {
            offset: [0, 4],
            blur: 14,
            spread: 0,
            color: Color32::from_rgba_unmultiplied(0, 0, 0, 110),
        };
        visuals.window_corner_radius = CornerRadius::same(6);
        visuals.widgets.noninteractive.bg_fill = PANE_BG;
        visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, HAIRLINE);
        visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, TEXT_PRIMARY);
        visuals.widgets.inactive.bg_fill = CHIP_BG;
        visuals.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, HAIRLINE);
        visuals.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, TEXT_PRIMARY);
        visuals.widgets.hovered.bg_fill = ROW_HOVER_BG;
        visuals.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, CHIP_BORDER);
        visuals.widgets.hovered.fg_stroke = Stroke::new(1.0_f32, TEXT_PRIMARY);
        visuals.widgets.active.bg_fill = ROW_HOVER_BG;
        visuals.widgets.active.bg_stroke = Stroke::new(1.0_f32, INDIGO);
        visuals.widgets.active.fg_stroke = Stroke::new(1.0_f32, TEXT_PRIMARY);
        ctx.set_visuals(visuals);
    }

    fn anim_time(&self) -> f32 {
        transition_duration(self.reduced_motion)
    }

    fn paint_leaf_mark(painter: &egui::Painter, center: Pos2, color: Color32) {
        let s = Stroke::new(1.25_f32, color);
        let top = Pos2::new(center.x + 4.5, center.y - 4.5);
        let bottom = Pos2::new(center.x - 4.5, center.y + 4.5);
        let left_ctrl = Pos2::new(center.x - 4.5, center.y - 3.5);
        let right_ctrl = Pos2::new(center.x + 3.5, center.y + 4.5);
        painter.add(egui::epaint::CubicBezierShape::from_points_stroke(
            [bottom, left_ctrl, top, top],
            false,
            Color32::TRANSPARENT,
            s,
        ));
        painter.add(egui::epaint::CubicBezierShape::from_points_stroke(
            [bottom, right_ctrl, top, top],
            false,
            Color32::TRANSPARENT,
            s,
        ));
        painter.line_segment([bottom, Pos2::new(center.x + 1.5, center.y - 1.5)], s);
    }

    fn render_header(&self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let (rect, drag_resp) = ui.allocate_exact_size(
            Vec2::new(ui.available_width(), HEADER_HEIGHT),
            Sense::click_and_drag(),
        );
        let painter = ui.painter();
        painter.rect_filled(rect, 0.0_f32, CHROME_BG);
        painter.line_segment(
            [rect.left_bottom(), rect.right_bottom()],
            Stroke::new(1.0_f32, HAIRLINE),
        );

        let mark_center = Pos2::new(rect.left() + WINDOW_PAD_X + 6.0, rect.center().y);
        Self::paint_leaf_mark(painter, mark_center, TEXT_PRIMARY);

        painter.text(
            Pos2::new(mark_center.x + 14.0, rect.center().y),
            Align2::LEFT_CENTER,
            "PvZ Trainer",
            FontId::proportional(13.0),
            TEXT_PRIMARY,
        );

        let btn_size = Vec2::new(28.0, 26.0);
        let close_rect = Rect::from_center_size(
            Pos2::new(rect.right() - 6.0 - btn_size.x * 0.5, rect.center().y),
            btn_size,
        );
        let min_rect = Rect::from_center_size(
            Pos2::new(close_rect.left() - 2.0 - btn_size.x * 0.5, rect.center().y),
            btn_size,
        );

        let dur = self.anim_time();

        let min_resp = ui.interact(min_rect, ui.id().with("btn_min"), Sense::click());
        let min_hover_t = ctx.animate_value_with_time(
            min_resp.id,
            if min_resp.hovered() || min_resp.has_focus() { 1.0 } else { 0.0 },
            dur,
        );
        if min_hover_t > 0.0 {
            painter.rect_filled(
                min_rect,
                CornerRadius::same(4),
                lerp_color(CHROME_BG, ROW_HOVER_BG, min_hover_t),
            );
        }
        if min_resp.has_focus() {
            painter.rect_stroke(
                min_rect,
                CornerRadius::same(4),
                Stroke::new(1.0_f32, INDIGO),
                StrokeKind::Inside,
            );
        }
        let min_col = lerp_color(TEXT_SECONDARY, TEXT_PRIMARY, min_hover_t);
        painter.line_segment(
            [
                Pos2::new(min_rect.center().x - 4.5, min_rect.center().y + 1.5),
                Pos2::new(min_rect.center().x + 4.5, min_rect.center().y + 1.5),
            ],
            Stroke::new(1.25_f32, min_col),
        );
        if min_resp.hovered() {
            ctx.set_cursor_icon(CursorIcon::PointingHand);
        }
        if min_resp.on_hover_text("Minimize window").clicked() {
            ctx.send_viewport_cmd(ViewportCommand::Minimized(true));
        }

        let close_resp = ui.interact(close_rect, ui.id().with("btn_close"), Sense::click());
        let close_hover_t = ctx.animate_value_with_time(
            close_resp.id,
            if close_resp.hovered() || close_resp.has_focus() { 1.0 } else { 0.0 },
            dur,
        );
        if close_hover_t > 0.0 {
            painter.rect_filled(
                close_rect,
                CornerRadius::same(4),
                lerp_color(CHROME_BG, ROW_HOVER_BG, close_hover_t),
            );
        }
        if close_resp.has_focus() {
            painter.rect_stroke(
                close_rect,
                CornerRadius::same(4),
                Stroke::new(1.0_f32, INDIGO),
                StrokeKind::Inside,
            );
        }
        let close_col = lerp_color(TEXT_SECONDARY, TEXT_PRIMARY, close_hover_t);
        let c = close_rect.center();
        let d = 4.0_f32;
        painter.line_segment([Pos2::new(c.x - d, c.y - d), Pos2::new(c.x + d, c.y + d)], Stroke::new(1.25_f32, close_col));
        painter.line_segment([Pos2::new(c.x + d, c.y - d), Pos2::new(c.x - d, c.y + d)], Stroke::new(1.25_f32, close_col));
        if close_resp.hovered() {
            ctx.set_cursor_icon(CursorIcon::PointingHand);
        }
        if close_resp
            .on_hover_text("Close trainer and restore original bytes")
            .clicked()
        {
            ctx.send_viewport_cmd(ViewportCommand::Close);
        }

        if drag_resp.drag_started_by(egui::PointerButton::Primary) {
            ctx.send_viewport_cmd(ViewportCommand::StartDrag);
        }
    }

    fn render_status(&self, ui: &mut egui::Ui) {
        let (rect, resp) = ui.allocate_exact_size(
            Vec2::new(ui.available_width(), STATUS_HEIGHT),
            Sense::hover(),
        );
        let painter = ui.painter();
        painter.rect_filled(rect, 0.0_f32, PANE_BG);
        painter.line_segment(
            [rect.left_bottom(), rect.right_bottom()],
            Stroke::new(1.0_f32, HAIRLINE),
        );

        let (dot_color, status_text, hash_text, tooltip) = match &self.snapshot.connection {
            ConnectionState::Searching => (
                DOT_NEUTRAL,
                "Checking process".to_string(),
                None,
                "Scanning for PlantsVsZombies.exe or popcapgame1.exe.".to_string(),
            ),
            ConnectionState::NotRunning => (
                DOT_NEUTRAL,
                "Not attached".to_string(),
                None,
                "Start PlantsVsZombies.exe or popcapgame1.exe to attach.".to_string(),
            ),
            ConnectionState::Attached {
                exe_name,
                pid,
                hash_prefix,
                profile_matched,
            } => {
                if *profile_matched {
                    (
                        INDIGO,
                        exe_name.clone(),
                        Some(hash_prefix.clone()),
                        format!("Attached to {exe_name} (pid {pid}), profile {hash_prefix} matched."),
                    )
                } else {
                    (
                        AMBER,
                        exe_name.clone(),
                        Some(hash_prefix.clone()),
                        format!("Attached to {exe_name} (pid {pid}), no profile for {hash_prefix}."),
                    )
                }
            }
            ConnectionState::Error(msg) => (
                AMBER,
                "Attach error".to_string(),
                None,
                msg.clone(),
            ),
        };

        let left_x = rect.left() + WINDOW_PAD_X;
        let dot_center = Pos2::new(left_x + 3.0, rect.center().y);
        painter.circle_filled(dot_center, 3.0_f32, dot_color);

        let hash_font = FontId::monospace(11.5);
        let status_font = FontId::proportional(12.0);
        let right_x = rect.right() - WINDOW_PAD_X;
        let mut max_name_w = right_x - (dot_center.x + 11.0);

        if let Some(hash) = &hash_text {
            let galley = painter.layout_no_wrap(hash.clone(), hash_font, TEXT_SECONDARY);
            let hash_w = galley.size().x;
            max_name_w -= hash_w + 8.0;
            painter.galley(
                Pos2::new(right_x - hash_w, rect.center().y - galley.size().y * 0.5),
                galley,
                TEXT_SECONDARY,
            );
        }

        let (name_galley, _) =
            truncate_text(painter, &status_text, &status_font, TEXT_SECONDARY, max_name_w.max(20.0));
        painter.galley(
            Pos2::new(dot_center.x + 11.0, rect.center().y - name_galley.size().y * 0.5),
            Arc::new(name_galley),
            TEXT_SECONDARY,
        );

        resp.on_hover_text(tooltip);
    }

    fn render_checklist(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let dur = self.anim_time();
        let section_width = ui.available_width();
        let inner_w = section_width - WINDOW_PAD_X * 2.0;

        ui.add_space(10.0);
        for idx in 0..self.snapshot.features.len() {
            let feature = self.snapshot.features[idx].clone();
            let row_sense = if feature.available {
                Sense::click()
            } else {
                Sense::hover()
            };

            let (outer, _) = ui.allocate_exact_size(Vec2::new(section_width, ROW_HEIGHT), Sense::hover());
            let row_rect = Rect::from_min_size(
                Pos2::new(outer.left() + WINDOW_PAD_X, outer.top()),
                Vec2::new(inner_w, ROW_HEIGHT),
            );
            let resp = ui.interact(row_rect, ui.id().with(("feat_row", idx)), row_sense);

            let hover_t = ctx.animate_value_with_time(
                resp.id.with("hover"),
                if feature.available && (resp.hovered() || resp.has_focus()) {
                    1.0
                } else {
                    0.0
                },
                dur,
            );
            let check_t = ctx.animate_value_with_time(
                resp.id.with("check"),
                if feature.enabled { 1.0 } else { 0.0 },
                dur,
            );

            let painter = ui.painter();
            let bg = lerp_color(PANE_BG, ROW_HOVER_BG, hover_t);
            painter.rect_filled(row_rect, CornerRadius::same(4), bg);
            if resp.has_focus() && feature.available {
                painter.rect_stroke(
                    row_rect,
                    CornerRadius::same(4),
                    Stroke::new(1.0_f32, INDIGO),
                    StrokeKind::Inside,
                );
            }

            // Checkbox (14x14 monochrome square)
            let box_rect = Rect::from_center_size(
                Pos2::new(row_rect.left() + 8.0 + 7.0, row_rect.center().y),
                Vec2::splat(14.0),
            );
            if feature.available {
                let fill = lerp_color(PANE_BG, INDIGO, check_t);
                painter.rect_filled(box_rect, CornerRadius::same(3), fill);
                let border = lerp_color(CHECKBOX_BORDER, INDIGO, check_t);
                painter.rect_stroke(
                    box_rect,
                    CornerRadius::same(3),
                    Stroke::new(1.0_f32, border),
                    StrokeKind::Inside,
                );
                if check_t > 0.05 {
                    let check_col = Color32::from_rgba_unmultiplied(
                        WHITE.r(),
                        WHITE.g(),
                        WHITE.b(),
                        (check_t * 255.0).round() as u8,
                    );
                    let s = Stroke::new(1.4_f32, check_col);
                    let p0 = Pos2::new(box_rect.left() + 3.2, box_rect.center().y + 0.2);
                    let p1 = Pos2::new(box_rect.left() + 6.0, box_rect.bottom() - 3.6);
                    let p2 = Pos2::new(box_rect.right() - 3.0, box_rect.top() + 3.8);
                    painter.line_segment([p0, p1], s);
                    painter.line_segment([p1, p2], s);
                }
            } else {
                painter.rect_stroke(
                    box_rect,
                    CornerRadius::same(3),
                    Stroke::new(1.0_f32, HAIRLINE),
                    StrokeKind::Inside,
                );
            }

            // Right-aligned state pill tag with dot
            let (pill_text, pill_text_col, dot_filled, dot_col) = if !feature.available {
                ("n/a", TEXT_DISABLED, false, TEXT_DISABLED)
            } else if feature.enabled {
                ("on", TEXT_PRIMARY, true, INDIGO)
            } else {
                ("off", TEXT_SECONDARY, true, DOT_NEUTRAL)
            };
            let pill_font = FontId::proportional(11.0);
            let pill_galley = painter.layout_no_wrap(pill_text.to_string(), pill_font, pill_text_col);
            let pill_w = pill_galley.size().x + 23.0;
            let pill_h = 18.0;
            let pill_rect = Rect::from_center_size(
                Pos2::new(row_rect.right() - 8.0 - pill_w * 0.5, row_rect.center().y),
                Vec2::new(pill_w, pill_h),
            );
            painter.rect_stroke(
                pill_rect,
                CornerRadius::same(9),
                Stroke::new(1.0_f32, HAIRLINE),
                StrokeKind::Inside,
            );
            let dot_c = Pos2::new(pill_rect.left() + 8.5, pill_rect.center().y);
            if dot_filled {
                let anim_dot = if feature.available {
                    lerp_color(DOT_NEUTRAL, INDIGO, check_t)
                } else {
                    dot_col
                };
                painter.circle_filled(dot_c, 2.5_f32, anim_dot);
            } else {
                painter.circle_stroke(dot_c, 2.5_f32, Stroke::new(1.0_f32, dot_col));
            }
            painter.galley(
                Pos2::new(dot_c.x + 8.0, pill_rect.center().y - pill_galley.size().y * 0.5),
                pill_galley,
                pill_text_col,
            );

            // Row label
            let label_col = if feature.available {
                TEXT_PRIMARY
            } else {
                TEXT_DISABLED
            };
            let label_x = box_rect.right() + 9.0;
            let max_label_w = (pill_rect.left() - 8.0 - label_x).max(20.0);
            let (label_galley, _) = truncate_text(
                painter,
                display_row_label(feature.kind),
                &FontId::proportional(13.0),
                label_col,
                max_label_w,
            );
            painter.galley(
                Pos2::new(label_x, row_rect.center().y - label_galley.size().y * 0.5),
                Arc::new(label_galley),
                label_col,
            );

            let tip = feature_detail_tooltip(&feature);
            if feature.available {
                if resp.hovered() {
                    ctx.set_cursor_icon(CursorIcon::PointingHand);
                }
                let toggled_by_key = resp.has_focus()
                    && ctx.input(|i| i.key_pressed(Key::Space) || i.key_pressed(Key::Enter));
                if resp.on_hover_text(tip).clicked() || toggled_by_key {
                    if let Some(worker) = &self.worker {
                        worker.send(UiCommand::SetFeature(feature.kind, !feature.enabled));
                    }
                }
            } else {
                if resp.hovered() {
                    ctx.set_cursor_icon(CursorIcon::NotAllowed);
                }
                resp.on_hover_text(tip);
            }

            if idx + 1 < self.snapshot.features.len() {
                ui.add_space(ROW_GAP);
            }
        }
        ui.add_space(10.0);

        let (div, _) = ui.allocate_exact_size(Vec2::new(section_width, 1.0), Sense::hover());
        ui.painter()
            .line_segment([div.left_center(), div.right_center()], Stroke::new(1.0_f32, HAIRLINE));
    }

    fn paint_kbd_chip(painter: &egui::Painter, right_x: f32, center_y: f32, label: &str) -> f32 {
        let galley = painter.layout_no_wrap(
            label.to_string(),
            FontId::monospace(10.0),
            Color32::from_rgb(0xB5, 0xBA, 0xC5),
        );
        let w = galley.size().x + 10.0;
        let h = 17.0;
        let rect = Rect::from_min_size(Pos2::new(right_x - w, center_y - h * 0.5), Vec2::new(w, h));
        painter.rect_filled(rect, CornerRadius::same(3), CHIP_BG);
        painter.rect_stroke(
            rect,
            CornerRadius::same(3),
            Stroke::new(1.0_f32, CHIP_BORDER),
            StrokeKind::Inside,
        );
        painter.galley(
            Pos2::new(rect.left() + 5.0, rect.center().y - galley.size().y * 0.5),
            galley,
            Color32::from_rgb(0xB5, 0xBA, 0xC5),
        );
        rect.left()
    }

    fn paint_chevron(painter: &egui::Painter, center: Pos2, left: bool, color: Color32) {
        let s = Stroke::new(1.35_f32, color);
        let dx = if left { 2.5_f32 } else { -2.5_f32 };
        let dy = 4.5_f32;
        painter.line_segment(
            [Pos2::new(center.x + dx, center.y - dy), Pos2::new(center.x - dx, center.y)],
            s,
        );
        painter.line_segment(
            [Pos2::new(center.x - dx, center.y), Pos2::new(center.x + dx, center.y + dy)],
            s,
        );
    }

    fn render_slider(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let dur = self.anim_time();
        let slider = self.snapshot.slider.clone();
        let current_id = slider.plant_id.min(MAX_PLANT_ID);
        let available = slider.available;
        let plant = get_plant(current_id);
        let section_w = ui.available_width();
        let inner_left = WINDOW_PAD_X;
        let inner_right = section_w - WINDOW_PAD_X;

        // Top row: label + optional experimental pill + kbd chips
        let (top_rect, _) = ui.allocate_exact_size(Vec2::new(section_w, 28.0), Sense::hover());
        let painter = ui.painter();
        let top_y = top_rect.center().y + 2.0;

        let lbl_galley = painter.layout_no_wrap(
            "Plant seed".to_string(),
            FontId::proportional(12.0),
            TEXT_SECONDARY,
        );
        let lbl_right = top_rect.left() + inner_left + lbl_galley.size().x;
        painter.galley(
            Pos2::new(top_rect.left() + inner_left, top_y - lbl_galley.size().y * 0.5),
            lbl_galley,
            TEXT_SECONDARY,
        );

        if plant.map(|p| p.experimental).unwrap_or(false) {
            let exp_galley = painter.layout_no_wrap(
                "experimental".to_string(),
                FontId::proportional(10.0),
                AMBER,
            );
            let pw = exp_galley.size().x + 12.0;
            let pr = Rect::from_min_size(
                Pos2::new(lbl_right + 8.0, top_y - 8.0),
                Vec2::new(pw, 16.0),
            );
            painter.rect_stroke(
                pr,
                CornerRadius::same(8),
                Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(0xE0, 0xB3, 0x5A, 110)),
                StrokeKind::Inside,
            );
            painter.galley(
                Pos2::new(pr.left() + 6.0, pr.center().y - exp_galley.size().y * 0.5),
                exp_galley,
                AMBER,
            );
        }

        let right_edge = top_rect.left() + inner_right;
        let pgdn_left = Self::paint_kbd_chip(painter, right_edge, top_y, "PgDn");
        Self::paint_kbd_chip(painter, pgdn_left - 4.0, top_y, "PgUp");

        // Stepper row: [ < ]  ID: Name  [ > ]
        let (step_rect, _) = ui.allocate_exact_size(Vec2::new(section_w, 34.0), Sense::hover());
        let btn_size = Vec2::new(28.0, 28.0);
        let prev_rect = Rect::from_center_size(
            Pos2::new(step_rect.left() + inner_left + btn_size.x * 0.5, step_rect.center().y),
            btn_size,
        );
        let next_rect = Rect::from_center_size(
            Pos2::new(step_rect.left() + inner_right - btn_size.x * 0.5, step_rect.center().y),
            btn_size,
        );

        let prev_enabled = available && current_id > 0;
        let next_enabled = available && current_id < MAX_PLANT_ID;

        let prev_resp = ui.interact(
            prev_rect,
            ui.id().with("btn_prev_plant"),
            if prev_enabled { Sense::click() } else { Sense::hover() },
        );
        let prev_t = ctx.animate_value_with_time(
            prev_resp.id,
            if prev_enabled && (prev_resp.hovered() || prev_resp.has_focus()) {
                1.0
            } else {
                0.0
            },
            dur,
        );
        let painter = ui.painter();
        painter.rect_filled(prev_rect, CornerRadius::same(4), lerp_color(CHIP_BG, ROW_HOVER_BG, prev_t));
        painter.rect_stroke(
            prev_rect,
            CornerRadius::same(4),
            Stroke::new(
                1.0_f32,
                if prev_resp.has_focus() && prev_enabled {
                    INDIGO
                } else {
                    HAIRLINE
                },
            ),
            StrokeKind::Inside,
        );
        let prev_col = if prev_enabled {
            lerp_color(TEXT_SECONDARY, TEXT_PRIMARY, prev_t)
        } else {
            TEXT_DISABLED
        };
        Self::paint_chevron(painter, prev_rect.center(), true, prev_col);
        if prev_enabled {
            if prev_resp.hovered() {
                ctx.set_cursor_icon(CursorIcon::PointingHand);
            }
            if prev_resp.on_hover_text("Previous plant (PageDown)").clicked() {
                if let Some(worker) = &self.worker {
                    worker.send(UiCommand::SetPlant(current_id.saturating_sub(1)));
                }
            }
        } else if prev_resp.hovered() {
            ctx.set_cursor_icon(CursorIcon::NotAllowed);
            prev_resp.on_hover_text(slider.reason.as_deref().unwrap_or("Unavailable."));
        }

        let next_resp = ui.interact(
            next_rect,
            ui.id().with("btn_next_plant"),
            if next_enabled { Sense::click() } else { Sense::hover() },
        );
        let next_t = ctx.animate_value_with_time(
            next_resp.id,
            if next_enabled && (next_resp.hovered() || next_resp.has_focus()) {
                1.0
            } else {
                0.0
            },
            dur,
        );
        let painter = ui.painter();
        painter.rect_filled(next_rect, CornerRadius::same(4), lerp_color(CHIP_BG, ROW_HOVER_BG, next_t));
        painter.rect_stroke(
            next_rect,
            CornerRadius::same(4),
            Stroke::new(
                1.0_f32,
                if next_resp.has_focus() && next_enabled {
                    INDIGO
                } else {
                    HAIRLINE
                },
            ),
            StrokeKind::Inside,
        );
        let next_col = if next_enabled {
            lerp_color(TEXT_SECONDARY, TEXT_PRIMARY, next_t)
        } else {
            TEXT_DISABLED
        };
        Self::paint_chevron(painter, next_rect.center(), false, next_col);
        if next_enabled {
            if next_resp.hovered() {
                ctx.set_cursor_icon(CursorIcon::PointingHand);
            }
            if next_resp.on_hover_text("Next plant (PageUp)").clicked() {
                if let Some(worker) = &self.worker {
                    worker.send(UiCommand::SetPlant((current_id + 1).min(MAX_PLANT_ID)));
                }
            }
        } else if next_resp.hovered() {
            ctx.set_cursor_icon(CursorIcon::NotAllowed);
            next_resp.on_hover_text(slider.reason.as_deref().unwrap_or("Unavailable."));
        }

        // Centered ID: Name readout with tabular monospace ID + proportional name
        let mid_left = prev_rect.right() + 8.0;
        let mid_right = next_rect.left() - 8.0;
        let mid_w = (mid_right - mid_left).max(20.0);
        let name_col = if available { TEXT_PRIMARY } else { TEXT_DISABLED };
        let id_str = format!("{current_id}:");
        let name_str = plant.map(|p| p.name).unwrap_or("Unknown");
        let id_galley = painter.layout_no_wrap(id_str, FontId::monospace(12.5), TEXT_SECONDARY);
        let id_w = id_galley.size().x;
        let gap = 5.0_f32;
        let (name_galley, _) = truncate_text(
            painter,
            name_str,
            &FontId::proportional(13.0),
            name_col,
            (mid_w - id_w - gap).max(16.0),
        );
        let total_w = id_w + gap + name_galley.size().x;
        let start_x = mid_left + ((mid_w - total_w) * 0.5).max(0.0);
        painter.galley(
            Pos2::new(start_x, step_rect.center().y - id_galley.size().y * 0.5),
            id_galley,
            TEXT_SECONDARY,
        );
        painter.galley(
            Pos2::new(start_x + id_w + gap, step_rect.center().y - name_galley.size().y * 0.5),
            Arc::new(name_galley),
            name_col,
        );

        // Slim flat range slider track (0..=52)
        let (track_outer, _) = ui.allocate_exact_size(Vec2::new(section_w, 30.0), Sense::hover());
        let track_rect = Rect::from_min_max(
            Pos2::new(track_outer.left() + inner_left, track_outer.top() + 3.0),
            Pos2::new(track_outer.left() + inner_right, track_outer.bottom() - 3.0),
        );
        let track_resp = ui.interact(
            track_rect,
            ui.id().with("plant_range_slider"),
            if available { Sense::click_and_drag() } else { Sense::hover() },
        );
        let frac = current_id as f32 / MAX_PLANT_ID as f32;
        let pad = 6.0_f32;
        let usable_w = (track_rect.width() - pad * 2.0).max(1.0);
        let bar_y = track_rect.center().y;
        let bar_left = track_rect.left() + pad;
        let bar_right = track_rect.right() - pad;
        let knob_x = bar_left + usable_w * frac;

        let painter = ui.painter();
        painter.rect_filled(
            Rect::from_min_max(Pos2::new(bar_left, bar_y - 2.0), Pos2::new(bar_right, bar_y + 2.0)),
            CornerRadius::same(2),
            TRACK_BG,
        );
        let fill_col = if available { INDIGO } else { Color32::from_rgb(0x36, 0x3A, 0x45) };
        painter.rect_filled(
            Rect::from_min_max(Pos2::new(bar_left, bar_y - 2.0), Pos2::new(knob_x, bar_y + 2.0)),
            CornerRadius::same(2),
            fill_col,
        );
        let knob_rect = Rect::from_center_size(Pos2::new(knob_x, bar_y), Vec2::splat(11.0));
        let knob_fill = if available { TEXT_PRIMARY } else { TEXT_DISABLED };
        painter.rect_filled(knob_rect, CornerRadius::same(5), knob_fill);
        if available && (track_resp.has_focus() || track_resp.hovered() || track_resp.dragged()) {
            painter.rect_stroke(
                knob_rect.expand(1.5),
                CornerRadius::same(6),
                Stroke::new(1.5_f32, INDIGO),
                StrokeKind::Outside,
            );
        }

        if available {
            if track_resp.hovered() || track_resp.dragged() {
                ctx.set_cursor_icon(CursorIcon::PointingHand);
            }
            if track_resp.clicked() || track_resp.dragged() {
                if let Some(pos) = track_resp.interact_pointer_pos() {
                    let norm = ((pos.x - bar_left) / usable_w).clamp(0.0, 1.0);
                    let next = (norm * MAX_PLANT_ID as f32).round() as u8;
                    if next != current_id {
                        if let Some(worker) = &self.worker {
                            worker.send(UiCommand::SetPlant(next));
                        }
                    }
                }
            }
            if track_resp.has_focus() {
                let mut key_delta: i8 = 0;
                ctx.input(|i| {
                    if i.key_pressed(Key::ArrowRight) {
                        key_delta += 1;
                    }
                    if i.key_pressed(Key::ArrowLeft) {
                        key_delta -= 1;
                    }
                });
                if key_delta != 0 {
                    let next = (current_id as i16 + key_delta as i16).clamp(0, MAX_PLANT_ID as i16) as u8;
                    if next != current_id {
                        if let Some(worker) = &self.worker {
                            worker.send(UiCommand::SetPlant(next));
                        }
                    }
                }
            }
        } else if track_resp.hovered() {
            ctx.set_cursor_icon(CursorIcon::NotAllowed);
            track_resp.on_hover_text(slider.reason.as_deref().unwrap_or("Unavailable."));
        }

        ui.add_space(6.0);
        let (div, _) = ui.allocate_exact_size(Vec2::new(section_w, 1.0), Sense::hover());
        ui.painter()
            .line_segment([div.left_center(), div.right_center()], Stroke::new(1.0_f32, HAIRLINE));
    }

    fn render_footer(&self, ui: &mut egui::Ui) {
        let avail_h = ui.available_height().max(32.0);
        let (rect, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), avail_h), Sense::hover());
        let painter = ui.painter();
        painter.rect_filled(rect, 0.0_f32, CHROME_BG);

        let (text, color) = if let Some(plant) = get_plant(self.snapshot.slider.plant_id.min(MAX_PLANT_ID)) {
            if let Some(warn) = plant.warning {
                (warn.to_string(), AMBER)
            } else if let ConnectionState::Error(msg) = &self.snapshot.connection {
                (msg.clone(), ERROR_RED)
            } else if let Some(reason) = &self.snapshot.slider.reason {
                (reason.clone(), TEXT_SECONDARY)
            } else {
                match &self.snapshot.connection {
                    ConnectionState::Error(msg) => (msg.clone(), ERROR_RED),
                    ConnectionState::NotRunning => {
                        ("Start PlantsVsZombies.exe to enable features.".to_string(), TEXT_SECONDARY)
                    }
                    ConnectionState::Searching => ("Checking running process.".to_string(), TEXT_SECONDARY),
                    ConnectionState::Attached { profile_matched: false, hash_prefix, .. } => (
                        format!("Missing profile-{hash_prefix}.toml next to exe."),
                        AMBER,
                    ),
                    ConnectionState::Attached { profile_matched: true, .. } => (
                        "Range 0 to 52. Click packet after sliding.".to_string(),
                        TEXT_SECONDARY,
                    ),
                }
            }
        } else {
            ("Range 0 to 52.".to_string(), TEXT_SECONDARY)
        };

        let max_w = (rect.width() - WINDOW_PAD_X * 2.0).max(20.0);
        let (galley, truncated) =
            truncate_text(painter, &text, &FontId::proportional(11.5), color, max_w);
        painter.galley(
            Pos2::new(rect.left() + WINDOW_PAD_X, rect.center().y - galley.size().y * 0.5),
            Arc::new(galley),
            color,
        );
        if truncated || text.len() > 36 {
            resp.on_hover_text(text);
        }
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
                    if i.key_pressed(Key::PageUp) {
                        delta += 1;
                    }
                    if i.key_pressed(Key::PageDown) {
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
            .frame(
                egui::Frame::NONE
                    .fill(PANE_BG)
                    .stroke(Stroke::new(1.0_f32, HAIRLINE)),
            )
            .show(ctx, |ui| {
                ui.spacing_mut().item_spacing = Vec2::ZERO;
                self.render_header(ui, ctx);
                self.render_status(ui);
                self.render_checklist(ui, ctx);
                self.render_slider(ui, ctx);
                self.render_footer(ui);
            });

        ctx.request_repaint_after(std::time::Duration::from_millis(100));
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        if let Some(worker) = self.worker.take() {
            worker.shutdown();
        }
    }
}
