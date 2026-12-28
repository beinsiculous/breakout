//! The rotated grip is a separate sprite. A costume change must leave
//! its paddle, the serving ball and all candy timers intact.
use super::*;
use engine_core::{
    players::{Outfit, Seat},
    test_support::{zap_and_boo, DrawCommand, GameHarness, SavedPlayers},
};
use KeyCode::*;
type Match = GameHarness<BreakoutGame>;

fn tong(run: &Match, side: PaddleSide) -> EntityId {
    [run.game().tong, run.game().tong_top][side.index()].unwrap()
}
fn texture(run: &Match, actor: EntityId) -> u32 {
    run.world().get::<Sprite>(actor).unwrap().texture_handle
}
/// From a match, pause and give a tong a bow.
fn change(run: &mut Match, side: PaddleSide, bow: &str) {
    for key in [Escape, ArrowDown, Enter] {
        run.tap(key);
    }
    assert!(run.game().wardrobe.as_ref().unwrap().is_open());
    let seat = (run.game().mode == GameMode::TwoPlayerCoop).then_some([Seat::One, Seat::Two][side.index()]);
    run.dress_on_player_screen(seat, &[["Gear", bow]]);
    assert!(run.game().pause.is_active());
}

#[test]
fn both_grips_survive_a_real_power_up_and_their_separate_playfield_rebuilds() {
    let mut run = harness(GameMode::TwoPlayerCoop, 0);
    run.context(|game, ctx| {
        game.spawn_pickup(
            ctx.world,
            PickupKind::Wrecking,
            Vec2::new(0., PADDLE_Y + 60.),
        )
    });
    for _ in 0..60 {
        run.step(FRAME, &[]);
        if run.game().wrecking_active() {
            break;
        }
    }
    let ball = run.game().ball.unwrap();
    let fresh = texture(&run, tong(&run, PaddleSide::Bottom));
    let ice = texture(&run, ball);
    assert_eq!(ice, run.game().sheets.ball_ice.texture.id);
    launch(&mut run);
    let mut dressed = [0; 2];
    for (side, bow) in [
        (PaddleSide::Bottom, "Mustard bow"),
        (PaddleSide::Top, "Berry bow"),
    ] {
        let hand = tong(&run, side);
        let body = paddle_of(&run, side);
        let state = |run: &Match| {
            let world = run.world();
            let frame = world.get::<SpriteAnimation>(hand).unwrap();
            (
                (
                    position_of(world, body),
                    world.get::<Transform2D>(body).unwrap().rotation,
                    world.get::<Collider>(body).unwrap().shape.clone(),
                ),
                (
                    position_of(world, hand),
                    world.get::<Transform2D>(hand).unwrap().rotation,
                    world.get::<Sprite>(hand).unwrap().tex_region,
                ),
                (
                    frame.current_clip.clone(),
                    frame.current_frame,
                    frame.time_accumulator,
                ),
                run.game().tongs,
                run.game().paddle_targets_x,
                (
                    position_of(world, ball),
                    run.game().physics.get_body_velocity(ball),
                    texture(run, ball),
                ),
                run.game().wrecking.remaining(),
                run.game().serving_side,
                run.game().score,
                run.game().lives,
            )
        };
        let before = state(&run);
        assert!(before.2 .0.as_deref().unwrap().starts_with(TONG_OPENING));
        change(&mut run, side, bow);
        assert_eq!(state(&run), before);
        let tied = texture(&run, hand);
        assert_ne!(tied, fresh);
        dressed[side.index()] = tied;
        run.tap(Escape);
    }
    assert_ne!(dressed[0], dressed[1]);
    start_match(&mut run, GameMode::SinglePlayer, 0);
    run.step(FRAME, &[]);
    assert!(run.game().tong_top.is_none());
    let lower = tong(&run, PaddleSide::Bottom);
    assert_eq!(texture(&run, lower), dressed[0]);
    start_match(&mut run, GameMode::TwoPlayerCoop, 0);
    run.step(FRAME, &[]);
    assert_ne!(tong(&run, PaddleSide::Bottom), lower);
    assert_eq!(
        [PaddleSide::Bottom, PaddleSide::Top].map(|side| texture(&run, tong(&run, side))),
        dressed
    );
    change(&mut run, PaddleSide::Bottom, "None");
    assert_eq!(texture(&run, tong(&run, PaddleSide::Bottom)), fresh);
    assert_eq!(texture(&run, tong(&run, PaddleSide::Top)), dressed[1]);
}

