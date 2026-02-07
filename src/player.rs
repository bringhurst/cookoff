use macroquad::prelude::*;

use crate::constants::*;
use crate::world::TileMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    Up,
    Down,
    Left,
    Right,
}

pub struct Player {
    pub x: f32,
    pub y: f32,
    pub direction: Direction,
    pub aura: i32,
    walk_timer: f32,
}

impl Player {
    pub fn new(x: f32, y: f32) -> Self {
        Self {
            x,
            y,
            direction: Direction::Down,
            aura: 0,
            walk_timer: 0.0,
        }
    }

    pub fn rect(&self) -> Rect {
        Rect::new(
            self.x + (TILE_SIZE - PLAYER_SIZE) / 2.0,
            self.y + (TILE_SIZE - PLAYER_SIZE) / 2.0,
            PLAYER_SIZE,
            PLAYER_SIZE,
        )
    }

    pub fn center(&self) -> Vec2 {
        vec2(self.x + TILE_SIZE / 2.0, self.y + TILE_SIZE / 2.0)
    }

    pub fn tile_x(&self) -> usize {
        ((self.x + TILE_SIZE / 2.0) / TILE_SIZE) as usize
    }

    pub fn tile_y(&self) -> usize {
        ((self.y + TILE_SIZE / 2.0) / TILE_SIZE) as usize
    }

    pub fn facing_tile(&self) -> (usize, usize) {
        let tx = self.tile_x() as i32;
        let ty = self.tile_y() as i32;
        match self.direction {
            Direction::Up => (tx as usize, (ty - 1).max(0) as usize),
            Direction::Down => (tx as usize, (ty + 1) as usize),
            Direction::Left => ((tx - 1).max(0) as usize, ty as usize),
            Direction::Right => ((tx + 1) as usize, ty as usize),
        }
    }

    pub fn update(&mut self, map: &TileMap, dt: f32) {
        let mut dx = 0.0f32;
        let mut dy = 0.0f32;

        if is_key_down(KeyCode::W) || is_key_down(KeyCode::Up) {
            dy -= 1.0;
            self.direction = Direction::Up;
        }
        if is_key_down(KeyCode::S) || is_key_down(KeyCode::Down) {
            dy += 1.0;
            self.direction = Direction::Down;
        }
        if is_key_down(KeyCode::A) || is_key_down(KeyCode::Left) {
            dx -= 1.0;
            self.direction = Direction::Left;
        }
        if is_key_down(KeyCode::D) || is_key_down(KeyCode::Right) {
            dx += 1.0;
            self.direction = Direction::Right;
        }

        let moving = dx != 0.0 || dy != 0.0;
        if moving {
            // Normalize diagonal movement
            let len = (dx * dx + dy * dy).sqrt();
            dx /= len;
            dy /= len;

            let speed = PLAYER_SPEED * dt;

            // Try X movement
            let new_x = self.x + dx * speed;
            let test_rect = Rect::new(
                new_x + (TILE_SIZE - PLAYER_SIZE) / 2.0,
                self.y + (TILE_SIZE - PLAYER_SIZE) / 2.0,
                PLAYER_SIZE,
                PLAYER_SIZE,
            );
            if !map.check_collision(test_rect) {
                self.x = new_x;
            }

            // Try Y movement
            let new_y = self.y + dy * speed;
            let test_rect = Rect::new(
                self.x + (TILE_SIZE - PLAYER_SIZE) / 2.0,
                new_y + (TILE_SIZE - PLAYER_SIZE) / 2.0,
                PLAYER_SIZE,
                PLAYER_SIZE,
            );
            if !map.check_collision(test_rect) {
                self.y = new_y;
            }

            self.walk_timer += dt * 8.0;
        } else {
            self.walk_timer = 0.0;
        }
    }

