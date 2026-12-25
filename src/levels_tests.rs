//! Tests for the scene-driven level rosters (solo and co-op).
//!
//! Lives outside `levels.rs` so the roster tables and the test battery can
//! both grow without crowding the 600-line file budget.

use std::path::PathBuf;

use engine_core::prelude::*;

use crate::constants::{
    food_for_row, Food, BRICK_CELL, BRICK_COLS, BRICK_GAP, BRICK_ROWS, BRICK_VALUE_STEP, FOODS,
    PADDLE_TOP_Y, PADDLE_Y, PLAYFIELD_HALF_W,
};
use crate::levels::*;
use crate::spawning::{brick_value, brick_x, brick_y, brick_y_2p};
use crate::types::{
    match_bricks, register_brick_components, BrickState, GameMode, MatchBrick, PickupKind,
    BRICK_ARMORED, BRICK_INTACT,
};
use engine_core::test_support::{save_to_ron, StubResolver};

fn manifest_scene_path() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("assets/scenes/level1.scene.ron")
}

fn load_scene() -> SceneData {
    SceneLoader::load_from_file(manifest_scene_path()).expect("level1.scene.ron should parse")
}

/// Effective components of an entity, through the engine's own merge: the prefab's,
/// each override field by field, then the inline components an editor save writes.
fn effective_components(scene: &SceneData, entity: &EntityData) -> Vec<ComponentData> {
    SceneLoader::effective_components(scene, entity)
        .unwrap_or_else(|error| panic!("{:?} should merge: {error}", entity.name))
}

/// Load a roster level via a CARGO_MANIFEST_DIR-anchored path (tests can't
/// rely on exe-dir anchoring).
fn load_roster_level(def: &LevelDef) -> SceneData {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("assets/scenes")
        .join(def.scene_file);
    SceneLoader::load_from_file(&path)
        .unwrap_or_else(|e| panic!("{} should parse: {e}", def.scene_file))
}

const BOTH_MODES: [GameMode; 2] = [GameMode::SinglePlayer, GameMode::TwoPlayerCoop];

#[test]
fn shipped_level_parses() {
    let scene = load_scene();
    assert_eq!(scene.name, "Fruits");
}

#[test]
fn every_roster_level_parses_with_valid_bricks() {
    let expected_tiers = [
        ("fruits", Food::Watermelon, ChaosMode::Normal),
        ("veggies", Food::Broccoli, ChaosMode::Normal),
        ("bread_grains", Food::Baguette, ChaosMode::Insane),
        ("dairy", Food::CheeseWheel, ChaosMode::Ridiculous),
        ("meats", Food::Steak, ChaosMode::Ridiculous),
        ("sweets_fats", Food::Donut, ChaosMode::Insiculous),
    ];
    for mode in BOTH_MODES {
        let levels = roster(mode);
        assert_eq!(levels.len(), expected_tiers.len(), "six pyramid tiers per mode");
        for (index, def) in levels.iter().enumerate() {
            let (expected_id, expected_food, expected_mode) = expected_tiers[index];
            assert_eq!(def.id, expected_id, "tier {index} id");
            assert_eq!(def.food, expected_food, "tier {index} food");
            assert_eq!(def.mode, expected_mode, "tier {index} chaos mode");
            assert!(!level_hint(mode, index).is_empty());

            let scene = load_roster_level(def);
            let brick_names: Vec<&str> = scene
                .entities
                .iter()
                .filter_map(|e| e.name.as_deref())
                .filter(|n| n.starts_with("brick"))
                .collect();
            assert!(!brick_names.is_empty(), "{} has no bricks", def.scene_file);
            for entity in &scene.entities {
                let state = authored_state(&effective_components(&scene, entity));
                assert!((1..=9).contains(&state.hits_left), "{:?} in {}", entity.name, def.scene_file);
            }
        }
    }
}

