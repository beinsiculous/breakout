//! Update the live jaw without rebuilding its clip machine or its collider.
use crate::{grips, types::*};
use engine_core::{players_menu::Entry, prelude::*};

impl BreakoutGame {
    pub(crate) fn human_seats(&self) -> [bool; 2] {
        [true, self.mode == GameMode::TwoPlayerCoop]
    }

    pub(crate) fn open_players(&mut self, ctx: &mut GameContext, entry: Entry) {
        if let Some(players) = &mut self.wardrobe {
            players.open(ctx, entry);
        }
    }

    /// Start the chosen level, first asking whoever has no code or color yet.
    pub(crate) fn start_when_players_are_ready(&mut self, ctx: &mut GameContext) {
        let humans = self.human_seats();
        if self.wardrobe.as_mut().is_none_or(|players| players.ready_to_play(ctx, humans)) {
            self.start_game(ctx);
        }
    }

    /// Seat the players of the match that is starting, with their own tongs.
    pub(crate) fn seat_players(&mut self, ctx: &mut GameContext) {
        let humans = self.human_seats();
        if let Some(players) = &mut self.wardrobe {
            players.begin_match(ctx, humans);
            grips::fit(ctx.world, players, &mut self.sheets, [self.tong, self.tong_top]);
        }
    }

    pub(crate) fn update_players(&mut self, ctx: &mut GameContext) -> bool {
        let humans = self.human_seats();
        let Some(players) = &mut self.wardrobe else {
            return false;
        };
        let update = players.update(ctx, humans);
        if update.refresh {
            let paddles = [self.tong, self.tong_top];
            grips::fit(ctx.world, players, &mut self.sheets, paddles);
        }
        if update.begin {
            self.start_game(ctx);
        }
        update.consumed
    }
}
