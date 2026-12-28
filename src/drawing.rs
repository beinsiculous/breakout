use engine_core::prelude::*;
use crate::achievements::DISPLAY_SECTIONS;
use crate::chaos_theme::theme_for;
use crate::menu::{achievements_panel, title_label, TITLE_ITEMS};
use crate::types::*;

/// Fit below the co-op food wall and above the resting ball, even when
/// the native window cuts off part of the lower counter.
fn serve_help(ctx: &mut GameContext, lines: &[String]) {
    let view = ctx.game_ui_bounds();
    let center = view.center();
    let end = (view.bottom() - 20.).min(center.y + 190.);
    let top = (center.y + 108.).min(end - 52.);
    let width = (view.width - 12.).clamp(32., 560.);
    let area = Rect::new(center.x - width * 0.5, top, width, end - top);
    ctx.ui
        .rect_rounded(area, Color::new(0.075, 0.06, 0.12, 0.94), 8.);
    let step = (area.height - 4.) / lines.len() as f32;
    for (index, line) in lines.iter().enumerate() {
        let row = Rect::new(area.x, area.y + 2. + index as f32 * step, width, step);
        let preferred = (16. * ctx.touch.menu_scale()).min(step);
        let natural = ctx.ui.measure_text_styled(line, preferred).x;
        let size = preferred * ((width - 20.) / natural.max(1.)).min(1.);
        ctx.ui
            .label_in_bounds_styled(line, row, TextAlign::Center, Color::WHITE, size, 0.);
    }
}

impl BreakoutGame {
    fn menu_style(&self) -> MenuStyle {
        MenuStyle::from_theme(&theme_for(self.chaos_mode))
    }

    pub(crate) fn draw_ui(&self, ctx: &mut GameContext) {
        if let Some(players) = self.wardrobe.as_ref().filter(|players| players.is_open()) {
            players.draw(ctx, crate::grips::preview);
        } else {
            self.draw_current_screen(ctx);
        }
        #[cfg(not(feature = "editor"))]
        {
            use engine_core::players_menu::{route_page_tab, TabUse};
            let controls = match self.state {
                // Even in solo, both action sets can serve and work the bottom jaw.
                GameState::Serving | GameState::Playing | GameState::GameOver { .. } => {
                    TabUse::Actions(&[PlayerId::P1, PlayerId::P2])
                }
                _ => TabUse::Menu,
            };
            route_page_tab(ctx, &self.settings_menu, &self.pause, controls);
        }
    }

    fn draw_current_screen(&self, ctx: &mut GameContext) {
        match &self.state {
            GameState::TitleScreen { selection } => self.draw_title(ctx, *selection),
            GameState::LevelSelect { selection } => self.draw_level_select(ctx, *selection),
            GameState::Achievements => self.draw_achievements(ctx),
            _ => self.draw_gameplay(ctx),
        }
    }

    fn draw_title(&self, ctx: &mut GameContext, selection: u8) {
        let style = self.menu_style();
        let layout = title_layout("THE FOOD PYRAMID", ctx.window_size, self.title_art.as_ref(), &crate::constants::TITLE_MENU, ctx.touch.menu_scale());
        draw_title_art(ctx.ui, ctx.window_size, &layout, self.title_art.as_ref());
        let panel = layout.panel;
        let mut y = panel.begin(ctx.ui, &style);
        for (i, item) in TITLE_ITEMS.iter().enumerate() {
            y = panel.item(ctx.ui, y, title_label(*item), i as u8 == selection, &style);
        }
        panel.hint(
            ctx.ui,
            ctx.touch.wording("W/S or D-Pad navigate - SPACE/ENTER, (A), or click confirm", ""),
            &style,
        );
        if self.settings_menu.is_open() {
            self.settings_menu.draw_in_context(ctx, &style);
        }
    }

    fn draw_level_select(&self, ctx: &mut GameContext, selection: u8) {
        self.draw_pyramid_select(ctx, selection);
    }

    fn draw_achievements(&self, ctx: &mut GameContext) {
        let style = self.menu_style();
        let cx = ctx.window_size.x / 2.0;
        let total = ctx.achievements.total();
        let unlocked = ctx.achievements.unlocked_count();

        // Tall window; the section list draws left-aligned inside it.
        let panel = achievements_panel("ACHIEVEMENTS", ctx.window_size);
        let first_y = panel.begin(ctx.ui, &style);
        let rect = panel.panel_rect();
        ctx.ui.label_centered(
            &format!("{unlocked} / {total} unlocked"),
            Vec2::new(cx, first_y - 8.0),
        );

        let left = rect.x + 28.0;
        let mut y = first_y + 18.0;

        let locked_color = Color::new(0.45, 0.45, 0.5, 1.0);
        let unlocked_color = Color::new(1.0, 0.85, 0.25, 1.0);
        let desc_color = Color::new(0.75, 0.75, 0.8, 1.0);
        let header_color = Color::new(0.6, 0.75, 1.0, 1.0);

        for (section, ids) in DISPLAY_SECTIONS {
            ctx.ui.label_styled(section, Vec2::new(left, y), header_color, 16.0);
            y += 22.0;
            for id in *ids {
                let is_unlocked = ctx.achievements.is_unlocked(id);
                // Registry always has entries for these ids (registered in `register_achievements`).
                let Some(ach) = ctx.achievements.get(id) else { continue };

                let (marker, name_color) = if is_unlocked {
                    ("[X]", unlocked_color)
                } else {
                    ("[ ]", locked_color)
                };

                ctx.ui.label_styled(
                    &format!("{marker} {}", ach.name),
                    Vec2::new(left + 8.0, y),
                    name_color,
                    14.0,
                );
                ctx.ui.label_styled(&ach.description, Vec2::new(left + 52.0, y + 16.0), desc_color, 12.0);
                y += 36.0;
            }
            y += 6.0;
        }

        panel.hint(ctx.ui, ctx.touch.wording("ESC, SPACE, or click to go back", "Tap to go back"), &style);
    }