/// Solo levels stay above the bottom paddle; co-op levels must ALSO stay
/// below the top paddle (the both-sides analogue of the solo guarantee).
#[test]
fn every_roster_level_fits_the_playfield() {
    for mode in BOTH_MODES {
        for def in roster(mode) {
            let scene = load_roster_level(def);
            for entity in &scene.entities {
                let name = entity.name.as_deref().unwrap_or("<unnamed>");
                let (pos, scale) = effective_components(&scene, entity)
                    .into_iter()
                    .find_map(|c| match c {
                        ComponentData::Transform2D { position, scale, .. } => {
                            Some((position, scale))
                        }
                        _ => None,
                    })
                    .unwrap_or_else(|| panic!("{name} in {} has no Transform2D", def.scene_file));

                let half_w = scale.0 * RENDER_UNIT / 2.0;
                assert!(
                    pos.0.abs() + half_w < PLAYFIELD_HALF_W,
                    "{name} in {} pokes past a side wall",
                    def.scene_file
                );
                let bottom = pos.1 - scale.1 * RENDER_UNIT / 2.0;
                assert!(
                    bottom > PADDLE_Y + 100.0,
                    "{name} in {} sits too close to the bottom paddle",
                    def.scene_file
                );
                if mode == GameMode::TwoPlayerCoop {
                    let top = pos.1 + scale.1 * RENDER_UNIT / 2.0;
                    assert!(
                        top < PADDLE_TOP_Y - 100.0,
                        "{name} in {} sits too close to the top paddle",
                        def.scene_file
                    );
                }
            }
        }
    }
}

#[test]
fn shipped_level_has_full_brick_grid() {
    let scene = load_scene();
    let brick_names: Vec<&str> = scene
        .entities
        .iter()
        .filter_map(|e| e.name.as_deref())
        .filter(|n| n.starts_with("brick"))
        .collect();
    assert_eq!(brick_names.len(), BRICK_ROWS * BRICK_COLS);
    for name in &brick_names {
        let row = brick_row_from_name(name).expect("brick name should parse");
        assert!(row < BRICK_ROWS, "row out of range in {name}");
    }
}

#[test]
fn each_stock_level_keeps_its_grid_coordinates_and_row_payouts() {
    for mode in BOTH_MODES {
        for def in roster(mode) {
            let scene = load_roster_level(def);
            for entity in &scene.entities {
                let name = entity.name.as_deref().expect("stock grid labels");
                let row = brick_row_from_name(name).expect("stock row label");
                let (_, column) = name.rsplit_once("_c").expect("stock column label");
                let column: usize = column.parse().expect("stock column number");
                let expected_y = match mode {
                    GameMode::SinglePlayer => brick_y(row),
                    GameMode::TwoPlayerCoop => brick_y_2p(row),
                };
                let components = effective_components(&scene, entity);
                let (position, scale) = components.iter().find_map(|component| match component {
                    ComponentData::Transform2D { position, scale, .. } => Some((*position, *scale)),
                    _ => None,
                }).expect("brick has a transform");
                assert_eq!(position, (brick_x(column), expected_y), "{name} in {}", def.scene_file);
                assert_eq!(scale, (BRICK_CELL.x / RENDER_UNIT, BRICK_CELL.y / RENDER_UNIT));
                assert_eq!(authored_state(&components).value, brick_value(row), "{name} in {}", def.scene_file);
            }
        }
    }
}

/// Guards the sprite/collider size footgun: physics ignores
/// Transform2D.scale, so every brick's collider must be its cell — the
/// same 64 x 32 its sprite draws — in EVERY roster level, both modes.
#[test]
fn every_brick_collider_is_its_cell() {
    for mode in BOTH_MODES {
        for def in roster(mode) {
            let scene = load_roster_level(def);
            for entity in &scene.entities {
                let name = entity.name.as_deref().expect("all level entities are named");
                let half_extents = effective_components(&scene, entity)
                    .into_iter()
                    .find_map(|c| match c {
                        ComponentData::Collider {
                            shape: engine_core::scene_data::ColliderShapeData::Box { half_extents },
                            ..
                        } => Some(half_extents),
                        _ => None,
                    })
                    .unwrap_or_else(|| panic!("{name} in {} has no box collider", def.scene_file));
                assert_eq!(
                    half_extents,
                    (BRICK_CELL.x / 2.0, BRICK_CELL.y / 2.0),
                    "collider of {name} in {}",
                    def.scene_file
                );
            }
        }
    }
}

