//! The match driven through the engine's harness: the real frame, the real physics and
//! the synced art, with no window. The loss sensor is real physics here, so a lost ball
//! is a ball sent past the paddle and stepped until the sensor fires.

use engine_core::prelude::*;
use engine_core::test_support::InputEvent;

use crate::chaos_theme::theme_for;
use crate::constants::*;
use crate::spawning::backdrop_color;
use crate::test_support::*;
use crate::types::*;

/// How far a position read back through physics may sit from the one it was set to: a
/// body's round trip through the physics world costs a few ulps.
const POSITION_TOLERANCE: f32 = 0.001;

/// Step until the life count drops, and say how many frames that took.
fn step_until_a_life_is_lost(harness: &mut engine_core::test_support::GameHarness<BreakoutGame>) -> usize {
    let lives = harness.game().lives;
    for frame in 1..=120 {
        harness.step(FRAME, &[]);
        if harness.game().lives < lives {
            return frame;
        }
    }
    panic!("no life was lost in two seconds");
}

#[test]
fn a_tong_lies_on_its_unturned_paddle_after_every_step_and_faces_the_way_it_moves() {
    let mut harness = harness(GameMode::SinglePlayer, 0);
    let (paddle, tong) = (harness.game().paddle.expect("paddle"), harness.game().tong.expect("tong"));

    harness.step(FRAME, &[InputEvent::KeyPressed(KeyCode::ArrowRight)]);
    for _ in 0..20 {
        harness.step(FRAME, &[]);
        let world = harness.world();
        assert_eq!(position_of(world, tong), position_of(world, paddle), "the tong rides its paddle");
        assert_eq!(world.get::<Transform2D>(paddle).expect("body").rotation, 0.0, "the body never turns");
        assert_eq!(world.get::<Transform2D>(tong).expect("art").rotation, TONG_ROTATION);
    }
    assert!(position_of(harness.world(), paddle).x > 0.0, "the paddle moved right");
    assert_eq!(state_of(harness.world(), tong), tong_state(TONG_CLOSED, Facing::Down), "mouth leads right");

    harness.step(FRAME, &[InputEvent::KeyReleased(KeyCode::ArrowRight)]);
    harness.steps(5, FRAME);
    assert_eq!(state_of(harness.world(), tong), tong_state(TONG_CLOSED, Facing::Down), "a stop keeps it");

    harness.step(FRAME, &[InputEvent::KeyPressed(KeyCode::ArrowLeft)]);
    harness.steps(3, FRAME);
    assert_eq!(state_of(harness.world(), tong), tong_state(TONG_CLOSED, Facing::Up), "mouth leads left");
}

#[test]
fn losing_one_ball_of_two_plays_no_scowl_and_losing_the_last_does() {
    let mut harness = harness(GameMode::SinglePlayer, 0);
    launch(&mut harness);
    let tong = harness.game().tong.expect("tong");
    let first = harness.game().ball.expect("ball");
    // A second ball resting mid-field, where nothing reaches it.
    let second = harness.context(|game, ctx| {
        let extra = game.spawn_ball(ctx.world, "Deion (extra)", Vec2::new(200.0, 0.0));
        game.extra_balls.push(extra);
        extra
    });

    send_past_the_bottom(&mut harness, first);
    harness.steps(30, FRAME);
    assert_eq!(harness.game().ball, Some(second), "the other ball plays on");
    assert_eq!(harness.game().lives, STARTING_LIVES);
    assert!(!state_of(harness.world(), tong).starts_with(TONG_SCORED_ON), "no scowl while a ball is in flight");

    send_past_the_bottom(&mut harness, second);
    step_until_a_life_is_lost(&mut harness);
    assert!(
        state_of(harness.world(), tong).starts_with(TONG_SCORED_ON),
        "the last ball lost makes the tong scowl, got {}",
        state_of(harness.world(), tong)
    );
    harness.steps(60, FRAME);
    assert!(state_of(harness.world(), tong).starts_with(TONG_CLOSED), "and the scowl ends at rest");
}

