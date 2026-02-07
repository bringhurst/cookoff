use macroquad::prelude::*;

use crate::constants::*;
use crate::quest::QuestId;
use crate::world::Area;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NpcKind {
    MrBussin,
    OhioSteve,
    GrandmaW,
    SalAMander,
    DefaultSkinDan,
    EmperorBrainrot,
}

pub struct Npc {
    pub kind: NpcKind,
    pub x: f32,
    pub y: f32,
    pub area: Area,
    pub name: &'static str,
    pub quest_id: Option<QuestId>,
    pub idle_lines: Vec<&'static str>,
}

impl Npc {
    pub fn center(&self) -> Vec2 {
        vec2(self.x + TILE_SIZE / 2.0, self.y + TILE_SIZE / 2.0)
    }

    pub fn rect(&self) -> Rect {
        Rect::new(
            self.x + (TILE_SIZE - NPC_SIZE) / 2.0,
            self.y + (TILE_SIZE - NPC_SIZE) / 2.0,
            NPC_SIZE,
            NPC_SIZE,
        )
    }

    pub fn draw(&self) {
        let cx = self.x + TILE_SIZE / 2.0;
        let cy = self.y + TILE_SIZE / 2.0;
        let t = get_time() as f32;

        // Shadow
        draw_ellipse(cx, cy + 14.0, 10.0, 4.0, 0.0, COLOR_SHADOW);

        // Idle bob
        let idle_bob = (t * 2.0).sin() * 1.0;
        let by = cy + idle_bob;

        match self.kind {
            NpcKind::MrBussin => self.draw_mr_bussin(cx, by, t),
            NpcKind::OhioSteve => self.draw_ohio_steve(cx, by, t),
            NpcKind::GrandmaW => self.draw_grandma_w(cx, by, t),
            NpcKind::SalAMander => self.draw_sal_a_mander(cx, by, t),
            NpcKind::DefaultSkinDan => self.draw_default_skin_dan(cx, by, t),
            NpcKind::EmperorBrainrot => self.draw_emperor_brainrot(cx, by, t),
        }

        // Quest exclamation mark (bouncing, glowing)
        if self.quest_id.is_some() {
            let mark_bob = (t * 3.0).sin() * 3.0;
            let glow = 0.3 + (t * 4.0).sin().abs() * 0.3;
            draw_circle(
                cx,
                by - NPC_SIZE / 2.0 - 16.0 + mark_bob,
                8.0,
                Color::new(1.0, 0.9, 0.0, glow),
            );
            draw_text(
                "!",
                cx - 4.0,
                by - NPC_SIZE / 2.0 - 10.0 + mark_bob,
                24.0,
                YELLOW,
            );
        }

        // Name tag with background
        let name_w = self.name.len() as f32 * 5.5;
        draw_rectangle(
            cx - name_w / 2.0 - 3.0,
            self.y + TILE_SIZE + 6.0,
            name_w + 6.0,
            14.0,
            Color::new(0.0, 0.0, 0.0, 0.5),
        );
        draw_text(
            self.name,
            cx - name_w / 2.0,
            self.y + TILE_SIZE + 17.0,
            13.0,
            WHITE,
        );
    }