#[test]
fn plain_bricks_do_not_glow_and_the_grid_fits_between_the_walls() {
    // The foods are art, not light: emissive belongs to the candy-dropping bricks'
    // pulse, which the game drives at runtime, never to the scene.
    let total_width = BRICK_COLS as f32 * BRICK_CELL.x + (BRICK_COLS as f32 - 1.0) * BRICK_GAP;
    assert!(total_width < 2.0 * PLAYFIELD_HALF_W);
    for mode in BOTH_MODES {
        for def in roster(mode) {
            let scene = load_roster_level(def);
            for entity in &scene.entities {
                let emissive = effective_components(&scene, entity)
                    .iter()
                    .find_map(|c| match c {
                        ComponentData::Sprite { emissive, .. } => Some(*emissive),
                        _ => None,
                    })
                    .expect("brick has a sprite");
                assert_eq!(emissive, 0.0, "{:?} in {}", entity.name, def.scene_file);
            }
        }
    }
}

fn authored_state(components: &[ComponentData]) -> BrickState {
    components.iter().find_map(|component| match component {
        ComponentData::Dynamic { component_type, data } if component_type == "BrickState" => {
            Some(serde_json::from_value(data.clone()).expect("valid authored BrickState"))
        }
        _ => None,
    }).expect("stock brick has BrickState")
}

/// A scene brick's appearance and authored gameplay data.
struct SceneBrick {
    name: String,
    sheet: Option<String>,
    state: BrickState,
    autoplay: Option<String>,
    offset: (f32, f32),
    depth: f32,
}

fn scene_bricks(scene: &SceneData) -> Vec<SceneBrick> {
    scene
        .entities
        .iter()
        .map(|entity| {
            let components = effective_components(scene, entity);
            let (sheet, autoplay) = components
                .iter()
                .find_map(|c| match c {
                    ComponentData::SpriteAnimation { sheet, autoplay, .. } => {
                        Some((sheet.clone(), autoplay.clone()))
                    }
                    _ => None,
                })
                .unwrap_or((None, None));
            let (offset, depth) = components
                .iter()
                .find_map(|c| match c {
                    ComponentData::Sprite { offset, depth, .. } => Some((*offset, *depth)),
                    _ => None,
                })
                .expect("brick has a sprite");
            let state = authored_state(&components);
            SceneBrick {
                name: entity.name.clone().expect("all level entities are named"),
                sheet,
                state,
                autoplay,
                offset,
                depth,
            }
        })
        .collect()
}

/// Each brick in a shipped tier scene wears that tier's food sheet, read through
/// the same path the game resolves a scene brick's food through.
#[test]
fn every_shipped_brick_matches_its_levels_food() {
    for mode in BOTH_MODES {
        for def in roster(mode) {
            for brick in scene_bricks(&load_roster_level(def)) {
                let food = brick.sheet.as_deref().and_then(Food::from_sheet_path);
                assert_eq!(
                    food,
                    Some(def.food),
                    "{} in {} plays {:?}",
                    brick.name,
                    def.scene_file,
                    brick.sheet
                );
                assert_eq!(brick_food(&brick.name, brick.sheet.as_deref()), def.food);
            }
        }
    }
}

