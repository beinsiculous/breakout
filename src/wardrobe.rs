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
        update.consumed
    }
}