    pub fn draw(&self) {
        let cx = self.x + TILE_SIZE / 2.0;
        let cy = self.y + TILE_SIZE / 2.0;

        // Walk cycle values
        let walk_phase = self.walk_timer;
        let bob = (walk_phase.sin() * 2.0).abs();
        let leg_swing = (walk_phase * 1.0).sin() * 3.0;
        let arm_swing = (walk_phase * 1.0).sin() * 4.0;
        let moving = self.walk_timer > 0.01;

        // Shadow
        draw_ellipse(cx, cy + 13.0, 10.0, 4.0, 0.0, COLOR_SHADOW);

        // --- Draw based on direction ---
        match self.direction {
            Direction::Down => self.draw_front(cx, cy, bob, leg_swing, arm_swing, moving),
            Direction::Up => self.draw_back(cx, cy, bob, leg_swing, arm_swing, moving),
            Direction::Left => self.draw_side(cx, cy, bob, leg_swing, arm_swing, moving, -1.0),
            Direction::Right => self.draw_side(cx, cy, bob, leg_swing, arm_swing, moving, 1.0),
        }
    }

    fn draw_front(&self, cx: f32, cy: f32, bob: f32, leg_swing: f32, arm_swing: f32, moving: bool) {
        let by = cy - bob;

        // Legs
        let left_leg_y = if moving { leg_swing } else { 0.0 };
        let right_leg_y = if moving { -leg_swing } else { 0.0 };
        draw_rectangle(
            cx - 5.0,
            by + 7.0 + left_leg_y,
            4.0,
            8.0,
            COLOR_PLAYER_PANTS,
        );
        draw_rectangle(
            cx + 1.0,
            by + 7.0 + right_leg_y,
            4.0,
            8.0,
            COLOR_PLAYER_PANTS,
        );
        // Shoes
        draw_rectangle(
            cx - 6.0,
            by + 13.0 + left_leg_y,
            6.0,
            3.0,
            COLOR_PLAYER_SHOE,
        );
        draw_rectangle(
            cx + 0.0,
            by + 13.0 + right_leg_y,
            6.0,
            3.0,
            COLOR_PLAYER_SHOE,
        );

        // Body (blue chef coat)
        draw_rectangle(cx - 8.0, by - 5.0, 16.0, 14.0, COLOR_PLAYER);
        // Apron
        draw_rectangle(cx - 6.0, by - 1.0, 12.0, 10.0, COLOR_PLAYER_APRON);
        // Apron strings
        draw_line(
            cx - 6.0,
            by + 2.0,
            cx - 8.0,
            by + 0.0,
            1.0,
            COLOR_PLAYER_APRON,
        );
        draw_line(
            cx + 6.0,
            by + 2.0,
            cx + 8.0,
            by + 0.0,
            1.0,
            COLOR_PLAYER_APRON,
        );

        // Arms
        let left_arm = if moving { -arm_swing } else { 0.0 };
        let right_arm = if moving { arm_swing } else { 0.0 };
        draw_rectangle(cx - 12.0, by - 3.0 + left_arm, 5.0, 10.0, COLOR_PLAYER);
        draw_rectangle(cx + 7.0, by - 3.0 + right_arm, 5.0, 10.0, COLOR_PLAYER);
        // Hands (skin)
        draw_circle(cx - 10.0, by + 7.0 + left_arm, 2.5, COLOR_PLAYER_SKIN);
        draw_circle(cx + 10.0, by + 7.0 + right_arm, 2.5, COLOR_PLAYER_SKIN);

        // Head
        draw_circle(cx, by - 10.0, 7.0, COLOR_PLAYER_SKIN);
        // Eyes
        draw_circle(cx - 3.0, by - 11.0, 2.0, WHITE);
        draw_circle(cx + 3.0, by - 11.0, 2.0, WHITE);
        draw_circle(cx - 3.0, by - 11.0, 1.0, BLACK);
        draw_circle(cx + 3.0, by - 11.0, 1.0, BLACK);
        // Mouth (smile)
        draw_line(
            cx - 2.5,
            by - 7.5,
            cx,
            by - 6.5,
            1.0,
            Color::new(0.6, 0.3, 0.2, 1.0),
        );
        draw_line(
            cx,
            by - 6.5,
            cx + 2.5,
            by - 7.5,
            1.0,
            Color::new(0.6, 0.3, 0.2, 1.0),
        );
        // Cheeks
        draw_circle(cx - 5.0, by - 8.5, 2.0, COLOR_PLAYER_CHEEK);
        draw_circle(cx + 5.0, by - 8.5, 2.0, COLOR_PLAYER_CHEEK);

        // Chef hat (toque)
        draw_rectangle(cx - 7.0, by - 17.0, 14.0, 3.0, COLOR_PLAYER_HAT); // brim
        draw_rectangle(cx - 6.0, by - 28.0, 12.0, 12.0, COLOR_PLAYER_HAT); // tall part
        draw_ellipse(cx, by - 28.0, 7.0, 3.0, 0.0, COLOR_PLAYER_HAT); // puff top
                                                                      // Hat pleats
        draw_line(
            cx - 3.0,
            by - 26.0,
            cx - 3.0,
            by - 18.0,
            0.5,
            Color::new(0.85, 0.85, 0.88, 1.0),
        );
        draw_line(
            cx + 3.0,
            by - 26.0,
            cx + 3.0,
            by - 18.0,
            0.5,
            Color::new(0.85, 0.85, 0.88, 1.0),
        );
    }