/// One cell per stock brick, read left to right from the top row. Digits are
/// hit counts, M/W/I are one-hit candy bricks and w is a two-hit wrecking brick.
#[test]
fn every_shipped_brick_keeps_its_armor_and_drop_at_the_original_cell() {
    let expected = [
        ("level1.scene.ron", ["1111111111", "1111111111", "1111M11111", "1111111111", "1111111111", "1111221111"]),
        ("level1_2p.scene.ron", ["1111111111", "1111111111", "1112222111", "1112222111", "1111111111", "1111111111"]),
        ("level2.scene.ron", [".11111111.", "111M11M111", "1121111211", ".122W2221.", "..121121..", "...2112..."]),
        ("level2_2p.scene.ron", [".111M1111.", "1121111211", "1221W11221", "12211W1221", "1121111211", ".1111M111."]),
        ("level3.scene.ron", ["1111111111", "111M11M111", "22.2222.22", "22.2222.22", "3331111333", "2.2.2.2.2."]),
        ("level3_2p.scene.ron", ["1111111111", "1222222221", "3333333333", "3333333333", "1222222221", "1111111111"]),
        ("level4.scene.ron", ["M.1.1.1.M.", ".W.1.1.W.1", "1.M.2.M.1.", ".1.2I2.1.1", "M.1.2.1.M.", ".1.1.W.1.1"]),
        ("level4_2p.scene.ron", ["1111I11111", "11M1111M11", "M111W11111", "11111W111M", "11M1111M11", "11111I1111"]),
        ("level5.scene.ron", ["2221I11222", "2M222222M2", "33.w22w.33", "2211W11122", "33.2222.33", "121M11M121"]),
        ("level5_2p.scene.ron", ["2211M11122", "2w222222w2", "33.3I33.33", "33.33I3.33", "2w222222w2", "22111M1122"]),
        ("level6.scene.ron", ["1111II1111", "1111111111", "33.3333.33", "33.3333.33", "22.2222.22", "2wM1WM1wM2"]),
        ("level6_2p.scene.ron", ["1111MM1111", "222w22w222", "3333II3333", "3333II3333", "222w22w222", "1111MM1111"]),
    ];
    let all_levels: Vec<&LevelDef> = BOTH_MODES.iter().flat_map(|&mode| roster(mode)).collect();
    assert_eq!(all_levels.len(), expected.len());

    for (scene_file, rows) in expected {
        let def = all_levels.iter().find(|def| def.scene_file == scene_file).unwrap();
        let bricks = scene_bricks(&load_roster_level(def));
        let mut found = [[b'.'; BRICK_COLS]; BRICK_ROWS];
        for brick in bricks {
            let row = brick_row_from_name(&brick.name).expect("stock row label");
            let (_, column) = brick.name.rsplit_once("_c").expect("stock column label");
            let column: usize = column.parse().expect("stock column number");
            let code = match (brick.state.hits_left, brick.state.drop) {
                (hits @ 1..=3, None) => b'0' + hits as u8,
                (1, Some(PickupKind::Multiball)) => b'M',
                (1, Some(PickupKind::Wrecking)) => b'W',
                (1, Some(PickupKind::Insiculous)) => b'I',
                (2, Some(PickupKind::Wrecking)) => b'w',
                other => panic!("unexpected stock brick {other:?}"),
            };
            assert_eq!(found[row][column], b'.', "duplicate cell in {scene_file}: {}", brick.name);
            found[row][column] = code;
        }
        for (row, cells) in found.iter().enumerate() {
            assert_eq!(std::str::from_utf8(cells).unwrap(), rows[row], "{scene_file} row {row}");
        }
    }
}

/// Armor is foil from the first frame: an armored brick autoplays the foil
/// frame, and every other brick the bare food. The scene is the one mechanism —
/// nothing at runtime sets the starting frame.
#[test]
fn every_armored_brick_starts_in_foil_and_every_other_bare() {
    for mode in BOTH_MODES {
        for def in roster(mode) {
            for brick in scene_bricks(&load_roster_level(def)) {
                let armored = brick.state.hits_left > 1;
                let clip = if armored { BRICK_ARMORED } else { BRICK_INTACT };
                assert_eq!(
                    brick.autoplay.as_deref(),
                    Some(clip),
                    "{} in {} with {} hits",
                    brick.name,
                    def.scene_file,
                    brick.state.hits_left
                );
            }
        }
    }
}

/// Every brick draws its cell on its collider (no anchor), at its food sheet's one
/// depth — a sheet split across depths would punch holes in the sheets between.
#[test]
fn every_scene_brick_is_drawn_on_its_cell_at_its_sheets_depth() {
    for mode in BOTH_MODES {
        for def in roster(mode) {
            for brick in scene_bricks(&load_roster_level(def)) {
                assert_eq!(brick.offset, (0.0, 0.0), "{} in {}", brick.name, def.scene_file);
                let food = brick.sheet.as_deref().and_then(Food::from_sheet_path).expect("a food sheet");
                assert_eq!(brick.depth, food.spec().depth, "{} in {}", brick.name, def.scene_file);
            }
        }
    }
    for spec in &FOODS {
        assert_eq!(spec.sheet.sprite_offset(), Vec2::ZERO, "{}", spec.sheet.path);
    }
}

#[test]
fn a_brick_whose_sheet_names_no_food_falls_back_to_its_row() {
    assert_eq!(brick_food("brick_r0_c3", Some("sprites/ai_pyramid_steak_64x32.png")), Food::Steak);
    assert_eq!(brick_food("brick_r0_c3", Some("sprites/unknown.png")), food_for_row(0));
    assert_eq!(brick_food("brick_r5_c3", None), food_for_row(5));
    assert_eq!(food_for_row(0), Food::Donut, "the top row is the pyramid's peak");
    assert_eq!(food_for_row(BRICK_ROWS - 1), Food::Watermelon, "the bottom row its base");
}

