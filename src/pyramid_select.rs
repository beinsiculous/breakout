//! The 1992-USDA-style Food Pyramid level select screen.
//!
//! Layout geometry (`PyramidLayout`), 2D navigation (`navigate_pyramid`), pointer/touch
//! hit-testing, rendering, and screen-reader announcements share this module so clicks,
//! taps, focus borders, and cards never diverge across desktop and phone viewports.

use engine_core::prelude::*;

use crate::chaos_theme::theme_for;
use crate::levels::{
    level_hint, roster, TIER_BREAD_GRAINS, TIER_DAIRY, TIER_FRUITS, TIER_MEATS, TIER_SWEETS_FATS,
    TIER_VEGGIES,
};
use crate::progress::PyramidProgress;
use crate::types::{BreakoutGame, GameMode, GameState};

const LOCKED_FEEDBACK_SECONDS: f32 = 1.6;
const REMOTE_AXIS_THRESHOLD: f32 = 0.5;

/// Visual connections between prerequisite tiers and the tier they unlock: `(from, to)`.
const GATE_EDGES: [(usize, usize); 6] = [
    (TIER_FRUITS, TIER_BREAD_GRAINS),
    (TIER_VEGGIES, TIER_BREAD_GRAINS),
    (TIER_BREAD_GRAINS, TIER_DAIRY),
    (TIER_BREAD_GRAINS, TIER_MEATS),
    (TIER_DAIRY, TIER_SWEETS_FATS),
    (TIER_MEATS, TIER_SWEETS_FATS),
];

/// Pointer/touch selection outcome for one frame on the pyramid screen.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct PyramidPointer {
    pub(crate) hovered: Option<u8>,
    pub(crate) clicked: Option<u8>,
}

/// Geometry of the pyramid screen inside the visible UI bounds.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct PyramidLayout {
    pub(crate) panel: Rect,
    pub(crate) header: Rect,
    pub(crate) cards: [Rect; 6],
    pub(crate) info_line: Rect,
    pub(crate) controls_line: Rect,
    pub(crate) compact: bool,
}

impl PyramidLayout {
    /// Compute all panel, header, card, and footer boxes strictly inside `view`.
    pub(crate) fn compute(view: Rect) -> Self {
        let margin_x = (view.width * 0.03).clamp(8.0, 28.0);
        let margin_y = (view.height * 0.03).clamp(8.0, 22.0);
        let panel_width = (view.width - margin_x * 2.0).clamp(240.0, 720.0);
        let panel_height = (view.height - margin_y * 2.0).clamp(220.0, 560.0);
        let panel = Rect::centered(view.center(), Vec2::new(panel_width, panel_height));
        let compact = panel.height < 420.0;

        let inner_pad_x = (panel.width * 0.04).clamp(10.0, 26.0);
        let inner_pad_y = if compact { 8.0 } else { 14.0 };
        let inner_width = (panel.width - inner_pad_x * 2.0).max(160.0);
        let inner_left = panel.x + inner_pad_x;

        let header_height = if compact { 24.0 } else { 32.0 };
        let header = Rect::new(inner_left, panel.y + inner_pad_y, inner_width, header_height);

        let info_height = if compact { 20.0 } else { 24.0 };
        let controls_height = if compact { 16.0 } else { 20.0 };
        let footer_gap = if compact { 2.0 } else { 4.0 };
        let controls_line = Rect::new(
            inner_left,
            panel.bottom() - inner_pad_y - controls_height,
            inner_width,
            controls_height,
        );
        let info_line = Rect::new(
            inner_left,
            controls_line.y - footer_gap - info_height,
            inner_width,
            info_height,
        );

        let grid_top = header.bottom() + if compact { 6.0 } else { 12.0 };
        let grid_bottom = info_line.y - if compact { 6.0 } else { 12.0 };
        let grid_height = (grid_bottom - grid_top).max(100.0);
        let row_gap = if compact { 8.0 } else { 14.0 };
        let row_height = ((grid_height - row_gap * 3.0) / 4.0).max(20.0);

        let col_gap = (inner_width * 0.05).clamp(10.0, 28.0);
        let base_card_width = ((inner_width - col_gap) * 0.5).min(276.0);
        let mid_card_width = (base_card_width * 0.92).min(inner_width);
        let peak_card_width = (base_card_width * 0.88).min(inner_width);

        let center_x = panel.center().x;
        let row_y = |visual_row: usize| grid_top + visual_row as f32 * (row_height + row_gap);

        let peak_rect = Rect::new(
            center_x - peak_card_width * 0.5,
            row_y(0),
            peak_card_width,
            row_height,
        );
        let upper_pair_width = (base_card_width * 0.92).min((inner_width - col_gap) * 0.5);
        let upper_pair_span = upper_pair_width * 2.0 + col_gap;
        let upper_left = center_x - upper_pair_span * 0.5;
        let dairy_rect = Rect::new(upper_left, row_y(1), upper_pair_width, row_height);
        let meats_rect = Rect::new(
            upper_left + upper_pair_width + col_gap,
            row_y(1),
            upper_pair_width,
            row_height,
        );
        let grains_rect = Rect::new(
            center_x - mid_card_width * 0.5,
            row_y(2),
            mid_card_width,
            row_height,
        );
        let base_span = base_card_width * 2.0 + col_gap;
        let base_left = center_x - base_span * 0.5;
        let fruits_rect = Rect::new(base_left, row_y(3), base_card_width, row_height);
        let veggies_rect = Rect::new(
            base_left + base_card_width + col_gap,
            row_y(3),
            base_card_width,
            row_height,
        );

        Self {
            panel,
            header,
            cards: [
                fruits_rect,
                veggies_rect,
                grains_rect,
                dairy_rect,
                meats_rect,
                peak_rect,
            ],
            info_line,
            controls_line,
            compact,
        }
    }

