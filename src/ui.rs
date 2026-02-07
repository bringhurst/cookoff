use macroquad::prelude::*;

use crate::achievement::{draw_achievement_toast, draw_level_badge, AchievementTracker};
use crate::constants::*;
use crate::inventory::{draw_item_sprite, Inventory, Item};
use crate::quest::{active_quest, quest_recipe_ingredients, Quest, QuestState};
use crate::recipe::Recipe;

/// Draw the bottom HUD bar (inventory + aura + level badge)
pub fn draw_hud(inventory: &Inventory, aura: i32, area_name: &str, tracker: &AchievementTracker) {
    let sw = screen_width();
    let sh = screen_height();

    // Background bar
    draw_rectangle(0.0, sh - HUD_HEIGHT, sw, HUD_HEIGHT, COLOR_HUD_BG);
    draw_line(
        0.0,
        sh - HUD_HEIGHT,
        sw,
        sh - HUD_HEIGHT,
        2.0,
        COLOR_DIALOGUE_BORDER,
    );

    // Area name (left)
    draw_text(area_name, 8.0, sh - HUD_HEIGHT + 20.0, 16.0, WHITE);

    // Aura counter (left, below area name)
    let aura_text = format!("AURA: {}", aura);
    draw_text(
        &aura_text,
        8.0,
        sh - HUD_HEIGHT + 38.0,
        16.0,
        COLOR_AURA_TEXT,
    );

    // Level badge (after aura)
    draw_level_badge(tracker, 90.0, sh - HUD_HEIGHT + 6.0);

    // Inventory slots (center-right) with item sprites
    let max_visible = inventory.slots.len().min(8);
    let slots_start_x = sw / 2.0 - (max_visible as f32 * (INVENTORY_SLOT_SIZE + 4.0)) / 2.0;
    let slot_y = sh - HUD_HEIGHT + 4.0;

    for (i, slot) in inventory.slots.iter().enumerate().take(max_visible) {
        let sx = slots_start_x + i as f32 * (INVENTORY_SLOT_SIZE + 4.0);
        let border_color = if i == inventory.selected {
            COLOR_INVENTORY_SELECTED
        } else {
            COLOR_INVENTORY_SLOT
        };

        draw_rectangle(
            sx,
            slot_y,
            INVENTORY_SLOT_SIZE,
            INVENTORY_SLOT_SIZE,
            COLOR_INVENTORY_SLOT,
        );
        draw_rectangle_lines(
            sx,
            slot_y,
            INVENTORY_SLOT_SIZE,
            INVENTORY_SLOT_SIZE,
            2.0,
            border_color,
        );

        // Item sprite instead of colored block
        let item_cx = sx + INVENTORY_SLOT_SIZE / 2.0;
        let item_cy = slot_y + INVENTORY_SLOT_SIZE / 2.0 - 2.0;
        draw_item_sprite(slot.item, item_cx, item_cy, INVENTORY_SLOT_SIZE * 0.3);

        // Count
        if slot.count > 1 {
            let count_text = format!("{}", slot.count);
            draw_text(
                &count_text,
                sx + INVENTORY_SLOT_SIZE - 12.0,
                slot_y + 14.0,
                14.0,
                WHITE,
            );
        }
    }
    if inventory.slots.len() > max_visible {
        let more = format!("+{}", inventory.slots.len() - max_visible);
        let mx = slots_start_x + max_visible as f32 * (INVENTORY_SLOT_SIZE + 4.0);
        draw_text(&more, mx, slot_y + 25.0, 14.0, GRAY);
    }

    // Controls hint (right side)
    draw_text(
        "[E]Talk  [I]Items  [Q]uests  [C]ook",
        sw - 310.0,
        sh - HUD_HEIGHT + 20.0,
        12.0,
        GRAY,
    );
    draw_text(
        "[WASD]Move  [ESC]Menu",
        sw - 200.0,
        sh - HUD_HEIGHT + 36.0,
        12.0,
        GRAY,
    );
}