#[test]
fn parse_brick_tag_grammar_table() {
    let d = BrickSpec::default();
    assert_eq!(d, BrickSpec { hits: 1, drop: None });

    assert_eq!(parse_brick_tag("armored2"), BrickSpec { hits: 2, drop: None });
    assert_eq!(parse_brick_tag("armored9"), BrickSpec { hits: 9, drop: None });
    assert_eq!(
        parse_brick_tag("drop_multiball"),
        BrickSpec { hits: 1, drop: Some(PickupKind::Multiball) }
    );
    assert_eq!(
        parse_brick_tag("drop_wrecking"),
        BrickSpec { hits: 1, drop: Some(PickupKind::Wrecking) }
    );
    assert_eq!(
        parse_brick_tag("drop_insiculous"),
        BrickSpec { hits: 1, drop: Some(PickupKind::Insiculous) }
    );
    assert_eq!(
        parse_brick_tag("armored2+drop_wrecking"),
        BrickSpec { hits: 2, drop: Some(PickupKind::Wrecking) }
    );
    // Token order doesn't matter; whitespace tolerated
    assert_eq!(
        parse_brick_tag(" drop_wrecking + armored3 "),
        BrickSpec { hits: 3, drop: Some(PickupKind::Wrecking) }
    );
    // Duplicates: last wins
    assert_eq!(
        parse_brick_tag("armored2+armored3"),
        BrickSpec { hits: 3, drop: None }
    );
    // Unknown/malformed tokens degrade to defaults, never panic
    assert_eq!(parse_brick_tag(""), d);
    assert_eq!(parse_brick_tag("bogus"), d);
    assert_eq!(parse_brick_tag("armored1"), d, "1-hit armor is not armor");
    assert_eq!(parse_brick_tag("armored99"), d, "out-of-range armor rejected");
    assert_eq!(parse_brick_tag("armoredX"), d);
    assert_eq!(
        parse_brick_tag("bogus+drop_multiball"),
        BrickSpec { hits: 1, drop: Some(PickupKind::Multiball) },
        "unknown tokens are skipped, not fatal"
    );
}

/// Upper tiers (Dairy, Meats, Sweets & Fats) must actually rain power-ups, in both
/// rosters.
#[test]
fn prize_levels_have_drop_bricks() {
    for mode in BOTH_MODES {
        for tier_index in [TIER_DAIRY, TIER_MEATS, TIER_SWEETS_FATS] {
            let def = &roster(mode)[tier_index];
            let scene = load_roster_level(def);
            let drops = scene_bricks(&scene).iter().filter(|brick| brick.state.drop.is_some()).count();
            assert!(drops >= 4, "{} has only {drops} drop bricks", def.scene_file);
        }
    }
}

#[test]
fn brick_row_from_name_parses_valid_and_rejects_invalid() {
    assert_eq!(brick_row_from_name("brick_r0_c0"), Some(0));
    assert_eq!(brick_row_from_name("brick_r5_c9"), Some(5));
    assert_eq!(brick_row_from_name("brick_r12_c3"), Some(12));
    assert_eq!(brick_row_from_name("brick_rX_c0"), None);
    assert_eq!(brick_row_from_name("brick"), None);
    assert_eq!(brick_row_from_name("paddle"), None);
}

#[test]
fn brick_value_from_name_maps_rows_and_defaults_minimum() {
    assert_eq!(brick_value_from_name("brick_r0_c0"), brick_value(0));
    assert_eq!(brick_value_from_name("brick_r5_c9"), brick_value(5));
    // Renamed or out-of-range bricks score the minimum instead of panicking
    assert_eq!(brick_value_from_name("brick_r99_c0"), BRICK_VALUE_STEP);
    assert_eq!(brick_value_from_name("brick_custom"), BRICK_VALUE_STEP);
}

#[test]
fn legacy_level_loads_its_original_score_armor_and_drop() {
    let scene = SceneLoader::parse(r#"SceneData(name: "Old level", entities: [
        EntityData(name: Some("brick_r1_c1"), components: [
            SpriteAnimation(sheet: Some("sprites/ai_pyramid_cheese_wheel_64x32.png")),
            EntityTag(tag: "armored3+drop_insiculous"),
        ]),
        EntityData(name: Some("decoration")),
    ])"#).unwrap();
    let mut world = World::new();
    spawn_bricks_from_scene(&scene, &mut world, &mut StubResolver::default()).unwrap();
    let bricks = match_bricks(&world);
    assert_eq!(bricks.len(), 1);
    assert_eq!(world.get::<BrickState>(bricks[0]), Some(&BrickState {
        value: brick_value(1), hits_left: 3, drop: Some(PickupKind::Insiculous),
    }));
    assert_eq!(world.get::<MatchBrick>(bricks[0]).unwrap().food, Food::CheeseWheel);
}