    pub(crate) fn card_at(&self, point: Vec2) -> Option<u8> {
        self.cards
            .iter()
            .position(|card| card.contains(point))
            .map(|index| index as u8)
    }

    pub(crate) fn pointer_select(
        &self,
        mouse_position: Vec2,
        mouse_moved: bool,
        left_clicked: bool,
    ) -> PyramidPointer {
        let card = self.card_at(mouse_position);
        PyramidPointer {
            hovered: if mouse_moved { card } else { None },
            clicked: if left_clicked { card } else { None },
        }
    }
}

/// Center of tier `level_index`'s card inside `view` (used by touch tests).
#[cfg(test)]
pub(crate) fn pyramid_card_center(view: Rect, level_index: usize) -> Vec2 {
    PyramidLayout::compute(view).cards[level_index].center()
}

/// Pure 2D pyramid navigation returning `(next_selection, next_preferred_column)`.
///
/// `preferred_column` (`0` = left, `1` = right) remembers which side the player climbed
/// from so moving vertically through single-card rows stays aligned with their branch.
pub(crate) fn navigate_pyramid(
    current: u8,
    preferred_column: u8,
    up: bool,
    down: bool,
    left: bool,
    right: bool,
) -> (u8, u8) {
    let column = preferred_column.min(1);
    let current = current.min(TIER_SWEETS_FATS as u8);

    if up {
        let next = match current as usize {
            TIER_FRUITS | TIER_VEGGIES => TIER_BREAD_GRAINS as u8,
            TIER_BREAD_GRAINS => (if column == 0 { TIER_DAIRY } else { TIER_MEATS }) as u8,
            TIER_DAIRY | TIER_MEATS => TIER_SWEETS_FATS as u8,
            TIER_SWEETS_FATS => (if column == 0 { TIER_FRUITS } else { TIER_VEGGIES }) as u8,
            _ => TIER_FRUITS as u8,
        };
        return (next, column);
    }

    if down {
        let next = match current as usize {
            TIER_SWEETS_FATS => (if column == 0 { TIER_DAIRY } else { TIER_MEATS }) as u8,
            TIER_DAIRY | TIER_MEATS => TIER_BREAD_GRAINS as u8,
            TIER_BREAD_GRAINS => (if column == 0 { TIER_FRUITS } else { TIER_VEGGIES }) as u8,
            TIER_FRUITS | TIER_VEGGIES => TIER_SWEETS_FATS as u8,
            _ => TIER_FRUITS as u8,
        };
        return (next, column);
    }

    if left {
        return match current as usize {
            TIER_FRUITS => (TIER_VEGGIES as u8, 1),
            TIER_VEGGIES => (TIER_FRUITS as u8, 0),
            TIER_DAIRY => (TIER_MEATS as u8, 1),
            TIER_MEATS => (TIER_DAIRY as u8, 0),
            TIER_BREAD_GRAINS => (TIER_FRUITS as u8, 0),
            TIER_SWEETS_FATS => (TIER_DAIRY as u8, 0),
            _ => (current, column),
        };
    }

    if right {
        return match current as usize {
            TIER_FRUITS => (TIER_VEGGIES as u8, 1),
            TIER_VEGGIES => (TIER_FRUITS as u8, 0),
            TIER_DAIRY => (TIER_MEATS as u8, 1),
            TIER_MEATS => (TIER_DAIRY as u8, 0),
            TIER_BREAD_GRAINS => (TIER_VEGGIES as u8, 1),
            TIER_SWEETS_FATS => (TIER_MEATS as u8, 1),
            _ => (current, column),
        };
    }

    let synced_column = column_for_selection(current, column);
    (current, synced_column)
}

