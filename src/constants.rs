use macroquad::prelude::*;

// Tile / grid
pub const TILE_SIZE: f32 = 32.0;
pub const MAP_WIDTH: usize = 20;
pub const MAP_HEIGHT: usize = 15;

// Player
pub const PLAYER_SPEED: f32 = 120.0;
pub const PLAYER_SIZE: f32 = 28.0;

// NPC
pub const NPC_SIZE: f32 = 28.0;
pub const INTERACT_DISTANCE: f32 = 40.0;

// UI
pub const HUD_HEIGHT: f32 = 48.0;
pub const DIALOGUE_BOX_HEIGHT: f32 = 120.0;
pub const FONT_SIZE: f32 = 20.0;
pub const TITLE_FONT_SIZE: f32 = 40.0;
pub const INVENTORY_SLOT_SIZE: f32 = 40.0;

// Inventory
pub const MAX_INVENTORY_SLOTS: usize = 10;

// Colors - World
pub const COLOR_GRASS: Color = Color::new(0.30, 0.65, 0.30, 1.0);
pub const COLOR_GRASS_DARK: Color = Color::new(0.22, 0.50, 0.22, 1.0);
pub const COLOR_GRASS_LIGHT: Color = Color::new(0.40, 0.75, 0.35, 1.0);
pub const COLOR_WALL: Color = Color::new(0.40, 0.30, 0.25, 1.0);
pub const COLOR_WALL_MORTAR: Color = Color::new(0.55, 0.50, 0.42, 1.0);
pub const COLOR_WALL_BRICK: Color = Color::new(0.45, 0.28, 0.22, 1.0);
pub const COLOR_WATER: Color = Color::new(0.20, 0.40, 0.80, 1.0);
pub const COLOR_WATER_LIGHT: Color = Color::new(0.35, 0.55, 0.90, 1.0);
pub const COLOR_WATER_FOAM: Color = Color::new(0.70, 0.85, 1.0, 0.6);
pub const COLOR_FLOOR: Color = Color::new(0.75, 0.70, 0.60, 1.0);
pub const COLOR_FLOOR_ALT: Color = Color::new(0.68, 0.63, 0.53, 1.0);
pub const COLOR_DOOR: Color = Color::new(0.85, 0.75, 0.20, 1.0);
pub const COLOR_DOOR_GLOW: Color = Color::new(1.0, 0.92, 0.40, 0.3);
pub const COLOR_COOKING_STATION: Color = Color::new(0.90, 0.45, 0.10, 1.0);
pub const COLOR_STOVE_BODY: Color = Color::new(0.25, 0.25, 0.28, 1.0);
pub const COLOR_STOVE_TOP: Color = Color::new(0.35, 0.35, 0.38, 1.0);
pub const COLOR_STEAM: Color = Color::new(0.90, 0.90, 0.95, 0.5);
pub const COLOR_SWAMP: Color = Color::new(0.25, 0.45, 0.20, 1.0);
pub const COLOR_SWAMP_BUBBLE: Color = Color::new(0.35, 0.55, 0.25, 0.7);
pub const COLOR_LILYPAD: Color = Color::new(0.20, 0.60, 0.15, 1.0);
pub const COLOR_DARK_GRASS: Color = Color::new(0.15, 0.35, 0.15, 1.0);
pub const COLOR_DARK_GRASS_BLADE: Color = Color::new(0.12, 0.45, 0.12, 1.0);
pub const COLOR_LAVA: Color = Color::new(0.90, 0.20, 0.05, 1.0);
pub const COLOR_LAVA_BRIGHT: Color = Color::new(1.0, 0.60, 0.10, 1.0);
pub const COLOR_LAVA_CRACK: Color = Color::new(1.0, 0.85, 0.20, 0.8);
pub const COLOR_MARKET_FLOOR: Color = Color::new(0.80, 0.75, 0.55, 1.0);
pub const COLOR_MARKET_FLOOR_ALT: Color = Color::new(0.70, 0.65, 0.48, 1.0);
pub const COLOR_STALL: Color = Color::new(0.60, 0.40, 0.20, 1.0);
pub const COLOR_AWNING_A: Color = Color::new(0.85, 0.25, 0.20, 1.0);
pub const COLOR_AWNING_B: Color = Color::new(0.95, 0.90, 0.80, 1.0);
pub const COLOR_MUSHROOM: Color = Color::new(0.70, 0.55, 0.80, 1.0);
pub const COLOR_ITEM_PICKUP: Color = Color::new(1.0, 1.0, 0.3, 1.0);
pub const COLOR_ITEM_GLOW: Color = Color::new(1.0, 1.0, 0.5, 0.25);