#[test]
fn a_renamed_and_moved_brick_retains_authored_state_when_saved_and_reloaded() {
    register_brick_components();
    let mut world = World::new();
    for (name, position, drop) in [
        (Some("The prize"), Vec2::new(37.0, -10.0), Some(PickupKind::Wrecking)),
        (None, Vec2::new(111.0, 97.0), None),
    ] {
        let entity = world.spawn()
            .with(Transform2D::new(position))
            .with(BrickState { value: 370, hits_left: 3, drop })
            .with(MatchBrick { food: Food::Donut })
            .with(RigidBody::new_static())
            .with(Collider::box_collider(BRICK_CELL.x, BRICK_CELL.y))
            .id();
        if let Some(name) = name {
            world.add_component(&entity, Name::new(name)).unwrap();
        }
    }
    let saved = save_to_ron(&world);
    assert!(!saved.contains("MatchBrick"));
    let scene = SceneLoader::parse(&saved).unwrap();
    let mut reloaded = World::new();
    spawn_bricks_from_scene(&scene, &mut reloaded, &mut StubResolver::default()).unwrap();

    let bricks = match_bricks(&reloaded);
    assert_eq!(bricks.len(), 2);
    for brick in bricks {
        let name = reloaded.get::<Name>(brick).map(|name| name.0.as_str());
        let (position, drop) = match name {
            Some("The prize") => (Vec2::new(37.0, -10.0), Some(PickupKind::Wrecking)),
            None => (Vec2::new(111.0, 97.0), None),
            other => panic!("unexpected saved name {other:?}"),
        };
        assert_eq!(reloaded.get::<Transform2D>(brick).unwrap().position, position);
        assert_eq!(reloaded.get::<BrickState>(brick), Some(&BrickState { value: 370, hits_left: 3, drop }));
    }
}

#[test]
fn bad_level_attempts_remove_only_the_entities_they_introduced() {
    register_brick_components();
    let mut world = World::new();
    let existing = world.spawn().with(Name::new("Editor selection")).id();
    let valid = r#"EntityData(name: Some("Valid"), components: [
        Dynamic(type: "BrickState", data: {"value": 40, "hits_left": 2}),
        Transform2D(), RigidBody(body_type: Static), Collider(shape: Box(half_extents: (32.0, 16.0))),
    ])"#;
    let fixtures = [
        (r#"EntityData(name: Some("brick_r1_c1"), components: [Collider()])"#, "missing BrickState"),
        (r#"EntityData(components: [Dynamic(type: "BrickState", data: {"value": 20, "hits_left": 2})])"#, "static colliding body"),
        (r#"EntityData(components: [Dynamic(type: "BrickState", data: {"value": 20, "hits_left": "zero"})])"#, "Failed to load dynamic component"),
        (
            r#"EntityData(name: Some("Zero-size brick"), components: [
                Dynamic(type: "BrickState", data: {"value": 20, "hits_left": 1}),
                Transform2D(), RigidBody(body_type: Static), Collider(shape: Box(half_extents: (0.0, 0.0))),
            ])"#,
            "Zero-size brick",
        ),
    ];
    for (invalid, diagnostic) in fixtures {
        let scene = SceneLoader::parse(&format!(r#"SceneData(name: "Broken", entities: [{valid}, {invalid}])"#)).unwrap();
        let error = spawn_bricks_from_scene(&scene, &mut world, &mut StubResolver::default()).unwrap_err();
        assert!(error.contains(diagnostic), "{error}");
        assert_eq!(world.entities(), [existing]);
    }
    let scene = SceneLoader::parse(r#"SceneData(name: "Empty", entities: [EntityData(name: Some("Decoration"))])"#).unwrap();
    let error = spawn_bricks_from_scene(&scene, &mut world, &mut StubResolver::default()).unwrap_err();
    assert!(error.contains("no bricks"), "{error}");
    assert_eq!(world.entities(), [existing]);
}