fn column_for_selection(selection: u8, fallback: u8) -> u8 {
    match selection as usize {
        TIER_FRUITS | TIER_DAIRY => 0,
        TIER_VEGGIES | TIER_MEATS => 1,
        _ => fallback.min(1),
    }
}

/// Screen-reader announcement for the focused pyramid card.
pub(crate) fn selection_announcement(
    mode: GameMode,
    progress: &PyramidProgress,
    selection: usize,
) -> String {
    let levels = roster(mode);
    let index = selection.min(levels.len() - 1);
    let level = &levels[index];
    if !progress.is_unlocked(index) {
        let reason = PyramidProgress::lock_reason(index).unwrap_or("Locked");
        format!("{}, {}, Locked: {reason}", level.title, level.mode.label())
    } else if progress.is_cleared(index) {
        format!("{}, {}, Cleared", level.title, level.mode.label())
    } else {
        format!("{}, {}, Ready", level.title, level.mode.label())
    }
}

fn fitted_label(
    ui: &mut UIContext,
    text: &str,
    bounds: Rect,
    align: TextAlign,
    color: Color,
    preferred: f32,
) {
    let max_height = (bounds.height - 2.0).max(8.0);
    let target = preferred.min(max_height);
    let natural_width = ui.measure_text_styled(text, target).x;
    let available_width = (bounds.width - 8.0).max(8.0);
    let size = (target * (available_width / natural_width.max(1.0)).min(1.0)).max(7.0);
    ui.label_in_bounds_styled(text, bounds, align, color, size, 0.0);
}

impl BreakoutGame {
    pub(crate) fn update_pyramid_select_input(&mut self, ctx: &mut GameContext, selection: u8) {
        self.locked_feedback = (self.locked_feedback - ctx.delta_time.max(0.0)).max(0.0);

        let levels = roster(self.mode);
        let input = MenuInput::read(ctx.input);
        let local_horizontal = MenuInput::read_local_horizontal(ctx.input);
        let mut left = local_horizontal < 0;
        let mut right = local_horizontal > 0;
        for (_, remote) in ctx.input.remote_players().iter() {
            left |= remote.is_action_just_activated(GameAction::MoveLeft)
                || remote.move_x_just_activated(AxisDirection::Negative, REMOTE_AXIS_THRESHOLD);
            right |= remote.is_action_just_activated(GameAction::MoveRight)
                || remote.move_x_just_activated(AxisDirection::Positive, REMOTE_AXIS_THRESHOLD);
        }

        let layout = PyramidLayout::compute(ctx.game_ui_bounds());
        let mouse = ctx.input.mouse_position();
        let pointer = layout.pointer_select(
            Vec2::new(mouse.x, mouse.y),
            ctx.input.mouse_movement_delta() != (0.0, 0.0),
            ctx.input.is_mouse_button_just_pressed(MouseButton::Left),
        );

        let mut next_selection = pointer.hovered.unwrap_or(selection).min(levels.len() as u8 - 1);
        let mut next_column = column_for_selection(next_selection, self.pyramid_column);
        let (nav_selection, nav_column) =
            navigate_pyramid(next_selection, next_column, input.up, input.down, left, right);
        next_selection = nav_selection;
        next_column = nav_column;
        if let Some(clicked) = pointer.clicked {
            next_selection = clicked.min(levels.len() as u8 - 1);
            next_column = column_for_selection(next_selection, next_column);
        }

        if next_selection != selection {
            self.locked_feedback = 0.0;
        }
        self.pyramid_column = next_column;
        self.state = GameState::LevelSelect {
            selection: next_selection,
        };

        let header = match self.mode {
            GameMode::SinglePlayer => "The Food Pyramid — 1 Player",
            GameMode::TwoPlayerCoop => "The Food Pyramid — 2 Player Co-op",
        };
        let announcement = selection_announcement(self.mode, &self.progress, next_selection as usize);
        ctx.ui.set_menu_selection(header, &announcement);

        if input.back {
            self.locked_feedback = 0.0;
            let title_row = match self.mode {
                GameMode::SinglePlayer => crate::menu::title_index(crate::menu::TitleItem::OnePlayer),
                GameMode::TwoPlayerCoop => {
                    crate::menu::title_index(crate::menu::TitleItem::TwoPlayerCoop)
                }
            };
            self.state = GameState::TitleScreen {
                selection: title_row,
            };
            return;
        }

        if input.confirm || pointer.clicked.is_some() {
            let index = next_selection as usize;
            if !self.progress.is_unlocked(index) {
                self.locked_feedback = LOCKED_FEEDBACK_SECONDS;
                return;
            }
            self.selected_level = index;
            self.chaos_mode = levels[index].mode;
            ctx.chaos_mode = self.chaos_mode;
            self.start_when_players_are_ready(ctx);
        }
    }

