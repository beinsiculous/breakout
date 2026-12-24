//! The whole game with fingers alone, through the engine's real frame.

use engine_core::prelude::*;
use engine_core::test_support::{row_centre, GameHarness, PhoneScreen, TouchMatch};

use crate::menu::level_select_panel;
use crate::test_support::{harness, title_harness, FRAME};
use crate::types::*;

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
