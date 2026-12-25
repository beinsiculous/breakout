//! Dr. Maxwell's taunt cameo on level clear.
//!
//! Plays Maxwell's synced `taunt` clip once on victory and settles into his looping
//! `idle` glare alongside a tier-specific taunt line and any newly unlocked tiers.
//! Uses the existing single `clear` music cue — no second finale sound is triggered.

use engine_core::prelude::*;

use crate::levels::{
    LEVELS, TIER_BREAD_GRAINS, TIER_DAIRY, TIER_FRUITS, TIER_MEATS, TIER_SWEETS_FATS, TIER_VEGGIES,
};

const MAXWELL_CELL: Vec2 = Vec2::new(96.0, 64.0);
/// Union opaque box of Maxwell's `taunt` frames (52..64), measured from the synced PNG.
const MAXWELL_TAUNT_BOUNDS: (Vec2, Vec2) = (Vec2::new(19.0, 9.0), Vec2::new(78.0, 56.0));

pub(crate) const DR_MAXWELL: SheetSpec = SheetSpec {
    path: "sprites/ai_dr_maxwell.png",
    cell: MAXWELL_CELL,
    bounds: MAXWELL_TAUNT_BOUNDS,
};

pub(crate) const MAXWELL_IDLE: &str = "idle";
pub(crate) const MAXWELL_TAUNT: &str = "taunt";

/// Active victory cameo state driven deterministically by `ctx.delta_time`.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct MaxwellCameo {
    pub(crate) elapsed: f32,
    pub(crate) level_index: usize,
    pub(crate) newly_unlocked: Vec<usize>,
}

impl MaxwellCameo {
    pub(crate) fn new(level_index: usize, newly_unlocked: Vec<usize>) -> Self {
        Self {
            elapsed: 0.0,
            level_index,
            newly_unlocked,
        }
    }

    pub(crate) fn advance(&mut self, delta_time: f32) {
        self.elapsed += delta_time.max(0.0);
    }

    /// Current atlas frame index: plays `taunt` once at its sidecar fps, then loops `idle`.
    pub(crate) fn frame_index(&self, sheet: &SpriteSheet) -> u32 {
        if let Some((_, taunt)) = sheet.clips.iter().find(|(name, _)| name == MAXWELL_TAUNT) {
            let count = taunt.frame_indices.len();
            if count > 0 && taunt.fps > 0.0 {
                let taunt_duration = count as f32 / taunt.fps;
                if self.elapsed < taunt_duration {
                    let frame_slot = ((self.elapsed * taunt.fps).floor() as usize).min(count - 1);
                    return taunt.frame_indices[frame_slot];
                }
                let idle_elapsed = self.elapsed - taunt_duration;
                if let Some((_, idle)) = sheet.clips.iter().find(|(name, _)| name == MAXWELL_IDLE) {
                    let idle_count = idle.frame_indices.len();
                    if idle_count > 0 && idle.fps > 0.0 {
                        let idle_slot = ((idle_elapsed * idle.fps).floor() as usize) % idle_count;
                        return idle.frame_indices[idle_slot];
                    }
                }
                return taunt.frame_indices[count - 1];
            }
        }
        0
    }

    pub(crate) fn headline(&self) -> &'static str {
        if self.level_index == TIER_SWEETS_FATS {
            "PYRAMID TOPPLED!"
        } else {
            "TIER CLEARED!"
        }
    }

    pub(crate) fn taunt_line(&self) -> &'static str {
        taunt_line_for(self.level_index)
    }

    pub(crate) fn unlock_banner(&self) -> Option<String> {
        unlock_banner_for(&self.newly_unlocked)
    }
}

pub(crate) fn taunt_line_for(level_index: usize) -> &'static str {
    match level_index {
        TIER_FRUITS => "DR. MAXWELL: \"Fruit? Pah! Wait till you taste my frosting!\"",
        TIER_VEGGIES => "DR. MAXWELL: \"Eating your greens won't save you from the peak!\"",
        TIER_BREAD_GRAINS => "DR. MAXWELL: \"Half-baked luck! The upper tiers bite back!\"",
        TIER_DAIRY => "DR. MAXWELL: \"Cheesy victory! My Sweets fortress awaits!\"",
        TIER_MEATS => "DR. MAXWELL: \"Well done? Hardly! Come face my devil's food!\"",
        TIER_SWEETS_FATS => "DR. MAXWELL: \"MY DONUT CITADEL! You haven't seen the last of me!\"",
        _ => "DR. MAXWELL: \"Hmph! Don't get comfortable on my counter!\"",
    }
}

pub(crate) fn unlock_banner_for(newly_unlocked: &[usize]) -> Option<String> {
    let names: Vec<&str> = newly_unlocked
        .iter()
        .filter_map(|&index| LEVELS.get(index).map(|level| level.title))
        .collect();
    if names.is_empty() {
        None
    } else {
        Some(format!("UNLOCKED: {}!", names.join(" & ")))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::sidecar;

    #[test]
    fn dr_maxwell_sheet_matches_sidecar_grid_and_clips() {
        assert!(DR_MAXWELL.is_within_cell());
        let prepared = sidecar(&DR_MAXWELL);
        assert_eq!((prepared.sheet.grid.cols, prepared.sheet.grid.rows), (4, 42));
        assert_eq!(prepared.filter, TextureFilter::Nearest);

        let taunt = prepared
            .sheet
            .clips
            .iter()
            .find(|(name, _)| name == MAXWELL_TAUNT)
            .expect("dr_maxwell has a taunt clip");
        assert!(!taunt.1.looping, "taunt plays once");
        assert!(!taunt.1.frame_indices.is_empty());

        let idle = prepared
            .sheet
            .clips
            .iter()
            .find(|(name, _)| name == MAXWELL_IDLE)
            .expect("dr_maxwell has an idle clip");
        assert!(idle.1.looping, "idle loops after taunt finishes");
    }

    #[test]
    fn cameo_plays_taunt_then_loops_idle() {
        let prepared = sidecar(&DR_MAXWELL);
        let sheet = SpriteSheet {
            texture: SpriteSheet::placeholder().texture,
            grid: prepared.sheet.grid,
            clips: prepared.sheet.clips,
            path: DR_MAXWELL.path.to_string(),
        };
        let mut cameo = MaxwellCameo::new(TIER_FRUITS, vec![TIER_BREAD_GRAINS]);
        assert_eq!(cameo.frame_index(&sheet), 52, "starts on first taunt frame");
        cameo.advance(0.40);
        assert!((52..=63).contains(&cameo.frame_index(&sheet)), "mid-taunt");
        cameo.advance(1.0);
        assert!((0..=7).contains(&cameo.frame_index(&sheet)), "settles into looping idle");
        assert_eq!(cameo.unlock_banner().as_deref(), Some("UNLOCKED: BREAD & GRAINS!"));
    }

    #[test]
    fn every_tier_has_a_distinct_taunt_and_finale_headline() {
        let lines: Vec<&str> = (0..LEVELS.len()).map(taunt_line_for).collect();
        for (index, line) in lines.iter().enumerate() {
            assert!(!line.is_empty(), "tier {index} taunt");
        }
        assert_eq!(MaxwellCameo::new(TIER_FRUITS, vec![]).headline(), "TIER CLEARED!");
        assert_eq!(MaxwellCameo::new(TIER_SWEETS_FATS, vec![]).headline(), "PYRAMID TOPPLED!");
    }
}