/// Draw the quest tracker in the top-right corner
pub fn draw_quest_tracker(quests: &[Quest], inventory: &Inventory) {
    let sw = screen_width();
    if let Some(quest) = active_quest(quests) {
        let panel_w = 220.0;
        let ingredients = quest_recipe_ingredients(quest);
        let panel_h = 42.0 + ingredients.len() as f32 * 22.0 + 20.0;
        let px = sw - panel_w - 8.0;
        let py = 8.0;

        // Background
        draw_rectangle(px, py, panel_w, panel_h, COLOR_TRACKER_BG);
        draw_rectangle_lines(
            px,
            py,
            panel_w,
            panel_h,
            1.0,
            Color::new(0.5, 0.4, 0.2, 0.5),
        );

        // Quest name
        let name_color = match quest.state {
            QuestState::NotStarted => DARKGRAY,
            QuestState::Active => COLOR_QUEST_ACTIVE,
            QuestState::ReadyToTurnIn => YELLOW,
            QuestState::Completed => COLOR_QUEST_COMPLETE,
        };
        draw_text(quest.name, px + 8.0, py + 16.0, 13.0, name_color);

        // Status line
        let status = match quest.state {
            QuestState::NotStarted => "Talk to quest giver!",
            QuestState::Active => "Gather ingredients:",
            QuestState::ReadyToTurnIn => "Return to quest giver!",
            QuestState::Completed => "Complete!",
        };
        draw_text(
            status,
            px + 8.0,
            py + 30.0,
            11.0,
            Color::new(0.7, 0.7, 0.7, 1.0),
        );

        // Ingredient checklist
        if quest.state == QuestState::Active || quest.state == QuestState::ReadyToTurnIn {
            for (i, (item, count)) in ingredients.iter().enumerate() {
                let iy = py + 40.0 + i as f32 * 22.0;
                let have = inventory.count_of(*item);
                let satisfied = have >= *count;

                // Checkmark or X
                let (mark, mark_color) = if satisfied {
                    ("OK", Color::new(0.3, 0.9, 0.3, 1.0))
                } else {
                    ("--", Color::new(0.9, 0.3, 0.3, 1.0))
                };
                draw_text(mark, px + 8.0, iy + 14.0, 11.0, mark_color);

                // Item sprite (tiny)
                draw_item_sprite(*item, px + 38.0, iy + 8.0, 5.0);

                // Name + count
                let text = format!("{} {}/{}", item.display_name(), have, count);
                let text_color = if satisfied {
                    Color::new(0.6, 0.9, 0.6, 1.0)
                } else {
                    Color::new(0.9, 0.7, 0.5, 1.0)
                };
                draw_text(&text, px + 50.0, iy + 14.0, 12.0, text_color);
            }

            // "Ready to cook!" hint
            let all_ready = ingredients
                .iter()
                .all(|(item, count)| inventory.has_item(*item, *count));
            if all_ready {
                let hint_y = py + 42.0 + ingredients.len() as f32 * 22.0;
                let blink = (get_time() * 3.0).sin() > 0.0;
                if blink {
                    draw_text(
                        "Find a stove! Press [C]!",
                        px + 8.0,
                        hint_y + 6.0,
                        12.0,
                        COLOR_HINT_READY,
                    );
                }
            }
        }
    }
}

/// Draw cooking station proximity hint above HUD
pub fn draw_cooking_hint(near_station: bool, quests: &[Quest], inventory: &Inventory) {
    if !near_station {
        return;
    }
    let sw = screen_width();
    let sh = screen_height();
    let y = sh - HUD_HEIGHT - 24.0;

    if let Some(quest) = active_quest(quests) {
        if quest.state == QuestState::Active || quest.state == QuestState::ReadyToTurnIn {
            let ingredients = quest_recipe_ingredients(quest);
            let all_ready = ingredients
                .iter()
                .all(|(item, count)| inventory.has_item(*item, *count));

            let (text, color) = if all_ready {
                ("Press [C] - Ready to cook!", COLOR_HINT_READY)
            } else {
                let missing: Vec<String> = ingredients
                    .iter()
                    .filter(|(item, count)| !inventory.has_item(*item, *count))
                    .map(|(item, count)| {
                        let have = inventory.count_of(*item);
                        format!("{} {}/{}", item.display_name(), have, count)
                    })
                    .collect();
                let msg = format!("Press [C] - Need: {}", missing.join(", "));
                // Leak is fine for transient UI text
                (msg.leak() as &str, COLOR_HINT_MISSING)
            };

            let text_w = text.len() as f32 * 5.5;
            let bx = (sw - text_w) / 2.0 - 8.0;
            draw_rectangle(
                bx,
                y - 4.0,
                text_w + 16.0,
                20.0,
                Color::new(0.0, 0.0, 0.0, 0.7),
            );
            draw_text(text, bx + 8.0, y + 10.0, 14.0, color);
        }
    } else {
        let text = "Press [C] to cook!";
        let text_w = text.len() as f32 * 5.5;
        let bx = (sw - text_w) / 2.0 - 8.0;
        draw_rectangle(
            bx,
            y - 4.0,
            text_w + 16.0,
            20.0,
            Color::new(0.0, 0.0, 0.0, 0.7),
        );
        draw_text(
            text,
            bx + 8.0,
            y + 10.0,
            14.0,
            Color::new(0.8, 0.8, 0.8, 1.0),
        );
    }
}