    fn draw_gameplay(&self, ctx: &mut GameContext) {
        let cx = ctx.window_size.x / 2.0;
        let cy = ctx.window_size.y / 2.0;

        self.draw_rails(ctx);

        match &self.state {
            GameState::Serving if ctx.touch.is_shown() => {
                let named = |action| ctx.touch.label(action).unwrap_or_default();
                let lines = [
                    format!("{} to serve", named(GameAction::Action1)),
                    format!("{} as it lands to smash", named(GameAction::MoveUp)),
                ];
                serve_help(ctx, &lines);
            }
            GameState::Serving => {
                let players = ctx.players.for_match(self.mode == GameMode::SinglePlayer);
                let key = |player, action| players.prompt_label(player, action);
                let launch = |player| players.action_summary(player, GameAction::Action1).to_uppercase();
                let [first, second] = [PlayerId::P1, PlayerId::P2].map(|player| ctx.identities.label(player));
                let [p1_up, p2_up] = [PlayerId::P1, PlayerId::P2].map(|player| key(player, GameAction::MoveUp));
                let [p1_down, p2_down] = [PlayerId::P1, PlayerId::P2].map(|player| key(player, GameAction::MoveDown));
                let server = match (self.mode, self.serving_side) {
                    (GameMode::SinglePlayer, _) => {
                        format!("{} or {} to launch", launch(PlayerId::P1), key(PlayerId::P2, GameAction::Action1))
                    }
                    (_, PaddleSide::Bottom) => format!("{first} SERVES - {} to launch", launch(PlayerId::P1)),
                    (_, PaddleSide::Top) => format!("{second} SERVES - {} to launch", launch(PlayerId::P2)),
                };
                // The second line teaches the jaw: toward the field bites, away opens, and
                // a bite timed as Deion lands is the chomp shot.
                let bite = match self.mode {
                    GameMode::SinglePlayer => format!(
                        "{p1_up}/{p2_up} bite - {p1_down}/{p2_down} open - RIGHT-CLICK bite - bite as it lands to smash"
                    ),
                    GameMode::TwoPlayerCoop => format!(
                        "{first}: {p1_up} bite, {p1_down} open, RIGHT-CLICK bite - {second}: {p2_down} bite, {p2_up} open"
                    ),
                };
                // Between the wall and the bottom paddle: the food wall reaches 26 px above
                // the centre solo, and co-op's band 106 px below it.
                let slide = |player| format!("{}/{}", key(player, GameAction::MoveLeft), key(player, GameAction::MoveRight));
                let movement =
                    format!("{}, {}, stick, or mouse to move - ESC to pause", slide(PlayerId::P1), slide(PlayerId::P2));
                serve_help(ctx, &[server, bite, movement]);
            }
            GameState::GameOver { won } => {
                self.draw_game_over(ctx, *won, cx, cy);
            }
            _ => {}
        }

        if self.pause.is_active() {
            let style = self.menu_style();
            let labels = PauseMenuLabels { hint: crate::music::PAUSE_HINT, ..PauseMenuLabels::default() };
            self.pause.draw_labeled_with_settings(ctx, &style, &labels);
        }
    }

