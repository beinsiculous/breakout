use engine_core::prelude::*;

pub(crate) const WIN_W: f32 = 800.0;
pub(crate) const WIN_H: f32 = 600.0;

// --- the sheets ---------------------------------------------------------------------
// Every bound is measured from the synced PNG: the opaque box of the named reference
// frame inside its own cell, Y down, the bottom-right corner one past the last opaque
// pixel.

/// A food brick's cell. Every brick's collider and sprite are this cell, not the
/// food's measured box: the smaller foods sit inside it with a margin a ball bounces
/// off, the stated price of a wall with no gaps a ball can thread.
pub(crate) const BRICK_CELL: Vec2 = Vec2::new(64.0, 32.0);

const TONG_CELL: Vec2 = Vec2::new(64.0, 96.0);
/// The tong's `closed` frame — frame 5 of the sheet: 22 x 78, centred in its cell both
/// ways, the same bytes Tong measured.
const TONG_CLOSED_BOUNDS: (Vec2, Vec2) = (Vec2::new(21.0, 9.0), Vec2::new(43.0, 87.0));

const BALL_CELL: Vec2 = Vec2::new(32.0, 48.0);
/// Deion's body in every `idle` frame of both ball sheets, a circle 30 px across with
/// the mohawk's 18 rows above it excluded: the outline never moves, so this box is the
/// collider and the anchor on either sheet, and swapping sheets moves nothing. The
/// crest is drawn, never collided — it draws over whatever Deion touches.
const BALL_BODY_BOUNDS: (Vec2, Vec2) = (Vec2::new(1.0, 18.0), Vec2::new(31.0, 48.0));

const CANDY_CELL: Vec2 = Vec2::new(48.0, 48.0);

const COURT_TILE_CELL: Vec2 = Vec2::new(64.0, 64.0);
const COURT_EDGE_CELL: Vec2 = Vec2::new(64.0, 16.0);

pub(crate) const PREVIEW_TURN: ImageRotation = ImageRotation::Left;
pub(crate) const CANDY_MUSTARD: &str = "sprites/ai_tong_candy_mustard.png";
pub(crate) const CANDY_BERRY: &str = "sprites/ai_tong_candy_berry.png";
pub(crate) const ICE_MUSTARD: &str = "sprites/ai_tong_ice_mustard.png";
pub(crate) const ICE_BERRY: &str = "sprites/ai_tong_ice_berry.png";

pub(crate) const TONG_LEFT: SheetSpec = SheetSpec {
    path: "sprites/ai_tong_candy.png",
    cell: TONG_CELL,
    bounds: TONG_CLOSED_BOUNDS,
};
pub(crate) const TONG_RIGHT: SheetSpec = SheetSpec {
    path: "sprites/ai_tong_ice.png",
    cell: TONG_CELL,
    bounds: TONG_CLOSED_BOUNDS,
};
/// Deion as the water ball — the form he plays in every chaos mode.
pub(crate) const BALL_WATER: SheetSpec = SheetSpec {
    path: "sprites/ai_deion_32.png",
    cell: BALL_CELL,
    bounds: BALL_BODY_BOUNDS,
};
/// Deion frozen — the form he takes while the wrecking candy runs.
pub(crate) const BALL_ICE: SheetSpec = SheetSpec {
    path: "sprites/ai_deion_ice_32.png",
    cell: BALL_CELL,
    bounds: BALL_BODY_BOUNDS,
};
/// The multiball candy's `idle` frames, their union: 39 x 21.
pub(crate) const CANDY_MULTIBALL: SheetSpec = SheetSpec {
    path: "sprites/ai_pyramid_multiball_candy_48x48.png",
    cell: CANDY_CELL,
    bounds: (Vec2::new(5.0, 14.0), Vec2::new(44.0, 35.0)),
};
/// The wrecking candy's `idle` frames, their union: 39 x 29.
pub(crate) const CANDY_WRECKING: SheetSpec = SheetSpec {
    path: "sprites/ai_pyramid_wrecking_candy_48x48.png",
    cell: CANDY_CELL,
    bounds: (Vec2::new(5.0, 9.0), Vec2::new(44.0, 38.0)),
};
/// The insiculous candy's `idle` frames, their union: 39 x 27.
pub(crate) const CANDY_INSICULOUS: SheetSpec = SheetSpec {
    path: "sprites/ai_pyramid_insiculous_candy_48x48.png",
    cell: CANDY_CELL,
    bounds: (Vec2::new(5.0, 11.0), Vec2::new(44.0, 38.0)),
};
pub(crate) const COURT_TILE: SheetSpec = SheetSpec {
    path: "sprites/ai_tong_court_64x64.png",
    cell: COURT_TILE_CELL,
    bounds: (Vec2::ZERO, COURT_TILE_CELL),
};
pub(crate) const COURT_EDGE: SheetSpec = SheetSpec {
    path: "sprites/ai_tong_court_edge_64x16.png",
    cell: COURT_EDGE_CELL,
    bounds: (Vec2::ZERO, COURT_EDGE_CELL),
};

