use engine_core::prelude::*;
use crate::achievements::DISPLAY_SECTIONS;
use crate::chaos_theme::theme_for;
use crate::menu::{achievements_panel, level_select_panel, title_label, TITLE_ITEMS};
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
        let style = self.menu_style();
        let roster = crate::levels::roster(self.mode);
        let panel = level_select_panel("SELECT LEVEL", ctx.window_size, self.mode, ctx.touch.menu_scale());
        let mut y = panel.begin(ctx.ui, &style);
        for (i, level) in roster.iter().enumerate() {
            // Each entry glows in its chaos mode's banner color.
            let c = theme_for(level.mode).banner_color;
            y = panel.item_colored(
                ctx.ui,
                y,
                &format!("{} - {}", level.title, level.mode.label()),
                c,
                i as u8 == selection,
                &style,
            );
        }
        panel.hint(
            ctx.ui,
            crate::levels::level_hint(self.mode, selection as usize),
            &style,
        );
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
                let [p1_up, p2_up] = [PlayerId::P1, PlayerId::P2].map(|player| key(player, GameAction::MoveUp));
                let [p1_down, p2_down] = [PlayerId::P1, PlayerId::P2].map(|player| key(player, GameAction::MoveDown));
                let server = match (self.mode, self.serving_side) {
                    (GameMode::SinglePlayer, _) => {
                        format!("{} or {} to launch", launch(PlayerId::P1), key(PlayerId::P2, GameAction::Action1))
                    }
                    (_, PaddleSide::Bottom) => format!("P1 SERVES - {} to launch", launch(PlayerId::P1)),
                    (_, PaddleSide::Top) => format!("P2 SERVES - {} to launch", launch(PlayerId::P2)),
                };
                // The second line teaches the jaw: toward the field bites, away opens, and
                // a bite timed as Deion lands is the chomp shot.
                let bite = match self.mode {
                    GameMode::SinglePlayer => format!(
                        "{p1_up}/{p2_up} bite - {p1_down}/{p2_down} open - RIGHT-CLICK bite - bite as it lands to smash"
                    ),
                    GameMode::TwoPlayerCoop => format!(
                        "P1: {p1_up} bite, {p1_down} open, RIGHT-CLICK bite - P2: {p2_down} bite, {p2_up} open"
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
                let msg = if *won { "BOARD CLEARED!" } else { "GAME OVER" };
                let style = self.menu_style();
                let panel = MenuPanel::new(msg, Vec2::new(cx, cy), 340.0, 2).scaled(ctx.touch.menu_scale());
                let mut y = panel.begin(ctx.ui, &style);
                y = panel.line(ctx.ui, y, &format!("Final score: {}", self.score), &style);
                let players = ctx.players.for_match(self.mode == GameMode::SinglePlayer);
                let fire = |player| players.prompt_label(player, GameAction::Action1);
                let again = match ctx.touch.label(GameAction::Action1) {
                    Some(button) => format!("{button} to play again"),
                    None => format!("{} or {} to play again", fire(PlayerId::P1), fire(PlayerId::P2)),
                };
                panel.line(ctx.ui, y, &again, &style);
                panel.hint(ctx.ui, ctx.touch.wording("ESC for title screen", "Menu for title screen"), &style);
            }
            _ => {}
        }

        if self.pause.is_active() {
            let style = self.menu_style();
            let labels = PauseMenuLabels { hint: crate::music::PAUSE_HINT, ..PauseMenuLabels::default() };
            self.pause.draw_labeled_with_settings(ctx, &style, &labels);
        }
    }
}
