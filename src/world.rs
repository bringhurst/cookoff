use macroquad::prelude::*;

use crate::constants::*;
use crate::inventory::{draw_item_sprite, Item};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Area {
    FlavortownSquare,
    SoggyGarden,
    SusMarket,
    FortniteForest,
    BrainrotKitchen,
}

impl Area {
    pub fn display_name(&self) -> &'static str {
        match self {
            Area::FlavortownSquare => "Flavortown Square",
            Area::SoggyGarden => "The Soggy Garden",
            Area::SusMarket => "The Sus Market",
            Area::FortniteForest => "The Fortnite Forest",
            Area::BrainrotKitchen => "Emperor Brainrot's Kitchen",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tile {
    Grass,
    Wall,
    Water,
    Floor,
    Door, // Transition to another area
    CookingStation,
    Swamp,
    DarkGrass,
    Lava,
    MarketFloor,
    Stall,
    ItemPickup(Item),
}

impl Tile {
    pub fn is_solid(&self) -> bool {
        matches!(self, Tile::Wall | Tile::Water | Tile::Lava | Tile::Stall)
    }

    pub fn color(&self) -> Color {
        match self {
            Tile::Grass => COLOR_GRASS,
            Tile::Wall => COLOR_WALL,
            Tile::Water => COLOR_WATER,
            Tile::Floor => COLOR_FLOOR,
            Tile::Door => COLOR_DOOR,
            Tile::CookingStation => COLOR_COOKING_STATION,
            Tile::Swamp => COLOR_SWAMP,
            Tile::DarkGrass => COLOR_DARK_GRASS,
            Tile::Lava => COLOR_LAVA,
            Tile::MarketFloor => COLOR_MARKET_FLOOR,
            Tile::Stall => COLOR_STALL,
            Tile::ItemPickup(_) => COLOR_ITEM_PICKUP,
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct DoorTarget {
    pub from_area: Area,
    pub from_x: usize,
    pub from_y: usize,
    pub to_area: Area,
    pub to_x: f32,
    pub to_y: f32,
}

pub struct TileMap {
    pub tiles: [[Tile; MAP_WIDTH]; MAP_HEIGHT],
    pub area: Area,
}

impl TileMap {
    pub fn get_tile(&self, x: usize, y: usize) -> Tile {
        if x < MAP_WIDTH && y < MAP_HEIGHT {
            self.tiles[y][x]
        } else {
            Tile::Wall
        }
    }

    pub fn set_tile(&mut self, x: usize, y: usize, tile: Tile) {
        if x < MAP_WIDTH && y < MAP_HEIGHT {
            self.tiles[y][x] = tile;
        }
    }

    pub fn is_solid(&self, x: usize, y: usize) -> bool {
        self.get_tile(x, y).is_solid()
    }

    /// Check collision for a rect against solid tiles
    pub fn check_collision(&self, rect: Rect) -> bool {
        let left = (rect.x / TILE_SIZE) as i32;
        let right = ((rect.x + rect.w) / TILE_SIZE) as i32;
        let top = (rect.y / TILE_SIZE) as i32;
        let bottom = ((rect.y + rect.h) / TILE_SIZE) as i32;

        for ty in top..=bottom {
            for tx in left..=right {
                if tx < 0 || ty < 0 || tx >= MAP_WIDTH as i32 || ty >= MAP_HEIGHT as i32 {
                    return true; // Out of bounds = solid
                }
                if self.is_solid(tx as usize, ty as usize) {
                    return true;
                }
            }
        }
        false
    }

    pub fn draw(&self) {
        let t = get_time() as f32;

        for y in 0..MAP_HEIGHT {
            for x in 0..MAP_WIDTH {
                let tile = self.tiles[y][x];
                let px = x as f32 * TILE_SIZE;
                let py = y as f32 * TILE_SIZE;
                let cx = px + TILE_SIZE / 2.0;
                let cy = py + TILE_SIZE / 2.0;

                // Deterministic hash for per-tile variation
                let hash = ((x * 7 + y * 13 + x * y * 3) % 100) as f32 / 100.0;

                // Base fill
                draw_rectangle(px, py, TILE_SIZE, TILE_SIZE, tile.color());

                // Detailed per-tile decorations
                match tile {
                    Tile::Grass => {
                        // Grass tufts (2-3 per tile, deterministic positions)
                        let n_blades = 2 + (hash * 2.0) as i32;
                        for i in 0..n_blades {
                            let bx = px + 4.0 + ((hash * 100.0 + i as f32 * 11.0) % 24.0);
                            let by = py + 8.0 + ((hash * 70.0 + i as f32 * 17.0) % 18.0);
                            let bh = 5.0 + hash * 4.0;
                            let sway = (t * 1.5 + bx * 0.1).sin() * 1.0;
                            draw_line(bx, by, bx + sway, by - bh, 1.0, COLOR_GRASS_DARK);
                            draw_line(
                                bx + 1.5,
                                by,
                                bx + 1.5 + sway * 0.7,
                                by - bh * 0.7,
                                1.0,
                                COLOR_GRASS_LIGHT,
                            );
                        }
                        // Occasional flower
                        if hash > 0.75 {
                            let fx = px + 10.0 + hash * 12.0;
                            let fy = py + 10.0 + hash * 8.0;
                            let flower_color = if hash > 0.9 {
                                YELLOW
                            } else {
                                Color::new(0.9, 0.4, 0.5, 1.0)
                            };
                            draw_circle(fx, fy, 2.0, flower_color);
                            draw_circle(fx, fy, 1.0, Color::new(1.0, 0.9, 0.3, 1.0));
                        }
                    }
                    Tile::Wall => {
                        // Brick pattern with mortar lines
                        let offset = if y % 2 == 0 { 0.0 } else { TILE_SIZE / 2.0 };
                        // Horizontal mortar
                        draw_line(
                            px,
                            py + TILE_SIZE / 2.0,
                            px + TILE_SIZE,
                            py + TILE_SIZE / 2.0,
                            1.0,
                            COLOR_WALL_MORTAR,
                        );
                        // Vertical mortar lines
                        draw_line(
                            px + offset + TILE_SIZE / 2.0,
                            py,
                            px + offset + TILE_SIZE / 2.0,
                            py + TILE_SIZE / 2.0,
                            1.0,
                            COLOR_WALL_MORTAR,
                        );
                        let v2 = (offset + TILE_SIZE) % (TILE_SIZE * 1.5);
                        draw_line(
                            px + v2,
                            py + TILE_SIZE / 2.0,
                            px + v2,
                            py + TILE_SIZE,
                            1.0,
                            COLOR_WALL_MORTAR,
                        );
                        // Slight color variation per brick
                        if hash > 0.6 {
                            draw_rectangle(
                                px + 2.0,
                                py + 2.0,
                                TILE_SIZE / 2.0 - 3.0,
                                TILE_SIZE / 2.0 - 3.0,
                                COLOR_WALL_BRICK,
                            );
                        }
                    }
                    Tile::Water => {
                        // Wave lines
                        for i in 0..3 {
                            let wy = py + 6.0 + i as f32 * 10.0;
                            let wave_offset = (t * 2.0 + x as f32 * 0.5 + i as f32).sin() * 3.0;
                            draw_line(
                                px + 2.0,
                                wy + wave_offset,
                                px + TILE_SIZE - 2.0,
                                wy + wave_offset + 1.5,
                                1.0,
                                COLOR_WATER_LIGHT,
                            );
                        }
                        // Foam/shine
                        let shine_x = px + 8.0 + (t * 1.5 + hash * 6.0).sin() * 4.0;
                        draw_circle(shine_x, py + 8.0, 2.0, COLOR_WATER_FOAM);
                    }
                    Tile::Floor => {
                        // Subtle tile pattern
                        if (x + y) % 2 == 0 {
                            draw_rectangle(
                                px + 1.0,
                                py + 1.0,
                                TILE_SIZE - 2.0,
                                TILE_SIZE - 2.0,
                                COLOR_FLOOR_ALT,
                            );
                        }
                        // Crack detail on some tiles
                        if hash > 0.8 {
                            draw_line(
                                px + 5.0,
                                py + 10.0,
                                px + 15.0,
                                py + 20.0,
                                0.5,
                                Color::new(0.55, 0.50, 0.40, 0.5),
                            );
                        }
                    }
                    Tile::Door => {
                        // Archway shape
                        let glow_pulse = 0.2 + (t * 2.5).sin().abs() * 0.15;
                        // Glow aura
                        draw_circle(
                            cx,
                            cy,
                            TILE_SIZE * 0.6,
                            Color::new(1.0, 0.92, 0.40, glow_pulse),
                        );
                        // Arch frame
                        draw_rectangle(
                            px + 2.0,
                            py + TILE_SIZE * 0.3,
                            TILE_SIZE - 4.0,
                            TILE_SIZE * 0.7,
                            Color::new(0.70, 0.55, 0.15, 1.0),
                        );
                        draw_rectangle(
                            px + 5.0,
                            py + TILE_SIZE * 0.35,
                            TILE_SIZE - 10.0,
                            TILE_SIZE * 0.6,
                            Color::new(0.20, 0.15, 0.05, 1.0),
                        );
                        // Arch top (semicircle approximation)
                        draw_circle(
                            cx,
                            py + TILE_SIZE * 0.35,
                            (TILE_SIZE - 10.0) / 2.0,
                            Color::new(0.20, 0.15, 0.05, 1.0),
                        );
                        // Arrow indicator
                        draw_text(">>", px + 8.0, cy + 8.0, 16.0, COLOR_DOOR);
                    }
                    Tile::CookingStation => {
                        // Stove body
                        draw_rectangle(
                            px + 2.0,
                            py + 4.0,
                            TILE_SIZE - 4.0,
                            TILE_SIZE - 6.0,
                            COLOR_STOVE_BODY,
                        );
                        // Stove top
                        draw_rectangle(px + 1.0, py + 2.0, TILE_SIZE - 2.0, 6.0, COLOR_STOVE_TOP);
                        // Burner rings
                        for (bx, by_off) in [(cx - 6.0, py + 5.0), (cx + 6.0, py + 5.0)] {
                            draw_circle_lines(
                                bx,
                                by_off,
                                4.0,
                                1.0,
                                Color::new(0.5, 0.5, 0.55, 1.0),
                            );
                        }
                        // Pot on left burner
                        draw_rectangle(
                            cx - 10.0,
                            py + 1.0,
                            8.0,
                            5.0,
                            Color::new(0.4, 0.4, 0.42, 1.0),
                        );
                        draw_rectangle(
                            cx - 11.0,
                            py + 0.0,
                            10.0,
                            2.0,
                            Color::new(0.45, 0.45, 0.48, 1.0),
                        );
                        // Steam wisps from pot
                        for i in 0..3 {
                            let sx = cx - 8.0 + i as f32 * 3.0;
                            let sy = py - 2.0 - (t * 2.5 + i as f32 * 1.1).sin().abs() * 5.0;
                            let alpha = 0.4 - (t * 1.8 + i as f32).sin().abs() * 0.2;
                            draw_circle(sx, sy, 2.0, Color::new(0.9, 0.9, 0.95, alpha));
                        }
                        // Flame under right burner
                        let f1 = (t * 6.0).sin() * 1.5;
                        let f2 = (t * 8.0 + 1.0).sin() * 1.5;
                        draw_circle(
                            cx + 6.0,
                            py + 10.0 + f1,
                            3.0,
                            Color::new(1.0, 0.4, 0.0, 0.7),
                        );
                        draw_circle(cx + 6.0, py + 9.0 + f2, 2.0, Color::new(1.0, 0.8, 0.1, 0.8));
                        // Oven door knobs
                        draw_circle(
                            cx - 4.0,
                            py + TILE_SIZE - 8.0,
                            1.5,
                            Color::new(0.55, 0.55, 0.6, 1.0),
                        );
                        draw_circle(
                            cx + 4.0,
                            py + TILE_SIZE - 8.0,
                            1.5,
                            Color::new(0.55, 0.55, 0.6, 1.0),
                        );
                        // Oven window
                        draw_rectangle(
                            cx - 6.0,
                            py + 14.0,
                            12.0,
                            8.0,
                            Color::new(0.15, 0.12, 0.10, 1.0),
                        );
                        draw_rectangle(
                            cx - 5.0,
                            py + 15.0,
                            10.0,
                            6.0,
                            Color::new(1.0, 0.5, 0.1, 0.3),
                        );
                    }
                    Tile::Swamp => {
                        // Darker splotches
                        if hash > 0.4 {
                            draw_circle(
                                cx + hash * 6.0 - 3.0,
                                cy + hash * 4.0,
                                5.0 + hash * 3.0,
                                Color::new(0.18, 0.35, 0.15, 1.0),
                            );
                        }
                        // Animated bubbles
                        let bubble_phase = (t * 1.5 + hash * 10.0).sin();
                        if bubble_phase > 0.7 {
                            let bx = cx + (hash * 20.0) - 10.0;
                            let by = cy + (hash * 16.0) - 8.0;
                            let bs = 1.0 + (bubble_phase - 0.7) * 5.0;
                            draw_circle(bx, by, bs, COLOR_SWAMP_BUBBLE);
                        }
                        // Lily pad on some tiles
                        if hash > 0.7 {
                            let lx = cx + hash * 6.0 - 3.0;
                            let ly = cy + hash * 4.0 - 2.0;
                            draw_circle(lx, ly, 4.0, COLOR_LILYPAD);
                            // Vein line
                            draw_line(
                                lx,
                                ly - 4.0,
                                lx,
                                ly + 2.0,
                                0.5,
                                Color::new(0.12, 0.40, 0.08, 1.0),
                            );
                            // Notch
                            draw_line(
                                lx,
                                ly,
                                lx + 3.0,
                                ly - 2.0,
                                1.5,
                                Color::new(0.25, 0.45, 0.20, 1.0),
                            );
                        }
                    }
                    Tile::DarkGrass => {
                        // Tall grass blades
                        for i in 0..4 {
                            let bx = px + 3.0 + ((hash * 80.0 + i as f32 * 9.0) % 26.0);
                            let by = py + TILE_SIZE - 2.0;
                            let bh = 8.0 + hash * 6.0 + i as f32 * 1.5;
                            let sway = (t * 1.2 + bx * 0.08 + i as f32 * 0.5).sin() * 2.0;
                            draw_line(bx, by, bx + sway, by - bh, 1.5, COLOR_DARK_GRASS_BLADE);
                        }
                        // Shadow patches
                        if hash > 0.5 {
                            draw_ellipse(
                                cx + hash * 5.0,
                                cy + 4.0,
                                6.0,
                                3.0,
                                0.0,
                                Color::new(0.0, 0.0, 0.0, 0.15),
                            );
                        }
                        // Small forest flower
                        if hash > 0.85 {
                            draw_circle(
                                px + hash * 20.0 + 6.0,
                                py + 20.0,
                                1.5,
                                Color::new(0.8, 0.7, 0.9, 1.0),
                            );
                        }
                    }
                    Tile::Lava => {
                        // Glowing cracks pattern
                        draw_line(
                            px + 4.0,
                            py + 8.0,
                            px + 16.0,
                            py + 12.0,
                            1.5,
                            COLOR_LAVA_CRACK,
                        );
                        draw_line(
                            px + 20.0,
                            py + 4.0,
                            px + 12.0,
                            py + 24.0,
                            1.0,
                            COLOR_LAVA_CRACK,
                        );
                        draw_line(
                            px + 8.0,
                            py + 20.0,
                            px + 28.0,
                            py + 16.0,
                            1.0,
                            COLOR_LAVA_CRACK,
                        );
                        // Multiple animated bubbles
                        for i in 0..3 {
                            let bphase = t * (2.0 + i as f32 * 0.7) + hash * 8.0 + i as f32 * 2.3;
                            let bx = cx + (bphase.sin() * 6.0);
                            let by = cy + (bphase.cos() * 5.0);
                            let bs = 2.0 + (bphase * 1.3).sin().abs() * 2.5;
                            draw_circle(bx, by, bs, COLOR_LAVA_BRIGHT);
                        }
                        // Edge glow
                        draw_rectangle(px, py, TILE_SIZE, 2.0, Color::new(1.0, 0.6, 0.1, 0.3));
                        draw_rectangle(
                            px,
                            py + TILE_SIZE - 2.0,
                            TILE_SIZE,
                            2.0,
                            Color::new(1.0, 0.6, 0.1, 0.3),
                        );
                    }
                    Tile::MarketFloor => {
                        // Checkerboard sub-tiles
                        let half = TILE_SIZE / 2.0;
                        if (x + y) % 2 == 0 {
                            draw_rectangle(px, py, half, half, COLOR_MARKET_FLOOR_ALT);
                            draw_rectangle(
                                px + half,
                                py + half,
                                half,
                                half,
                                COLOR_MARKET_FLOOR_ALT,
                            );
                        } else {
                            draw_rectangle(px + half, py, half, half, COLOR_MARKET_FLOOR_ALT);
                            draw_rectangle(px, py + half, half, half, COLOR_MARKET_FLOOR_ALT);
                        }
                    }
                    Tile::Stall => {
                        // Wooden frame
                        draw_rectangle(
                            px + 1.0,
                            py + 8.0,
                            TILE_SIZE - 2.0,
                            TILE_SIZE - 9.0,
                            COLOR_STALL,
                        );
                        draw_rectangle_lines(
                            px + 1.0,
                            py + 8.0,
                            TILE_SIZE - 2.0,
                            TILE_SIZE - 9.0,
                            1.0,
                            Color::new(0.45, 0.30, 0.12, 1.0),
                        );
                        // Table top (lighter)
                        draw_rectangle(
                            px,
                            py + 8.0,
                            TILE_SIZE,
                            4.0,
                            Color::new(0.70, 0.50, 0.28, 1.0),
                        );
                        // Striped awning
                        for i in 0..4 {
                            let stripe_x = px + i as f32 * 8.0;
                            let color = if i % 2 == 0 {
                                COLOR_AWNING_A
                            } else {
                                COLOR_AWNING_B
                            };
                            draw_rectangle(stripe_x, py, 8.0, 8.0, color);
                        }
                        // Awning drape edge
                        draw_line(
                            px,
                            py + 8.0,
                            px + TILE_SIZE,
                            py + 8.0,
                            1.5,
                            Color::new(0.3, 0.15, 0.05, 1.0),
                        );
                    }
                    Tile::ItemPickup(item) => {
                        // Pulsing glow aura
                        let glow_size = 12.0 + (t * 3.0 + hash * 6.0).sin() * 3.0;
                        let glow_alpha = 0.15 + (t * 2.5 + hash * 4.0).sin().abs() * 0.15;
                        draw_circle(cx, cy, glow_size, Color::new(1.0, 1.0, 0.5, glow_alpha));
                        // Smaller inner glow
                        draw_circle(cx, cy, 8.0, Color::new(1.0, 1.0, 0.7, glow_alpha * 1.5));
                        // Item sprite
                        draw_item_sprite(item, cx, cy, 7.0);
                    }
                }

                // Subtle grid on non-special tiles
                if !matches!(
                    tile,
                    Tile::ItemPickup(_) | Tile::Door | Tile::CookingStation
                ) {
                    draw_rectangle_lines(
                        px,
                        py,
                        TILE_SIZE,
                        TILE_SIZE,
                        0.5,
                        Color::new(0.0, 0.0, 0.0, 0.06),
                    );
                }
            }
        }
    }
}

// ---- Map builders ----

use Tile::*;

fn fill(tile: Tile) -> [[Tile; MAP_WIDTH]; MAP_HEIGHT] {
    [[tile; MAP_WIDTH]; MAP_HEIGHT]
}

fn border(tiles: &mut [[Tile; MAP_WIDTH]; MAP_HEIGHT], tile: Tile) {
    for x in 0..MAP_WIDTH {
        tiles[0][x] = tile;
        tiles[MAP_HEIGHT - 1][x] = tile;
    }
    for y in 0..MAP_HEIGHT {
        tiles[y][0] = tile;
        tiles[y][MAP_WIDTH - 1] = tile;
    }
}

pub fn build_flavortown() -> TileMap {
    let mut tiles = fill(Floor);
    border(&mut tiles, Wall);

    // Some grass patches
    for x in 2..6 {
        for y in 2..5 {
            tiles[y][x] = Grass;
        }
    }
    for x in 14..18 {
        for y in 2..5 {
            tiles[y][x] = Grass;
        }
    }

    // Cooking station
    tiles[7][10] = CookingStation;

    // Item pickups - ingredients for tutorial
    tiles[3][3] = ItemPickup(Item::Flour);
    tiles[3][15] = ItemPickup(Item::Cheese);

    // Water feature in center
    tiles[5][9] = Water;
    tiles[5][10] = Water;
    tiles[6][9] = Water;
    tiles[6][10] = Water;

    // Door to Soggy Garden (right side)
    tiles[7][MAP_WIDTH - 1] = Door;

    TileMap {
        tiles,
        area: Area::FlavortownSquare,
    }
}

pub fn build_soggy_garden() -> TileMap {
    let mut tiles = fill(Swamp);
    border(&mut tiles, Wall);

    // Paths through the swamp
    for x in 1..MAP_WIDTH - 1 {
        tiles[7][x] = Grass;
    }
    for y in 1..MAP_HEIGHT - 1 {
        tiles[y][5] = Grass;
        tiles[y][14] = Grass;
    }

    // Garden patches with items
    tiles[3][3] = ItemPickup(Item::Tomato);
    tiles[4][7] = ItemPickup(Item::Tomato);
    tiles[10][16] = ItemPickup(Item::Tomato);
    tiles[2][12] = ItemPickup(Item::Herb);
    tiles[11][4] = ItemPickup(Item::Herb);

    // Cooking station
    tiles[7][10] = CookingStation;

    // Floor area near station
    for x in 8..13 {
        for y in 6..9 {
            tiles[y][x] = Grass;
        }
    }
    tiles[7][10] = CookingStation;

    // Door back to Flavortown (left)
    tiles[7][0] = Door;
    // Door to Sus Market (right)
    tiles[7][MAP_WIDTH - 1] = Door;

    TileMap {
        tiles,
        area: Area::SoggyGarden,
    }
}

pub fn build_sus_market() -> TileMap {
    let mut tiles = fill(MarketFloor);
    border(&mut tiles, Wall);

    // Market stalls scattered around
    for x in [3, 7, 11, 15] {
        for y in [3, 4] {
            tiles[y][x] = Stall;
        }
        for y in [10, 11] {
            tiles[y][x] = Stall;
        }
    }

    // Real fish hidden among stalls
    tiles[5][7] = ItemPickup(Item::Fish);
    // Herb available too
    tiles[9][15] = ItemPickup(Item::Herb);

    // Extra ingredients
    tiles[12][3] = ItemPickup(Item::Egg);
    tiles[2][11] = ItemPickup(Item::Sugar);

    // Cooking station
    tiles[7][10] = CookingStation;

    // Door back to Garden (left)
    tiles[7][0] = Door;
    // Door to Forest (right)
    tiles[7][MAP_WIDTH - 1] = Door;

    TileMap {
        tiles,
        area: Area::SusMarket,
    }
}

pub fn build_fortnite_forest() -> TileMap {
    let mut tiles = fill(DarkGrass);
    border(&mut tiles, Wall);

    // Dense tree walls
    for y in 2..5 {
        for x in [2, 3, 8, 9, 15, 16, 17] {
            tiles[y][x] = Wall;
        }
    }
    for y in 9..12 {
        for x in [3, 4, 10, 11, 14, 15] {
            tiles[y][x] = Wall;
        }
    }

    // Mushroom pickups scattered in clearings
    tiles[3][6] = ItemPickup(Item::Mushroom);
    tiles[6][13] = ItemPickup(Item::Mushroom);
    tiles[10][7] = ItemPickup(Item::Mushroom);
    tiles[12][16] = ItemPickup(Item::Mushroom);

    // Cooking station in a clearing
    tiles[7][10] = CookingStation;
    // Clear area around station
    for x in 8..13 {
        for y in 6..9 {
            if tiles[y][x] == Wall {
                tiles[y][x] = DarkGrass;
            }
        }
    }
    tiles[7][10] = CookingStation;

    // Door back to Market (left)
    tiles[7][0] = Door;
    // Door to Brainrot Kitchen (right)
    tiles[7][MAP_WIDTH - 1] = Door;

    TileMap {
        tiles,
        area: Area::FortniteForest,
    }
}

pub fn build_brainrot_kitchen() -> TileMap {
    let mut tiles = fill(Floor);
    border(&mut tiles, Wall);

    // Lava hazards
    for x in 3..6 {
        tiles[4][x] = Lava;
        tiles[10][x] = Lava;
    }
    for x in 14..17 {
        tiles[4][x] = Lava;
        tiles[10][x] = Lava;
    }
    for y in 4..7 {
        tiles[y][8] = Lava;
    }
    for y in 8..11 {
        tiles[y][11] = Lava;
    }

    // Recipe fragment pickups
    tiles[2][2] = ItemPickup(Item::RecipeFragment);
    tiles[12][17] = ItemPickup(Item::RecipeFragment);

    // Final ingredients
    tiles[2][17] = ItemPickup(Item::Tomato);
    tiles[12][2] = ItemPickup(Item::Fish);
    tiles[6][15] = ItemPickup(Item::Mushroom);
    tiles[9][4] = ItemPickup(Item::Herb);

    // The final cooking station - center
    tiles[7][10] = CookingStation;

    // Door back to Forest (left)
    tiles[7][0] = Door;

    TileMap {
        tiles,
        area: Area::BrainrotKitchen,
    }
}

pub fn build_map(area: Area) -> TileMap {
    match area {
        Area::FlavortownSquare => build_flavortown(),
        Area::SoggyGarden => build_soggy_garden(),
        Area::SusMarket => build_sus_market(),
        Area::FortniteForest => build_fortnite_forest(),
        Area::BrainrotKitchen => build_brainrot_kitchen(),
    }
}

pub fn get_door_targets() -> Vec<DoorTarget> {
    vec![
        // Flavortown -> Soggy Garden (right door)
        DoorTarget {
            from_area: Area::FlavortownSquare,
            from_x: MAP_WIDTH - 1,
            from_y: 7,
            to_area: Area::SoggyGarden,
            to_x: 1.5 * TILE_SIZE,
            to_y: 7.0 * TILE_SIZE,
        },
        // Soggy Garden -> Flavortown (left door)
        DoorTarget {
            from_area: Area::SoggyGarden,
            from_x: 0,
            from_y: 7,
            to_area: Area::FlavortownSquare,
            to_x: (MAP_WIDTH as f32 - 2.5) * TILE_SIZE,
            to_y: 7.0 * TILE_SIZE,
        },
        // Soggy Garden -> Sus Market (right door)
        DoorTarget {
            from_area: Area::SoggyGarden,
            from_x: MAP_WIDTH - 1,
            from_y: 7,
            to_area: Area::SusMarket,
            to_x: 1.5 * TILE_SIZE,
            to_y: 7.0 * TILE_SIZE,
        },
        // Sus Market -> Soggy Garden (left door)
        DoorTarget {
            from_area: Area::SusMarket,
            from_x: 0,
            from_y: 7,
            to_area: Area::SoggyGarden,
            to_x: (MAP_WIDTH as f32 - 2.5) * TILE_SIZE,
            to_y: 7.0 * TILE_SIZE,
        },
        // Sus Market -> Fortnite Forest (right door)
        DoorTarget {
            from_area: Area::SusMarket,
            from_x: MAP_WIDTH - 1,
            from_y: 7,
            to_area: Area::FortniteForest,
            to_x: 1.5 * TILE_SIZE,
            to_y: 7.0 * TILE_SIZE,
        },
        // Fortnite Forest -> Sus Market (left door)
        DoorTarget {
            from_area: Area::FortniteForest,
            from_x: 0,
            from_y: 7,
            to_area: Area::SusMarket,
            to_x: (MAP_WIDTH as f32 - 2.5) * TILE_SIZE,
            to_y: 7.0 * TILE_SIZE,
        },
        // Fortnite Forest -> Brainrot Kitchen (right door)
        DoorTarget {
            from_area: Area::FortniteForest,
            from_x: MAP_WIDTH - 1,
            from_y: 7,
            to_area: Area::BrainrotKitchen,
            to_x: 1.5 * TILE_SIZE,
            to_y: 7.0 * TILE_SIZE,
        },
        // Brainrot Kitchen -> Fortnite Forest (left door)
        DoorTarget {
            from_area: Area::BrainrotKitchen,
            from_x: 0,
            from_y: 7,
            to_area: Area::FortniteForest,
            to_x: (MAP_WIDTH as f32 - 2.5) * TILE_SIZE,
            to_y: 7.0 * TILE_SIZE,
        },
    ]
}