#[test]
fn a_lost_ball_splashes_once_at_the_windows_edge_from_the_sheet_it_wore() {
    for frozen in [false, true] {
        let mut harness = harness(GameMode::SinglePlayer, 0);
        launch(&mut harness);
        if frozen {
            harness.context(|game, ctx| {
                game.wrecking.start(WRECKING_DURATION);
                game.apply_ball_visuals(ctx.world);
            });
        }
        let ball = harness.game().ball.expect("ball");
        send_past_the_bottom(&mut harness, ball);
        step_until_a_life_is_lost(&mut harness);

        let world = harness.world();
        let splashes = named(world, "Splash");
        assert_eq!(splashes.len(), 1, "exactly one splash");
        let position = position_of(world, splashes[0]);
        assert_eq!(position.y, -(WIN_H / 2.0 - SPLASH_EDGE_INSET), "at the edge it was lost past");
        assert!(position.x.abs() < WIN_W / 2.0, "inside the window");
        let (spec, depth) = if frozen { (&BALL_ICE, BALL_ICE_DEPTH) } else { (&BALL_WATER, BALL_WATER_DEPTH) };
        let animation = world.get::<SpriteAnimation>(splashes[0]).expect("the splash animates");
        assert_eq!(animation.sheet.as_deref(), Some(spec.path), "frozen: {frozen}");
        assert_eq!(animation.current_clip.as_deref(), Some(BALL_HURT));
        assert_eq!(world.get::<Sprite>(splashes[0]).expect("sprite").depth, depth, "at the ball's depth");

        harness.steps(60, FRAME);
        assert!(named(harness.world(), "Splash").is_empty(), "and it ends itself");
    }
}

#[test]
fn a_restart_and_a_quit_leave_no_one_shot_and_no_candy() {
    let leftovers = |harness: &mut engine_core::test_support::GameHarness<BreakoutGame>| {
        launch(harness);
        let ball = harness.game().ball.expect("ball");
        send_past_the_bottom(harness, ball);
        step_until_a_life_is_lost(harness);
        harness.context(|game, ctx| game.spawn_pickup(ctx.world, PickupKind::Multiball, Vec2::new(0.0, 200.0)));
        harness.step(FRAME, &[]);
        assert_eq!(named(harness.world(), "Splash").len(), 1);
        assert_eq!(named(harness.world(), "Candy (Multiball)").len(), 1);
    };
    let assert_clean = |harness: &engine_core::test_support::GameHarness<BreakoutGame>, after: &str| {
        assert!(named(harness.world(), "Splash").is_empty(), "a splash outlived the {after}");
        assert!(named(harness.world(), "Candy (Multiball)").is_empty(), "a candy outlived the {after}");
        assert!(harness.game().transient_visuals.is_empty() && harness.game().pickups.is_empty());
    };

    let mut harness = harness(GameMode::SinglePlayer, 0);
    leftovers(&mut harness);
    harness.context(|game, ctx| game.start_game(ctx));
    assert_clean(&harness, "restart");

    leftovers(&mut harness);
    harness.context(|game, ctx| game.reset_to_title(ctx.world));
    assert_clean(&harness, "quit");
}

#[test]
fn wrecking_freezes_deion_and_its_end_thaws_him_where_he_stands() {
    // Serving: the ball rests glued to the paddle, so any movement would be the swap's.
    let mut harness = harness(GameMode::SinglePlayer, 0);
    let ball = harness.game().ball.expect("ball");
    let resting = position_of(harness.world(), ball);
    let offset = harness.world().get::<Sprite>(ball).expect("sprite").offset;

    harness.context(|game, ctx| {
        game.spawn_pickup(ctx.world, PickupKind::Wrecking, Vec2::new(0.0, PADDLE_Y + 60.0));
    });
    for _ in 0..60 {
        harness.step(FRAME, &[]);
        if harness.game().pickups.is_empty() {
            break;
        }
    }
    assert!(harness.game().wrecking_active(), "the wrecking candy was caught");
    let world = harness.world();
    assert_eq!(world.get::<SpriteAnimation>(ball).expect("anim").sheet.as_deref(), Some(BALL_ICE.path));
    assert_eq!(world.get::<Sprite>(ball).expect("sprite").texture_handle, harness.game().sheets.ball_ice.texture.id);
    assert_eq!(world.get::<Sprite>(ball).expect("sprite").color, Vec4::ONE, "a sheet, never a tint");
    assert!(position_of(world, ball).distance(resting) < POSITION_TOLERANCE, "the freeze moves nothing");
    assert_eq!(world.get::<Sprite>(ball).expect("sprite").offset, offset);

    harness.context(|game, _| game.wrecking.start(FRAME / 2.0));
    harness.steps(2, FRAME);
    let world = harness.world();
    assert_eq!(world.get::<SpriteAnimation>(ball).expect("anim").sheet.as_deref(), Some(BALL_WATER.path));
    assert_eq!(world.get::<Sprite>(ball).expect("sprite").depth, BALL_WATER_DEPTH);
    assert!(position_of(world, ball).distance(resting) < POSITION_TOLERANCE, "the thaw moves nothing");
}

