use crate::ui::commands::{DrawList, StrId, ALIGN_CENTER, ALIGN_LEFT, WEIGHT_BOLD, WEIGHT_MONO_BOLD};
use crate::ui::icons::IconStyle;
use crate::ui::state::{ControlId, HitBox, UiEngine};
use crate::ui::theme::ThemePalette;

pub(super) const HEADER_H_DP: f32 = 102.0;
const ICON_BOX_DP: f32 = 40.0;
const ICON_OVERHANG_DP: f32 = 9.0;
const ICON_TOP_DP: f32 = 6.0;
const DIVIDER_TOP_DP: f32 = 49.0;
const SPEC_TOP_DP: f32 = 58.0;
const SPEC_H_DP: f32 = 34.0;

type DrawIcon = fn(&mut DrawList, (f32, f32), f32, IconStyle);

impl UiEngine {
    pub(super) fn draw_header(&mut self, pad: f32, content_w: f32, header_h: f32, pal: &ThemePalette) {
        self.draw_list
            .round_rect(0.0, 0.0, self.width, header_h, 0.0, pal.header_bg, 0, 0.0);
        self.draw_header_rule(header_h - self.dp(1.0), pal);
        self.draw_header_rule(self.top_inset + self.dp(DIVIDER_TOP_DP), pal);

        let icon_box = self.dp(ICON_BOX_DP);
        let lang_x = pad - self.dp(ICON_OVERHANG_DP);
        let recordings_x = pad + content_w + self.dp(ICON_OVERHANG_DP) - icon_box;
        let about_x = recordings_x - icon_box;
        self.draw_header_icon(lang_x, ControlId::BtnLang, DrawList::globe_icon, pal);
        self.draw_header_icon(about_x, ControlId::BtnAbout, DrawList::info_icon, pal);
        let recordings_icon = if self.settings.is_rtl {
            DrawList::recordings_icon_before_mirroring
        } else {
            DrawList::recordings_icon
        };
        self.draw_header_icon(recordings_x, ControlId::BtnRecordings, recordings_icon, pal);

        let title_x = lang_x + icon_box + self.dp(4.0);
        self.draw_brand_title(title_x, about_x - title_x - self.dp(6.0), pal);
        self.draw_live_spec(pad, content_w, pal);
    }

    fn draw_header_rule(&mut self, y: f32, pal: &ThemePalette) {
        self.draw_list
            .line(0.0, y, self.width, y, pal.card_stroke, self.dp(1.0));
    }

    fn draw_header_icon(&mut self, x: f32, id: ControlId, draw_icon: DrawIcon, pal: &ThemePalette) {
        let size = self.dp(ICON_BOX_DP);
        let y = self.top_inset + self.dp(ICON_TOP_DP);
        let center = (x + size * 0.5, y + size * 0.5);
        if self.pressed_control == Some(id) {
            self.draw_list
                .circle(center.0, center.1, size * 0.5, pal.accent_soft, 0, 0.0);
        }
        let style = IconStyle::for_theme(self.settings.theme, pal);
        draw_icon(&mut self.draw_list, center, self.density, style);
        self.hit_boxes.push(HitBox { x, y, w: size, h: size, id, stops: 0, pinned: true });
    }

    fn draw_brand_title(&mut self, x: f32, max_w: f32, pal: &ThemePalette) {
        let top = self.top_inset + self.dp(ICON_TOP_DP);
        let (title_y, badge_y) = (top + self.dp(18.0), top + self.dp(33.0));
        let (title_size, badge_size) = (self.dp(16.0), self.dp(9.5));
        self.draw_list
            .text(x, title_y, max_w, title_size, pal.accent, ALIGN_LEFT, WEIGHT_BOLD, StrId::AppTitle);
        self.draw_list
            .text(x, badge_y, max_w, badge_size, pal.text_muted, ALIGN_LEFT, WEIGHT_MONO_BOLD, StrId::EngineBadge);
    }

    fn draw_live_spec(&mut self, x: f32, w: f32, pal: &ThemePalette) {
        let y = self.top_inset + self.dp(SPEC_TOP_DP);
        let h = self.dp(SPEC_H_DP);
        let radius = self.dp(pal.pill_radius_dp);
        self.draw_list
            .round_rect(x, y, w, h, radius, pal.pill_bg, pal.pill_stroke, self.dp(1.2));
        let (cx, text_y, max_w) = (x + w * 0.5, y + h * 0.64, w - self.dp(16.0));
        self.draw_list
            .text(cx, text_y, max_w, self.dp(12.0), pal.text_primary, ALIGN_CENTER, WEIGHT_MONO_BOLD, StrId::LiveSpec);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn left_edges(is_rtl: bool) -> [f32; 3] {
        let mut ui = UiEngine::new();
        ui.settings.is_rtl = is_rtl;
        ui.layout_and_draw();
        [ControlId::BtnLang, ControlId::BtnAbout, ControlId::BtnRecordings]
            .map(|id| ui.hit_boxes.iter().find(|h| h.id == id).unwrap().x)
    }

    #[test]
    fn language_is_on_the_left_and_recordings_on_the_far_right() {
        let [lang, about, recordings] = left_edges(false);
        assert!(lang < about && about < recordings);
    }

    #[test]
    fn icons_mirror_in_rtl() {
        let [lang, about, recordings] = left_edges(true);
        assert!(lang > about && about > recordings);
    }

    #[test]
    fn guide_is_not_in_the_header() {
        let mut ui = UiEngine::new();
        ui.layout_and_draw();
        assert!(!ui.hit_boxes.iter().any(|h| h.id == ControlId::BtnGuide));
    }
}