// --- the foods ----------------------------------------------------------------------

/// The six food groups, one per row of the wall and tier of the pyramid.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) enum Food {
    Watermelon,
    Broccoli,
    Baguette,
    CheeseWheel,
    Steak,
    Donut,
}

/// Everything a food brick draws with: its sheet, the tint of its shatter, and the
/// one depth its whole sheet is drawn at.
pub(crate) struct FoodSpec {
    pub(crate) food: Food,
    pub(crate) sheet: SheetSpec,
    /// The most-used second or third shade of the food's § 4 ramp in its `intact`
    /// frame — the colour the brick reads as, measured rather than chosen.
    pub(crate) burst_color: Vec4,
    pub(crate) depth: f32,
}

const fn brick_sheet(path: &'static str) -> SheetSpec {
    SheetSpec { path, cell: BRICK_CELL, bounds: (Vec2::ZERO, BRICK_CELL) }
}

/// The pyramid from its base up. `scripts/regenerate_levels.py` writes each sheet's
/// depth into the scenes' prefabs, and `levels_tests.rs` holds the two together.
pub(crate) const FOODS: [FoodSpec; 6] = [
    FoodSpec {
        food: Food::Watermelon,
        sheet: brick_sheet("sprites/ai_pyramid_watermelon_64x32.png"),
        burst_color: rgb(0xD33F4C),
        depth: -0.60,
    },
    FoodSpec {
        food: Food::Broccoli,
        sheet: brick_sheet("sprites/ai_pyramid_broccoli_64x32.png"),
        burst_color: rgb(0x3FA45C),
        depth: -0.55,
    },
    FoodSpec {
        food: Food::Baguette,
        sheet: brick_sheet("sprites/ai_pyramid_baguette_64x32.png"),
        burst_color: rgb(0xD8A05C),
        depth: -0.50,
    },
    FoodSpec {
        food: Food::CheeseWheel,
        sheet: brick_sheet("sprites/ai_pyramid_cheese_wheel_64x32.png"),
        burst_color: rgb(0xFFE08A),
        depth: -0.45,
    },
    FoodSpec {
        food: Food::Steak,
        sheet: brick_sheet("sprites/ai_pyramid_steak_64x32.png"),
        burst_color: rgb(0xD33F4C),
        depth: -0.40,
    },
    FoodSpec {
        food: Food::Donut,
        sheet: brick_sheet("sprites/ai_pyramid_donut_64x32.png"),
        burst_color: rgb(0xD8A05C),
        depth: -0.35,
    },
];

impl Food {
    pub(crate) fn spec(self) -> &'static FoodSpec {
        FOODS
            .iter()
            .find(|spec| spec.food == self)
            .expect("every food has a row in FOODS")
    }

    /// The food whose sheet `path` names, matched by file name so a scene may spell
    /// the directory either way.
    pub(crate) fn from_sheet_path(path: &str) -> Option<Food> {
        let file_name = |full: &str| full.rsplit('/').next().unwrap_or(full).to_string();
        let wanted = file_name(path);
        FOODS.iter().find(|spec| file_name(spec.sheet.path) == wanted).map(|spec| spec.food)
    }
}

