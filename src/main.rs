mod achievement;
mod camera;
mod constants;
mod cutscene;
mod intro;
mod inventory;
mod npc;
mod player;
mod quest;
mod recipe;
mod ui;
mod world;

use macroquad::prelude::*;

use achievement::AchievementTracker;
use camera::GameCamera;
use constants::*;
use cutscene::{area_entrance_cutscene, cooking_cutscene, quest_complete_cutscene, CutscenePlayer};
use intro::IntroState;
use inventory::Inventory;
use npc::{create_npcs, Npc};
use player::Player;
use quest::{
    create_quests, current_quest_index, unlocked_areas, update_quest_states, Quest, QuestState,
};
use recipe::{all_recipes, try_craft, Recipe};
use ui::*;
use world::{build_map, get_door_targets, Area, Tile, TileMap};

// ---------------------------------------------------------------------------
// Game state machine
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum GameScreen {
    Title,
    Intro,
    Playing,
    Victory,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum PlayState {
    Exploring,
    Dialogue,
    InventoryScreen,
    QuestLog,
    Cooking,
    Cutscene,
}

// ---------------------------------------------------------------------------
// Floating text for "+10 AURA" popups
// ---------------------------------------------------------------------------

struct FloatingText {
    text: String,
    x: f32,
    y: f32,
    age: f32,
    max_age: f32,
}

// ---------------------------------------------------------------------------
// Main game struct
// ---------------------------------------------------------------------------

struct Game {
    screen: GameScreen,
    play_state: PlayState,
    player: Player,
    inventory: Inventory,
    map: TileMap,
    current_area: Area,
    quests: Vec<Quest>,
    npcs: Vec<Npc>,
    recipes: Vec<Recipe>,
    cam: GameCamera,

    // Dialogue
    dialogue_speaker: String,
    dialogue_text: String,
    dialogue_queue: Vec<(String, String)>,

    // Cooking UI
    cooking_selected: usize,

    // Floating texts
    floating_texts: Vec<FloatingText>,

    // Track picked-up items per area to avoid respawning
    picked_up: Vec<(Area, usize, usize)>,

    // New systems
    achievements: AchievementTracker,
    intro: IntroState,
    cutscene: CutscenePlayer,
    near_cooking_station: bool,
    has_moved: bool,
    areas_entered_cutscene: Vec<Area>,
    /// Restore state after cutscene ends
    post_cutscene_state: Option<PlayState>,
}

impl Game {
    fn new() -> Self {
        let area = Area::FlavortownSquare;
        let map = build_map(area);
        Self {
            screen: GameScreen::Title,
            play_state: PlayState::Exploring,
            player: Player::new(5.0 * TILE_SIZE, 7.0 * TILE_SIZE),
            inventory: Inventory::new(),
            map,
            current_area: area,
            quests: create_quests(),
            npcs: create_npcs(),
            recipes: all_recipes(),
            cam: GameCamera::new(),
            dialogue_speaker: String::new(),
            dialogue_text: String::new(),
            dialogue_queue: Vec::new(),
            cooking_selected: 0,
            floating_texts: Vec::new(),
            picked_up: Vec::new(),
            achievements: AchievementTracker::new(),
            intro: IntroState::new(),
            cutscene: CutscenePlayer::new(),
            near_cooking_station: false,
            has_moved: false,
            areas_entered_cutscene: vec![Area::FlavortownSquare], // skip cutscene for starting area
            post_cutscene_state: None,
        }
    }

    fn start_game(&mut self) {
        self.screen = GameScreen::Intro;
        self.intro.start();
    }

    fn begin_playing(&mut self) {
        self.screen = GameScreen::Playing;
        self.play_state = PlayState::Exploring;
        self.player = Player::new(5.0 * TILE_SIZE, 7.0 * TILE_SIZE);
        self.inventory = Inventory::new();
        self.current_area = Area::FlavortownSquare;
        self.map = build_map(self.current_area);
        self.quests = create_quests();
        self.npcs = create_npcs();
        self.floating_texts.clear();
        self.picked_up.clear();
        self.dialogue_queue.clear();
        self.achievements.reset();
        self.cutscene = CutscenePlayer::new();
        self.near_cooking_station = false;
        self.has_moved = false;
        self.areas_entered_cutscene = vec![Area::FlavortownSquare];
        self.post_cutscene_state = None;
    }

    fn change_area(&mut self, area: Area, spawn_x: f32, spawn_y: f32) {
        self.current_area = area;
        self.map = build_map(area);

        // Remove picked-up items from this map
        for &(a, x, y) in &self.picked_up {
            if a == area {
                self.map.set_tile(x, y, Tile::Grass);
            }
        }

        self.player.x = spawn_x;
        self.player.y = spawn_y;

        // Achievement
        self.achievements.on_area_enter(area);
        self.achievements.on_aura_change(self.player.aura);

        // Area entrance cutscene (only first time)
        if !self.areas_entered_cutscene.contains(&area) {
            self.areas_entered_cutscene.push(area);
            let beats = area_entrance_cutscene(area.display_name());
            if !beats.is_empty() {
                let focus_x = self.player.x + TILE_SIZE / 2.0;
                let focus_y = self.player.y + TILE_SIZE / 2.0;
                self.cutscene.start(beats, focus_x, focus_y);
                self.post_cutscene_state = Some(PlayState::Exploring);
                self.play_state = PlayState::Cutscene;
            }
        }
    }

    fn show_dialogue(&mut self, speaker: &str, text: &str) {
        self.play_state = PlayState::Dialogue;
        self.dialogue_speaker = speaker.to_string();
        self.dialogue_text = text.to_string();
    }

    fn add_floating_text(&mut self, text: &str, x: f32, y: f32) {
        self.floating_texts.push(FloatingText {
            text: text.to_string(),
            x,
            y,
            age: 0.0,
            max_age: 2.0,
        });
    }

    // ---- Proximity check ----
    fn update_proximity(&mut self) {
        let (fx, fy) = self.player.facing_tile();
        let px = self.player.tile_x();
        let py = self.player.tile_y();
        self.near_cooking_station = self.map.get_tile(fx, fy) == Tile::CookingStation
            || self.map.get_tile(px, py) == Tile::CookingStation;
    }

    // ---- Interaction logic ----

    fn try_interact(&mut self) {
        let player_center = self.player.center();

        // Check NPCs
        let npcs_in_area: Vec<usize> = self
            .npcs
            .iter()
            .enumerate()
            .filter(|(_, n)| n.area == self.current_area)
            .map(|(i, _)| i)
            .collect();

        for idx in npcs_in_area {
            let npc_center = self.npcs[idx].center();
            let dist = player_center.distance(npc_center);
            if dist < INTERACT_DISTANCE * 1.5 {
                self.interact_npc(idx);
                return;
            }
        }

        // Check tile in front of player
        let (fx, fy) = self.player.facing_tile();
        let tile = self.map.get_tile(fx, fy);

        match tile {
            Tile::CookingStation => {
                self.play_state = PlayState::Cooking;
                self.cooking_selected = 0;
            }
            Tile::ItemPickup(item) => {
                self.pickup_item(item, fx, fy);
            }
            Tile::Door => {
                self.try_door(fx, fy);
            }
            _ => {}
        }

        // Also check tile player is standing on
        let px = self.player.tile_x();
        let py = self.player.tile_y();
        let standing_tile = self.map.get_tile(px, py);
        if let Tile::ItemPickup(item) = standing_tile {
            self.pickup_item(item, px, py);
        }
    }

    fn pickup_item(&mut self, item: inventory::Item, tx: usize, ty: usize) {
        if self.inventory.add_item(item, 1) {
            self.map.set_tile(tx, ty, Tile::Grass);
            self.picked_up.push((self.current_area, tx, ty));
            let msg = format!("Got {}!", item.display_name());
            self.add_floating_text(&msg, self.player.x, self.player.y);

            // Achievements
            let unique_count = self.inventory.slots.len();
            let full = unique_count >= MAX_INVENTORY_SLOTS;
            self.achievements.on_item_pickup(unique_count, full);

            // Fragment achievements
            if item == inventory::Item::RecipeFragment {
                self.achievements
                    .on_fragment_get(self.inventory.fragment_count());
            }
        } else {
            self.add_floating_text(
                "Pockets full! NPC energy!",
                self.player.x,
                self.player.y,
            );
        }
    }

    fn interact_npc(&mut self, npc_idx: usize) {
        let npc = &self.npcs[npc_idx];
        let quest_id = npc.quest_id;
        let npc_kind = npc.kind;

        // Achievement: talked to NPC
        self.achievements.on_npc_talk(npc_kind);

        if let Some(qid) = quest_id {
            // Pre-compute indices before taking mutable borrow
            let cur_idx = current_quest_index(&self.quests);
            let quest_idx = self
                .quests
                .iter()
                .position(|q| q.id == qid)
                .unwrap_or(99);

            // Find the quest
            if let Some(quest) = self.quests.iter_mut().find(|q| q.id == qid) {
                match quest.state {
                    QuestState::NotStarted => {
                        if quest_idx <= cur_idx {
                            let text = quest.start_dialogue.to_string();
                            let name = npc.name.to_string();
                            quest.state = QuestState::Active;
                            self.achievements.on_quest_start();
                            self.show_dialogue(&name, &text);
                        } else {
                            let name = npc.name.to_string();
                            self.show_dialogue(
                                &name,
                                "You're not ready for this yet.\nFinish your current quest first!",
                            );
                        }
                    }
                    QuestState::Active => {
                        let text = quest.active_dialogue.to_string();
                        let name = npc.name.to_string();
                        self.show_dialogue(&name, &text);
                    }
                    QuestState::ReadyToTurnIn => {
                        let quest_name = quest.name.to_string();
                        let text = quest.turn_in_dialogue.to_string();
                        let complete_text = quest.complete_dialogue.to_string();
                        let reward_frags = quest.reward_fragments;
                        let aura_reward = quest.aura_reward;
                        let required_item = quest.required_item;
                        let required_count = quest.required_count;
                        let name = npc.name.to_string();

                        // Turn in
                        quest.state = QuestState::Completed;
                        self.inventory.remove_item(required_item, required_count);

                        if reward_frags > 0 {
                            self.inventory
                                .add_item(inventory::Item::RecipeFragment, reward_frags);
                            self.achievements
                                .on_fragment_get(self.inventory.fragment_count());
                        }
                        self.player.aura += aura_reward;

                        // Achievements
                        let completed_count = self
                            .quests
                            .iter()
                            .filter(|q| q.state == QuestState::Completed)
                            .count();
                        self.achievements.on_quest_complete(completed_count);
                        self.achievements.on_aura_change(self.player.aura);

                        // Show the turn-in dialogue, then queue completion text
                        self.dialogue_queue.push((name.clone(), complete_text));
                        self.show_dialogue(&name, &text);

                        let aura_text = format!("+{} AURA", aura_reward);
                        self.add_floating_text(&aura_text, self.player.x, self.player.y - 20.0);

                        // Queue a dramatic cutscene after dialogue clears
                        let cutscene_beats = quest_complete_cutscene(&quest_name);
                        if !cutscene_beats.is_empty() {
                            // We'll trigger this when dialogue ends — store it
                            // Actually, we can just queue it into the dialogue flow via a marker
                            // For simplicity: we start the cutscene from a special dialogue end hook
                            let npc_x = self.npcs[npc_idx].x + TILE_SIZE / 2.0;
                            let npc_y = self.npcs[npc_idx].y + TILE_SIZE / 2.0;
                            self.cutscene.start(cutscene_beats, npc_x, npc_y);
                            // Don't switch to cutscene yet — let dialogue play first
                            // The cutscene will activate after dialogue ends
                        }
                    }
                    QuestState::Completed => {
                        let name = npc.name.to_string();
                        let idle =
                            npc.idle_lines[(get_time() as usize) % npc.idle_lines.len()];
                        self.show_dialogue(&name, idle);
                    }
                }
                return;
            }
        }

        // No quest - idle dialogue
        let name = npc.name.to_string();
        let idle = npc.idle_lines[(get_time() as usize) % npc.idle_lines.len()];
        self.show_dialogue(&name, idle);
    }

    fn try_door(&mut self, door_x: usize, door_y: usize) {
        let targets = get_door_targets();
        let unlocked = unlocked_areas(&self.quests);

        for target in &targets {
            if target.from_area == self.current_area
                && target.from_x == door_x
                && target.from_y == door_y
            {
                if unlocked.contains(&target.to_area) {
                    self.change_area(target.to_area, target.to_x, target.to_y);
                    let name = target.to_area.display_name().to_string();
                    self.add_floating_text(&name, self.player.x, self.player.y - 30.0);
                } else {
                    self.achievements.on_locked_door();
                    self.add_floating_text(
                        "Locked! Complete your quest first.",
                        self.player.x,
                        self.player.y,
                    );
                }
                return;
            }
        }
    }

    fn try_cook(&mut self) {
        let recipe_idx = self.cooking_selected;
        if recipe_idx < self.recipes.len() {
            let recipe = self.recipes[recipe_idx].clone();
            if let Some(item) = try_craft(&mut self.inventory, &recipe) {
                // Achievement
                self.achievements.on_cook(item);

                // Cooking cutscene!
                let beats = cooking_cutscene(item.display_name());
                let focus_x = self.player.x + TILE_SIZE / 2.0;
                let focus_y = self.player.y + TILE_SIZE / 2.0;
                self.cutscene.start(beats, focus_x, focus_y);
                self.post_cutscene_state = Some(PlayState::Exploring);
                self.play_state = PlayState::Cutscene;

                let msg = recipe.unlock_message.to_string();
                self.dialogue_queue
                    .push(("Chef Rizz".to_string(), msg));

                self.add_floating_text(
                    &format!("Cooked {}!", item.display_name()),
                    self.player.x,
                    self.player.y,
                );
            } else {
                self.add_floating_text(
                    "Missing ingredients! That's mid.",
                    self.player.x,
                    self.player.y,
                );
            }
        }
    }

    fn check_auto_pickup(&mut self) {
        let px = self.player.tile_x();
        let py = self.player.tile_y();
        if let Tile::ItemPickup(item) = self.map.get_tile(px, py) {
            self.pickup_item(item, px, py);
        }
    }

    fn check_door_collision(&mut self) {
        let px = self.player.tile_x();
        let py = self.player.tile_y();
        if self.map.get_tile(px, py) == Tile::Door {
            self.try_door(px, py);
        }
    }

    // ---- Update ----

    fn update(&mut self) {
        let dt = get_frame_time();

        // Always update achievement toasts
        self.achievements.update_toasts(dt);

        match self.screen {
            GameScreen::Title => {
                if is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::Space) {
                    self.start_game();
                }
            }
            GameScreen::Intro => {
                if self.intro.update(dt) {
                    self.begin_playing();
                }
            }
            GameScreen::Victory => {
                if is_key_pressed(KeyCode::Escape) {
                    self.screen = GameScreen::Title;
                }
            }
            GameScreen::Playing => {
                self.update_playing(dt);
            }
        }
    }

    fn update_playing(&mut self, dt: f32) {
        // Update floating texts
        self.floating_texts.retain_mut(|ft| {
            ft.age += dt;
            ft.age < ft.max_age
        });

        // Update quest states based on inventory
        update_quest_states(&mut self.quests, &self.inventory);

        // Check for victory condition
        if self.quests.iter().all(|q| q.state == QuestState::Completed)
            && self.play_state == PlayState::Exploring
        {
            self.screen = GameScreen::Victory;
            return;
        }

        match self.play_state {
            PlayState::Exploring => {
                self.player.update(&self.map, dt);
                self.cam.follow_player(self.player.x, self.player.y);

                // First movement achievement
                if !self.has_moved
                    && (is_key_down(KeyCode::W)
                        || is_key_down(KeyCode::A)
                        || is_key_down(KeyCode::S)
                        || is_key_down(KeyCode::D)
                        || is_key_down(KeyCode::Up)
                        || is_key_down(KeyCode::Down)
                        || is_key_down(KeyCode::Left)
                        || is_key_down(KeyCode::Right))
                {
                    self.has_moved = true;
                    self.achievements.on_move();
                }

                // Update proximity for cooking hint
                self.update_proximity();

                // Auto-pickup items
                self.check_auto_pickup();

                // Door collision
                self.check_door_collision();

                // Interact
                if is_key_pressed(KeyCode::E) {
                    self.try_interact();
                }

                // Open inventory
                if is_key_pressed(KeyCode::I) {
                    self.play_state = PlayState::InventoryScreen;
                }

                // Open quest log
                if is_key_pressed(KeyCode::Q) {
                    self.play_state = PlayState::QuestLog;
                }

                // Cook
                if is_key_pressed(KeyCode::C) && self.near_cooking_station {
                    self.play_state = PlayState::Cooking;
                    self.cooking_selected = 0;
                }

                // ESC to title
                if is_key_pressed(KeyCode::Escape) {
                    self.screen = GameScreen::Title;
                }
            }
            PlayState::Dialogue => {
                if is_key_pressed(KeyCode::E)
                    || is_key_pressed(KeyCode::Enter)
                    || is_key_pressed(KeyCode::Space)
                {
                    if let Some((speaker, text)) = self.dialogue_queue.pop() {
                        self.dialogue_speaker = speaker;
                        self.dialogue_text = text;
                    } else {
                        // Dialogue is done — check if a cutscene is queued
                        if self.cutscene.active {
                            self.post_cutscene_state = Some(PlayState::Exploring);
                            self.play_state = PlayState::Cutscene;
                        } else {
                            self.play_state = PlayState::Exploring;
                        }
                    }
                }
            }
            PlayState::InventoryScreen => {
                if is_key_pressed(KeyCode::I) || is_key_pressed(KeyCode::Escape) {
                    self.play_state = PlayState::Exploring;
                }
                if (is_key_pressed(KeyCode::Right) || is_key_pressed(KeyCode::D))
                    && !self.inventory.slots.is_empty()
                {
                    self.inventory.selected =
                        (self.inventory.selected + 1) % self.inventory.slots.len();
                }
                if (is_key_pressed(KeyCode::Left) || is_key_pressed(KeyCode::A))
                    && !self.inventory.slots.is_empty()
                {
                    self.inventory.selected = if self.inventory.selected == 0 {
                        self.inventory.slots.len() - 1
                    } else {
                        self.inventory.selected - 1
                    };
                }
            }
            PlayState::QuestLog => {
                if is_key_pressed(KeyCode::Q) || is_key_pressed(KeyCode::Escape) {
                    self.play_state = PlayState::Exploring;
                }
            }
            PlayState::Cooking => {
                if is_key_pressed(KeyCode::C) || is_key_pressed(KeyCode::Escape) {
                    self.play_state = PlayState::Exploring;
                }
                if (is_key_pressed(KeyCode::Up) || is_key_pressed(KeyCode::W))
                    && self.cooking_selected > 0
                {
                    self.cooking_selected -= 1;
                }
                if (is_key_pressed(KeyCode::Down) || is_key_pressed(KeyCode::S))
                    && self.cooking_selected < self.recipes.len() - 1
                {
                    self.cooking_selected += 1;
                }
                if is_key_pressed(KeyCode::E) || is_key_pressed(KeyCode::Enter) {
                    self.try_cook();
                }
            }
            PlayState::Cutscene => {
                // Update cutscene; apply camera zoom
                let done = self.cutscene.update(dt);

                // Apply cutscene camera overrides
                if self.cutscene.active {
                    self.cam.zoom = self.cutscene.camera_zoom;
                    self.cam.target = self.cutscene.camera_target;
                }

                if done {
                    self.cam.zoom = 1.0;
                    self.cam.follow_player(self.player.x, self.player.y);

                    // Check if there's queued dialogue to show after cutscene
                    if let Some((speaker, text)) = self.dialogue_queue.pop() {
                        self.dialogue_speaker = speaker;
                        self.dialogue_text = text;
                        self.play_state = PlayState::Dialogue;
                    } else if let Some(state) = self.post_cutscene_state.take() {
                        self.play_state = state;
                    } else {
                        self.play_state = PlayState::Exploring;
                    }
                }
            }
        }
    }

    // ---- Draw ----

    fn draw(&self) {
        match self.screen {
            GameScreen::Title => {
                draw_title_screen();
            }
            GameScreen::Intro => {
                self.intro.draw();
            }
            GameScreen::Victory => {
                draw_victory_screen(self.player.aura, &self.achievements);
            }
            GameScreen::Playing => {
                self.draw_playing();
            }
        }

        // Achievement toasts always on top
        if self.screen == GameScreen::Playing {
            draw_toasts(&self.achievements);
        }
    }

    fn draw_playing(&self) {
        clear_background(BLACK);

        // World camera (may be overridden by cutscene zoom)
        let mut cam = self.cam.to_macroquad_camera();
        if self.cutscene.active {
            cam.zoom = vec2(
                self.cutscene.camera_zoom * 2.0 / screen_width(),
                self.cutscene.camera_zoom * 2.0 / screen_height(),
            );
            cam.target = self.cutscene.camera_target;
        }
        set_camera(&cam);

        // Draw map
        self.map.draw();

        // Draw NPCs in current area
        for npc in &self.npcs {
            if npc.area == self.current_area {
                npc.draw();
            }
        }

        // Draw player
        self.player.draw();

        // Draw floating texts (in world space)
        for ft in &self.floating_texts {
            draw_floating_text(&ft.text, ft.x, ft.y, ft.age, ft.max_age);
        }

        // Switch to screen-space for UI
        set_default_camera();

        // HUD (always visible unless in cutscene)
        if self.play_state != PlayState::Cutscene {
            draw_hud(
                &self.inventory,
                self.player.aura,
                self.current_area.display_name(),
                &self.achievements,
            );

            // Quest tracker (top-right, always during exploration)
            if self.play_state == PlayState::Exploring {
                draw_quest_tracker(&self.quests, &self.inventory);

                // Cooking station proximity hint
                draw_cooking_hint(self.near_cooking_station, &self.quests, &self.inventory);
            }
        }

        // Overlays
        match self.play_state {
            PlayState::Dialogue => {
                draw_dialogue(&self.dialogue_speaker, &self.dialogue_text);
            }
            PlayState::InventoryScreen => {
                draw_inventory_screen(&self.inventory);
            }
            PlayState::QuestLog => {
                draw_quest_log(&self.quests, self.inventory.fragment_count());
            }
            PlayState::Cooking => {
                draw_cooking_ui(&self.recipes, self.cooking_selected, &self.inventory);
            }
            PlayState::Cutscene => {
                self.cutscene.draw();
            }
            PlayState::Exploring => {}
        }
    }
}

// ---------------------------------------------------------------------------
// Entry point
// ---------------------------------------------------------------------------

fn window_conf() -> Conf {
    Conf {
        window_title: "COOKOFF: The Skibidi Chef Saga".to_string(),
        window_width: 800,
        window_height: 600,
        window_resizable: true,
        ..Default::default()
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    let mut game = Game::new();

    loop {
        game.update();
        game.draw();
        next_frame().await;
    }
}
