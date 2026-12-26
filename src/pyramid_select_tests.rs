//! Tests for the Food Pyramid level select screen: 2D navigation, gate refusal,
//! screen-reader selection text, and desktop/phone layout + glyph non-overlap.

use engine_core::prelude::*;
use engine_core::test_support::{DrawCommand, InputEvent, PhoneScreen};

use crate::levels::{TIER_BREAD_GRAINS, TIER_FRUITS, TIER_VEGGIES};
use crate::pyramid_select::{navigate_pyramid, selection_announcement, PyramidLayout};
use crate::test_support::{title_harness, FRAME};
use crate::types::{GameMode, GameState};

fn rects_overlap(first: Rect, second: Rect) -> bool {
    first.left() < second.right()
        && first.right() > second.left()
        && first.top() < second.bottom()
        && first.bottom() > second.top()
}

#[test]
fn navigate_pyramid_climbs_descends_and_remembers_branch_column() {
    let (selection, column) = navigate_pyramid(0, 0, true, false, false, false);
    assert_eq!((selection, column), (2, 0));
    let (selection, column) = navigate_pyramid(selection, column, true, false, false, false);
    assert_eq!((selection, column), (3, 0));
    let (selection, column) = navigate_pyramid(selection, column, true, false, false, false);
    assert_eq!((selection, column), (5, 0));
    let (selection, column) = navigate_pyramid(selection, column, true, false, false, false);
    assert_eq!((selection, column), (0, 0));

    let (selection, column) = navigate_pyramid(0, 0, false, false, false, true);
    assert_eq!((selection, column), (1, 1));
    let (selection, column) = navigate_pyramid(selection, column, true, false, false, false);
    assert_eq!((selection, column), (2, 1));
    let (selection, column) = navigate_pyramid(selection, column, true, false, false, false);
    assert_eq!((selection, column), (4, 1));
    let (selection, column) = navigate_pyramid(selection, column, true, false, false, false);
    assert_eq!((selection, column), (5, 1));

    let (selection, column) = navigate_pyramid(selection, column, false, true, false, false);
    assert_eq!((selection, column), (4, 1));
    let (selection, column) = navigate_pyramid(selection, column, false, true, false, false);
    assert_eq!((selection, column), (2, 1));
    let (selection, column) = navigate_pyramid(selection, column, false, true, false, false);
    assert_eq!((selection, column), (1, 1));
}

#[test]
fn locked_tier_cannot_launch_and_announces_lock_requirement() {
    let mut harness = title_harness();
    harness.game_mut().state = GameState::LevelSelect {
        selection: TIER_BREAD_GRAINS as u8,
    };
    harness.step(FRAME, &[InputEvent::KeyPressed(KeyCode::Enter)]);
    harness.step(FRAME, &[InputEvent::KeyReleased(KeyCode::Enter)]);
    assert_eq!(
        harness.game().state,
        GameState::LevelSelect {
            selection: TIER_BREAD_GRAINS as u8
        },
        "confirming a locked tier must not launch it"
    );
    assert!(harness.game().locked_feedback > 0.0);
    assert!(harness.draws_text("LOCKED - Clear Fruits & Veggies to unlock"));
    assert_eq!(
        selection_announcement(
            GameMode::SinglePlayer,
            &harness.game().progress,
            TIER_BREAD_GRAINS,
        ),
        "BREAD & GRAINS, Insane, Locked: Clear Fruits & Veggies to unlock"
    );

    harness.game_mut().progress.record_clear(TIER_FRUITS);
    harness.game_mut().progress.record_clear(TIER_VEGGIES);
    harness.step(FRAME, &[InputEvent::KeyPressed(KeyCode::Enter)]);
    harness.step(FRAME, &[InputEvent::KeyReleased(KeyCode::Enter)]);
    assert_eq!(harness.game().state, GameState::Serving);
    assert_eq!(harness.game().selected_level, TIER_BREAD_GRAINS);
    assert_eq!(harness.game().chaos_mode, ChaosMode::Insane);
}

#[test]
fn pyramid_cards_and_rendered_text_fit_without_overlap_on_desktop_and_phone() {
    let configs: [(Option<PhoneScreen>, &str); 3] = [
        (None, "desktop"),
        (Some(PhoneScreen::Portrait), "phone portrait"),
        (Some(PhoneScreen::Landscape), "phone landscape"),
    ];
    for (phone, label) in configs {
        let mut harness = title_harness();
        if let Some(screen) = phone {
            harness.use_phone(screen);
        }
        harness.game_mut().mode = GameMode::TwoPlayerCoop;
        harness.game_mut().state = GameState::LevelSelect {
            selection: TIER_BREAD_GRAINS as u8,
        };
        harness.steps(2, FRAME);

        let view = harness.context(|_, ctx| ctx.game_ui_bounds());
        let layout = PyramidLayout::compute(view);
        assert!(
            layout.panel.left() >= view.left() - 0.5
                && layout.panel.right() <= view.right() + 0.5
                && layout.panel.top() >= view.top() - 0.5
                && layout.panel.bottom() <= view.bottom() + 0.5,
            "{label}: panel stays inside view"
        );
        for first in 0..layout.cards.len() {
            for second in (first + 1)..layout.cards.len() {
                assert!(
                    !rects_overlap(layout.cards[first], layout.cards[second]),
                    "{label}: card {first} overlaps card {second}"
                );
            }
        }

        let touch_buttons = ["Menu", "Bite", "Open", "Launch"];
        let texts: Vec<(&str, Rect)> = harness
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
            texts
                .iter()
                .any(|(text, _)| *text == "LOCKED - Clear Fruits & Veggies to unlock"),
            "{label}: missing longest locked requirement"
        );
        for (text, bounds) in &texts {
            assert!(
                bounds.left() >= view.left() - 1.0
                    && bounds.right() <= view.right() + 1.0
                    && bounds.top() >= view.top() - 1.0
                    && bounds.bottom() <= view.bottom() + 1.0,
                "{label}: text {text:?} overflowed view {view:?}: {bounds:?}"
            );
        }
        for first in 0..texts.len() {
            for second in (first + 1)..texts.len() {
                assert!(
                    !rects_overlap(texts[first].1, texts[second].1),
                    "{label}: text {:?} overlaps {:?} ({:?} vs {:?})",
                    texts[first].0,
                    texts[second].0,
                    texts[first].1,
                    texts[second].1
                );
            }
        }
    }
}