    fn draw_mr_bussin(&self, cx: f32, by: f32, _t: f32) {
        // Fridge body - tall rounded rectangle
        draw_rectangle(cx - 10.0, by - 12.0, 20.0, 26.0, COLOR_NPC_BUSSIN);
        draw_rectangle_lines(cx - 10.0, by - 12.0, 20.0, 26.0, 1.5, COLOR_NPC_BUSSIN_DARK);

        // Freezer compartment (top)
        draw_rectangle(
            cx - 8.0,
            by - 10.0,
            16.0,
            8.0,
            Color::new(0.68, 0.68, 0.74, 1.0),
        );
        draw_line(
            cx - 8.0,
            by - 2.0,
            cx + 8.0,
            by - 2.0,
            1.5,
            COLOR_NPC_BUSSIN_DARK,
        );

        // Fridge compartment (bottom)
        draw_rectangle(cx - 8.0, by, 16.0, 12.0, Color::new(0.72, 0.72, 0.78, 1.0));

        // Handle
        draw_rectangle(cx + 5.0, by - 8.0, 2.0, 5.0, DARKGRAY);
        draw_rectangle(cx + 5.0, by + 2.0, 2.0, 8.0, DARKGRAY);

        // Googly eyes on top
        draw_circle(cx - 4.0, by - 15.0, 4.0, WHITE);
        draw_circle(cx + 4.0, by - 15.0, 4.0, WHITE);
        draw_circle(cx - 3.0, by - 15.0, 2.0, BLACK);
        draw_circle(cx + 5.0, by - 15.0, 2.0, BLACK);

        // Little stick arms
        draw_line(cx - 10.0, by + 2.0, cx - 16.0, by - 2.0, 2.0, DARKGRAY);
        draw_line(cx + 10.0, by + 2.0, cx + 16.0, by - 2.0, 2.0, DARKGRAY);
        // Hands
        draw_circle(cx - 16.0, by - 2.0, 2.0, COLOR_NPC_BUSSIN_DARK);
        draw_circle(cx + 16.0, by - 2.0, 2.0, COLOR_NPC_BUSSIN_DARK);

        // Magnets on fridge
        draw_rectangle(cx - 6.0, by + 3.0, 4.0, 4.0, RED);
        draw_rectangle(cx + 1.0, by + 6.0, 3.0, 3.0, Color::new(0.2, 0.5, 0.9, 1.0));

        // "BUSSIN" label
        draw_text(
            "B",
            cx - 3.0,
            by - 4.0,
            10.0,
            Color::new(0.3, 0.3, 0.35, 0.6),
        );
    }

    fn draw_ohio_steve(&self, cx: f32, by: f32, _t: f32) {
        // Boots
        draw_rectangle(
            cx - 6.0,
            by + 10.0,
            5.0,
            5.0,
            Color::new(0.45, 0.28, 0.12, 1.0),
        );
        draw_rectangle(
            cx + 1.0,
            by + 10.0,
            5.0,
            5.0,
            Color::new(0.45, 0.28, 0.12, 1.0),
        );
        // Spurs
        draw_circle(cx - 7.0, by + 13.0, 1.5, GOLD);
        draw_circle(cx + 7.0, by + 13.0, 1.5, GOLD);

        // Legs (jeans)
        draw_rectangle(
            cx - 5.0,
            by + 3.0,
            4.0,
            8.0,
            Color::new(0.3, 0.35, 0.55, 1.0),
        );
        draw_rectangle(
            cx + 1.0,
            by + 3.0,
            4.0,
            8.0,
            Color::new(0.3, 0.35, 0.55, 1.0),
        );

        // Body (flannel shirt)
        draw_rectangle(cx - 8.0, by - 6.0, 16.0, 11.0, COLOR_NPC_OHIO_SHIRT);
        // Vest over flannel
        draw_rectangle(cx - 9.0, by - 6.0, 5.0, 11.0, COLOR_NPC_OHIO_VEST);
        draw_rectangle(cx + 4.0, by - 6.0, 5.0, 11.0, COLOR_NPC_OHIO_VEST);
        // Belt
        draw_rectangle(
            cx - 7.0,
            by + 2.0,
            14.0,
            2.5,
            Color::new(0.35, 0.22, 0.10, 1.0),
        );
        // Belt buckle
        draw_rectangle(cx - 2.0, by + 2.0, 4.0, 2.5, GOLD);

        // Arms
        draw_rectangle(cx - 13.0, by - 4.0, 5.0, 9.0, COLOR_NPC_OHIO_SHIRT);
        draw_rectangle(cx + 8.0, by - 4.0, 5.0, 9.0, COLOR_NPC_OHIO_SHIRT);
        // Hands
        draw_circle(cx - 11.0, by + 5.0, 2.5, Color::new(0.85, 0.68, 0.52, 1.0));
        draw_circle(cx + 11.0, by + 5.0, 2.5, Color::new(0.85, 0.68, 0.52, 1.0));

        // Head
        draw_circle(cx, by - 11.0, 7.0, Color::new(0.85, 0.68, 0.52, 1.0));
        // Stubble
        for dx in [-3.0, -1.0, 1.0, 3.0_f32] {
            draw_circle(cx + dx, by - 7.0, 0.5, Color::new(0.5, 0.35, 0.2, 0.4));
        }
        // Squinty eyes
        draw_line(cx - 4.0, by - 12.0, cx - 1.5, by - 11.5, 1.5, BLACK);
        draw_line(cx + 1.5, by - 12.0, cx + 4.0, by - 11.5, 1.5, BLACK);
        // Mouth (smirk)
        draw_line(
            cx - 2.0,
            by - 8.0,
            cx + 3.0,
            by - 8.5,
            1.0,
            Color::new(0.5, 0.3, 0.2, 1.0),
        );

        // Cowboy hat - wide brim
        draw_ellipse(cx, by - 17.0, 14.0, 4.0, 0.0, BROWN);
        // Hat crown
        draw_rectangle(cx - 7.0, by - 25.0, 14.0, 9.0, BROWN);
        draw_ellipse(
            cx,
            by - 25.0,
            7.0,
            2.5,
            0.0,
            Color::new(0.55, 0.35, 0.18, 1.0),
        );
        // Hat band
        draw_rectangle(
            cx - 7.0,
            by - 18.0,
            14.0,
            2.0,
            Color::new(0.3, 0.18, 0.08, 1.0),
        );
    }