    pub(crate) fn draw_pyramid_select(&self, ctx: &mut GameContext, selection: u8) {
        let levels = roster(self.mode);
        let selected = (selection as usize).min(levels.len() - 1);
        let layout = PyramidLayout::compute(ctx.game_ui_bounds());
        let style = MenuStyle::from_theme(&theme_for(levels[selected].mode));

        let panel_bg = Color::new(
            style.background.x,
            style.background.y,
            style.background.z,
            style.background.w,
        );
        let panel_border = Color::new(
            style.border.x,
            style.border.y,
            style.border.z,
            style.border.w,
        );
        ctx.ui.panel_styled(layout.panel, panel_bg, panel_border, 2.0);

        let header_text = match self.mode {
            GameMode::SinglePlayer => "THE FOOD PYRAMID - 1 PLAYER",
            GameMode::TwoPlayerCoop => "THE FOOD PYRAMID - 2 PLAYER CO-OP",
        };
        fitted_label(
            ctx.ui,
            header_text,
            layout.header,
            TextAlign::Center,
            Color::new(1.0, 0.96, 0.82, 1.0),
            if layout.compact { 16.0 } else { 22.0 },
        );

        // Draw connecting gate lines behind the cards.
        for &(from_tier, to_tier) in &GATE_EDGES {
            let open = self.progress.is_unlocked(to_tier);
            let line_color = if open {
                Color::new(0.95, 0.80, 0.32, 0.78)
            } else {
                Color::new(0.42, 0.42, 0.50, 0.45)
            };
            let start = Vec2::new(layout.cards[from_tier].center().x, layout.cards[from_tier].top());
            let end = Vec2::new(layout.cards[to_tier].center().x, layout.cards[to_tier].bottom());
            ctx.ui.line(start, end, line_color, if open { 2.5 } else { 1.5 });
        }

        for (index, level) in levels.iter().enumerate() {
            let card = layout.cards[index];
            let unlocked = self.progress.is_unlocked(index);
            let cleared = self.progress.is_cleared(index);
            let is_selected = index == selected;
            let chaos_banner = theme_for(level.mode).banner_color;
            let chaos_color = Color::new(chaos_banner.x, chaos_banner.y, chaos_banner.z, 1.0);

            let fill = if !unlocked {
                Color::new(0.11, 0.10, 0.16, 0.94)
            } else if cleared {
                Color::new(0.16, 0.18, 0.24, 0.96)
            } else {
                Color::new(0.14, 0.12, 0.22, 0.96)
            };
            let border = if is_selected {
                if unlocked {
                    Color::new(1.0, 0.90, 0.35, 1.0)
                } else {
                    Color::new(0.92, 0.45, 0.45, 1.0)
                }
            } else if cleared {
                Color::new(0.45, 0.85, 0.55, 0.85)
            } else if unlocked {
                Color::new(chaos_banner.x, chaos_banner.y, chaos_banner.z, 0.65)
            } else {
                Color::new(0.32, 0.32, 0.40, 0.70)
            };

            ctx.ui.panel_styled(card, fill, border, if is_selected { 3.0 } else { 1.5 });

            let icon_pad = if layout.compact { 5.0 } else { 8.0 };
            let max_icon_height = (card.height - icon_pad * 2.0).max(12.0);
            let max_icon_width = (card.width * 0.28).min(max_icon_height * 2.0);
            let icon_width = max_icon_width.max(16.0);
            let icon_height = (icon_width * 0.5).min(max_icon_height);
            let icon_rect = Rect::new(
                card.x + icon_pad,
                card.center().y - icon_height * 0.5,
                icon_width,
                icon_height,
            );
            let food_sheet = self.sheets.food(level.food);
            let icon_tint = if unlocked {
                Color::WHITE
            } else {
                Color::new(0.42, 0.42, 0.48, 0.75)
            };
            ctx.ui.image_region(
                icon_rect,
                food_sheet.texture.id,
                icon_tint,
                food_sheet.grid.uv_rect(0),
            );

            let text_left = icon_rect.right() + if layout.compact { 4.0 } else { 8.0 };
            let text_width = (card.right() - text_left - icon_pad).max(32.0);
            let top_row = Rect::new(text_left, card.y + 3.0, text_width, (card.height - 6.0) * 0.54);
            let bottom_row = Rect::new(
                text_left,
                top_row.bottom(),
                text_width,
                (card.height - 6.0) * 0.46,
            );

            let title_color = if unlocked {
                Color::WHITE
            } else {
                Color::new(0.62, 0.62, 0.68, 1.0)
            };
            fitted_label(
                ctx.ui,
                level.title,
                top_row,
                TextAlign::Left,
                title_color,
                if layout.compact { 13.0 } else { 16.0 },
            );

            let status_text = if !unlocked {
                "LOCKED"
            } else if cleared {
                "CLEARED"
            } else {
                "READY"
            };
            let status_color = if !unlocked {
                Color::new(0.75, 0.45, 0.48, 1.0)
            } else if cleared {
                Color::new(0.48, 0.92, 0.58, 1.0)
            } else {
                Color::new(0.82, 0.92, 1.0, 1.0)
            };
            let split = text_width * 0.56;
            let chaos_box = Rect::new(text_left, bottom_row.y, split, bottom_row.height);
            let status_box = Rect::new(
                text_left + split,
                bottom_row.y,
                text_width - split,
                bottom_row.height,
            );
            fitted_label(
                ctx.ui,
                level.mode.label(),
                chaos_box,
                TextAlign::Left,
                if unlocked { chaos_color } else { Color::new(0.50, 0.50, 0.58, 1.0) },
                if layout.compact { 10.0 } else { 12.0 },
            );
            fitted_label(
                ctx.ui,
                status_text,
                status_box,
                TextAlign::Right,
                status_color,
                if layout.compact { 10.0 } else { 12.0 },
            );
        }

        let (info_text, info_color) = if !self.progress.is_unlocked(selected) {
            let reason = PyramidProgress::lock_reason(selected).unwrap_or("Locked");
            let text = format!("LOCKED - {reason}");
            let color = if self.locked_feedback > 0.0 {
                Color::new(1.0, 0.50, 0.48, 1.0)
            } else {
                Color::new(0.95, 0.78, 0.52, 1.0)
            };
            (text, color)
        } else {
            (
                level_hint(self.mode, selected).to_string(),
                Color::new(0.92, 0.92, 0.96, 1.0),
            )
        };
        fitted_label(
            ctx.ui,
            &info_text,
            layout.info_line,
            TextAlign::Center,
            info_color,
            if layout.compact { 12.0 } else { 14.0 },
        );

        let controls_text = ctx.touch.wording(
            "WASD/Arrows or D-Pad navigate - SPACE/ENTER or click play - ESC back",
            "Tap a tier to play - Menu for title",
        );
        fitted_label(
            ctx.ui,
            controls_text,
            layout.controls_line,
            TextAlign::Center,
            Color::new(0.72, 0.74, 0.82, 1.0),
            if layout.compact { 10.0 } else { 12.0 },
        );
    }
}