    fn draw_game_over(&self, ctx: &mut GameContext, won: bool, center_x: f32, center_y: f32) {
        let style = self.menu_style();
        let players = ctx.players.for_match(self.mode == GameMode::SinglePlayer);
        let fire = |player| players.prompt_label(player, GameAction::Action1);
        let again = match ctx.touch.label(GameAction::Action1) {
            Some(button) => format!("{button} to play again"),
            None => format!("{} or {} to play again", fire(PlayerId::P1), fire(PlayerId::P2)),
        };

        if !won {
            let panel = MenuPanel::new("GAME OVER", Vec2::new(center_x, center_y), 340.0, 2)
                .scaled(ctx.touch.menu_scale());
            let mut y = panel.begin(ctx.ui, &style);
            y = panel.line(ctx.ui, y, &format!("Final score: {}", self.score), &style);
            panel.line(ctx.ui, y, &again, &style);
            panel.hint(
                ctx.ui,
                ctx.touch.wording("ESC for Food Pyramid", "Menu for Food Pyramid"),
                &style,
            );
            return;
        }

        let view = ctx.game_ui_bounds();
        let margin_x = (view.width * 0.05).clamp(12.0, 48.0);
        let margin_y = (view.height * 0.06).clamp(12.0, 36.0);
        let panel_width = (view.width - margin_x * 2.0).clamp(260.0, 520.0);
        let panel_height = (view.height - margin_y * 2.0).clamp(210.0, 340.0);
        let panel = Rect::centered(view.center(), Vec2::new(panel_width, panel_height));
        let compact = panel.height < 260.0;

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
        ctx.ui.panel_styled(panel, panel_bg, panel_border, 2.0);

        let pad_x = if compact { 12.0 } else { 18.0 };
        let pad_y = if compact { 8.0 } else { 12.0 };
        let inner_width = (panel.width - pad_x * 2.0).max(120.0);
        let inner_left = panel.x + pad_x;

        let headline = self
            .maxwell_cameo
            .as_ref()
            .map_or("TIER CLEARED!", crate::cameo::MaxwellCameo::headline);
        let taunt = self
            .maxwell_cameo
            .as_ref()
            .map_or(crate::cameo::taunt_line_for(self.selected_level), crate::cameo::MaxwellCameo::taunt_line);
        let unlock_banner = self
            .maxwell_cameo
            .as_ref()
            .and_then(crate::cameo::MaxwellCameo::unlock_banner);
        let score_line = format!("Final score: {}", self.score);
        let hint_line = ctx.touch.wording("ESC for Food Pyramid", "Menu for Food Pyramid");

        let fit_line = |ui: &mut UIContext, text: &str, area: Rect, color: Color, preferred: f32| {
            let max_height = (area.height - 2.0).max(8.0);
            let target = preferred.min(max_height);
            let natural = ui.measure_text_styled(text, target).x;
            let size = (target * ((area.width - 8.0).max(8.0) / natural.max(1.0)).min(1.0)).max(7.0);
            ui.label_in_bounds_styled(text, area, TextAlign::Center, color, size, 0.0);
        };

        let title_height = if compact { 24.0 } else { 32.0 };
        let title_rect = Rect::new(inner_left, panel.y + pad_y, inner_width, title_height);
        fit_line(
            ctx.ui,
            headline,
            title_rect,
            Color::new(1.0, 0.92, 0.36, 1.0),
            if compact { 18.0 } else { 24.0 },
        );

        let line_count = if unlock_banner.is_some() { 5usize } else { 4usize };
        let line_gap = if compact { 2.0 } else { 4.0 };
        let line_height = if compact { 18.0 } else { 22.0 };
        let footer_block = line_count as f32 * line_height + (line_count.saturating_sub(1)) as f32 * line_gap;

        let sprite_top = title_rect.bottom() + if compact { 4.0 } else { 6.0 };
        let sprite_bottom = (panel.bottom() - pad_y - footer_block - if compact { 4.0 } else { 8.0 }).max(sprite_top + 28.0);
        let sprite_height = (sprite_bottom - sprite_top).min(if compact { 64.0 } else { 96.0 });
        let sprite_width = (sprite_height * 1.5).min(inner_width * 0.65);
        let sprite_rect = Rect::centered(
            Vec2::new(panel.center().x, (sprite_top + sprite_bottom) * 0.5),
            Vec2::new(sprite_width, sprite_height),
        );
        let maxwell_frame = self
            .maxwell_cameo
            .as_ref()
            .map_or(0, |cameo| cameo.frame_index(&self.sheets.dr_maxwell));
        ctx.ui.image_region(
            sprite_rect,
            self.sheets.dr_maxwell.texture.id,
            Color::WHITE,
            self.sheets.dr_maxwell.grid.uv_rect(maxwell_frame),
        );

        let mut cursor_y = sprite_bottom + if compact { 4.0 } else { 8.0 };
        let mut emit_row = |ui: &mut UIContext, text: &str, color: Color, preferred: f32| {
            let row = Rect::new(inner_left, cursor_y, inner_width, line_height);
            fit_line(ui, text, row, color, preferred);
            cursor_y += line_height + line_gap;
        };

        emit_row(
            ctx.ui,
            taunt,
            Color::new(1.0, 0.72, 0.68, 1.0),
            if compact { 12.0 } else { 14.0 },
        );
        if let Some(banner) = unlock_banner.as_deref() {
            emit_row(
                ctx.ui,
                banner,
                Color::new(0.48, 0.94, 0.62, 1.0),
                if compact { 13.0 } else { 15.0 },
            );
        }
        emit_row(ctx.ui, &score_line, Color::WHITE, if compact { 13.0 } else { 15.0 });
        emit_row(ctx.ui, &again, Color::new(0.88, 0.92, 1.0, 1.0), if compact { 12.0 } else { 14.0 });
        emit_row(ctx.ui, hint_line, Color::new(0.72, 0.75, 0.84, 1.0), if compact { 11.0 } else { 12.0 });
    }
}