    fn draw_grandma_w(&self, cx: f32, by: f32, t: f32) {
        // Slippers
        draw_ellipse(
            cx - 4.0,
            by + 13.0,
            5.0,
            2.5,
            0.0,
            Color::new(0.75, 0.40, 0.55, 1.0),
        );
        draw_ellipse(
            cx + 4.0,
            by + 13.0,
            5.0,
            2.5,
            0.0,
            Color::new(0.75, 0.40, 0.55, 1.0),
        );

        // Body (short, wider - purple dress)
        draw_rectangle(cx - 10.0, by - 3.0, 20.0, 16.0, COLOR_NPC_GRANDMA);
        // Shawl
        draw_triangle(
            vec2(cx, by - 3.0),
            vec2(cx - 12.0, by + 5.0),
            vec2(cx + 12.0, by + 5.0),
            COLOR_NPC_GRANDMA_SHAWL,
        );
        // Shawl fringe
        for i in 0..5 {
            let fx = cx - 8.0 + i as f32 * 4.0;
            draw_line(fx, by + 5.0, fx, by + 8.0, 1.0, COLOR_NPC_GRANDMA_SHAWL);
        }

        // Arms
        draw_rectangle(cx - 14.0, by - 1.0, 5.0, 8.0, COLOR_NPC_GRANDMA);
        draw_rectangle(cx + 9.0, by - 1.0, 5.0, 8.0, COLOR_NPC_GRANDMA);

        // Wooden spoon in right hand (gently waving)
        let spoon_angle = (t * 1.5).sin() * 0.2;
        let sx = cx + 14.0;
        let sy = by - 2.0;
        draw_line(
            sx,
            sy,
            sx + spoon_angle * 8.0,
            sy - 14.0,
            2.0,
            Color::new(0.6, 0.4, 0.2, 1.0),
        );
        draw_ellipse(
            sx + spoon_angle * 10.0,
            sy - 16.0,
            3.0,
            4.5,
            0.0,
            Color::new(0.55, 0.35, 0.18, 1.0),
        );

        // Head
        draw_circle(cx, by - 8.0, 7.0, Color::new(0.90, 0.75, 0.62, 1.0));

        // Hair bun on top
        draw_circle(cx, by - 17.0, 5.0, COLOR_NPC_GRANDMA_HAIR);
        draw_circle(cx, by - 14.0, 4.0, COLOR_NPC_GRANDMA_HAIR);
        // Hair pin
        draw_line(
            cx - 3.0,
            by - 18.0,
            cx + 3.0,
            by - 16.0,
            1.0,
            Color::new(0.6, 0.5, 0.2, 1.0),
        );

        // Round spectacles with glint
        draw_circle_lines(
            cx - 4.0,
            by - 9.0,
            3.5,
            1.5,
            Color::new(0.4, 0.35, 0.2, 1.0),
        );
        draw_circle_lines(
            cx + 4.0,
            by - 9.0,
            3.5,
            1.5,
            Color::new(0.4, 0.35, 0.2, 1.0),
        );
        // Bridge
        draw_line(
            cx - 0.5,
            by - 9.0,
            cx + 0.5,
            by - 9.0,
            1.0,
            Color::new(0.4, 0.35, 0.2, 1.0),
        );
        // Glint on left lens
        draw_circle(cx - 3.0, by - 10.0, 1.0, Color::new(1.0, 1.0, 1.0, 0.6));
        // Eyes behind glasses
        draw_circle(cx - 4.0, by - 9.0, 1.0, BLACK);
        draw_circle(cx + 4.0, by - 9.0, 1.0, BLACK);
        // Smile
        draw_line(
            cx - 2.0,
            by - 5.0,
            cx,
            by - 4.0,
            1.0,
            Color::new(0.5, 0.3, 0.2, 1.0),
        );
        draw_line(
            cx,
            by - 4.0,
            cx + 2.0,
            by - 5.0,
            1.0,
            Color::new(0.5, 0.3, 0.2, 1.0),
        );
    }