/// Draw dialogue box overlay - auto-sizes to fit text content
pub fn draw_dialogue(speaker: &str, text: &str) {
    let sw = screen_width();
    let sh = screen_height();

    let box_x = 20.0;
    let box_w = sw - 40.0;
    let line_height = 18.0;
    let padding_top = 32.0; // space for speaker name
    let padding_bottom = 24.0; // space for continue hint

    // Count lines and compute needed height
    let lines: Vec<&str> = text.split('\n').collect();
    let text_height = lines.len() as f32 * line_height;
    let box_h = (padding_top + text_height + padding_bottom).max(80.0);

    // Position: sit above the HUD, grow upward as needed
    let box_y = sh - HUD_HEIGHT - box_h - 10.0;

    // Dim the area behind the dialogue slightly
    draw_rectangle(
        0.0,
        box_y - 20.0,
        sw,
        sh - box_y + 20.0 - HUD_HEIGHT,
        Color::new(0.0, 0.0, 0.0, 0.3),
    );

    // Background
    draw_rectangle(box_x, box_y, box_w, box_h, COLOR_DIALOGUE_BG);
    draw_rectangle_lines(box_x, box_y, box_w, box_h, 2.0, COLOR_DIALOGUE_BORDER);

    // Speaker name tab
    let name_w = speaker.len() as f32 * 9.0 + 20.0;
    draw_rectangle(box_x + 10.0, box_y - 12.0, name_w, 24.0, COLOR_DIALOGUE_BG);
    draw_rectangle_lines(
        box_x + 10.0,
        box_y - 12.0,
        name_w,
        24.0,
        1.0,
        COLOR_DIALOGUE_BORDER,
    );
    draw_text(
        speaker,
        box_x + 18.0,
        box_y + 6.0,
        FONT_SIZE,
        COLOR_DIALOGUE_BORDER,
    );

    // Dialogue text lines
    for (i, line) in lines.iter().enumerate() {
        draw_text(
            line,
            box_x + 18.0,
            box_y + padding_top + i as f32 * line_height,
            15.0,
            WHITE,
        );
    }

    // Continue hint (bottom-right of box)
    let blink = (get_time() * 3.0).sin() > 0.0;
    if blink {
        draw_text(
            "[E] Continue",
            box_x + box_w - 120.0,
            box_y + box_h - 8.0,
            14.0,
            GRAY,
        );
    }
}

