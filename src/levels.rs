//! Read and instantiate the selected brick layout from the game's asset base.

use std::collections::HashSet;
use std::path::{Path, PathBuf};

use engine_core::prelude::*;

use crate::constants::{food_for_row, Food, BRICK_ROWS, BRICK_VALUE_STEP};
use crate::spawning::brick_value;
use crate::types::{BrickState, GameMode, MatchBrick, PickupKind};

/// A selectable level: display name, scene file, and the chaos mode it
/// plays in. The layouts live in the scene files.
pub(crate) struct LevelDef {
    pub(crate) title: &'static str,
    pub(crate) scene_file: &'static str,
    pub(crate) mode: ChaosMode,
}

/// The solo level roster, one per chaos mode.
pub(crate) const LEVELS: [LevelDef; 4] = [
    LevelDef { title: "CLASSIC", scene_file: "level1.scene.ron", mode: ChaosMode::Normal },
    LevelDef { title: "THE VAULT", scene_file: "level2.scene.ron", mode: ChaosMode::Insane },
    LevelDef { title: "PINATA", scene_file: "level3.scene.ron", mode: ChaosMode::Ridiculous },
    LevelDef { title: "THE GAUNTLET", scene_file: "level4.scene.ron", mode: ChaosMode::Insiculous },
];

/// The co-op roster: dedicated layouts designed for the middle band between
/// the two paddles (ball in play off both edges), one per chaos mode.
pub(crate) const LEVELS_2P: [LevelDef; 4] = [
    LevelDef { title: "CLASSIC DUO", scene_file: "level1_2p.scene.ron", mode: ChaosMode::Normal },
    LevelDef { title: "THE VAULT DUO", scene_file: "level2_2p.scene.ron", mode: ChaosMode::Insane },
    LevelDef { title: "PINATA DUO", scene_file: "level3_2p.scene.ron", mode: ChaosMode::Ridiculous },
    LevelDef { title: "GAUNTLET DUO", scene_file: "level4_2p.scene.ron", mode: ChaosMode::Insiculous },
];

/// The level roster for a game mode.
pub(crate) fn roster(mode: GameMode) -> &'static [LevelDef] {
    match mode {
        GameMode::SinglePlayer => &LEVELS,
        GameMode::TwoPlayerCoop => &LEVELS_2P,
    }
}

/// One-line flavor text per level, shown under the roster.
pub(crate) fn level_hint(mode: GameMode, index: usize) -> &'static str {
    match (mode, index) {
        (GameMode::SinglePlayer, 0) => "The classic wall. A gentle taste of armor.",
        (GameMode::SinglePlayer, 1) => "A fortress of foil. Ball speeds up per paddle hit.",
        (GameMode::SinglePlayer, 2) => "Crack it open - it rains power-ups. Two-ball serves.",
        (GameMode::SinglePlayer, 3) => "Armor, chaos, and everything at once.",
        (GameMode::TwoPlayerCoop, 0) => "The wall between you. Guard both edges.",
        (GameMode::TwoPlayerCoop, 1) => "An armored core - and the ball keeps speeding up.",
        (GameMode::TwoPlayerCoop, 2) => "A prize band ripe for the cracking. Two-ball serves.",
        (GameMode::TwoPlayerCoop, 3) => "Everything at once, coming from both sides.",
        _ => "",
    }
}

/// Path of a level scene file, anchored to the configured asset base.
///
/// `SceneLoader::load_from_file` takes a path rather than an asset-base
/// relative name, so the join happens here. `asset_base` must be the same
/// string the game passed to `GameConfig::with_asset_base_path`
/// (`ctx.assets.base_path()`): natively that is the absolute `assets` dir,
/// on the web it is the deploy URL base and the joined string is the
/// scene's exact VFS key (`{base}/scenes/level1.scene.ron`).
pub(crate) fn level_scene_path(asset_base: &str, scene_file: &str) -> PathBuf {
    Path::new(asset_base).join("scenes").join(scene_file)
}

