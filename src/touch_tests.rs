//! The whole game with fingers alone, through the engine's real frame.

use engine_core::prelude::*;
use engine_core::test_support::{row_centre, GameHarness, PhoneScreen, TouchMatch};

use crate::menu::level_select_panel;
use crate::test_support::{harness, title_harness, FRAME};
use crate::types::*;

#[test]
fn players_and_settings_fit_and_both_open_from_the_touch_title() {
    use crate::menu::{title_index, TitleItem};

    for screen in [PhoneScreen::Portrait, PhoneScreen::Landscape] {
        let mut harness = title_harness();
        harness.use_phone(screen);
        harness.steps(3, FRAME);
        let [players, settings] = harness.context(|game, ctx| {
            let panel = title_layout(
                "",
                ctx.window_size,
                game.title_art.as_ref(),
                &crate::constants::TITLE_MENU,
                ctx.touch.menu_scale(),
            )
            .panel;
            let bounds = panel.panel_rect();
            assert!(bounds.left() >= 0. && bounds.right() <= ctx.window_size.x);
            assert!(bounds.top() >= 0. && bounds.bottom() <= ctx.window_size.y);
            [TitleItem::Players, TitleItem::Settings]
                .map(|item| row_centre(&panel, usize::from(title_index(item))))
        });
        harness.tap_window(players);
        harness.steps(3, FRAME);
        assert!(harness.game().wardrobe.as_ref().unwrap().is_open());
        harness.tap_control(GameAction::Menu);
        harness.steps(3, FRAME);
        assert!(!harness.game().wardrobe.as_ref().unwrap().is_open());
        harness.tap_window(settings);
        harness.steps(3, FRAME);
        assert!(harness.game().settings_menu.is_open());
    }
}

#[test]
fn touch_serve_instructions_fit_above_the_bottom_rail() {
    use engine_core::test_support::DrawCommand;

    for screen in [PhoneScreen::Portrait, PhoneScreen::Landscape] {
        for mode in [GameMode::SinglePlayer, GameMode::TwoPlayerCoop] {
            let mut run = harness(mode, 0);
            run.use_phone(screen);
            run.steps(3, FRAME);
            let view = run.context(|_, ctx| ctx.game_ui_bounds());
            let [launch, bite] = ["Launch to serve", "Bite as it lands to smash"].map(|label| {
                let text = run
                    .ui_commands()
                    .iter()
                    .find_map(|command| match command {
                        DrawCommand::Text { data, .. } if data.text == label => Some(data),
                        _ => None,
                    })
                    .unwrap_or_else(|| panic!("missing {label}"));
                assert!(text.height >= 16., "{label} is too small");
                let bounds = text.glyph_bounds().unwrap();
                assert!(bounds.left() >= view.left() && bounds.right() <= view.right());
                assert!(bounds.top() >= view.top() && bounds.bottom() <= view.bottom() - 16.);
                bounds
            });
            assert!(launch.bottom() <= bite.top());
        }
    }
}

#[test]
fn a_match_starts_steers_pauses_resumes_and_restarts_by_touch_alone() {
    let walk = TouchMatch::<BreakoutGame> {
        rows: vec![
            |game, ctx| row_centre(&title_layout("", ctx.window_size, game.title_art.as_ref(), &crate::constants::TITLE_MENU, ctx.touch.menu_scale()).panel, 0),
            |game, ctx| row_centre(&level_select_panel("", ctx.window_size, game.mode, ctx.touch.menu_scale()), 0),
        ],
        in_a_match: |game| matches!(game.state, GameState::Serving | GameState::Playing),
        pause: |game| &game.pause,
        mark: |game| game.score = 777,
        is_marked: |game| game.score == 777,
        steers: (GameAction::MoveLeft, |harness| harness.game().paddle_targets_x[0]),
    };
    GameHarness::play_a_match_by_touch(title_harness, &walk);
}

#[test]
fn the_buttons_launch_bite_and_open() {
    for screen in [PhoneScreen::Portrait, PhoneScreen::Landscape] {
        let mut harness = harness(GameMode::SinglePlayer, 0);
        harness.use_phone(screen);
        harness.step(FRAME, &[]);
        harness.tap_control(GameAction::Action1);
        assert_eq!(harness.game().state, GameState::Playing, "{screen:?}: Launch serves");

        // The launch opens the jaw itself, and reads no ask until it has.
        while harness.game().tongs[0].launch_opening {
            harness.step(FRAME, &[]);
        }
        for (button, jaw) in [(GameAction::MoveUp, Jaw::Closed), (GameAction::MoveDown, Jaw::Open)] {
            harness.tap_control(button);
            assert_eq!(harness.game().tongs[0].jaw, jaw, "{screen:?}: {button:?}");
        }
    }
}
