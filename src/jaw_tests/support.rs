//! Fixtures for exercising the tong's jaw with real physics and animation.

use engine_core::prelude::*;
use engine_core::test_support::{GameHarness, InputEvent};

use crate::jaw::{tong_body_collider, JawPose};
use crate::test_support::{harness, launch, paddle_of, state_of, FRAME};
use crate::types::{BreakoutGame, Facing, GameMode, PaddleSide, TONG_OPEN};

pub(super) fn press(key: KeyCode) -> InputEvent {
    InputEvent::KeyPressed(key)
}

pub(super) fn release(key: KeyCode) -> InputEvent {
    InputEvent::KeyReleased(key)
}

fn tong_of(harness: &GameHarness<BreakoutGame>, side: PaddleSide) -> EntityId {
    match side {
        PaddleSide::Bottom => harness.game().tong.expect("the bottom tong"),
        PaddleSide::Top => harness.game().tong_top.expect("co-op's top tong"),
    }
}

pub(super) fn clip_of(harness: &GameHarness<BreakoutGame>, side: PaddleSide) -> String {
    let (clip, _) = Facing::split(&state_of(harness.world(), tong_of(harness, side)))
        .map(|(clip, facing)| (clip.to_string(), facing))
        .expect("a tong state names its facing");
    clip
}

/// The clip and clip-relative frame a tong's animation is drawing.
pub(super) fn drawn(harness: &GameHarness<BreakoutGame>, side: PaddleSide) -> (String, usize) {
    let animation = harness.world().get::<SpriteAnimation>(tong_of(harness, side)).expect("the tong animates");
    (animation.current_clip.clone().expect("a clip is playing"), animation.current_frame)
}

pub(super) fn shape_of(harness: &GameHarness<BreakoutGame>, side: PaddleSide) -> ColliderShape {
    harness.world().get::<Collider>(paddle_of(harness, side)).expect("the body collides").shape.clone()
}

/// Step with `events` on the first frame until `side`'s tong rests in `clip`, returning
/// every clip it was in along the way, the resting one last.
pub(super) fn step_until_resting(
    harness: &mut GameHarness<BreakoutGame>,
    side: PaddleSide,
    clip: &str,
    events: &[InputEvent],
) -> Vec<String> {
    let mut seen = vec![clip_of(harness, side)];
    harness.step(FRAME, events);
    for _ in 0..90 {
        let now = clip_of(harness, side);
        if seen.last() != Some(&now) {
            seen.push(now.clone());
        }
        if now == clip {
            return seen;
        }
        harness.step(FRAME, &[]);
    }
    panic!("{side:?}'s tong never rested {clip}; it went {seen:?}");
}

/// A match in play with no ball on the field, its tongs rested open after the launch:
/// the jaw alone, with nothing to hit.
pub(super) fn open_and_empty(mode: GameMode) -> GameHarness<BreakoutGame> {
    let mut harness = harness(mode, 0);
    launch(&mut harness);
    harness.context(|game, ctx| game.destroy_all_balls(ctx.world));
    step_until_resting(&mut harness, PaddleSide::Bottom, TONG_OPEN, &[]);
    harness
}

pub(super) fn a_fresh_ball(harness: &mut GameHarness<BreakoutGame>) -> EntityId {
    harness.context(|game, ctx| {
        let ball = game.spawn_ball(ctx.world, "Deion", Vec2::new(0.0, 0.0));
        game.ball = Some(ball);
        ball
    })
}

pub(super) fn velocity_of(harness: &GameHarness<BreakoutGame>, ball: EntityId) -> Vec2 {
    harness.game().physics.get_body_velocity(ball).expect("the ball has a body").0
}

/// How far a pose's field-side collider rises over the paddle's centre at the paddle's
/// centre line, where the arm crosses it: what a ball dropped at the paddle's centre
/// meets first.
pub(super) fn arm_top_over_centre(pose: JawPose) -> f32 {
    match tong_body_collider(pose, Facing::Up, PaddleSide::Bottom) {
        ColliderShape::CapsuleX { radius, .. } => radius,
        ColliderShape::Compound(parts) => match &parts[0] {
            ColliderShape::Capsule { a, b, radius } => {
                let along = a.x / (a.x - b.x);
                a.y + (b.y - a.y) * along + radius
            }
            other => panic!("an arm is a capsule, not {other:?}"),
        },
        other => panic!("{pose:?} is a compound, not {other:?}"),
    }
}

/// The field-side surface of `pose`'s arm over `x`, for the tong on `side` facing `facing`:
/// where a ball dropped onto the arm there meets it.
pub(super) fn arm_surface_at(pose: JawPose, facing: Facing, side: PaddleSide, x: f32) -> f32 {
    match tong_body_collider(pose, facing, side) {
        ColliderShape::Compound(parts) => match &parts[0] {
            ColliderShape::Capsule { a, b, radius } => {
                let centre = a.y + (b.y - a.y) * (x - a.x) / (b.x - a.x);
                match side {
                    PaddleSide::Bottom => centre + radius,
                    PaddleSide::Top => centre - radius,
                }
            }
            other => panic!("an arm is a capsule, not {other:?}"),
        },
        other => panic!("{pose:?} is a compound, not {other:?}"),
    }
}
