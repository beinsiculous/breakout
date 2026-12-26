//! The whole game with fingers alone, through the engine's real frame.

use engine_core::prelude::*;
use engine_core::test_support::{row_centre, GameHarness, PhoneScreen, TouchMatch};

use crate::pyramid_select::pyramid_card_center;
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
            |_game, ctx| pyramid_card_center(ctx.game_ui_bounds(), 0),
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

#[test]
fn portrait_phone_score_and_lives_stay_at_least_twelve_css_px_clear_of_the_playfield() {
    use engine_core::players::{Outfit, Roster, Seat};
    use engine_core::test_support::DrawCommand;

    for mode in [GameMode::SinglePlayer, GameMode::TwoPlayerCoop] {
        let mut run = harness(mode, 0);
        let mut roster = Roster::default();
        let mut draft = roster.players().clone();
        let pip = draft.create("Pip", Outfit::new("ice", Some("mustard"))).unwrap();
        let rue = draft.create("Rue", Outfit::new("candy", Some("berry"))).unwrap();
        draft.select(Seat::One, Some(pip)).unwrap();
        draft.select(Seat::Two, Some(rue)).unwrap();
        roster.apply(&draft).unwrap();
        run.context(|game, ctx| {
            game.wardrobe = Some(crate::grips::load_for_roster(ctx, &game.sheets.tong_left, roster));
        });
        run.use_phone(PhoneScreen::Portrait);
        run.steps(2, FRAME);
        let (scale, view) = run.context(|_, ctx| (ctx.touch.menu_scale(), ctx.game_ui_bounds()));
        for prefix in ["SCORE ", "LIVES "] {
            let label = run
                .ui_commands()
                .iter()
                .find_map(|command| match command {
                    DrawCommand::Text { data, .. } if data.text.starts_with(prefix) => Some(data),
                    _ => None,
                })
                .unwrap_or_else(|| panic!("missing {prefix} in {mode:?}"));
            assert!(
                label.height / scale >= 12.0,
                "{mode:?} {prefix} is {} CSS px",
                label.height / scale
            );
            let bounds = label.glyph_bounds().expect("HUD glyphs");
            assert!(bounds.left() >= view.left() && bounds.right() <= view.right());
            assert!(bounds.bottom() <= view.top() + 29.0, "rail stays above top paddle");
        }
        let p1_label = run.game().wardrobe.as_ref().unwrap().label(0).expect("P1 label");
        assert!(run.draws_text(&p1_label), "{mode:?} keeps P1 local name on portrait phone");
        if mode == GameMode::TwoPlayerCoop {
            let p2_label = run.game().wardrobe.as_ref().unwrap().label(1).expect("P2 label");
            assert!(run.draws_text(&p2_label), "co-op keeps P2 local name on portrait phone");
        }
    }
}

#[test]
fn victory_overlay_with_maxwell_cameo_and_unlock_banner_fits_without_overlap() {
    use engine_core::test_support::DrawCommand;

    let screens: [(Option<PhoneScreen>, &str); 3] = [
        (None, "desktop"),
        (Some(PhoneScreen::Portrait), "phone portrait"),
        (Some(PhoneScreen::Landscape), "phone landscape"),
    ];
    for (screen, label) in screens {
        let mut run = harness(GameMode::TwoPlayerCoop, crate::levels::TIER_BREAD_GRAINS);
        if let Some(phone) = screen {
            run.use_phone(phone);
        }
        run.game_mut().state = GameState::GameOver { won: true };
        run.game_mut().maxwell_cameo = Some(crate::cameo::MaxwellCameo::new(
            crate::levels::TIER_BREAD_GRAINS,
            vec![crate::levels::TIER_DAIRY, crate::levels::TIER_MEATS],
        ));
        run.steps(2, FRAME);

        let view = run.context(|_, ctx| ctx.game_ui_bounds());
        let touch_buttons = ["Menu", "Bite", "Open", "Launch"];
        let texts: Vec<(&str, Rect)> = run
            .ui_commands()
            .iter()
            .filter_map(|command| match command {
                DrawCommand::Text { data, .. }
                    if !touch_buttons.contains(&data.text.as_str()) =>
                {
                    data.glyph_bounds().map(|bounds| (data.text.as_str(), bounds))
                }
                _ => None,
            })
            .collect();
        assert!(
            texts.iter().any(|(text, _)| *text == "UNLOCKED: DAIRY & MEATS!"),
            "{label}: missing unlock banner"
        );
        for (text, bounds) in &texts {
            assert!(
                bounds.left() >= view.left() - 1.0
                    && bounds.right() <= view.right() + 1.0
                    && bounds.top() >= view.top() - 1.0
                    && bounds.bottom() <= view.bottom() + 1.0,
                "{label}: text {text:?} overflowed {view:?}: {bounds:?}"
            );
        }
        for first in 0..texts.len() {
            for second in (first + 1)..texts.len() {
                let first_rect = texts[first].1;
                let second_rect = texts[second].1;
                let overlaps = first_rect.left() < second_rect.right()
                    && first_rect.right() > second_rect.left()
                    && first_rect.top() < second_rect.bottom()
                    && first_rect.bottom() > second_rect.top();
                assert!(
                    !overlaps,
                    "{label}: text {:?} overlaps {:?} ({:?} vs {:?})",
                    texts[first].0,
                    texts[second].0,
                    first_rect,
                    second_rect
                );
            }
        }
    }
}