#[test]
fn a_caught_candy_unwraps_where_it_was_caught_not_where_the_paddle_is() {
    let mut harness = harness(GameMode::SinglePlayer, 0);
    harness.context(|game, ctx| {
        game.spawn_pickup(ctx.world, PickupKind::Multiball, Vec2::new(30.0, PADDLE_Y + 60.0));
    });
    let mut falling_at = Vec2::ZERO;
    for _ in 0..60 {
        if let Some(candy) = harness.game().pickups.entities().next() {
            falling_at = position_of(harness.world(), candy);
        }
        harness.step(FRAME, &[]);
        if harness.game().pickups.is_empty() {
            break;
        }
    }
    let collects = named(harness.world(), "Candy Collect");
    assert_eq!(collects.len(), 1, "one collect for one catch");
    let position = position_of(harness.world(), collects[0]);
    assert!((position.x - 30.0).abs() < POSITION_TOLERANCE, "at the candy's x, not the paddle's 0: {position:?}");
    assert!((position.y - falling_at.y).abs() <= PICKUP_FALL_SPEED * FRAME + 0.01, "where it was falling");
    assert_eq!(state_of(harness.world(), collects[0]), CANDY_COLLECT);
    assert_eq!(harness.world().get::<Sprite>(collects[0]).expect("sprite").depth, CANDY_MULTIBALL_DEPTH);
}

#[test]
fn starting_a_match_gives_the_backdrop_the_chosen_modes_colour() {
    let mut harness = title_harness();
    let backdrop = harness.game().backdrop.expect("init spawns the backdrop");
    let born_with = harness.world().get::<GridBackdrop>(backdrop).expect("grid").color;

    start_match(&mut harness, GameMode::SinglePlayer, crate::levels::TIER_BREAD_GRAINS);
    let grid = harness.world().get::<GridBackdrop>(backdrop).expect("grid");
    assert_eq!(grid.color, backdrop_color(&theme_for(ChaosMode::Insane)), "Bread & Grains lattice");
    assert_ne!(grid.color, born_with, "and not the boot mode's colour");
}

#[test]
fn a_restart_and_a_quit_rest_both_tongs_closed() {
    let scowl_both = |harness: &mut engine_core::test_support::GameHarness<BreakoutGame>| {
        harness.context(|game, ctx| {
            for tong in [game.tong, game.tong_top].into_iter().flatten() {
                let facing = Facing::split(ctx.world.get::<ClipStateMachine>(tong).expect("m").state())
                    .expect("a tong state")
                    .1;
                set_clip_state(ctx.world, tong, &tong_state(TONG_SCORED_ON, facing));
            }
        });
    };
    let assert_rested = |harness: &engine_core::test_support::GameHarness<BreakoutGame>| {
        let game = harness.game();
        for (tong, side) in [(game.tong, PaddleSide::Bottom), (game.tong_top, PaddleSide::Top)] {
            let tong = tong.expect("co-op has both tongs");
            assert_eq!(
                state_of(harness.world(), tong),
                tong_state(TONG_CLOSED, game.tongs[side.index()].facing)
            );
        }
    };

    let mut harness = harness(GameMode::TwoPlayerCoop, 0);
    scowl_both(&mut harness);
    harness.context(|game, ctx| game.start_game(ctx));
    assert_rested(&harness);

    scowl_both(&mut harness);
    harness.context(|game, ctx| game.reset_to_title(ctx.world));
    assert_rested(&harness);
}