/// The food a row of the wall is made of: the top row is the pyramid's peak, sweets,
/// and the bottom row its base, fruit. A row past the base is the base.
pub(crate) fn food_for_row(row: usize) -> Food {
    let tiers_from_the_base = BRICK_ROWS - 1 - row.min(BRICK_ROWS - 1);
    FOODS[tiers_from_the_base].food
}

// --- the playfield ------------------------------------------------------------------
// Re-derived from the measured art above, in the order the geometry nests: the window,
// the walls, then the things standing inside them.

/// The court edge strip's thickness, and so the wall's: the collider's inner face is
/// the drawn rail's.
pub(crate) const WALL_THICKNESS: f32 = COURT_EDGE_CELL.y;
/// Inner edge of the side walls — the playfield half-width.
pub(crate) const PLAYFIELD_HALF_W: f32 = WIN_W / 2.0 - WALL_THICKNESS;

/// The paddle body is the closed tong lying on its side: the art's length along x, its
/// thickness along y.
pub(crate) const PADDLE_W: f32 = TONG_CLOSED_BOUNDS.1.y - TONG_CLOSED_BOUNDS.0.y;
pub(crate) const PADDLE_H: f32 = TONG_CLOSED_BOUNDS.1.x - TONG_CLOSED_BOUNDS.0.x;
/// A quarter turn counter-clockwise lays a tong on the counter with the arm that faced
/// Tong's court facing the field and its mouth along the direction of travel.
pub(crate) const TONG_ROTATION: f32 = std::f32::consts::FRAC_PI_2;
pub(crate) const PADDLE_Y: f32 = -260.0;
/// Player 2's paddle in co-op guards the top edge, mirroring the bottom one.
pub(crate) const PADDLE_TOP_Y: f32 = -PADDLE_Y;
/// How far a tong may travel before its art would cross a wall.
pub(crate) const PADDLE_MAX_X: f32 = PLAYFIELD_HALF_W - PADDLE_W / 2.0;
pub(crate) const PADDLE_SPEED: f32 = 520.0;
/// Maximum bounce deflection off the paddle, in radians from straight up.
/// Hitting the paddle dead center returns the ball vertically; the very
/// edge sends it out at this angle.
pub(crate) const PADDLE_MAX_BOUNCE_ANGLE: f32 = std::f32::consts::FRAC_PI_3; // 60 degrees

/// The ball's collider: Deion's body's measured width, and one circle on it.
pub(crate) const BALL_SIZE: f32 = BALL_BODY_BOUNDS.1.x - BALL_BODY_BOUNDS.0.x;
pub(crate) const BALL_RADIUS: f32 = BALL_SIZE / 2.0;
pub(crate) const BALL_SPEED: f32 = 360.0;
pub(crate) const BALL_MAX_SPEED: f32 = 760.0;
/// Minimum fraction of the ball's speed that must be vertical. Prevents the
/// ball ping-ponging horizontally between the side walls forever.
pub(crate) const MIN_VERTICAL_FRACTION: f32 = 0.25;
/// Insane mode: ball speed multiplier gained on every paddle hit.
pub(crate) const INSANE_SPEED_GAIN: f32 = 1.15;

/// Resting offset of a served ball above the paddle center: on the closed jaw the serve
/// holds, 2 px clear of it.
pub(crate) const SERVE_OFFSET_Y: f32 = PADDLE_H / 2.0 + BALL_RADIUS + 2.0;
/// Where a ball spawned in play appears above the paddle center: clear of the open
/// jaw's field-side pad, the highest any pose rises, so it touches no tong on its first
/// step whatever the jaw is drawing.
pub(crate) const EXTRA_BALL_OFFSET_Y: f32 = crate::jaw::TONG_OPEN_FIELD_REACH + BALL_RADIUS + 4.0;
/// A chomp's aim: the offset aim's spread, narrowed. The plain aim leaves within ±60°,
/// a chomp within ±30° — steeper, toward the wall.
pub(crate) const CHOMP_ANGLE_FACTOR: f32 = 0.5;
/// A chomped ball's speed over the plain one, Insane's per-hit gain, held until its
/// next plain paddle hit.
pub(crate) const CHOMP_SPEED_GAIN: f32 = 1.15;
/// Full width of the random launch-angle spread, in radians. A served ball
/// leaves within ±half this off vertical.
pub(crate) const LAUNCH_ANGLE_SPREAD: f32 = 0.6;