    fn draw_sal_a_mander(&self, cx: f32, by: f32, t: f32) {
        // Tail curving out behind
        let tail_wave = (t * 3.0).sin() * 3.0;
        draw_line(
            cx + 8.0,
            by + 5.0,
            cx + 16.0,
            by + 2.0 + tail_wave,
            3.0,
            COLOR_SAL_BODY,
        );
        draw_line(
            cx + 16.0,
            by + 2.0 + tail_wave,
            cx + 20.0,
            by + 5.0 + tail_wave,
            2.0,
            COLOR_SAL_BODY,
        );

        // Webbed feet
        for dx in [-5.0, 3.0_f32] {
            draw_circle(cx + dx, by + 13.0, 3.0, COLOR_SAL_BODY);
            draw_circle(cx + dx - 2.0, by + 14.0, 1.5, COLOR_SAL_BODY);
            draw_circle(cx + dx + 2.0, by + 14.0, 1.5, COLOR_SAL_BODY);
        }
        // Short legs
        draw_rectangle(cx - 6.0, by + 8.0, 4.0, 6.0, COLOR_SAL_BODY);
        draw_rectangle(cx + 2.0, by + 8.0, 4.0, 6.0, COLOR_SAL_BODY);

        // Elongated body (oval)
        draw_ellipse(cx, by + 2.0, 12.0, 9.0, 0.0, COLOR_SAL_BODY);
        // Belly (lighter)
        draw_ellipse(
            cx,
            by + 4.0,
            8.0,
            5.0,
            0.0,
            Color::new(0.95, 0.80, 0.45, 1.0),
        );

        // Orange/red spots
        draw_circle(cx - 5.0, by - 1.0, 2.0, COLOR_SAL_SPOTS);
        draw_circle(cx + 4.0, by + 1.0, 2.5, COLOR_SAL_SPOTS);
        draw_circle(cx - 2.0, by + 6.0, 1.5, COLOR_SAL_SPOTS);
        draw_circle(cx + 7.0, by + 4.0, 1.5, COLOR_SAL_SPOTS);

        // Head
        draw_ellipse(cx, by - 7.0, 8.0, 6.0, 0.0, COLOR_SAL_BODY);
        // Eyes (big, bulging)
        draw_circle(cx - 4.0, by - 10.0, 3.5, YELLOW);
        draw_circle(cx + 4.0, by - 10.0, 3.5, YELLOW);
        draw_circle(cx - 4.0, by - 10.0, 1.5, BLACK);
        draw_circle(cx + 4.0, by - 10.0, 1.5, BLACK);

        // Forked tongue (animated flick)
        let tongue_out = ((t * 5.0).sin() > 0.5) as i32 as f32;
        if tongue_out > 0.0 {
            let tongue_len = 6.0;
            draw_line(cx, by - 4.0, cx, by - 4.0 + tongue_len, 1.5, RED);
            draw_line(
                cx,
                by - 4.0 + tongue_len,
                cx - 2.0,
                by - 4.0 + tongue_len + 2.0,
                1.0,
                RED,
            );
            draw_line(
                cx,
                by - 4.0 + tongue_len,
                cx + 2.0,
                by - 4.0 + tongue_len + 2.0,
                1.0,
                RED,
            );
        }

        // Chef hat on fire!
        draw_rectangle(cx - 5.0, by - 16.0, 10.0, 3.0, COLOR_PLAYER_HAT);
        draw_rectangle(cx - 4.0, by - 22.0, 8.0, 7.0, COLOR_PLAYER_HAT);
        // Flames on hat
        let f1 = (t * 6.0).sin() * 2.0;
        let f2 = (t * 7.0 + 1.0).sin() * 2.0;
        draw_circle(
            cx - 2.0,
            by - 23.0 + f1,
            3.0,
            Color::new(1.0, 0.5, 0.0, 0.8),
        );
        draw_circle(
            cx + 2.0,
            by - 24.0 + f2,
            3.0,
            Color::new(1.0, 0.3, 0.0, 0.8),
        );
        draw_circle(
            cx,
            by - 25.0 + f1 * 0.5,
            2.5,
            Color::new(1.0, 0.8, 0.0, 0.7),
        );
    }

