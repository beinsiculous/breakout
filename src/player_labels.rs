//! The rails leave both chomp lanes clear, including during a co-op power-up.
use crate::chaos_theme::theme_for;
use crate::constants::{PADDLE_W, PREVIEW_TURN, RAIL_HEIGHT, WIN_H, WIN_W, WRECKING_LABEL_COLOR};
use crate::gameplay::entity_position;
use crate::types::*;
use engine_core::{players::SeatIdentities, players_menu::markers, prelude::*};

const PANEL: Color = Color::new(0.075, 0.06, 0.12, 0.97);
const INK: Color = Color::new(1., 0.96, 0.82, 1.);

fn caption(ui: &mut UIContext, text: &str, area: Rect, tint: Color, target_size: f32) {
    let width = ui.measure_text_styled(text, target_size).x;
    let size = target_size * ((area.width - 4.) / width.max(1.)).min(1.);
    ui.label_in_bounds_styled(text, area, TextAlign::Center, tint, size, 0.);
}

fn plate(view: Rect, camera: &Camera, point: Vec2, index: usize, rail_height: f32) -> Option<Rect> {
    let center = camera.world_to_screen(point).round();
    let half_width = PADDLE_W * 0.5 * camera.zoom;
    if !view.expand(half_width).contains(center)
        || center.y < view.top() + rail_height + 9.
        || center.y > view.bottom() - rail_height - 9.
        || view.width < 160.
    {
        return None;
    }
    let distance = half_width + 19.;
    let offset = if index == 0 { -distance } else { distance };
    for side in [offset, -offset] {
        let mark = Rect::centered(center + Vec2::X * side, Vec2::new(26., 18.));
        if mark.left() >= view.left() && mark.right() <= view.right() {
            return Some(mark);
        }
    }
    None
}

impl BreakoutGame {
    fn draw_identity(&self, ui: &mut UIContext, identities: &SeatIdentities, index: usize, area: Rect, rail_height: f32) {
        let Some(players) = &self.wardrobe else {
            return;
        };
        let sheet = players.equipped(index);
        let state = tong_state(TONG_OPEN, DEFAULT_TONGS[index].facing);
        let frame = sheet
            .clips
            .iter()
            .find(|(key, _)| key == &state)
            .and_then(|(_, clip)| clip.frame_indices.first())
            .copied()
            .unwrap_or(0);
        ui.image_region_rotated(
            Rect::new(area.x + 2., area.y, 24., rail_height),
            sheet.texture.id,
            Color::WHITE,
            sheet.grid.uv_rect(frame),
            PREVIEW_TURN,
        );
        let number = Rect::new(area.x + 28., area.y, 24., rail_height);
        let seat = PlayerId(index as u8);
        caption(ui, &identities.label(seat), number, identities.color(seat).color(), 15.);
        let rest = Rect::new(number.right() + 2., area.y, area.width - 54., rail_height);
        if let Some(name) = players.label(index) {
            engine_core::players_menu::names::draw_name(ui, &name, rest, TextAlign::Left, INK);
        }
    }