pub(crate) const BRICK_COLS: usize = 10;
pub(crate) const BRICK_ROWS: usize = 6;
pub(crate) const BRICK_GAP: f32 = 4.0;
/// Y position of the center of the top brick row: the wall's top edge 46 px under the
/// ceiling's face, the flank channels' width, so a 30 px Deion can ride a flank up and
/// over the wall.
pub(crate) const BRICK_TOP_Y: f32 = 222.0;
/// Co-op: the top row of the middle band, placed so the band is centred on the
/// window and each paddle faces the same reaction room.
pub(crate) const BRICK_TOP_Y_2P: f32 = (BRICK_ROWS as f32 - 1.0) * (BRICK_CELL.y + BRICK_GAP) / 2.0;
/// Points awarded per brick = (rows from the bottom of the grid) * this.
pub(crate) const BRICK_VALUE_STEP: u32 = 10;

// Falling candies dropped by special bricks.
pub(crate) const PICKUP_FALL_SPEED: f32 = 180.0;
/// Wrecking-ball effect length; catching another pickup refreshes it.
pub(crate) const WRECKING_DURATION: f32 = 10.0;
/// Cap on simultaneous extra balls (multiball grants beyond it fizzle).
pub(crate) const MAX_EXTRA_BALLS: usize = 6;

pub(crate) const STARTING_LIVES: u32 = 3;
/// Bricks destroyed in one volley (without touching the paddle) to unlock
/// the combo achievement.
pub(crate) const COMBO_TARGET: u32 = 5;

/// Extra margin past the window edge before an off-screen ball counts as
/// lost (safety net for CCD misses / NaN positions).
pub(crate) const BALL_LOST_BOUNDS_PAD: f32 = 60.0;
/// Score and player labels occupy one rail at each open edge.
pub(crate) const RAIL_HEIGHT: f32 = 16.0;
/// The loss sensor fires outside the window. Draw the splash body just
/// inside the rail, with the same two pixels of clearance at either end.
pub(crate) const SPLASH_EDGE_INSET: f32 = RAIL_HEIGHT + BALL_RADIUS + 2.0;

// Radial impulses rippled into the backdrop grid, one strength and radius per event
// that disturbs it.
pub(crate) const GRID_IMPULSE_PADDLE_HIT_STRENGTH: f32 = 200.0;
pub(crate) const GRID_IMPULSE_PADDLE_HIT_RADIUS: f32 = 70.0;
/// A chomp ripples the grid half again as hard and as wide as a plain paddle hit.
pub(crate) const GRID_IMPULSE_CHOMP_STRENGTH: f32 = GRID_IMPULSE_PADDLE_HIT_STRENGTH * 1.5;
pub(crate) const GRID_IMPULSE_CHOMP_RADIUS: f32 = GRID_IMPULSE_PADDLE_HIT_RADIUS * 1.5;
pub(crate) const GRID_IMPULSE_BRICK_DESTROY_STRENGTH: f32 = 260.0;
pub(crate) const GRID_IMPULSE_BRICK_DESTROY_RADIUS: f32 = 90.0;
pub(crate) const GRID_IMPULSE_BALL_LOST_STRENGTH: f32 = 700.0;
pub(crate) const GRID_IMPULSE_BALL_LOST_RADIUS: f32 = 160.0;

/// The backdrop grid's alpha, well under the preset's resting value: the lattice
/// reads over the counter art without veiling it.
pub(crate) const BACKDROP_ALPHA: f32 = 0.25;

/// Collider outlines for the F1 overlay: bright magenta at a high emissive so they
/// bloom over the art.
pub(crate) const DEBUG_COLLIDER_COLOR: Vec4 = Vec4::new(1.0, 0.2, 1.0, 0.9);
pub(crate) const DEBUG_COLLIDER_EMISSIVE: f32 = 2.0;