    fn draw_default_skin_dan(&self, cx: f32, by: f32, _t: f32) {
        // Completely featureless gray humanoid - the joke IS that he's a default skin

        // Legs
        draw_rectangle(cx - 5.0, by + 5.0, 4.0, 10.0, COLOR_DAN_BODY);
        draw_rectangle(cx + 1.0, by + 5.0, 4.0, 10.0, COLOR_DAN_BODY);
        // Feet
        draw_rectangle(cx - 6.0, by + 13.0, 6.0, 3.0, COLOR_DAN_OUTLINE);
        draw_rectangle(cx + 0.0, by + 13.0, 6.0, 3.0, COLOR_DAN_OUTLINE);

        // Body (plain gray)
        draw_rectangle(cx - 8.0, by - 5.0, 16.0, 12.0, COLOR_DAN_BODY);
        draw_rectangle_lines(cx - 8.0, by - 5.0, 16.0, 12.0, 1.0, COLOR_DAN_OUTLINE);

        // T-pose arms (it's a default skin after all)
        draw_rectangle(cx - 18.0, by - 4.0, 11.0, 4.0, COLOR_DAN_BODY);
        draw_rectangle(cx + 7.0, by - 4.0, 11.0, 4.0, COLOR_DAN_BODY);
        draw_rectangle_lines(cx - 18.0, by - 4.0, 11.0, 4.0, 1.0, COLOR_DAN_OUTLINE);
        draw_rectangle_lines(cx + 7.0, by - 4.0, 11.0, 4.0, 1.0, COLOR_DAN_OUTLINE);

        // Head (perfectly round, featureless except eyes)
        draw_circle(cx, by - 10.0, 7.0, COLOR_DAN_BODY);
        draw_circle_lines(cx, by - 10.0, 7.0, 1.0, COLOR_DAN_OUTLINE);

        // Blank dot eyes (unsettling)
        draw_circle(cx - 3.0, by - 11.0, 1.5, BLACK);
        draw_circle(cx + 3.0, by - 11.0, 1.5, BLACK);

        // "DEFAULT" text on chest
        draw_text("DEF", cx - 8.0, by + 4.0, 9.0, COLOR_DAN_OUTLINE);
    }