    fn draw_back(&self, cx: f32, cy: f32, bob: f32, leg_swing: f32, _arm_swing: f32, moving: bool) {
        let by = cy - bob;

        // Legs
        let left_leg_y = if moving { leg_swing } else { 0.0 };
        let right_leg_y = if moving { -leg_swing } else { 0.0 };
        draw_rectangle(
            cx - 5.0,
            by + 7.0 + left_leg_y,
            4.0,
            8.0,
            COLOR_PLAYER_PANTS,
        );
        draw_rectangle(
            cx + 1.0,
            by + 7.0 + right_leg_y,
            4.0,
            8.0,
            COLOR_PLAYER_PANTS,
        );
        draw_rectangle(
            cx - 6.0,
            by + 13.0 + left_leg_y,
            6.0,
            3.0,
            COLOR_PLAYER_SHOE,
        );
        draw_rectangle(
            cx + 0.0,
            by + 13.0 + right_leg_y,
            6.0,
            3.0,
            COLOR_PLAYER_SHOE,
        );

        // Body
        draw_rectangle(cx - 8.0, by - 5.0, 16.0, 14.0, COLOR_PLAYER);
        // Apron ties visible from back
        draw_line(
            cx - 3.0,
            by + 0.0,
            cx - 5.0,
            by + 6.0,
            1.5,
            COLOR_PLAYER_APRON,
        );
        draw_line(
            cx + 3.0,
            by + 0.0,
            cx + 5.0,
            by + 6.0,
            1.5,
            COLOR_PLAYER_APRON,
        );
        // Apron bow
        draw_circle(cx, by + 0.0, 2.5, COLOR_PLAYER_APRON);

        // Arms
        let la = if moving { leg_swing } else { 0.0 };
        let ra = if moving { -leg_swing } else { 0.0 };
        draw_rectangle(cx - 12.0, by - 3.0 + la, 5.0, 10.0, COLOR_PLAYER);
        draw_rectangle(cx + 7.0, by - 3.0 + ra, 5.0, 10.0, COLOR_PLAYER);

        // Head (back of head - just hair color circle)
        draw_circle(cx, by - 10.0, 7.0, Color::new(0.35, 0.22, 0.12, 1.0));

        // Chef hat
        draw_rectangle(cx - 7.0, by - 17.0, 14.0, 3.0, COLOR_PLAYER_HAT);
        draw_rectangle(cx - 6.0, by - 28.0, 12.0, 12.0, COLOR_PLAYER_HAT);
        draw_ellipse(cx, by - 28.0, 7.0, 3.0, 0.0, COLOR_PLAYER_HAT);
        draw_line(
            cx - 3.0,
            by - 26.0,
            cx - 3.0,
            by - 18.0,
            0.5,
            Color::new(0.85, 0.85, 0.88, 1.0),
        );
        draw_line(
            cx + 3.0,
            by - 26.0,
            cx + 3.0,
            by - 18.0,
            0.5,
            Color::new(0.85, 0.85, 0.88, 1.0),
        );
    }