// Particle tints — every art sprite is drawn white, so these colour only the bursts.
/// Hit colors belong to the seats even when the grips match.
pub(crate) const P1_BURST_COLOR: Vec4 = rgb(0xD33F4C);
pub(crate) const P2_BURST_COLOR: Vec4 = rgb(0x29D1EA);
/// An armor hit's spark: the foil's plate neutral.
pub(crate) const FOIL_BURST_COLOR: Vec4 = rgb(0xCFC9DC);
/// A lost ball's burst under the splash: Deion's body core.
pub(crate) const SPLASH_BURST_COLOR: Vec4 = rgb(0x29D1EA);
/// A chomp's spray: the pale rim of Deion's water, unlike either tong's grip or a lost
/// ball's splash, so a chomp reads on both tongs.
pub(crate) const CHOMP_BURST_COLOR: Vec4 = rgb(0x8DF3F8);
/// The wrecking countdown label: the ice ramp's pale highlight, the frozen ball's.
pub(crate) const WRECKING_LABEL_COLOR: Vec4 = rgb(0x8DF3F8);

// --- draw depths --------------------------------------------------------------------
// One depth per sheet, never per entity: the batcher draws a texture's batch whole,
// ordered by its lowest depth, and transparent texels write depth — so a sheet with
// entities both under and over another sheet's would punch holes in it. Nested, from
// the counter up; every one stays under the particles the engine draws at 0.5. The six
// food sheets' depths are in `FOODS`, between the strips and the tongs.

pub(crate) const COURT_TILE_DEPTH: f32 = -2.0;
pub(crate) const WALL_DEPTH: f32 = -1.0;
pub(crate) const TONG_LEFT_DEPTH: f32 = -0.20;
pub(crate) const TONG_RIGHT_DEPTH: f32 = -0.15;
/// The water ball, and the splash a water ball leaves.
pub(crate) const BALL_WATER_DEPTH: f32 = 0.0;
/// The frozen ball, and the shatter a frozen ball leaves.
pub(crate) const BALL_ICE_DEPTH: f32 = 0.05;
/// The candies and the collects they leave: over the tongs, because a candy is caught
/// the frame it touches one.
pub(crate) const CANDY_MULTIBALL_DEPTH: f32 = 0.20;
pub(crate) const CANDY_WRECKING_DEPTH: f32 = 0.25;
pub(crate) const CANDY_INSICULOUS_DEPTH: f32 = 0.30;