    fn draw_emperor_brainrot(&self, cx: f32, by: f32, t: f32) {
        // Cape billowing behind
        let cape_wave = (t * 2.0).sin() * 2.0;
        draw_triangle(
            vec2(cx - 8.0, by - 5.0),
            vec2(cx + 8.0, by - 5.0),
            vec2(cx + cape_wave, by + 18.0),
            COLOR_EMPEROR_CAPE,
        );
        // Cape inner lining
        draw_triangle(
            vec2(cx - 5.0, by - 3.0),
            vec2(cx + 5.0, by - 3.0),
            vec2(cx + cape_wave * 0.7, by + 15.0),
            Color::new(0.60, 0.10, 0.25, 1.0),
        );

        // Legs (hidden under robe mostly)
        draw_rectangle(cx - 5.0, by + 8.0, 4.0, 6.0, COLOR_EMPEROR_ROBE);
        draw_rectangle(cx + 1.0, by + 8.0, 4.0, 6.0, COLOR_EMPEROR_ROBE);
        // Evil shoes (pointed)
        draw_triangle(
            vec2(cx - 7.0, by + 14.0),
            vec2(cx - 1.0, by + 14.0),
            vec2(cx - 9.0, by + 12.0),
            Color::new(0.2, 0.05, 0.1, 1.0),
        );
        draw_triangle(
            vec2(cx + 1.0, by + 14.0),
            vec2(cx + 7.0, by + 14.0),
            vec2(cx + 9.0, by + 12.0),
            Color::new(0.2, 0.05, 0.1, 1.0),
        );

        // Royal robe body (large, imposing)
        draw_rectangle(cx - 10.0, by - 5.0, 20.0, 14.0, COLOR_EMPEROR_ROBE);
        // Gold trim
        draw_rectangle(cx - 10.0, by - 5.0, 20.0, 2.0, COLOR_EMPEROR_CROWN);
        draw_rectangle(cx - 10.0, by + 7.0, 20.0, 2.0, COLOR_EMPEROR_CROWN);
        // Center medallion
        draw_circle(cx, by + 1.0, 3.5, COLOR_EMPEROR_CROWN);
        draw_circle(cx, by + 1.0, 2.0, Color::new(0.8, 0.2, 0.1, 1.0));

        // Arms
        draw_rectangle(cx - 14.0, by - 3.0, 5.0, 10.0, COLOR_EMPEROR_ROBE);
        draw_rectangle(cx + 9.0, by - 3.0, 5.0, 10.0, COLOR_EMPEROR_ROBE);

        // Scepter in right hand (topped with microwave icon)
        draw_line(
            cx + 14.0,
            by + 4.0,
            cx + 14.0,
            by - 18.0,
            2.0,
            COLOR_EMPEROR_CROWN,
        );
        // Microwave on top of scepter
        draw_rectangle(cx + 10.0, by - 22.0, 8.0, 6.0, DARKGRAY);
        draw_rectangle(
            cx + 11.0,
            by - 21.0,
            4.0,
            4.0,
            Color::new(0.3, 0.8, 0.3, 0.6),
        );
        draw_circle(cx + 16.0, by - 19.0, 1.0, WHITE);

        // Head (larger)
        draw_circle(cx, by - 10.0, 8.0, Color::new(0.85, 0.65, 0.50, 1.0));

        // Spiral eyes (the brainrot!)
        for eye_x in [cx - 4.0, cx + 4.0] {
            draw_circle(eye_x, by - 11.0, 3.5, Color::new(0.9, 0.85, 0.0, 1.0));
            // Spiral pattern
            let spiral_phase = t * 3.0;
            for i in 0..8 {
                let angle = spiral_phase + i as f32 * 0.8;
                let r = 0.4 + i as f32 * 0.3;
                let sx = eye_x + angle.cos() * r;
                let sy = by - 11.0 + angle.sin() * r;
                draw_circle(sx, sy, 0.6, Color::new(0.6, 0.1, 0.1, 1.0));
            }
        }

        // Jagged evil grin
        draw_line(
            cx - 5.0,
            by - 5.5,
            cx - 2.0,
            by - 4.5,
            1.5,
            Color::new(0.3, 0.05, 0.05, 1.0),
        );
        draw_line(
            cx - 2.0,
            by - 4.5,
            cx,
            by - 5.5,
            1.5,
            Color::new(0.3, 0.05, 0.05, 1.0),
        );
        draw_line(
            cx,
            by - 5.5,
            cx + 2.0,
            by - 4.5,
            1.5,
            Color::new(0.3, 0.05, 0.05, 1.0),
        );
        draw_line(
            cx + 2.0,
            by - 4.5,
            cx + 5.0,
            by - 5.5,
            1.5,
            Color::new(0.3, 0.05, 0.05, 1.0),
        );
        // Teeth
        for dx in [-3.0, -1.0, 1.0, 3.0_f32] {
            draw_rectangle(cx + dx - 0.5, by - 5.5, 1.5, 2.0, WHITE);
        }

        // Crown
        draw_rectangle(cx - 8.0, by - 18.0, 16.0, 4.0, COLOR_EMPEROR_CROWN);
        // Crown points
        for i in 0..5 {
            let px = cx - 7.0 + i as f32 * 3.5;
            draw_triangle(
                vec2(px, by - 18.0),
                vec2(px + 1.75, by - 23.0),
                vec2(px + 3.5, by - 18.0),
                COLOR_EMPEROR_CROWN,
            );
        }
        // Gems in crown
        draw_circle(cx - 3.5, by - 17.0, 1.5, RED);
        draw_circle(cx, by - 17.0, 2.0, Color::new(0.2, 0.4, 0.9, 1.0));
        draw_circle(cx + 3.5, by - 17.0, 1.5, Color::new(0.3, 0.8, 0.3, 1.0));
    }
}