#[test]
fn a_top_loss_keeps_the_scowl_and_the_glued_serve_while_dressing() {
    let mut run = harness(GameMode::TwoPlayerCoop, 0);
    launch(&mut run);
    let ball = run.game().ball.unwrap();
    run.context(|game, _| {
        game.physics
            .reset_body(ball, Vec2::new(0., PADDLE_TOP_Y + 40.));
        game.physics
            .set_velocity(ball, Vec2::new(0., BALL_SPEED), 0.);
    });
    step_until_a_life_is_lost(&mut run);
    let hand = tong(&run, PaddleSide::Top);
    let before = texture(&run, hand);
    let scowl = state_of(run.world(), hand);
    assert!(scowl.starts_with(TONG_SCORED_ON));
    let fresh = run.game().ball.unwrap();
    let position = position_of(run.world(), fresh);
    let lives = run.game().lives;
    change(&mut run, PaddleSide::Top, "Mustard bow");
    assert_ne!(texture(&run, hand), before);
    assert_eq!(state_of(run.world(), hand), scowl);
    assert_eq!(run.game().serving_side, PaddleSide::Top);
    assert_eq!(position_of(run.world(), fresh), position);
    assert_eq!(run.game().lives, lives);
    run.tap(Escape);
    run.steps(66, FRAME);
    assert!(state_of(run.world(), hand).starts_with(TONG_CLOSED));
    run.tap(Enter);
    assert_eq!(run.game().state, GameState::Playing);
}

#[test]
fn serving_hints_and_combo_fit_above_the_lower_players_name() {
    for (width, height) in [(480, 360), (640, 480), (800, 600), (1024, 768)] {
        let base = concat!(env!("CARGO_MANIFEST_DIR"), "/assets");
        let mut run = Match::new(
            BreakoutGame::default(),
            crate::game_config(base).with_size(width, height),
        );
        run.step(FRAME, &[]);
        start_match(&mut run, GameMode::TwoPlayerCoop, crate::levels::TIER_DAIRY);
        run.game_mut().combo = 3;
        run.game_mut().wrecking.start(WRECKING_DURATION);
        run.step(FRAME, &[]);
        let bottom = (height as f32 + WIN_H.min(height as f32)) * 0.5;
        for label in ["SERVES", "bite", "pause", "COMBO", "WRECKING", "RIDICULOUS"] {
            let bounds = run
                .ui_commands()
                .iter()
                .find_map(|command| match command {
                    DrawCommand::Text { data, .. } if data.text.contains(label) => {
                        data.glyph_bounds()
                    }
                    _ => None,
                })
                .unwrap_or_else(|| panic!("missing {label}"));
            if ["SERVES", "bite", "pause"].contains(&label) {
                assert!(bounds.bottom() <= bottom - 16., "{label} {bounds:?}");
            } else {
                assert!(
                    bounds.top() >= bottom - 16. && bounds.bottom() <= bottom,
                    "{label} {bounds:?}"
                );
            }
            assert!(bounds.left() >= 0. && bounds.right() <= width as f32);
        }
    }
}

#[test]
fn the_first_match_uses_distinct_guest_grips_or_their_saved_bows() {
    use crate::constants::{CANDY_BERRY, ICE_MUSTARD, TONG_LEFT, TONG_RIGHT};
    use engine_core::players::Roster;
    for saved in [false, true] {
        let mut run = title_harness();
        let expected = if saved {
            let mut roster = Roster::default();
            let mut draft = roster.players().clone();
            let pip = draft
                .create("Pip", Outfit::new("ice", Some("mustard")))
                .unwrap();
            let rue = draft
                .create("Rue", Outfit::new("candy", Some("berry")))
                .unwrap();
            draft.select(Seat::One, Some(pip)).unwrap();
            draft.select(Seat::Two, Some(rue)).unwrap();
            roster.apply(&draft).unwrap();
            run.context(|game, ctx| {
                game.wardrobe = Some(crate::grips::load_for_roster(
                    ctx,
                    &game.sheets.tong_left,
                    roster,
                ));
            });
            [ICE_MUSTARD, CANDY_BERRY]
        } else {
            [TONG_LEFT.path, TONG_RIGHT.path]
        };
        for key in [ArrowDown, Enter, Enter] {
            run.tap(key);
        }
        let textures =
            [PaddleSide::Bottom, PaddleSide::Top].map(|side| texture(&run, tong(&run, side)));
        run.context(|_, ctx| {
            assert_eq!(
                textures.map(|handle| ctx.assets.texture_path(handle)),
                expected.map(Some)
            );
        });
    }
}