#[test]
fn every_shipped_level_spawns_its_bricks_on_the_loaded_food_sheets() {
    // The scene loader resolves each brick's texture through the asset base: the handle
    // it gets must be the one `init` loaded, or a sheet's bricks would draw as two
    // batches.
    for mode in [GameMode::SinglePlayer, GameMode::TwoPlayerCoop] {
        for level in 0..crate::levels::roster(mode).len() {
            let harness = harness(mode, level);
            let game = harness.game();
            let world = harness.world();
            let bricks = match_bricks(world);
            assert!(!bricks.is_empty());
            for entity in bricks {
                let brick = world.get::<BrickState>(entity).unwrap();
                let food = world.get::<MatchBrick>(entity).unwrap().food;
                let sprite = world.get::<Sprite>(entity).expect("sprite");
                assert_eq!(sprite.texture_handle, game.sheets.food(food).texture.id);
                let clip = world.get::<SpriteAnimation>(entity).and_then(|a| a.current_clip.as_deref());
                let wanted = if brick.hits_left > 1 { BRICK_ARMORED } else { BRICK_INTACT };
                assert_eq!(clip, Some(wanted), "{mode:?} level {level}");
            }
        }
    }
}

#[test]
fn every_shipped_levels_bricks_load_drawn_at_their_cell_and_collide_on_it() {
    // A brick's override names only its position, so its scale is the prefab's: lost,
    // the sprite would draw at scale 1 (80 x 80) over a 64 x 32 collider.
    let cell_scale = Vec2::new(BRICK_CELL.x / RENDER_UNIT, BRICK_CELL.y / RENDER_UNIT);
    for mode in [GameMode::SinglePlayer, GameMode::TwoPlayerCoop] {
        for level in 0..crate::levels::roster(mode).len() {
            let harness = harness(mode, level);
            let world = harness.world();
            for entity in match_bricks(world) {
                let scale = world.get::<Transform2D>(entity).expect("transform").scale;
                assert_eq!(scale, cell_scale, "{mode:?} level {level}: the prefab's (0.8, 0.4)");
                let shape = world.get::<Collider>(entity).map(|collider| collider.shape.clone());
                assert_eq!(
                    shape,
                    Some(ColliderShape::Box { half_extents: scale * RENDER_UNIT / 2.0 }),
                    "{mode:?} level {level}: the collider is what the sprite draws"
                );
            }
        }
    }
}

#[test]
fn a_fresh_serve_is_drawn_on_the_serving_paddle_the_frame_it_spawns() {
    // After a loss past the top in co-op, the top tong serves: the fresh ball's first
    // rendered frame must already sit on it, not at the bottom paddle it used to spawn on.
    let mut harness = harness(GameMode::TwoPlayerCoop, 0);
    launch(&mut harness);
    let ball = harness.game().ball.expect("ball");
    harness.context(|game, _| {
        game.physics.reset_body(ball, Vec2::new(0.0, PADDLE_TOP_Y + 40.0));
        game.physics.set_velocity(ball, Vec2::new(0.0, BALL_SPEED), 0.0);
    });
    step_until_a_life_is_lost(&mut harness);

    let game = harness.game();
    assert_eq!(game.serving_side, PaddleSide::Top);
    let fresh = game.ball.expect("a fresh ball is served");
    let top_paddle_x = position_of(harness.world(), game.paddle_top.expect("co-op top paddle")).x;
    assert_eq!(
        position_of(harness.world(), fresh),
        Vec2::new(top_paddle_x, PADDLE_TOP_Y - SERVE_OFFSET_Y),
        "drawn on the top tong in the frame it was spawned"
    );
}

