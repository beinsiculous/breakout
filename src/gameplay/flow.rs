//! Match state transitions, win detection, and entity visibility.

use engine_core::prelude::*;
use crate::chaos_theme::theme_for;
use crate::constants::STARTING_LIVES;
use crate::spawning::backdrop_color;
use crate::types::*;

/// High-score board a session records into (see docs/WEB_SAVES.md: mode
/// strings are game-defined, lowercase, stable).
pub(crate) fn score_mode(mode: GameMode) -> &'static str {
    match mode {
        GameMode::SinglePlayer => "single",
        GameMode::TwoPlayerCoop => "coop",
    }
}

/// Who serves after a lost ball: in co-op the side that lost it redeems;
/// solo always serves from the bottom (there is no top paddle).
pub(crate) fn serve_side_after_loss(mode: GameMode, lost_past: PaddleSide) -> PaddleSide {
    match mode {
        GameMode::SinglePlayer => PaddleSide::Bottom,
        GameMode::TwoPlayerCoop => lost_past,
    }
}

impl BreakoutGame {
    /// State transitions during a match. Either player's primary action
    /// (Space/Enter/click/pad A) launches or restarts. Menu (Escape/pad
    /// Start) during Serving/Playing is handled by the pause gate upstream;
    /// GameOver keeps the direct exit to the title screen.
    pub(super) fn handle_state_input(&mut self, ctx: &mut GameContext) {
        let launch = ctx.players.for_match(self.mode == GameMode::SinglePlayer).just_activated_any(GameAction::Action1, ctx.input);
        let menu = ctx.players.just_activated_any(GameAction::Menu, ctx.input);

        match &self.state {
            GameState::Serving => {
                if launch {
                    self.launch_balls(ctx);
                }
            }
            GameState::GameOver { .. } => {
                if launch {
                    self.start_game(ctx);
                } else if menu {
                    self.return_to_level_select(ctx.world);
                }
            }
            _ => {}
        }
    }

    pub(super) fn check_win_condition(&mut self, ctx: &mut GameContext) {
        if !matches!(self.state, GameState::Playing | GameState::Serving) { return; }
        if !match_bricks(ctx.world).is_empty() { return; }

        self.destroy_all_balls(ctx.world);
        self.destroy_all_pickups(ctx.world);
        self.wrecking.stop();
        self.pickup_callout = None;
        self.unlock_win_achievements(ctx);
        let _ = ctx.scores.submit(score_mode(self.mode), self.score as u64);
        let newly_unlocked = self.progress.record_clear(self.selected_level);
        self.maxwell_cameo = Some(crate::cameo::MaxwellCameo::new(
            self.selected_level,
            newly_unlocked,
        ));
        self.state = GameState::GameOver { won: true };
        self.music.clear(ctx);
        ctx.emit_room_cue(&RoomCue::haptic(PlayerId::P1, "score"));
        if self.mode == GameMode::TwoPlayerCoop {
            ctx.emit_room_cue(&RoomCue::haptic(PlayerId::P2, "score"));
        }
    }

    pub(crate) fn return_to_level_select(&mut self, world: &mut World) {
        self.progress.refresh_from_disk();
        let next_selection = match &self.maxwell_cameo {
            Some(cameo) => self
                .progress
                .next_suggested_level(cameo.level_index, &cameo.newly_unlocked),
            None => self.selected_level,
        };
        self.music.reset_movement();
        self.destroy_all_balls(world);
        self.destroy_all_pickups(world);
        self.clear_transient_visuals(world);
        self.wrecking.stop();
        self.maxwell_cameo = None;
        self.pickup_callout = None;
        self.locked_feedback = 0.0;
        self.rest_tongs(world);
        self.state = GameState::LevelSelect {
            selection: next_selection as u8,
        };
    }

    pub(crate) fn reset_to_title(&mut self, world: &mut World) {
        self.music.reset_movement();
        self.destroy_all_balls(world);
        self.destroy_all_pickups(world);
        self.clear_transient_visuals(world);
        self.wrecking.stop();
        self.maxwell_cameo = None;
        self.pickup_callout = None;
        self.locked_feedback = 0.0;
        self.rest_tongs(world);
        self.state = GameState::TitleScreen { selection: 0 };
    }