#[test]
fn the_body_of_either_loss_splash_clears_the_score_rail() {
    for direction in [-1., 1.] {
        let mut run = harness(GameMode::TwoPlayerCoop, 0);
        launch(&mut run);
        let ball = run.game().ball.unwrap();
        run.context(|game, _| {
            game.physics
                .reset_body(ball, Vec2::new(0., direction * (PADDLE_Y.abs() + 40.)));
            game.physics
                .set_velocity(ball, Vec2::new(0., direction * BALL_SPEED), 0.);
        });
        step_until_a_life_is_lost(&mut run);
        let world = run.world();
        let splashes = named(world, "Splash");
        assert_eq!(splashes.len(), 1);
        let center = position_of(world, splashes[0]).y * direction;
        assert_eq!(WIN_H * 0.5 - RAIL_HEIGHT - center - BALL_RADIUS, 2.);
    }
}

fn with_players(run: &mut Match, roster: engine_core::players::Roster) {
    run.context(|game, ctx| game.wardrobe = Some(crate::grips::load_for_roster(ctx, &game.sheets.tong_left, roster)));
}

#[test]
fn a_first_match_waits_for_the_creator_and_saved_players_just_load() {
    let saved = SavedPlayers::new("food-pyramid");
    let launch = || {
        let mut run = title_harness();
        with_players(&mut run, saved.roster());
        for key in [ArrowDown, Enter, Enter] {
            run.tap(key);
        }
        run
    };
    let mut run = launch();
    assert!(run.player_screen_is_open());
    assert!(matches!(run.game().state, GameState::LevelSelect { .. }));
    run.tap(Escape);
    assert!(matches!(run.game().state, GameState::LevelSelect { .. }), "leaving starts nothing");
    run.tap(Enter);
    assert!(run.press_through_the_creator() > 2);
    assert_eq!(run.game().state, GameState::Serving);
    assert_eq!(launch().game().state, GameState::Serving);
}

#[test]
fn players_go_by_their_codes_and_colors_on_every_screen() {
    let mut run = title_harness();
    with_players(&mut run, zap_and_boo([Outfit::new("ice", None), Outfit::new("candy", None)]));
    run.step(FRAME, &[]);
    assert_eq!(run.texts_naming_a_seat(), [""; 0]);
    for side in [PaddleSide::Bottom, PaddleSide::Top] {
        start_match(&mut run, GameMode::TwoPlayerCoop, 0);
        run.game_mut().serving_side = side;
        run.step(FRAME, &[]);
        assert!(run.draws_text("ZAP") && run.draws_text("BOO"));
        let server = ["ZAP SERVES", "BOO SERVES"][side.index()];
        assert!(run.ui_commands().iter().any(|command| matches!(command, DrawCommand::Text { data, .. } if data.text.starts_with(server))), "{server}");
        assert_eq!(run.texts_naming_a_seat(), [""; 0]);
    }
    assert_eq!(run.context(|_, ctx| ctx.identities.color(PlayerId::P1).id()), "pink");
    let bottom = texture(&run, tong(&run, PaddleSide::Bottom));
    run.context(|_, ctx| assert_eq!(ctx.assets.texture_path(bottom), Some(crate::constants::TONG_RIGHT.path)));
}

#[test]
fn every_listed_tong_can_be_worn() {
    let listing = BreakoutGame::default().list_wardrobe();
    assert_eq!(listing.looks.len(), 2);
    let mut run = title_harness();
    run.context(|game, ctx| game.open_players(ctx, engine_core::players_menu::Entry::Title));
    run.step(FRAME, &[]);
    run.choose_on_player_screen("Continue");
    for look in &listing.looks {
        for name in ["Look", look.choice.label, "Gear"].into_iter().chain(look.gear.iter().map(|(gear, _)| gear.label)) {
            run.choose_on_player_screen(name);
        }
    }
}

#[test]
fn the_wardrobe_the_site_reads_can_be_written() {
    let folder = std::env::temp_dir().join(format!("breakout-wardrobe-{}", std::process::id()));
    let written = BreakoutGame::default().list_wardrobe().write(&folder.join("wardrobe.json"), &crate::test_support::asset_base(), &Strings::default());
    std::fs::remove_dir_all(&folder).ok();
    written.expect("every listed sheet and clip");
}