#[test]
fn two_candies_caught_in_one_frame_each_unwrap_their_own_kind_where_they_were() {
    // The unwraps are paired to their candies by the order `Pickups::collect` reports
    // catches in; two kinds caught in the same frame are the case that order decides.
    let mut harness = harness(GameMode::SinglePlayer, 0);
    harness.context(|game, ctx| {
        game.spawn_pickup(ctx.world, PickupKind::Wrecking, Vec2::new(-20.0, PADDLE_Y + 60.0));
        game.spawn_pickup(ctx.world, PickupKind::Multiball, Vec2::new(20.0, PADDLE_Y + 60.0));
    });
    for _ in 0..60 {
        harness.step(FRAME, &[]);
        if harness.game().pickups.is_empty() {
            break;
        }
    }
    let collects = named(harness.world(), "Candy Collect");
    assert_eq!(collects.len(), 2, "both candies caught");
    for collect in collects {
        let world = harness.world();
        let sheet = world.get::<SpriteAnimation>(collect).and_then(|a| a.sheet.clone());
        let x = position_of(world, collect).x;
        let wanted = if x < 0.0 { CANDY_WRECKING.path } else { CANDY_MULTIBALL.path };
        assert_eq!(sheet.as_deref(), Some(wanted), "the unwrap at x {x} plays its own candy's sheet");
        assert!((x.abs() - 20.0).abs() < POSITION_TOLERANCE, "where its candy was: {x}");
    }
}


#[test]
fn restarting_replaces_match_bricks_but_stop_restores_the_open_editor_brick() {
    let mut harness = title_harness();
    let authored = harness.context(|_, ctx| {
        ctx.world.spawn()
            .with(Transform2D::new(Vec2::new(0.0, 130.0)))
            .with(BrickState { value: 310, hits_left: 3, drop: Some(PickupKind::Insiculous) })
            .with(Sprite::new(0))
            .with(RigidBody::new_static())
            .with(Collider::box_collider(BRICK_CELL.x, BRICK_CELL.y))
            .id()
    });
    let editor_snapshot = editor::world_snapshot::WorldSnapshot::capture(harness.world());
    start_match(&mut harness, GameMode::SinglePlayer, 0);
    let first_match = match_bricks(harness.world());
    assert_eq!(first_match.len(), BRICK_ROWS * BRICK_COLS);
    assert_eq!(harness.world().get::<Collider>(authored).unwrap().collision_groups, 0);
    assert!(!harness.world().get::<Sprite>(authored).unwrap().visible);

    start_match(&mut harness, GameMode::TwoPlayerCoop, 0);
    assert_eq!(match_bricks(harness.world()).len(), BRICK_ROWS * BRICK_COLS);
    for brick in first_match {
        assert!(harness.world().get::<BrickState>(brick).is_none());
    }
    assert_eq!(harness.world().get::<BrickState>(authored).unwrap().value, 310);

    harness.context(|_, ctx| editor_snapshot.restore(ctx.world));
    assert!(match_bricks(harness.world()).is_empty());
    assert_eq!(harness.world().get::<Collider>(authored).unwrap().collision_groups, u32::MAX);
    assert!(harness.world().get::<Sprite>(authored).unwrap().visible);
    assert_eq!(harness.world().get::<BrickState>(authored).unwrap().hits_left, 3);
}

#[test]
fn coop_double_serves_launch_symmetrically_from_both_sides_without_ball_overlap_drift() {
    for side in [PaddleSide::Bottom, PaddleSide::Top] {
        let mut harness = harness(GameMode::TwoPlayerCoop, crate::levels::TIER_DAIRY);
        harness.context(|game, ctx| {
            game.serving_side = side;
            let ball = game.ball.expect("serving ball");
            let position = game.serve_position(ctx.world);
            game.physics.reset_body(ball, position);
            if let Some(transform) = ctx.world.get_mut::<Transform2D>(ball) {
                transform.position = position;
            }
        });
        harness.step(FRAME, &[]);
        let serve_origin = harness.context(|game, ctx| game.serve_position(ctx.world));

        launch(&mut harness);
        let primary = harness.game().ball.expect("primary ball");
        let extra = *harness.game().extra_balls.first().expect("mirrored second ball");

        // Advance several frames before either ball reaches a wall or brick: both
        // must travel at identical height and opposite horizontal offsets.
        for frame in 0..8 {
            harness.step(FRAME, &[]);
            let primary_position = position_of(harness.world(), primary);
            let extra_position = position_of(harness.world(), extra);
            assert!(
                (primary_position.y - extra_position.y).abs() < POSITION_TOLERANCE,
                "side {side:?} frame {frame}: balls diverged vertically ({primary_position:?} vs {extra_position:?})"
            );
            assert!(
                ((primary_position.x - serve_origin.x) + (extra_position.x - serve_origin.x)).abs()
                    < POSITION_TOLERANCE,
                "side {side:?} frame {frame}: balls lost horizontal mirror symmetry ({primary_position:?} vs {extra_position:?})"
            );
        }
    }
}