/// The counter's tile, which also sets how many cells cover the window — the counts
/// are `ceil(WIN / COURT_TILE_PX)` each way, computed where the map is built.
pub(crate) const COURT_TILE_PX: f32 = COURT_TILE_CELL.x;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::spawning::{ball_machine, candy_machine, tong_machine};
    use crate::test_support::sidecar;
    use crate::types::*;

    /// Every sheet the game declares, beside the machines that play it and the grid its
    /// declared cell must cut the synced PNG into.
    fn every_sheet() -> Vec<(&'static SheetSpec, Vec<ClipStateMachine>, (u32, u32))> {
        let tongs = || vec![tong_machine(Facing::Up), tong_machine(Facing::Down)];
        let ball = || vec![ball_machine(), ClipStateMachine::one_shot(BALL_HURT)];
        let candy = || vec![candy_machine(), ClipStateMachine::one_shot(CANDY_COLLECT)];
        let mut sheets = vec![
            (&TONG_LEFT, tongs(), (4, 7)),
            (&TONG_RIGHT, tongs(), (4, 7)),
            (&BALL_WATER, ball(), (4, 2)),
            (&BALL_ICE, ball(), (4, 2)),
            (&CANDY_MULTIBALL, candy(), (4, 2)),
            (&CANDY_WRECKING, candy(), (4, 2)),
            (&CANDY_INSICULOUS, candy(), (4, 2)),
            (&COURT_TILE, Vec::new(), (1, 1)),
            (&COURT_EDGE, Vec::new(), (1, 1)),
        ];
        for spec in &FOODS {
            sheets.push((&spec.sheet, Vec::new(), (3, 1)));
        }
        sheets
    }

    #[test]
    fn every_sheet_is_measured_inside_its_own_cell() {
        // A transposed or overflowing box still yields a plausible offset, so the
        // measurement itself is checked before anything is derived from it.
        for (spec, _, _) in every_sheet() {
            assert!(spec.is_within_cell(), "{} is measured outside its cell", spec.path);
        }
    }

    #[test]
    fn every_state_plays_a_clip_its_sheet_really_has() {
        // The synced PNGs and their sidecars, read through the engine's own GPU-free load
        // path — the one check that ties the game's tables to the committed art. The
        // declared cell over the real PNG must also cut the sheet into the grid the art
        // really has.
        for (spec, machines, expected_grid) in every_sheet() {
            let prepared = sidecar(spec);
            assert_eq!(
                (prepared.sheet.grid.cols, prepared.sheet.grid.rows),
                expected_grid,
                "{}: the declared {}x{} cell does not cut the PNG into {expected_grid:?}",
                spec.path, spec.cell.x, spec.cell.y
            );
            assert_eq!(prepared.filter, TextureFilter::Nearest, "{}: pixel art", spec.path);

            let clips: Vec<&str> = prepared.sheet.clips.iter().map(|(name, _)| name.as_str()).collect();
            for machine in &machines {
                for (state, row) in machine.states() {
                    assert!(
                        clips.contains(&row.clip.as_str()),
                        "{}: state '{state}' plays '{}', which the sheet does not have ({clips:?})",
                        spec.path, row.clip
                    );
                }
            }
        }
        for spec in &FOODS {
            let clips: Vec<String> = sidecar(&spec.sheet).sheet.clips.into_iter().map(|(name, _)| name).collect();
            for clip in [BRICK_INTACT, BRICK_ARMORED, BRICK_ARMOR_DAMAGED] {
                assert!(clips.iter().any(|name| name == clip), "{} has no '{clip}'", spec.sheet.path);
            }
        }
    }

    #[test]
    fn every_one_shot_clip_plays_once() {
        // A one-shot despawns when its clip finishes, and a looping clip never does: a
        // splash or a collect whose sidecar loops would stay on screen until the next
        // match start drained it.
        let one_shots = [
            (&BALL_WATER, BALL_HURT),
            (&BALL_ICE, BALL_HURT),
            (&CANDY_MULTIBALL, CANDY_COLLECT),
            (&CANDY_WRECKING, CANDY_COLLECT),
            (&CANDY_INSICULOUS, CANDY_COLLECT),
        ];
        for (spec, clip) in one_shots {
            let prepared = sidecar(spec);
            let (_, declared) = prepared
                .sheet
                .clips
                .iter()
                .find(|(name, _)| name == clip)
                .unwrap_or_else(|| panic!("{} has no '{clip}'", spec.path));
            assert!(!declared.looping, "{}: '{clip}' loops", spec.path);
        }
    }

    #[test]
    fn the_two_balls_share_one_body_and_every_brick_is_its_cell() {
        // Spec-level: the pixels behind these numbers are the art batch's gate.
        assert_eq!(BALL_WATER.bounds, BALL_ICE.bounds, "a sheet swap must move nothing");
        assert_eq!(BALL_WATER.cell, BALL_ICE.cell);
        assert_eq!(BALL_WATER.sprite_offset(), BALL_ICE.sprite_offset());
        for spec in &FOODS {
            assert_eq!(spec.sheet.bounds, (Vec2::ZERO, BRICK_CELL), "{}", spec.sheet.path);
            assert_eq!(spec.sheet.sprite_offset(), Vec2::ZERO);
        }
    }

    #[test]
    fn the_colliders_are_the_measured_art() {
        let footprint = |spec: &SheetSpec| spec.bounds.1 - spec.bounds.0;
        // The tong lies on its side: its drawn length is the paddle's width.
        assert_eq!(footprint(&TONG_LEFT), Vec2::new(PADDLE_H, PADDLE_W));
        assert_eq!(footprint(&TONG_RIGHT), Vec2::new(PADDLE_H, PADDLE_W));
        assert_eq!(TONG_LEFT.sprite_offset(), Vec2::ZERO, "the closed tong is centred both ways");
        assert_eq!(footprint(&BALL_WATER).x, BALL_SIZE);
        assert_eq!(BALL_SIZE, BALL_RADIUS * 2.0);
    }

    #[test]
    fn deion_is_the_meatballs_size_on_both_sheets() {
        // A 30 px body in a 32x48 cell, the crest's 18 rows above it: collider radius
        // 15, and the anchor puts the body's centre, not the cell's, on the position.
        for spec in [&BALL_WATER, &BALL_ICE] {
            assert_eq!(spec.cell, Vec2::new(32.0, 48.0), "{}", spec.path);
            assert_eq!(spec.bounds, (Vec2::new(1.0, 18.0), Vec2::new(31.0, 48.0)), "{}", spec.path);
        }
        assert_eq!(BALL_RADIUS, 15.0);
        // The body's centre is 9 px below the cell's centre, so the sprite is drawn
        // 9 px higher than the position.
        assert_eq!(BALL_WATER.sprite_offset(), Vec2::new(0.0, 9.0));
        assert_eq!(SERVE_OFFSET_Y, 28.0);
        assert_eq!(EXTRA_BALL_OFFSET_Y, 42.0);
        assert_eq!(SPLASH_EDGE_INSET, 33.0);
    }

    #[test]
    fn a_chomps_spray_differs_from_both_grips_and_the_splash() {
        for other in [P1_BURST_COLOR, P2_BURST_COLOR, SPLASH_BURST_COLOR] {
            assert_ne!(CHOMP_BURST_COLOR, other);
        }
    }

    #[test]
    fn the_wall_leaves_a_deion_wide_channel_under_the_ceiling() {
        let ceiling_face = WIN_H / 2.0 - WALL_THICKNESS;
        let wall_top = BRICK_TOP_Y + BRICK_CELL.y / 2.0;
        assert_eq!(ceiling_face - wall_top, 46.0, "the flank channels' width");
        assert!(ceiling_face - wall_top > BALL_SIZE, "Deion rides over the wall");
        let flank = PLAYFIELD_HALF_W - (crate::spawning::brick_x(BRICK_COLS - 1) + BRICK_CELL.x / 2.0);
        assert_eq!(flank, 46.0);
        const { assert!(BRICK_GAP < BALL_SIZE, "and threads no gap between bricks") };
    }

    #[test]
    fn the_derived_playfield_numbers() {
        assert_eq!((PADDLE_W, PADDLE_H), (78.0, 22.0));
        assert_eq!(WALL_THICKNESS, 16.0);
        assert_eq!(PLAYFIELD_HALF_W, 384.0);
        assert_eq!(PADDLE_MAX_X, 345.0);
        assert_eq!(BRICK_TOP_Y_2P, 90.0);
        // The tong's art reaches the wall's inner face and stops there.
        assert_eq!(PADDLE_MAX_X + PADDLE_W / 2.0, PLAYFIELD_HALF_W);
    }

    #[test]
    fn each_sheet_draws_at_one_depth_nested_from_the_counter_up() {
        // Batches are drawn whole, ordered by their lowest depth: the nesting order is
        // the draw order, and every depth stays under the engine's particles at 0.5.
        let brick_depths: Vec<f32> = FOODS.iter().map(|spec| spec.depth).collect();
        let highest_brick = brick_depths.iter().copied().fold(f32::MIN, f32::max);
        let lowest_brick = brick_depths.iter().copied().fold(f32::MAX, f32::min);
        let ladder = [
            COURT_TILE_DEPTH,
            WALL_DEPTH,
            lowest_brick,
            highest_brick,
            TONG_LEFT_DEPTH,
            TONG_RIGHT_DEPTH,
            BALL_WATER_DEPTH,
            BALL_ICE_DEPTH,
            CANDY_MULTIBALL_DEPTH,
            CANDY_WRECKING_DEPTH,
            CANDY_INSICULOUS_DEPTH,
        ];
        assert!(ladder.windows(2).all(|pair| pair[0] < pair[1]), "{ladder:?}");
        const { assert!(CANDY_INSICULOUS_DEPTH < 0.5) };
        let mut distinct = brick_depths.clone();
        distinct.sort_by(f32::total_cmp);
        distinct.dedup();
        assert_eq!(distinct.len(), FOODS.len(), "one depth per food sheet");
    }

    #[test]
    fn a_sheet_path_names_its_food() {
        for spec in &FOODS {
            assert_eq!(Food::from_sheet_path(spec.sheet.path), Some(spec.food));
            assert_eq!(spec.food.spec().sheet.path, spec.sheet.path);
        }
        assert_eq!(Food::from_sheet_path("elsewhere/ai_pyramid_donut_64x32.png"), Some(Food::Donut));
        assert_eq!(Food::from_sheet_path("sprites/ai_deion_32.png"), None);
    }
}

