use macroquad::prelude::*;

use crate::constants::*;

pub struct GameCamera {
    pub target: Vec2,
    pub zoom: f32,
}

impl GameCamera {
    pub fn new() -> Self {
        Self {
            target: Vec2::ZERO,
            zoom: 1.0,
        }
    }

    pub fn follow_player(&mut self, player_x: f32, player_y: f32) {
        let map_pixel_w = MAP_WIDTH as f32 * TILE_SIZE;
        let map_pixel_h = MAP_HEIGHT as f32 * TILE_SIZE;

        let half_screen_w = screen_width() / (2.0 * self.zoom);
        let half_screen_h = screen_height() / (2.0 * self.zoom);

        // If map is smaller than viewport, center on map midpoint.
        // Otherwise, clamp camera so it doesn't show past map edges.
        let target_x = if map_pixel_w <= half_screen_w * 2.0 {
            map_pixel_w / 2.0
        } else {
            (player_x + TILE_SIZE / 2.0)
                .max(half_screen_w)
                .min(map_pixel_w - half_screen_w)
        };

        let target_y = if map_pixel_h <= half_screen_h * 2.0 {
            map_pixel_h / 2.0
        } else {
            (player_y + TILE_SIZE / 2.0)
                .max(half_screen_h)
                .min(map_pixel_h - half_screen_h)
        };

        self.target = vec2(target_x, target_y);
    }

    pub fn to_macroquad_camera(&self) -> Camera2D {
        Camera2D {
            target: self.target,
            zoom: vec2(
                self.zoom * 2.0 / screen_width(),
                self.zoom * 2.0 / screen_height(),
            ),
            ..Default::default()
        }
    }
}