    /// Clear non-ECS match state and rebind persistent playfield handles after
    /// the editor restores `ctx.world` to its pre-Play snapshot. Never spawns
    /// or removes entities so authored scenes and kept paused edits stay intact.
    pub(crate) fn reset_after_editor_stop(&mut self, ctx: &mut GameContext) {
        self.pause.close();
        self.settings_menu.close();
        if let Some(wardrobe) = &mut self.wardrobe {
            wardrobe.close(ctx);
        }
        self.physics.clear();
        self.music.reset_movement();
        self.ball = None;
        self.extra_balls.clear();
        self.chomped.clear();
        self.pickups = Pickups::new();
        self.wrecking.stop();
        self.transient_visuals.clear();
        self.score = 0;
        self.lives = STARTING_LIVES;
        self.combo = 0;
        self.speed_mult = 1.0;
        self.serving_side = PaddleSide::Bottom;
        self.tongs = DEFAULT_TONGS;
        self.paddle_targets_x = [0.0; 2];
        self.paddle_body_positions_x = [0.0; 2];
        self.bite_button_was_down = false;
        self.locked_feedback = 0.0;
        self.maxwell_cameo = None;
        self.pickup_callout = None;
        self.state = GameState::TitleScreen { selection: 0 };
        self.rebind_persistent_entities(ctx.world);
    }

    fn rebind_persistent_entities(&mut self, world: &World) {
        let entities = world.entities();
        let live = |handle: Option<EntityId>| handle.filter(|entity| entities.contains(entity));
        self.court = live(self.initial_playfield.court);
        self.backdrop = live(self.initial_playfield.backdrop);
        self.paddle = live(self.initial_playfield.paddle);
        self.paddle_top = live(self.initial_playfield.paddle_top);
        self.tong = live(self.initial_playfield.tong);
        self.tong_top = live(self.initial_playfield.tong_top);
        self.bottom_sensor = live(self.initial_playfield.bottom_sensor);
        self.top_sensor = live(self.initial_playfield.top_sensor);
        self.walls = self
            .initial_playfield
            .walls
            .iter()
            .copied()
            .filter(|entity| entities.contains(entity))
            .collect();
        self.wall_strips = self
            .initial_playfield
            .wall_strips
            .iter()
            .copied()
            .filter(|entity| entities.contains(entity))
            .collect();
    }

    /// Put each tong back at rest, closed in the facing it holds, and ask each jaw for
    /// nothing but shut — a scowl or a bite a quit interrupted does not resume under the
    /// menus.
    pub(crate) fn rest_tongs(&mut self, world: &mut World) {
        self.hold_jaws_shut();
        for (tong, side) in [(self.tong, PaddleSide::Bottom), (self.tong_top, PaddleSide::Top)] {
            let Some(tong) = tong else { continue };
            let rest = tong_state(TONG_CLOSED, self.tongs[side.index()].facing);
            if let Some(machine) = world.get_mut::<ClipStateMachine>(tong) {
                let _ = machine.transition_to(&rest);
            }
        }
    }

    /// Give the backdrop grid the chosen chaos mode's colour. The level pick is the only
    /// thing that changes the mode, and it happens after `init()` spawned the backdrop,
    /// so the colour it was born with is the boot mode's.
    pub(crate) fn apply_backdrop_theme(&self, world: &mut World) {
        let color = backdrop_color(&theme_for(self.chaos_mode));
        if let Some(backdrop) = self.backdrop {
            if let Some(grid) = world.get_mut::<GridBackdrop>(backdrop) {
                grid.color = color;
            }
        }
    }

    /// Drop every detached one-shot. An id the world has already dropped — a splash
    /// whose `hurt` ran out — is skipped: the id is generational, so a stale entry can
    /// never remove anything else.
    pub(crate) fn clear_transient_visuals(&mut self, world: &mut World) {
        for entity in self.transient_visuals.drain(..) {
            world.remove_entity(&entity).ok();
        }
    }

    /// Gameplay sprites only render during a match — the menus get the bare counter
    /// and the grid over it, which stay up the way Tong's court does.
    pub(crate) fn update_entity_visibility(&self, ctx: &mut GameContext) {
        let visible = !matches!(
            self.state,
            GameState::TitleScreen { .. } | GameState::LevelSelect { .. } | GameState::Achievements
        );
        let entities = [self.tong, self.tong_top, self.ball].into_iter().flatten()
            .chain(self.extra_balls.iter().copied())
            .chain(self.wall_strips.iter().copied())
            .chain(match_bricks(ctx.world))
            .chain(self.pickups.entities().collect::<Vec<_>>())
            .chain(self.transient_visuals.iter().copied())
            .collect::<Vec<_>>();
        set_sprites_visible(ctx.world, entities, visible);
    }
}