#[test]
fn coop_double_serve_replay_produces_identical_score_lives_and_ball_positions() {
    let run_replay = || {
        let mut harness = title_harness();
        start_match(&mut harness, GameMode::TwoPlayerCoop, crate::levels::TIER_DAIRY);
        for tick in 0..240usize {
            let mut events = Vec::new();
            let phase_p1 = tick % 120;
            let phase_p2 = (tick + 12) % 120;
            for (phase, key, press_at, release_at) in [
                (phase_p1, KeyCode::KeyD, 0, 28),
                (phase_p1, KeyCode::KeyA, 29, 88),
                (phase_p1, KeyCode::KeyD, 89, 119),
                (phase_p1, KeyCode::KeyW, 30, 50),
                (phase_p1, KeyCode::Space, 0, 4),
                (phase_p1, KeyCode::Space, 30, 45),
                (phase_p1, KeyCode::Space, 95, 106),
                (phase_p2, KeyCode::ArrowLeft, 0, 28),
                (phase_p2, KeyCode::ArrowRight, 29, 88),
                (phase_p2, KeyCode::ArrowLeft, 89, 119),
                (phase_p2, KeyCode::ArrowDown, 30, 50),
                (phase_p2, KeyCode::Enter, 0, 4),
                (phase_p2, KeyCode::Enter, 30, 45),
                (phase_p2, KeyCode::Enter, 95, 106),
            ] {
                if phase == press_at {
                    events.push(InputEvent::KeyPressed(key));
                }
                if phase == release_at {
                    events.push(InputEvent::KeyReleased(key));
                }
            }
            harness.step(FRAME, &events);
        }
        let primary = harness.game().ball.map(|entity| position_of(harness.world(), entity));
        let extras: Vec<Vec2> = harness
            .game()
            .extra_balls
            .iter()
            .map(|&entity| position_of(harness.world(), entity))
            .collect();
        (harness.game().score, harness.game().lives, harness.game().state.clone(), primary, extras)
    };

    let baseline = run_replay();
    for attempt in 1..4 {
        assert_eq!(run_replay(), baseline, "replay attempt {attempt} diverged");
    }
}