// Colors - Player
pub const COLOR_PLAYER: Color = Color::new(0.20, 0.60, 0.95, 1.0);
pub const COLOR_PLAYER_HAT: Color = WHITE;
pub const COLOR_PLAYER_SKIN: Color = Color::new(0.93, 0.76, 0.60, 1.0);
pub const COLOR_PLAYER_APRON: Color = Color::new(0.95, 0.95, 0.97, 1.0);
pub const COLOR_PLAYER_PANTS: Color = Color::new(0.20, 0.20, 0.25, 1.0);
pub const COLOR_PLAYER_SHOE: Color = Color::new(0.15, 0.12, 0.10, 1.0);
pub const COLOR_PLAYER_CHEEK: Color = Color::new(0.95, 0.55, 0.50, 0.5);
pub const COLOR_SHADOW: Color = Color::new(0.0, 0.0, 0.0, 0.25);

// Colors - NPC
pub const COLOR_NPC_BUSSIN: Color = Color::new(0.75, 0.75, 0.80, 1.0);
pub const COLOR_NPC_BUSSIN_DARK: Color = Color::new(0.55, 0.55, 0.62, 1.0);
pub const COLOR_NPC_OHIO: Color = Color::new(0.90, 0.60, 0.20, 1.0);
pub const COLOR_NPC_OHIO_VEST: Color = Color::new(0.50, 0.30, 0.15, 1.0);
pub const COLOR_NPC_OHIO_SHIRT: Color = Color::new(0.85, 0.20, 0.20, 1.0);
pub const COLOR_NPC_GRANDMA: Color = Color::new(0.85, 0.50, 0.65, 1.0);
pub const COLOR_NPC_GRANDMA_SHAWL: Color = Color::new(0.60, 0.30, 0.55, 1.0);
pub const COLOR_NPC_GRANDMA_HAIR: Color = Color::new(0.80, 0.80, 0.82, 1.0);
pub const COLOR_NPC_BOSS: Color = Color::new(0.80, 0.15, 0.15, 1.0);
pub const COLOR_SAL_BODY: Color = Color::new(0.90, 0.55, 0.15, 1.0);
pub const COLOR_SAL_SPOTS: Color = Color::new(0.95, 0.30, 0.10, 1.0);
pub const COLOR_DAN_BODY: Color = Color::new(0.60, 0.60, 0.62, 1.0);
pub const COLOR_DAN_OUTLINE: Color = Color::new(0.45, 0.45, 0.48, 1.0);
pub const COLOR_EMPEROR_ROBE: Color = Color::new(0.40, 0.10, 0.50, 1.0);
pub const COLOR_EMPEROR_CROWN: Color = Color::new(1.0, 0.85, 0.0, 1.0);
pub const COLOR_EMPEROR_CAPE: Color = Color::new(0.55, 0.05, 0.15, 1.0);

// Colors - UI
pub const COLOR_HUD_BG: Color = Color::new(0.10, 0.10, 0.15, 0.90);
pub const COLOR_DIALOGUE_BG: Color = Color::new(0.05, 0.05, 0.10, 0.92);
pub const COLOR_DIALOGUE_BORDER: Color = Color::new(0.80, 0.70, 0.30, 1.0);
pub const COLOR_INVENTORY_SLOT: Color = Color::new(0.20, 0.20, 0.25, 0.85);
pub const COLOR_INVENTORY_SELECTED: Color = Color::new(0.80, 0.70, 0.30, 1.0);
pub const COLOR_QUEST_ACTIVE: Color = Color::new(0.30, 0.90, 0.40, 1.0);
pub const COLOR_QUEST_COMPLETE: Color = Color::new(0.60, 0.60, 0.60, 1.0);
pub const COLOR_AURA_TEXT: Color = Color::new(1.0, 0.85, 0.0, 1.0);
pub const COLOR_TRACKER_BG: Color = Color::new(0.08, 0.08, 0.12, 0.85);
pub const COLOR_HINT_READY: Color = Color::new(0.30, 0.95, 0.40, 1.0);
pub const COLOR_HINT_MISSING: Color = Color::new(0.95, 0.80, 0.20, 1.0);
