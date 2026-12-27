use crate::ui::commands::DrawList;
use crate::ui::theme::{blend, with_alpha, ThemePalette, UiTheme};

const STROKE_DP: f32 = 1.7;
const GLOBE_STEPS: usize = 24;

#[derive(Clone, Copy)]
pub(super) struct IconStyle {
    outline: u32,
    fill: u32,
    detail: u32,
}

impl IconStyle {
    pub(super) fn for_theme(theme: UiTheme, pal: &ThemePalette) -> Self {
        let accent = pal.accent;
        match theme {
            UiTheme::Amoled => Self { outline: accent, fill: 0, detail: accent },
            UiTheme::Frost => {
                let frosted = blend(accent, 0xFFFF_FFFF, 0.55);
                Self { outline: frosted, fill: with_alpha(accent, 0x58), detail: frosted }
            }
            UiTheme::Slate => Self { outline: accent, fill: accent, detail: pal.bg_top },
        }
    }
}

impl DrawList {
    pub(super) fn globe_icon(&mut self, (cx, cy): (f32, f32), dp: f32, style: IconStyle) {
        let (radius, stroke) = (10.0 * dp, STROKE_DP * dp);
        self.circle(cx, cy, radius, style.fill, style.outline, stroke);
        self.line(cx - radius, cy, cx + radius, cy, style.detail, stroke);
        let point = |step: usize| {
            let angle = std::f32::consts::TAU * step as f32 / GLOBE_STEPS as f32;
            (cx + angle.cos() * radius * 0.45, cy + angle.sin() * radius)
        };
        for step in 0..GLOBE_STEPS {
            let (from, to) = (point(step), point(step + 1));
            self.line(from.0, from.1, to.0, to.1, style.detail, stroke);
        }
    }

    pub(super) fn info_icon(&mut self, (cx, cy): (f32, f32), dp: f32, style: IconStyle) {
        self.circle(cx, cy, 10.0 * dp, style.fill, style.outline, STROKE_DP * dp);
        self.circle(cx, cy - 4.4 * dp, 1.3 * dp, style.detail, 0, 0.0);
        self.round_line((cx, cy - 0.8 * dp), (cx, cy + 4.8 * dp), 2.0 * dp, style.detail);
    }

    pub(super) fn recordings_icon(&mut self, center: (f32, f32), dp: f32, style: IconStyle) {
        self.video_frame(center, dp, style);
        self.play_triangle(center, dp, style.detail);
    }

    pub(super) fn recordings_icon_before_mirroring(&mut self, center: (f32, f32), dp: f32, style: IconStyle) {
        self.video_frame(center, dp, style);
        self.play_triangle(center, -dp, style.detail);
    }

    fn video_frame(&mut self, (cx, cy): (f32, f32), dp: f32, style: IconStyle) {
        let (half_w, half_h, stroke) = (10.5 * dp, 8.5 * dp, STROKE_DP * dp);
        let (x, y) = (cx - half_w, cy - half_h);
        self.round_rect(x, y, half_w * 2.0, half_h * 2.0, 4.0 * dp, style.fill, style.outline, stroke);
    }

    fn play_triangle(&mut self, (cx, cy): (f32, f32), dp: f32, color: u32) {
        let stroke = STROKE_DP * dp.abs();
        let top = (cx - 2.4 * dp, cy - 3.6 * dp);
        let bottom = (cx - 2.4 * dp, cy + 3.6 * dp);
        let tip = (cx + 3.8 * dp, cy);
        self.round_line(top, bottom, stroke, color);
        self.round_line(bottom, tip, stroke, color);
        self.round_line(tip, top, stroke, color);
    }

    pub(super) fn chevron_icon(&mut self, (cx, cy): (f32, f32), dp: f32, color: u32, up: bool) {
        let rise = if up { -2.5 * dp } else { 2.5 * dp };
        let tip = (cx, cy + rise);
        self.round_line((cx - 5.0 * dp, cy - rise), tip, 1.8 * dp, color);
        self.round_line(tip, (cx + 5.0 * dp, cy - rise), 1.8 * dp, color);
    }

    fn round_line(&mut self, from: (f32, f32), to: (f32, f32), width: f32, color: u32) {
        self.line(from.0, from.1, to.0, to.1, color, width);
        self.circle(from.0, from.1, width * 0.5, color, 0, 0.0);
        self.circle(to.0, to.1, width * 0.5, color, 0, 0.0);
    }
}
