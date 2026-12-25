//! Read and instantiate the selected brick layout from the game's asset base.

use std::collections::HashSet;
use std::path::{Path, PathBuf};

use engine_core::prelude::*;

use crate::constants::{food_for_row, Food, BRICK_ROWS, BRICK_VALUE_STEP};
use crate::spawning::brick_value;
use crate::types::{BrickState, GameMode, MatchBrick, PickupKind};

/// Tier indices into `LEVELS` and `LEVELS_2P`, climbing the pyramid from base to peak.
pub(crate) const TIER_FRUITS: usize = 0;
pub(crate) const TIER_VEGGIES: usize = 1;
pub(crate) const TIER_BREAD_GRAINS: usize = 2;
pub(crate) const TIER_DAIRY: usize = 3;
pub(crate) const TIER_MEATS: usize = 4;
pub(crate) const TIER_SWEETS_FATS: usize = 5;

/// A selectable tier of The Food Pyramid: persistence id, display name, scene file,
/// primary food brick theme, and the chaos mode it plays in.
pub(crate) struct LevelDef {
    pub(crate) id: &'static str,
    pub(crate) title: &'static str,
    pub(crate) scene_file: &'static str,
    pub(crate) food: Food,
    pub(crate) mode: ChaosMode,
}

/// The solo six-tier pyramid roster, base to peak.
pub(crate) const LEVELS: [LevelDef; 6] = [
    LevelDef {
        id: "fruits",
        title: "FRUITS",
        scene_file: "level1.scene.ron",
        food: Food::Watermelon,
        mode: ChaosMode::Normal,
    },
    LevelDef {
        id: "veggies",
        title: "VEGGIES",
        scene_file: "level2.scene.ron",
        food: Food::Broccoli,
        mode: ChaosMode::Normal,
    },
    LevelDef {
        id: "bread_grains",
        title: "BREAD & GRAINS",
        scene_file: "level3.scene.ron",
        food: Food::Baguette,
        mode: ChaosMode::Insane,
    },
    LevelDef {
        id: "dairy",
        title: "DAIRY",
        scene_file: "level4.scene.ron",
        food: Food::CheeseWheel,
        mode: ChaosMode::Ridiculous,
    },
    LevelDef {
        id: "meats",
        title: "MEATS",
        scene_file: "level5.scene.ron",
        food: Food::Steak,
        mode: ChaosMode::Ridiculous,
    },
    LevelDef {
        id: "sweets_fats",
        title: "SWEETS & FATS",
        scene_file: "level6.scene.ron",
        food: Food::Donut,
        mode: ChaosMode::Insiculous,
    },
];

/// The co-op six-tier pyramid roster: dedicated middle-band layouts between both tongs.
pub(crate) const LEVELS_2P: [LevelDef; 6] = [
    LevelDef {
        id: "fruits",
        title: "FRUITS DUO",
        scene_file: "level1_2p.scene.ron",
        food: Food::Watermelon,
        mode: ChaosMode::Normal,
    },
    LevelDef {
        id: "veggies",
        title: "VEGGIES DUO",
        scene_file: "level2_2p.scene.ron",
        food: Food::Broccoli,
        mode: ChaosMode::Normal,
    },
    LevelDef {
        id: "bread_grains",
        title: "BREAD & GRAINS DUO",
        scene_file: "level3_2p.scene.ron",
        food: Food::Baguette,
        mode: ChaosMode::Insane,
    },
    LevelDef {
        id: "dairy",
        title: "DAIRY DUO",
        scene_file: "level4_2p.scene.ron",
        food: Food::CheeseWheel,
        mode: ChaosMode::Ridiculous,
    },
    LevelDef {
        id: "meats",
        title: "MEATS DUO",
        scene_file: "level5_2p.scene.ron",
        food: Food::Steak,
        mode: ChaosMode::Ridiculous,
    },
    LevelDef {
        id: "sweets_fats",
        title: "SWEETS & FATS DUO",
        scene_file: "level6_2p.scene.ron",
        food: Food::Donut,
        mode: ChaosMode::Insiculous,
    },
];

/// The level roster for a game mode.
pub(crate) fn roster(mode: GameMode) -> &'static [LevelDef] {
    match mode {
        GameMode::SinglePlayer => &LEVELS,
        GameMode::TwoPlayerCoop => &LEVELS_2P,
    }
}

/// One-line flavor text per tier, shown under the pyramid.
pub(crate) fn level_hint(mode: GameMode, index: usize) -> &'static str {
    match (mode, index) {
        (GameMode::SinglePlayer, TIER_FRUITS) => "Sweet melon base. A gentle taste of foil armor.",
        (GameMode::SinglePlayer, TIER_VEGGIES) => "Crunchy broccoli crown with foil stalks and candy drops.",
        (GameMode::SinglePlayer, TIER_BREAD_GRAINS) => "Crusty baguette fortress. Ball speeds up every paddle hit.",
        (GameMode::SinglePlayer, TIER_DAIRY) => "Swiss-cheese prize vault raining candies. Two-ball serves.",
        (GameMode::SinglePlayer, TIER_MEATS) => "Heavy foil grill bars. Smash through with two-ball serves.",
        (GameMode::SinglePlayer, TIER_SWEETS_FATS) => "Dr. Maxwell's donut citadel. Speed, double serves, everything.",
        (GameMode::TwoPlayerCoop, TIER_FRUITS) => "Melon band between both tongs. Guard top and bottom.",
        (GameMode::TwoPlayerCoop, TIER_VEGGIES) => "Mirrored broccoli lanes built for two-tong volleys.",
        (GameMode::TwoPlayerCoop, TIER_BREAD_GRAINS) => "Armored baguette core that speeds up every paddle hit.",
        (GameMode::TwoPlayerCoop, TIER_DAIRY) => "Cheese-wheel prize band with two-ball serves from both edges.",
        (GameMode::TwoPlayerCoop, TIER_MEATS) => "Marbled steak slab guarded from both sides. Two-ball serves.",
        (GameMode::TwoPlayerCoop, TIER_SWEETS_FATS) => "Dr. Maxwell's donut peak, coming at both tongs at once.",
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