// --- the startup cards and the window icon ---------------------------------------
// Synced from deion_assets like every sheet (`assets/sprites/sync.list`).

/// The cards every Insiculous game opens on, in order: the studio's, then the
/// engine's. The engine shows them before `init` (`GameConfig::with_startup_splashes`).
pub(crate) const STARTUP_CARDS: [&str; 2] = [
    "sprites/ai_be_insiculous_320x192.png",
    "sprites/ai_insiculous_2d_cubert_splash_320x192.png",
];
/// The engine's icon: the window's until the game draws one of its own.
pub(crate) const WINDOW_ICON: &str = "sprites/ai_insiculous_2d_cubert_icon_64x64.png";

// --- the title art --------------------------------------------------------------

/// The Food Pyramid's title composition, 480×288, synced from deion_assets.
pub(crate) const TITLE_ART: &str = "sprites/ai_food_pyramid_title_480x288.png";
/// The title menu as the layout needs it: the panel's width, this build's rows, the
/// fit decided on the native build's rows (the web drops Achievements), and what is
/// drawn under the panel. Nothing is drawn under the title panel.
pub(crate) const TITLE_MENU: TitleMenu = TitleMenu {
    panel_width: 380.0,
    rows: crate::menu::TITLE_ITEMS.len(),
    fit_rows: crate::menu::TITLE_ITEMS.len() + cfg!(target_arch = "wasm32") as usize,
    lines_below_panel: 0.0,
};