/// Parse a level's scene from the asset base. Returns `None` (with a console
/// warning) if the file is missing or malformed — the game then uses the
/// generated grid instead of failing to start.
pub(crate) fn load_level_data(
    asset_base: &str,
    mode: GameMode,
    index: usize,
) -> Option<SceneData> {
    let Some(def) = roster(mode).get(index) else {
        eprintln!("breakout: level index {index} out of range; using generated brick grid");
        return None;
    };
    let path = level_scene_path(asset_base, def.scene_file);
    match SceneLoader::load_from_file(&path) {
        Ok(data) => Some(data),
        Err(e) => {
            eprintln!(
                "breakout: could not load level scene {}: {e}; using generated brick grid",
                path.display()
            );
            None
        }
    }
}

/// Extract the row index from a `brick_r{row}_c{col}` entity name.
pub(crate) fn brick_row_from_name(name: &str) -> Option<usize> {
    let rest = name.strip_prefix("brick_r")?;
    let digits: String = rest.chars().take_while(|c| c.is_ascii_digit()).collect();
    digits.parse().ok()
}

/// Score paid out by a brick with the given entity name. Bricks whose name
/// doesn't yield an in-range row still score the minimum payout, so renamed
/// bricks degrade gracefully instead of breaking the game.
pub(crate) fn brick_value_from_name(name: &str) -> u32 {
    match brick_row_from_name(name) {
        Some(row) if row < BRICK_ROWS => brick_value(row),
        _ => BRICK_VALUE_STEP,
    }
}

/// What a brick's `EntityTag` says about it. Untagged bricks get the
/// defaults: one hit, no drop.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct BrickSpec {
    pub(crate) hits: u32,
    pub(crate) drop: Option<PickupKind>,
}

impl Default for BrickSpec {
    fn default() -> Self {
        Self { hits: 1, drop: None }
    }
}

/// Parse a brick's `EntityTag` string: tokens joined by `+`.
///
/// - `armored{N}` — N total hits to destroy (2..=9)
/// - `drop_multiball` / `drop_wrecking` / `drop_insiculous` — pickup dropped
///
/// Unknown or malformed tokens warn and are skipped (graceful degradation,
/// same philosophy as `brick_value_from_name`); duplicates: last wins.
pub(crate) fn parse_brick_tag(tag: &str) -> BrickSpec {
    let mut spec = BrickSpec::default();
    for token in tag.split('+') {
        let token = token.trim();
        if token.is_empty() {
            continue;
        }
        if let Some(n) = token.strip_prefix("armored") {
            match n.parse::<u32>() {
                Ok(hits) if (2..=9).contains(&hits) => spec.hits = hits,
                _ => eprintln!("breakout: ignoring malformed armor token '{token}'"),
            }
        } else {
            match token {
                "drop_multiball" => spec.drop = Some(PickupKind::Multiball),
                "drop_wrecking" => spec.drop = Some(PickupKind::Wrecking),
                "drop_insiculous" => spec.drop = Some(PickupKind::Insiculous),
                _ => eprintln!("breakout: ignoring unknown brick tag token '{token}'"),
            }
        }
    }
    spec
}

/// The food a scene brick is made of: the food whose sheet its `SpriteAnimation`
/// plays, so a level can be authored in any food by changing the scene. A brick
/// whose sheet names no food falls back to its row's tier, with a warning.
pub(crate) fn brick_food(name: &str, sheet: Option<&str>) -> Food {
    if let Some(food) = sheet.and_then(Food::from_sheet_path) {
        return food;
    }
    let row = brick_row_from_name(name).unwrap_or(BRICK_ROWS - 1);
    eprintln!(
        "breakout: brick {name} plays no known food sheet ({}); using its row's food",
        sheet.unwrap_or("<none>")
    );
    food_for_row(row)
}

/// The old name and tag encodings are accepted at the load boundary for legacy levels.
fn legacy_brick(world: &World, entity: EntityId, name: &str) -> BrickState {
    let spec = world.get::<EntityTag>(entity)
        .map(|tag| parse_brick_tag(&tag.0))
        .unwrap_or_default();
    BrickState { value: brick_value_from_name(name), hits_left: spec.hits, drop: spec.drop }
}