/// Draw the inventory screen overlay with item sprites
pub fn draw_inventory_screen(inventory: &Inventory) {
    let sw = screen_width();
    let sh = screen_height();

    draw_rectangle(0.0, 0.0, sw, sh, Color::new(0.0, 0.0, 0.0, 0.7));

    let panel_w = 420.0;
    let panel_h = 370.0;
    let px = (sw - panel_w) / 2.0;
    let py = (sh - panel_h) / 2.0;

    draw_rectangle(px, py, panel_w, panel_h, COLOR_DIALOGUE_BG);
    draw_rectangle_lines(px, py, panel_w, panel_h, 2.0, COLOR_DIALOGUE_BORDER);
    draw_text(
        "INVENTORY",
        px + panel_w / 2.0 - 50.0,
        py + 30.0,
        FONT_SIZE,
        COLOR_DIALOGUE_BORDER,
    );

    if inventory.slots.is_empty() {
        draw_text(
            "Your pockets are giving NPC energy.",
            px + 40.0,
            py + 80.0,
            16.0,
            GRAY,
        );
        draw_text(
            "Nothing here. Go pick stuff up!",
            px + 40.0,
            py + 100.0,
            16.0,
            GRAY,
        );
    } else {
        for (i, slot) in inventory.slots.iter().enumerate() {
            let row = i / 5;
            let col = i % 5;
            let sx = px + 26.0 + col as f32 * 76.0;
            let sy = py + 60.0 + row as f32 * 76.0;

            let border = if i == inventory.selected {
                COLOR_INVENTORY_SELECTED
            } else {
                GRAY
            };

            draw_rectangle(sx, sy, 64.0, 64.0, COLOR_INVENTORY_SLOT);
            draw_rectangle_lines(sx, sy, 64.0, 64.0, 2.0, border);

            // Item sprite
            draw_item_sprite(slot.item, sx + 32.0, sy + 28.0, 12.0);

            // Count
            let count_text = format!("x{}", slot.count);
            draw_text(&count_text, sx + 6.0, sy + 58.0, 13.0, WHITE);
        }

        // Selected item details
        if let Some(slot) = inventory.slots.get(inventory.selected) {
            let detail_y = py + panel_h - 55.0;
            draw_text(
                slot.item.display_name(),
                px + 26.0,
                detail_y,
                FONT_SIZE,
                WHITE,
            );
            if slot.item.is_dish() {
                draw_text(
                    "(Cooked Dish)",
                    px + 26.0,
                    detail_y + 20.0,
                    14.0,
                    COLOR_AURA_TEXT,
                );
            }
        }
    }
    draw_text(
        "[I] Close  [Left/Right] Select",
        px + panel_w / 2.0 - 100.0,
        py + panel_h - 15.0,
        14.0,
        GRAY,
    );
}

/// Draw the quest log overlay
pub fn draw_quest_log(quests: &[Quest], fragment_count: u32) {
    let sw = screen_width();
    let sh = screen_height();

    draw_rectangle(0.0, 0.0, sw, sh, Color::new(0.0, 0.0, 0.0, 0.7));

    let panel_w = 500.0;
    let panel_h = 400.0;
    let px = (sw - panel_w) / 2.0;
    let py = (sh - panel_h) / 2.0;

    draw_rectangle(px, py, panel_w, panel_h, COLOR_DIALOGUE_BG);
    draw_rectangle_lines(px, py, panel_w, panel_h, 2.0, COLOR_DIALOGUE_BORDER);
    draw_text(
        "QUEST LOG",
        px + panel_w / 2.0 - 50.0,
        py + 30.0,
        FONT_SIZE,
        COLOR_DIALOGUE_BORDER,
    );

    let frag_text = format!("Recipe Fragments: {}/5", fragment_count);
    draw_text(&frag_text, px + 30.0, py + 55.0, 16.0, COLOR_AURA_TEXT);

    // Recipe fragment sprites
    for i in 0..5 {
        let fx = px + 200.0 + i as f32 * 25.0;
        if (i as u32) < fragment_count {
            draw_item_sprite(Item::RecipeFragment, fx, py + 48.0, 6.0);
        } else {
            draw_circle(fx, py + 48.0, 5.0, Color::new(0.3, 0.3, 0.3, 0.5));
        }
    }

    for (i, quest) in quests.iter().enumerate() {
        let qy = py + 80.0 + i as f32 * 55.0;
        let (status_text, color) = match quest.state {
            QuestState::NotStarted => ("[ ? ]", DARKGRAY),
            QuestState::Active => ("[...]", COLOR_QUEST_ACTIVE),
            QuestState::ReadyToTurnIn => ("[ ! ]", YELLOW),
            QuestState::Completed => ("[ W ]", COLOR_QUEST_COMPLETE),
        };

        draw_text(status_text, px + 20.0, qy + 16.0, 16.0, color);
        draw_text(quest.name, px + 70.0, qy + 16.0, 16.0, color);

        if quest.state == QuestState::Active || quest.state == QuestState::ReadyToTurnIn {
            draw_text(quest.description, px + 70.0, qy + 34.0, 12.0, GRAY);
        }
    }
    draw_text(
        "[Q] Close",
        px + panel_w / 2.0 - 30.0,
        py + panel_h - 15.0,
        14.0,
        GRAY,
    );
}