    fn draw_side(
        &self,
        cx: f32,
        cy: f32,
        bob: f32,
        leg_swing: f32,
        arm_swing: f32,
        moving: bool,
        dir: f32,
    ) {
        let by = cy - bob;

        // Legs (one in front, one behind)
        let front_leg = if moving { leg_swing } else { 0.0 };
        let back_leg = if moving { -leg_swing } else { 0.0 };
        // Back leg (drawn first)
        draw_rectangle(
            cx - 2.0,
            by + 7.0 + back_leg,
            4.0,
            8.0,
            Color::new(0.15, 0.15, 0.20, 1.0),
        );
        draw_rectangle(
            cx - 3.0 + dir * 1.0,
            by + 13.0 + back_leg,
            5.0,
            3.0,
            COLOR_PLAYER_SHOE,
        );
        // Front leg
        draw_rectangle(cx - 2.0, by + 7.0 + front_leg, 4.0, 8.0, COLOR_PLAYER_PANTS);
        draw_rectangle(
            cx - 3.0 + dir * 1.0,
            by + 13.0 + front_leg,
            5.0,
            3.0,
            COLOR_PLAYER_SHOE,
        );

        // Body (side view - narrower)
        draw_rectangle(cx - 6.0, by - 5.0, 12.0, 14.0, COLOR_PLAYER);
        // Apron (side sliver)
        draw_rectangle(
            cx - dir * 1.0,
            by - 1.0,
            6.0 * dir.abs(),
            10.0,
            COLOR_PLAYER_APRON,
        );

        // Arm (only one visible from side)
        let arm_y = if moving { arm_swing } else { 0.0 };
        draw_rectangle(cx + dir * 3.0, by - 3.0 + arm_y, 5.0, 10.0, COLOR_PLAYER);
        draw_circle(cx + dir * 5.5, by + 7.0 + arm_y, 2.5, COLOR_PLAYER_SKIN);

        // Head (side view)
        draw_circle(cx + dir * 1.0, by - 10.0, 7.0, COLOR_PLAYER_SKIN);
        // Eye (one, on facing side)
        draw_circle(cx + dir * 4.0, by - 11.0, 2.0, WHITE);
        draw_circle(cx + dir * 4.5, by - 11.0, 1.0, BLACK);
        // Mouth
        draw_line(
            cx + dir * 5.0,
            by - 7.5,
            cx + dir * 7.0,
            by - 8.0,
            1.0,
            Color::new(0.6, 0.3, 0.2, 1.0),
        );
        // Cheek
        draw_circle(cx + dir * 5.5, by - 8.5, 2.0, COLOR_PLAYER_CHEEK);
        // Nose
        draw_circle(
            cx + dir * 6.5,
            by - 9.5,
            1.2,
            Color::new(0.88, 0.70, 0.55, 1.0),
        );

        // Chef hat
        draw_rectangle(cx - 5.0 + dir * 1.0, by - 17.0, 12.0, 3.0, COLOR_PLAYER_HAT);
        draw_rectangle(
            cx - 4.0 + dir * 1.0,
            by - 28.0,
            10.0,
            12.0,
            COLOR_PLAYER_HAT,
        );
        draw_ellipse(cx + dir * 1.0, by - 28.0, 6.0, 3.0, 0.0, COLOR_PLAYER_HAT);
    }
}