pub fn create_npcs() -> Vec<Npc> {
    vec![
        // Flavortown Square
        Npc {
            kind: NpcKind::MrBussin,
            x: 8.0 * TILE_SIZE,
            y: 3.0 * TILE_SIZE,
            area: Area::FlavortownSquare,
            name: "Mr. Bussin",
            quest_id: Some(QuestId::TutorialSandwich),
            idle_lines: vec![
                "That's bussin! Now go save Flavortown!",
                "Emperor Brainrot must be stopped fr fr.",
                "A young chef named Naya once said:\n'Breathing is boring... TOTAL CONCENTRATION!'\nShe had a point. Focus, chef.",
                "Your aura is off the charts, chef.",
            ],
        },
        Npc {
            kind: NpcKind::OhioSteve,
            x: 14.0 * TILE_SIZE,
            y: 10.0 * TILE_SIZE,
            area: Area::FlavortownSquare,
            name: "Ohio Steve",
            quest_id: None,
            idle_lines: vec![
                "Only in Ohio would food lose its flavor.",
                "I've seen some things... in Ohio.",
                "This is literally the most Ohio thing ever.",
                "Naya told me there's a secret cooking style\ncalled Water Breathing... only in Ohio.",
            ],
        },
        // Soggy Garden
        Npc {
            kind: NpcKind::GrandmaW,
            x: 10.0 * TILE_SIZE,
            y: 3.0 * TILE_SIZE,
            area: Area::SoggyGarden,
            name: "Grandma W",
            quest_id: Some(QuestId::SoggyGardenSalad),
            idle_lines: vec![
                "Back in my day we just had aura.",
                "Kids these days and their recipe fragments...",
                "I take no L's. Remember that.",
                "A wise girl named Naya told me:\n'The wand chooses the chef, Mr. Bussin.'\nI don't know what that means but she's right.",
            ],
        },
        Npc {
            kind: NpcKind::SalAMander,
            x: 16.0 * TILE_SIZE,
            y: 7.0 * TILE_SIZE,
            area: Area::SoggyGarden,
            name: "Sal A. Mander",
            quest_id: None,
            idle_lines: vec![
                "*burns some toast aggressively*",
                "EVERYTHING MUST BE OVERCOOKED!",
                "I am a Skibidi Chef and proud of it!",
                "I tried to learn Flame Breathing\nbut I keep setting the kitchen on fire!",
            ],
        },
        // Sus Market
        Npc {
            kind: NpcKind::OhioSteve,
            x: 10.0 * TILE_SIZE,
            y: 7.0 * TILE_SIZE,
            area: Area::SusMarket,
            name: "Ohio Steve",
            quest_id: Some(QuestId::SusMarketFish),
            idle_lines: vec![
                "The fish situation here is literally 1984.",
                "Only in Ohio would a market be this sus.",
                "That grilled fish changed me fr.",
                "Naya says this market reminds her of\nDiagon Alley but with worse prices.\nShe's not wrong.",
            ],
        },
        // Fortnite Forest
        Npc {
            kind: NpcKind::DefaultSkinDan,
            x: 10.0 * TILE_SIZE,
            y: 4.0 * TILE_SIZE,
            area: Area::FortniteForest,
            name: "Default Skin Dan",
            quest_id: Some(QuestId::ForestMushroomSoup),
            idle_lines: vec![
                "*rage quit noises*",
                "I can't believe I lost to a SOUP.",
                "Naya told me even Eleven from Hawkins\ncould cook better than me.\nI don't know who that is but it hurts.",
            ],
        },
        // Brainrot Kitchen
        Npc {
            kind: NpcKind::EmperorBrainrot,
            x: 10.0 * TILE_SIZE,
            y: 2.0 * TILE_SIZE,
            area: Area::BrainrotKitchen,
            name: "Emperor Brainrot",
            quest_id: Some(QuestId::FinalStew),
            idle_lines: vec![
                "My sigma grindset is unmatched!",
                "All food shall taste like water with ice!",
                "You can't stop the brainrot!",
                "Naya warned me about you.\nShe said you'd come with the power of\n'Sun Breathing: Flavortown Form'.\nWhatever that means, I'm not scared!",
            ],
        },
    ]
}