/// Draw the cooking UI overlay with item sprites per ingredient
pub fn draw_cooking_ui(recipes: &[Recipe], selected: usize, inventory: &Inventory) {
    let sw = screen_width();
    let sh = screen_height();

    draw_rectangle(0.0, 0.0, sw, sh, Color::new(0.0, 0.0, 0.0, 0.7));

    let panel_w = 480.0;
    let panel_h = 400.0;
    let px = (sw - panel_w) / 2.0;
    let py = (sh - panel_h) / 2.0;

    draw_rectangle(px, py, panel_w, panel_h, COLOR_DIALOGUE_BG);
    draw_rectangle_lines(px, py, panel_w, panel_h, 2.0, COLOR_COOKING_STATION);
    draw_text(
        "COOKING STATION",
        px + panel_w / 2.0 - 80.0,
        py + 30.0,
        FONT_SIZE,
        COLOR_COOKING_STATION,
    );

    for (i, recipe) in recipes.iter().enumerate() {
        let ry = py + 50.0 + i as f32 * 62.0;
        let is_selected = i == selected;
        let can_craft = recipe
            .ingredients
            .iter()
            .all(|(item, count)| inventory.has_item(*item, *count));

        // Selection highlight
        if is_selected {
            draw_rectangle(
                px + 4.0,
                ry - 2.0,
                panel_w - 8.0,
                58.0,
                Color::new(0.3, 0.3, 0.35, 0.4),
            );
        }

        let name_color = if is_selected && can_craft {
            COLOR_AURA_TEXT
        } else if is_selected {
            WHITE
        } else if can_craft {
            Color::new(0.5, 0.9, 0.5, 1.0)
        } else {
            GRAY
        };

        // Result item sprite
        draw_item_sprite(recipe.result, px + 24.0, ry + 18.0, 9.0);

        let marker = if is_selected { "> " } else { "  " };
        draw_text(
            &format!("{}{}", marker, recipe.name),
            px + 44.0,
            ry + 16.0,
            15.0,
            name_color,
        );

        // Ingredients with individual sprites and color coding
        let mut ing_x = px + 50.0;
        for (item, count) in &recipe.ingredients {
            let have = inventory.count_of(*item);
            let satisfied = have >= *count;

            // Tiny item sprite
            draw_item_sprite(*item, ing_x + 6.0, ry + 38.0, 5.0);

            let label = format!("{}/{}", have, count);
            let color = if satisfied {
                Color::new(0.4, 0.9, 0.4, 1.0)
            } else {
                Color::new(0.9, 0.35, 0.3, 1.0)
            };
            draw_text(&label, ing_x + 14.0, ry + 42.0, 11.0, color);

            ing_x += 55.0 + item.display_name().len() as f32 * 1.5;
        }
    }

    draw_text(
        "[Up/Down] Select  [E] Cook  [C/ESC] Close",
        px + panel_w / 2.0 - 150.0,
        py + panel_h - 15.0,
        14.0,
        GRAY,
    );
}

/// Draw floating text that fades out
pub fn draw_floating_text(text: &str, x: f32, y: f32, age: f32, max_age: f32) {
    let alpha = 1.0 - (age / max_age).min(1.0);
    let float_y = y - age * 30.0;
    let color = Color::new(1.0, 0.85, 0.0, alpha);
    draw_text(text, x, float_y, FONT_SIZE, color);
}

