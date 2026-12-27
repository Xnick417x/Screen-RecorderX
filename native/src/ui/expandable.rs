use crate::ui::commands::StrId;
use crate::ui::state::{ControlId, HitBox, UiAction, UiActionId, UiEngine};
use crate::ui::theme::ThemePalette;

pub(super) const COLLAPSED_H_DP: f32 = 44.0;
pub(super) const BOTTOM_TOGGLE_H_DP: f32 = 36.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(i32)]
pub enum CardId {
    Capture = 0,
    Tools = 1,
    Storage = 2,
    Appearance = 3,
}

impl CardId {
    fn bit(self) -> i32 {
        1 << self as i32
    }

    fn title(self) -> StrId {
        match self {
            Self::Capture => StrId::SecCapture,
            Self::Tools => StrId::SecTools,
            Self::Storage => StrId::SecStorage,
            Self::Appearance => StrId::SecAppearance,
        }
    }
}

impl UiEngine {
    pub(super) fn is_card_open(&self, card: CardId) -> bool {
        self.settings.open_cards & card.bit() != 0
    }

    pub(super) fn toggle_card(&mut self, card: CardId) -> UiAction {
        self.settings.open_cards ^= card.bit();
        self.scroll_target = None;
        self.card_to_reveal = self.is_card_open(card).then_some(card);
        UiAction { id: UiActionId::SetOpenCards, arg: self.settings.open_cards }
    }

    pub(super) fn begin_expandable_card(
        &mut self,
        (x, y, w, h): (f32, f32, f32, f32),
        card: CardId,
        pal: &ThemePalette,
    ) -> f32 {
        let header_h = self.dp(COLLAPSED_H_DP);
        self.draw_card_frame(x, y, w, h, pal);
        self.draw_card_title(x, y, w - self.dp(60.0), card.title(), pal);
        let toggle = HitBox { x, y, w, h: header_h, id: ControlId::CardHeader(card), stops: 0, pinned: false };
        self.draw_card_toggle(toggle, card, pal);
        self.note_revealed_bounds(card, y, y + h);
        y + self.dp(40.0)
    }

    pub(super) fn begin_bottom_toggle_card(
        &mut self,
        (x, y, w, h): (f32, f32, f32, f32),
        card: CardId,
        pal: &ThemePalette,
    ) -> f32 {
        let content_y = self.begin_card(x, y, w, h, card.title(), pal);
        let toggle_h = self.dp(BOTTOM_TOGGLE_H_DP);
        let id = ControlId::CardHeader(card);
        let toggle = HitBox { x, y: y + h - toggle_h, w, h: toggle_h, id, stops: 0, pinned: false };
        self.draw_card_toggle(toggle, card, pal);
        self.note_revealed_bounds(card, y, y + h);
        content_y
    }

    fn draw_card_toggle(&mut self, area: HitBox, card: CardId, pal: &ThemePalette) {
        let pressed = self.pressed_control == Some(area.id);
        let color = if pressed { pal.text_primary } else { pal.accent };
        let center = (area.x + area.w - self.dp(24.0), area.y + area.h * 0.5);
        self.draw_list
            .chevron_icon(center, self.density, color, self.is_card_open(card));
        self.hit_boxes.push(area);
    }

    fn note_revealed_bounds(&mut self, card: CardId, top: f32, bottom: f32) {
        if self.card_to_reveal == Some(card) {
            self.revealed_bounds = Some((top, bottom));
        }
    }