#[cfg(test)]
mod startup_card_tests {
    use super::*;
    use engine_core::{AssetConfig, AssetManager};

    #[test]
    fn the_startup_cards_are_the_studio_then_the_engine_on_their_contract_backdrops() {
        let assets_directory = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("assets");
        let config = crate::game_config(assets_directory.to_str().expect("the asset path is UTF-8"));
        assert_eq!(config.startup_splashes, STARTUP_CARDS, "the studio's card, then the engine's");
        assert_eq!(config.window_icon.as_deref(), Some(WINDOW_ICON));

        // The corners are BRANDING.md's named fills, which the engine letterboxes each
        // card in; a redrawn backdrop that drifts from the contract fails here. The title
        // art's size is pinned too: its content bottom is measured on that canvas.
        let assets = AssetManager::headless(AssetConfig::from(&config));
        for (path, size, corner) in [
            (STARTUP_CARDS[0], (320, 192), Some([0x14, 0x10, 0x1F, 0xFF])),
            (STARTUP_CARDS[1], (320, 192), Some([0x4A, 0x44, 0x58, 0xFF])),
            (WINDOW_ICON, (64, 64), None),
            (TITLE_ART, (480, 288), Some([0x14, 0x10, 0x1F, 0xFF])),
        ] {
            let image = assets.image_backdrop(path).unwrap_or_else(|| panic!("{path} is synced"));
            assert_eq!((image.size.x, image.size.y), size, "{path}");
            if let Some(corner) = corner {
                assert_eq!(image.corner.to_rgba8(), corner, "{path}");
            }
        }
    }
}


/// Movement feedback ignores slow drift and limits reversal chatter.
pub(crate) const MOVEMENT_SOUND_MIN_SPEED: f32 = 15.0;
pub(crate) const MOVEMENT_SOUND_COOLDOWN: f32 = 0.18;