#[cfg(feature = "editor")]
#[test]
fn editor_stop_then_play_resets_match_and_runs_two_clean_coop_cycles() {
    use editor_integration::EditorGame;
    use engine_core::test_support::GameHarness;

    let assets = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("assets");
    let config = crate::game_config(assets.to_str().expect("the asset path is UTF-8"));
    let prefs = std::env::temp_dir().join("insiculous_breakout_editor_stop_play_test.json");
    let editor = EditorGame::new(BreakoutGame::default()).with_prefs_path(prefs);
    let mut harness = GameHarness::new(editor, config);
    harness.step(FRAME, &[]);

    // Rename the initial top wall in the editor to verify rebinding never depends
    // on editable Name values and co-op still opens the top edge cleanly.
    let top_wall = harness
        .world()
        .entities()
        .into_iter()
        .find(|&entity| harness.world().get::<Name>(entity).is_some_and(|name| name.0 == "Wall top"))
        .expect("initial top wall");
    if let Some(name) = harness.world_mut().get_mut::<Name>(top_wall) {
        name.0 = "Renamed Ceiling".to_string();
    }

    let tap = |harness: &mut GameHarness<EditorGame<BreakoutGame>>, key: KeyCode| {
        harness.step(FRAME, &[InputEvent::KeyPressed(key)]);
        harness.step(FRAME, &[InputEvent::KeyReleased(key)]);
    };

    for cycle in 1..=2 {
        tap(&mut harness, KeyCode::F5);
        harness.steps(2, FRAME);
        assert_eq!(
            harness.game().inner().state,
            GameState::TitleScreen { selection: 0 },
            "cycle {cycle} opens on the title screen"
        );
        tap(&mut harness, KeyCode::ArrowDown);
        tap(&mut harness, KeyCode::Enter);
        tap(&mut harness, KeyCode::Enter);
        harness.steps(4, FRAME);
        assert_eq!(harness.game().inner().mode, GameMode::TwoPlayerCoop);
        assert_eq!(harness.game().inner().state, GameState::Serving);
        assert!(
            !match_bricks(harness.world()).is_empty(),
            "cycle {cycle} spawned match bricks"
        );
        assert!(harness.game().inner().paddle_top.is_some());
        assert!(
            harness.world().validate_entity(&top_wall).is_err(),
            "cycle {cycle} co-op removed the renamed top wall"
        );
        assert_eq!(harness.achievements().unlocked_count(), 0, "no spurious achievement");

        harness.step(
            FRAME,
            &[
                InputEvent::KeyPressed(KeyCode::ControlLeft),
                InputEvent::KeyPressed(KeyCode::ShiftLeft),
            ],
        );
        harness.step(FRAME, &[InputEvent::KeyPressed(KeyCode::KeyP)]);
        harness.step(
            FRAME,
            &[
                InputEvent::KeyReleased(KeyCode::KeyP),
                InputEvent::KeyReleased(KeyCode::ShiftLeft),
                InputEvent::KeyReleased(KeyCode::ControlLeft),
            ],
        );
        harness.step(FRAME, &[]);
        assert_eq!(
            harness.game().inner().state,
            GameState::TitleScreen { selection: 0 },
            "cycle {cycle} Stop returns the game to TitleScreen"
        );
        assert!(harness.game().inner().paddle.is_some(), "persistent P1 paddle rebounds after Stop");
        assert!(harness.game().inner().paddle_top.is_none(), "co-op P2 paddle clears after Stop");
        assert_eq!(harness.achievements().unlocked_count(), 0, "no spurious achievement after Stop");
    }
}

#[test]
fn clearing_a_tier_unlocks_next_plays_maxwell_cameo_and_returns_to_pyramid() {
    use engine_core::test_support::DrawCommand;

    let mut harness = harness(GameMode::SinglePlayer, crate::levels::TIER_VEGGIES);
    harness.game_mut().progress.record_clear(crate::levels::TIER_FRUITS);
    launch(&mut harness);
    // Destroy every remaining brick to trigger `check_win_condition`.
    harness.context(|game, ctx| {
        for brick in match_bricks(ctx.world) {
            game.physics.destroy_entity(ctx.world, brick);
        }
    });
    harness.step(FRAME, &[]);
    assert_eq!(harness.game().state, GameState::GameOver { won: true });
    assert!(harness.game().progress.is_cleared(crate::levels::TIER_VEGGIES));
    assert!(harness.game().progress.is_unlocked(crate::levels::TIER_BREAD_GRAINS));
    let maxwell_tex = harness.game().sheets.dr_maxwell.texture.id;
    let draws_maxwell = harness.ui_commands().iter().any(|command| {
        matches!(command, DrawCommand::Image { texture_id, .. } if *texture_id == maxwell_tex)
    });
    assert!(draws_maxwell, "victory overlay renders Dr. Maxwell's cameo");
    assert!(harness.draws_text("UNLOCKED: BREAD & GRAINS!"));

    // Pressing Escape on victory returns directly to the pyramid focused on the newly unlocked tier.
    harness.step(FRAME, &[InputEvent::KeyPressed(KeyCode::Escape)]);
    harness.step(FRAME, &[InputEvent::KeyReleased(KeyCode::Escape)]);
    assert_eq!(
        harness.game().state,
        GameState::LevelSelect {
            selection: crate::levels::TIER_BREAD_GRAINS as u8
        }
    );
}

mod wardrobe;