fn positive_dimension(value: f32) -> bool {
    value.is_finite() && value > 0.0
}

fn valid_brick_shape(shape: &ColliderShape) -> bool {
    match shape {
        ColliderShape::Box { half_extents } => {
            positive_dimension(half_extents.x) && positive_dimension(half_extents.y)
        }
        ColliderShape::Circle { radius } => positive_dimension(*radius),
        ColliderShape::CapsuleX { half_height, radius }
        | ColliderShape::CapsuleY { half_height, radius } => {
            half_height.is_finite() && *half_height >= 0.0 && positive_dimension(*radius)
        }
        ColliderShape::Capsule { a, b, radius } => {
            a.is_finite() && b.is_finite() && positive_dimension(*radius)
        }
        ColliderShape::Compound(parts) => !parts.is_empty() && parts.iter().all(valid_brick_shape),
    }
}

fn validate_brick(world: &World, entity: EntityId, brick: BrickState) -> Result<(), String> {
    let placed = world.get::<Transform2D>(entity).is_some_and(|transform| {
        transform.position.is_finite() && transform.rotation.is_finite()
    }) && world.get::<RigidBody>(entity).is_some_and(|body| body.body_type == RigidBodyType::Static);
    let collides = world.get::<Collider>(entity).is_some_and(|collider| {
        !collider.is_sensor
            && collider.collision_groups != 0
            && collider.collision_filter != 0
            && collider.offset.is_finite()
            && valid_brick_shape(&collider.shape.flattened())
    });
    if !placed || !collides || !(1..=9).contains(&brick.hits_left) {
        let label = world.get::<Name>(entity).map_or("<unnamed>", |name| name.0.as_str());
        return Err(format!("brick {label:?} needs a finite transform, a valid static colliding body and 1–9 hits"));
    }
    Ok(())
}

fn mark_scene_bricks(world: &mut World, entities: &[EntityId]) -> Result<(), String> {
    let typed = entities.iter().any(|&entity| world.get::<BrickState>(entity).is_some());
    let mut found_brick = false;
    for &entity in entities {
        let name = world.get::<Name>(entity).map(|name| name.0.as_str());
        let legacy_name = name.filter(|name| name.starts_with("brick"));
        let sheet = world.get::<SpriteAnimation>(entity).and_then(|animation| animation.sheet.as_deref());
        let food = match world.get::<BrickState>(entity).copied() {
            Some(brick) => {
                validate_brick(world, entity, brick)?;
                sheet.and_then(Food::from_sheet_path).unwrap_or(Food::Watermelon)
            }
            None if typed => {
                if let Some(name) = legacy_name.filter(|_| world.get::<Collider>(entity).is_some()) {
                    return Err(format!("brick {name:?} is missing BrickState in a typed level"));
                }
                continue;
            }
            None => {
                let Some(name) = legacy_name else { continue };
                let brick = legacy_brick(world, entity, name);
                let food = brick_food(name, sheet);
                world.add_component(&entity, brick).map_err(|error| error.to_string())?;
                food
            }
        };
        world.add_component(&entity, MatchBrick { food }).map_err(|error| error.to_string())?;
        found_brick = true;
    }
    if !found_brick {
        return Err("level scene has no bricks".into());
    }
    Ok(())
}

/// Instantiate one level. The loader creates ECS entities before all its checks finish.
/// Roll back the new IDs on failure, before the next physics step can register them.
pub(crate) fn spawn_bricks_from_scene(
    data: &SceneData,
    world: &mut World,
    assets: &mut impl engine_core::TextureResolver,
) -> Result<(), String> {
    let existing: HashSet<_> = world.entity_ids().collect();
    let result = SceneLoader::instantiate(data, world, assets)
        .map_err(|error| error.to_string())
        .and_then(|instance| mark_scene_bricks(world, &instance.entities));
    if result.is_err() {
        let introduced: Vec<_> = world.entity_ids().filter(|entity| !existing.contains(entity)).collect();
        for entity in introduced {
            let _ = world.remove_entity(&entity);
        }
    }
    result
}