    pub(super) fn aim_scroll_at_revealed_card(&mut self) {
        self.card_to_reveal = None;
        let Some((top, bottom)) = self.revealed_bounds.take() else {
            return;
        };
        let margin = self.dp(10.0);
        let hidden_below = bottom + margin - self.body_bottom;
        let room_above = top - margin - self.body_top;
        let shift = hidden_below.min(room_above);
        if shift > 0.0 {
            self.scroll_target = Some((self.scroll_y + shift).min(self.max_scroll_y));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::state::{TOUCH_DOWN, TOUCH_UP};

    fn engine() -> UiEngine {
        let mut ui = UiEngine::new();
        ui.set_viewport(1080.0, 2340.0, 3.0, 96.0, 60.0);
        ui.layout_and_draw();
        ui
    }

    fn hit_box(ui: &UiEngine, id: ControlId) -> Option<HitBox> {
        ui.hit_boxes.iter().find(|h| h.id == id).copied()
    }

    fn tap(ui: &mut UiEngine, id: ControlId) -> Vec<UiAction> {
        let hb = hit_box(ui, id).unwrap();
        let (x, y) = (hb.x + hb.w * 0.5, hb.y + hb.h * 0.5);
        ui.handle_touch(TOUCH_DOWN, x, y, 0);
        let actions = ui.handle_touch(TOUCH_UP, x, y, 20);
        ui.layout_and_draw();
        actions
    }

    fn settle(ui: &mut UiEngine) {
        for _ in 0..200 {
            ui.tick(16.0);
            ui.layout_and_draw();
        }
        assert!(!ui.needs_next_frame());
    }

    #[test]
    fn capture_hides_only_its_switches() {
        let mut ui = engine();
        assert!(hit_box(&ui, ControlId::CaptureModeSeg).is_some());
        assert!(hit_box(&ui, ControlId::CountdownSeg).is_some());
        assert!(hit_box(&ui, ControlId::SwitchFloatingBubble).is_none());
        tap(&mut ui, ControlId::CardHeader(CardId::Capture));
        assert!(hit_box(&ui, ControlId::SwitchFloatingBubble).is_some());
        assert!(hit_box(&ui, ControlId::SwitchStopScreenOff).is_some());
    }

    #[test]
    fn capture_toggle_stays_below_the_card_content() {
        let mut ui = engine();
        let toggle = ControlId::CardHeader(CardId::Capture);
        let top = |ui: &UiEngine, id| hit_box(ui, id).unwrap().y;
        assert!(top(&ui, toggle) > top(&ui, ControlId::CountdownSeg));
        tap(&mut ui, toggle);
        assert!(top(&ui, toggle) > top(&ui, ControlId::SwitchStopScreenOff));
    }

    #[test]
    fn tapping_a_header_opens_then_closes_and_reports_it() {
        let mut ui = engine();
        ui.scroll_y = ui.max_scroll_y;
        ui.layout_and_draw();
        let header = ControlId::CardHeader(CardId::Storage);
        assert!(hit_box(&ui, ControlId::BtnChangeSave).is_none());
        let opened = tap(&mut ui, header);
        assert_eq!(opened, [UiAction { id: UiActionId::SetOpenCards, arg: 4 }]);
        assert!(hit_box(&ui, ControlId::BtnChangeSave).is_some());
        settle(&mut ui);
        let closed = tap(&mut ui, header);
        assert_eq!(closed, [UiAction { id: UiActionId::SetOpenCards, arg: 0 }]);
        assert!(hit_box(&ui, ControlId::BtnChangeSave).is_none());
    }

    #[test]
    fn opening_the_last_card_scrolls_it_into_view() {
        let mut ui = engine();
        ui.scroll_y = ui.max_scroll_y;
        ui.layout_and_draw();
        tap(&mut ui, ControlId::CardHeader(CardId::Appearance));
        settle(&mut ui);
        let swatch = hit_box(&ui, ControlId::AccentSwatch(0)).unwrap();
        assert!(swatch.y + swatch.h <= ui.body_bottom);
    }

    #[test]
    fn closing_a_card_at_the_bottom_scrolls_back_into_range() {
        let mut ui = engine();
        ui.settings.open_cards = 15;
        ui.layout_and_draw();
        ui.scroll_y = ui.max_scroll_y;
        ui.layout_and_draw();
        tap(&mut ui, ControlId::CardHeader(CardId::Appearance));
        assert!(ui.needs_next_frame());
        settle(&mut ui);
        assert!(ui.scroll_y <= ui.max_scroll_y);
    }
}