/// Draw the title screen
pub fn draw_title_screen() {
    let sw = screen_width();
    let sh = screen_height();
    let t = get_time() as f32;

    clear_background(Color::new(0.08, 0.06, 0.12, 1.0));

    // Animated background particles
    for i in 0..30 {
        let px = ((i as f32 * 29.3 + t * 8.0) % sw).abs();
        let py = ((i as f32 * 19.7 + t * 3.0) % sh).abs();
        let brightness = 0.1 + (t * 0.5 + i as f32 * 0.3).sin().abs() * 0.15;
        draw_circle(px, py, 1.5, Color::new(1.0, 0.85, 0.3, brightness));
    }

    // Title with glow
    let glow = 0.3 + (t * 1.5).sin().abs() * 0.2;
    draw_text(
        "COOKOFF",
        sw / 2.0 - 125.0,
        sh / 3.0 + 2.0,
        62.0,
        Color::new(0.8, 0.6, 0.0, glow),
    );
    draw_text("COOKOFF", sw / 2.0 - 124.0, sh / 3.0, 60.0, COLOR_AURA_TEXT);

    draw_text(
        "The Skibidi Chef Saga",
        sw / 2.0 - 100.0,
        sh / 3.0 + 40.0,
        FONT_SIZE,
        WHITE,
    );

    let blink = (t * 2.0).sin() > 0.0;
    if blink {
        draw_text(
            "Press [ENTER] to start",
            sw / 2.0 - 90.0,
            sh / 2.0 + 40.0,
            FONT_SIZE,
            WHITE,
        );
    }

    draw_text(
        "WASD/Arrows = Move | E = Interact | I = Inventory | Q = Quests",
        sw / 2.0 - 230.0,
        sh - 60.0,
        13.0,
        GRAY,
    );
    draw_text(
        "A game for Naya - featuring Demon Slayer, Harry Potter & Stranger Things",
        sw / 2.0 - 250.0,
        sh - 40.0,
        12.0,
        Color::new(0.5, 0.5, 0.6, 0.7),
    );
}

/// Draw the victory screen
pub fn draw_victory_screen(aura: i32, tracker: &AchievementTracker) {
    let sw = screen_width();
    let sh = screen_height();
    let t = get_time() as f32;

    clear_background(Color::new(0.05, 0.02, 0.08, 1.0));

    // Firework particles
    for i in 0..40 {
        let phase = t * 2.0 + i as f32 * 0.7;
        let px = sw / 2.0 + (phase * 1.3).cos() * (100.0 + i as f32 * 5.0) * (phase * 0.3).sin();
        let py = sh / 3.0 + (phase * 1.7).sin() * (80.0 + i as f32 * 3.0) * (phase * 0.4).cos();
        let colors = [RED, YELLOW, GREEN, Color::new(0.3, 0.5, 1.0, 1.0), MAGENTA];
        let c = colors[i % colors.len()];
        let alpha = 0.3 + (phase * 2.0).sin().abs() * 0.5;
        draw_circle(px, py, 2.0, Color::new(c.r, c.g, c.b, alpha));
    }

    // Screen shake
    let shake_x = (t * 20.0).sin() * 3.0;
    let shake_y = (t * 25.0).cos() * 3.0;

    draw_text(
        "GG",
        sw / 2.0 - 60.0 + shake_x,
        sh / 4.0 + shake_y,
        100.0,
        COLOR_AURA_TEXT,
    );
    draw_text(
        "FLAVORTOWN IS SAVED!",
        sw / 2.0 - 120.0,
        sh / 4.0 + 60.0,
        FONT_SIZE,
        WHITE,
    );

    draw_text(
        &format!("Final Aura: {}", aura),
        sw / 2.0 - 60.0,
        sh / 2.0 - 10.0,
        FONT_SIZE,
        COLOR_AURA_TEXT,
    );

    let level = tracker.level();
    let title = crate::achievement::level_title(level);
    draw_text(
        &format!("Level {} - {}", level, title),
        sw / 2.0 - 80.0,
        sh / 2.0 + 20.0,
        16.0,
        Color::new(0.4, 0.8, 1.0, 1.0),
    );
    draw_text(
        &format!("Achievements: {}/20", tracker.unlocked.len()),
        sw / 2.0 - 70.0,
        sh / 2.0 + 45.0,
        16.0,
        Color::new(0.8, 0.8, 0.8, 1.0),
    );

    draw_text(
        "Chef Rizz is the GOAT",
        sw / 2.0 - 80.0,
        sh / 2.0 + 80.0,
        16.0,
        WHITE,
    );
    draw_text(
        "Naya approved!",
        sw / 2.0 - 50.0,
        sh / 2.0 + 100.0,
        14.0,
        Color::new(0.6, 0.7, 1.0, 1.0),
    );

    let blink = (t * 2.0).sin() > 0.0;
    if blink {
        draw_text(
            "Press [ESC] to return to title",
            sw / 2.0 - 110.0,
            sh - 60.0,
            16.0,
            GRAY,
        );
    }
}

/// Draw achievement toasts (delegates to achievement module)
pub fn draw_toasts(tracker: &AchievementTracker) {
    draw_achievement_toast(tracker);
}