    pub(crate) fn draw_rails(&self, ctx: &mut GameContext) {
        let visible = ctx.game_ui_bounds();
        let view = Rect::centered(
            visible.center(),
            visible.size().min(Vec2::new(WIN_W, WIN_H)),
        );
        let scaled = ctx.touch.menu_scale() > 1.0;
        let text_size = ctx.touch.hud_font_size(15., 12.);
        let rail_height = if scaled {
            (text_size + 3.).clamp(RAIL_HEIGHT, 28.)
        } else {
            RAIL_HEIGHT
        };
        if view.width < 200. || view.height < rail_height * 2. {
            return;
        }
        let coop = self.mode == GameMode::TwoPlayerCoop;
        let tongs = [self.tong, self.tong_top];
        let camera = ctx.game_ui_camera();
        let plates = [0, 1].map(|index| {
            let position = entity_position(ctx.world, tongs[index]?)?;
            plate(view, &camera, position, index, rail_height)
        });
        markers::draw_seats(ctx.ui, plates, ctx.identities);
        let top = Rect::new(view.x, view.y, view.width, rail_height);
        let bottom = Rect::new(view.x, view.bottom() - rail_height, view.width, rail_height);
        ctx.ui.rect(top, PANEL);
        ctx.ui.rect(bottom, PANEL);
        let score = format!("SCORE {}", self.score);
        let lives = format!("LIVES {}", "* ".repeat(self.lives as usize).trim_end());
        if scaled {
            let cell = view.width / 3.;
            let top_column = |index: usize| {
                Rect::new(top.x + index as f32 * cell, top.y, cell, rail_height)
            };
            let bottom_column = |index: usize| {
                Rect::new(bottom.x + index as f32 * cell, bottom.y, cell, rail_height)
            };
            caption(ctx.ui, &score, top_column(0), INK, text_size);
            if coop {
                caption(ctx.ui, "CO-OP", top_column(1), INK, text_size);
            } else {
                self.draw_identity(ctx.ui, ctx.identities, 0, top_column(1), rail_height);
            }
            caption(ctx.ui, &lives, top_column(2), INK, text_size);
            if self.combo >= 3 {
                caption(
                    ctx.ui,
                    &format!("COMBO x{}", self.combo),
                    bottom_column(0),
                    INK,
                    text_size,
                );
            } else if coop {
                self.draw_identity(ctx.ui, ctx.identities, 0, bottom_column(0), rail_height);
            }
            let theme = theme_for(self.chaos_mode);
            if let Some(banner) = theme.banner_text {
                let color = theme.banner_color;
                caption(
                    ctx.ui,
                    banner,
                    bottom_column(1),
                    Color::new(color.x, color.y, color.z, color.w),
                    text_size,
                );
            }
            if self.wrecking_active() {
                let color = WRECKING_LABEL_COLOR;
                let label = wrecking_rail_label(self.pickup_callout, self.wrecking.remaining());
                caption(
                    ctx.ui,
                    &label,
                    bottom_column(2),
                    Color::new(color.x, color.y, color.z, color.w),
                    text_size,
                );
            } else if let Some((_, callout, _)) = self.pickup_callout {
                let color = WRECKING_LABEL_COLOR;
                caption(
                    ctx.ui,
                    callout,
                    bottom_column(2),
                    Color::new(color.x, color.y, color.z, color.w),
                    text_size,
                );
            } else if coop {
                self.draw_identity(ctx.ui, ctx.identities, 1, bottom_column(2), rail_height);
            }
            return;
        }
        let width = 0.41 * view.width;
        let column = |line: Rect, index: usize| {
            let cell = (view.width - width) / 3.;
            Rect::new(
                line.x + width + index as f32 * cell,
                line.y,
                cell,
                rail_height,
            )
        };
        self.draw_identity(ctx.ui, ctx.identities, 0, Rect::new(bottom.x, bottom.y, width, rail_height), rail_height);
        if coop {
            self.draw_identity(ctx.ui, ctx.identities, 1, Rect::new(top.x, top.y, width, rail_height), rail_height);
        }
        caption(ctx.ui, &score, column(top, 0), INK, text_size);
        if coop {
            caption(ctx.ui, "CO-OP", column(top, 1), INK, text_size);
        }
        caption(ctx.ui, &lives, column(top, 2), INK, text_size);
        if self.combo >= 3 {
            caption(
                ctx.ui,
                &format!("COMBO x{}", self.combo),
                column(bottom, 0),
                INK,
                text_size,
            );
        }
        let theme = theme_for(self.chaos_mode);
        if let Some(banner) = theme.banner_text {
            let color = theme.banner_color;
            caption(
                ctx.ui,
                banner,
                column(bottom, 1),
                Color::new(color.x, color.y, color.z, color.w),
                text_size,
            );
        }
        if self.wrecking_active() {
            let color = WRECKING_LABEL_COLOR;
            let label = wrecking_rail_label(self.pickup_callout, self.wrecking.remaining());
            caption(
                ctx.ui,
                &label,
                column(bottom, 2),
                Color::new(color.x, color.y, color.z, color.w),
                text_size,
            );
        } else if let Some((_, callout, _)) = self.pickup_callout {
            let color = WRECKING_LABEL_COLOR;
            caption(
                ctx.ui,
                callout,
                column(bottom, 2),
                Color::new(color.x, color.y, color.z, color.w),
                text_size,
            );
        }
    }
}

fn wrecking_rail_label(
    pickup_callout: Option<(PickupKind, &'static str, f32)>,
    remaining: f32,
) -> String {
    match pickup_callout {
        Some((PickupKind::Wrecking | PickupKind::Insiculous, callout, _)) => {
            format!("{callout} {remaining:.1}s")
        }
        _ => format!("WRECKING {remaining:.1}s"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_multiball_callout_never_relabels_an_active_wrecking_timer() {
        assert_eq!(
            wrecking_rail_label(Some((PickupKind::Multiball, "CURD SPLIT", 1.5)), 7.8),
            "WRECKING 7.8s"
        );
        assert_eq!(
            wrecking_rail_label(Some((PickupKind::Wrecking, "FROZEN CHURN", 1.5)), 7.8),
            "FROZEN CHURN 7.8s"
        );
        assert_eq!(
            wrecking_rail_label(Some((PickupKind::Insiculous, "TRIPLE SCOOP", 1.5)), 7.8),
            "TRIPLE SCOOP 7.8s"
        );
        assert_eq!(wrecking_rail_label(None, 7.8), "WRECKING 7.8s");
    }

    #[test]
    fn a_side_label_stays_clear_of_the_rotated_grip_in_a_zoomed_scene() {
        let camera = Camera::new(Vec2::new(-45., 12.), Vec2::new(900., 610.)).with_zoom(1.5);
        let view = Rect::new(200., 110., 500., 330.);
        for (index, point) in [Vec2::new(-173., -48.), Vec2::new(89., 118.)]
            .into_iter()
            .enumerate()
        {
            let label = plate(view, &camera, point, index, RAIL_HEIGHT).unwrap();
            let center = camera.world_to_screen(point);
            assert!(view.contains(label.center()));
            assert!((label.center().y - center.y).abs() < 0.01);
            assert!(!label.expand(PADDLE_W * camera.zoom * 0.5).contains(center));
        }
        assert!(plate(view, &camera, Vec2::new(300., 0.), 1, RAIL_HEIGHT).is_none());
    }
}
