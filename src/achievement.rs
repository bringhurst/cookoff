use macroquad::prelude::*;

use crate::constants::*;

// ---------------------------------------------------------------------------
// Achievement IDs
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AchievementId {
    // Movement
    FirstSteps,   // Walk for the first time
    Explorer,     // Visit 2 areas
    Globetrotter, // Visit all 5 areas
    // Interaction
    SocialButterfly, // Talk to 3 NPCs
    Chatterbox,      // Talk to every NPC
    // Items
    FirstPickup, // Pick up first item
    Hoarder,     // Have 5+ different items
    FullPockets, // Fill inventory to max
    // Cooking
    BabyChef,   // Cook first dish
    LineCook,   // Cook 3 dishes
    MasterChef, // Cook all 5 recipes
    // Quest
    QuestAccepted, // Start first quest
    Halfway,       // Complete 3 quests
    Savior,        // Complete all quests
    // Misc
    FragmentFinder, // Find first recipe fragment
    AllFragments,   // Collect all 5 fragments
    AuraRising,     // Reach 10 aura
    AuraMaxxing,    // Reach 50 aura
    SpeedCooker,    // Cook something within 30 seconds of starting
    DoorKnocker,    // Try a locked door
}

// ---------------------------------------------------------------------------
// Achievement data
// ---------------------------------------------------------------------------

pub struct Achievement {
    pub id: AchievementId,
    pub name: &'static str,
    pub description: &'static str,
    pub xp: u32,
}

pub fn all_achievements() -> Vec<Achievement> {
    vec![
        Achievement {
            id: AchievementId::FirstSteps,
            name: "First Steps",
            description: "Started walking. Gotta start somewhere!",
            xp: 5,
        },
        Achievement {
            id: AchievementId::Explorer,
            name: "Explorer",
            description: "Visited 2 areas. The world awaits!",
            xp: 10,
        },
        Achievement {
            id: AchievementId::Globetrotter,
            name: "Globetrotter",
            description: "Visited all 5 areas. Total Concentration!",
            xp: 25,
        },
        Achievement {
            id: AchievementId::SocialButterfly,
            name: "Social Butterfly",
            description: "Talked to 3 NPCs. Making friends!",
            xp: 10,
        },
        Achievement {
            id: AchievementId::Chatterbox,
            name: "Chatterbox",
            description: "Talked to every NPC. You know everyone!",
            xp: 20,
        },
        Achievement {
            id: AchievementId::FirstPickup,
            name: "First Pickup",
            description: "Picked up your first item!",
            xp: 5,
        },
        Achievement {
            id: AchievementId::Hoarder,
            name: "Hoarder",
            description: "5 different items! Like Hermione's bag.",
            xp: 15,
        },
        Achievement {
            id: AchievementId::FullPockets,
            name: "Full Pockets",
            description: "Inventory maxed out. Impressive!",
            xp: 20,
        },
        Achievement {
            id: AchievementId::BabyChef,
            name: "Baby Chef",
            description: "Cooked your first dish. Not mid!",
            xp: 10,
        },
        Achievement {
            id: AchievementId::LineCook,
            name: "Line Cook",
            description: "Cooked 3 dishes. Getting good!",
            xp: 15,
        },
        Achievement {
            id: AchievementId::MasterChef,
            name: "Master Chef",
            description: "Cooked all recipes. Sun Breathing: Chef Form!",
            xp: 30,
        },
        Achievement {
            id: AchievementId::QuestAccepted,
            name: "Quest Accepted",
            description: "Started your first quest!",
            xp: 5,
        },
        Achievement {
            id: AchievementId::Halfway,
            name: "Halfway There",
            description: "Completed 3 quests. Keep going!",
            xp: 20,
        },
        Achievement {
            id: AchievementId::Savior,
            name: "Savior of Flavortown",
            description: "All quests done. GG!",
            xp: 50,
        },
        Achievement {
            id: AchievementId::FragmentFinder,
            name: "Fragment Finder",
            description: "Found a recipe fragment!",
            xp: 10,
        },
        Achievement {
            id: AchievementId::AllFragments,
            name: "All Fragments",
            description: "Got all 5 fragments. The recipe is complete!",
            xp: 25,
        },
        Achievement {
            id: AchievementId::AuraRising,
            name: "Aura Rising",
            description: "Reached 10 aura. Respect.",
            xp: 10,
        },
        Achievement {
            id: AchievementId::AuraMaxxing,
            name: "Aura Maxxing",
            description: "50+ aura. You're a sigma chef!",
            xp: 20,
        },
        Achievement {
            id: AchievementId::SpeedCooker,
            name: "Speed Cooker",
            description: "Cooked within 30 seconds. Speedrun!",
            xp: 15,
        },
        Achievement {
            id: AchievementId::DoorKnocker,
            name: "Door Knocker",
            description: "Tried a locked door. Patience!",
            xp: 5,
        },
    ]
}

// ---------------------------------------------------------------------------
// Leveling
// ---------------------------------------------------------------------------

pub fn level_from_xp(xp: u32) -> u32 {
    // Very easy leveling: 20 XP per level, starts at level 1
    1 + xp / 20
}

pub fn xp_for_next_level(xp: u32) -> (u32, u32) {
    let current_level = level_from_xp(xp);
    let xp_at_current = (current_level - 1) * 20;
    let xp_at_next = current_level * 20;
    (xp - xp_at_current, xp_at_next - xp_at_current)
}

pub fn level_title(level: u32) -> &'static str {
    match level {
        1 => "Kitchen Newbie",
        2 => "Dishwasher",
        3 => "Prep Cook",
        4 => "Line Cook",
        5 => "Sous Chef",
        6 => "Head Chef",
        7 => "Executive Chef",
        8 => "Master Chef",
        9 => "Legendary Chef",
        10 => "Hashira of Flavor",
        _ => "Chosen One of Flavortown",
    }
}

// ---------------------------------------------------------------------------
// Achievement tracker (lives in Game)
// ---------------------------------------------------------------------------

pub struct AchievementTracker {
    pub unlocked: Vec<AchievementId>,
    pub total_xp: u32,
    // Toast display
    pub toast_queue: Vec<(String, String, f32)>, // (name, description, time_remaining)
    pub areas_visited: Vec<crate::world::Area>,
    pub npcs_talked_to: Vec<crate::npc::NpcKind>,
    pub dishes_cooked: u32,
    pub unique_recipes_cooked: Vec<crate::inventory::Item>,
    pub game_start_time: f64,
}

impl AchievementTracker {
    pub fn new() -> Self {
        Self {
            unlocked: Vec::new(),
            total_xp: 0,
            toast_queue: Vec::new(),
            areas_visited: Vec::new(),
            npcs_talked_to: Vec::new(),
            dishes_cooked: 0,
            unique_recipes_cooked: Vec::new(),
            game_start_time: get_time(),
        }
    }

    pub fn reset(&mut self) {
        self.unlocked.clear();
        self.total_xp = 0;
        self.toast_queue.clear();
        self.areas_visited.clear();
        self.npcs_talked_to.clear();
        self.dishes_cooked = 0;
        self.unique_recipes_cooked.clear();
        self.game_start_time = get_time();
    }

    pub fn has(&self, id: AchievementId) -> bool {
        self.unlocked.contains(&id)
    }

    pub fn level(&self) -> u32 {
        level_from_xp(self.total_xp)
    }

    /// Try to unlock an achievement. Returns true if newly unlocked.
    pub fn try_unlock(&mut self, id: AchievementId) -> bool {
        if self.has(id) {
            return false;
        }
        let achievements = all_achievements();
        if let Some(ach) = achievements.iter().find(|a| a.id == id) {
            let old_level = self.level();
            self.unlocked.push(id);
            self.total_xp += ach.xp;
            let new_level = self.level();

            // Queue toast
            let name = ach.name.to_string();
            let desc = ach.description.to_string();
            self.toast_queue.push((name, desc, 3.0)); // 3 second display

            // Level up toast
            if new_level > old_level {
                let title = level_title(new_level);
                self.toast_queue.push((
                    format!("Level {}!", new_level),
                    format!("You are now: {}", title),
                    3.0,
                ));
            }
            true
        } else {
            false
        }
    }

    /// Update toast timers. Call each frame.
    pub fn update_toasts(&mut self, dt: f32) {
        if let Some(toast) = self.toast_queue.first_mut() {
            toast.2 -= dt;
        }
        self.toast_queue.retain(|t| t.2 > -0.5); // keep a bit past 0 for fade-out
    }

    // --- Event handlers (called from main.rs) ---

    pub fn on_move(&mut self) {
        self.try_unlock(AchievementId::FirstSteps);
    }

    pub fn on_area_enter(&mut self, area: crate::world::Area) {
        if !self.areas_visited.contains(&area) {
            self.areas_visited.push(area);
        }
        if self.areas_visited.len() >= 2 {
            self.try_unlock(AchievementId::Explorer);
        }
        if self.areas_visited.len() >= 5 {
            self.try_unlock(AchievementId::Globetrotter);
        }
    }

    pub fn on_npc_talk(&mut self, kind: crate::npc::NpcKind) {
        if !self.npcs_talked_to.contains(&kind) {
            self.npcs_talked_to.push(kind);
        }
        if self.npcs_talked_to.len() >= 3 {
            self.try_unlock(AchievementId::SocialButterfly);
        }
        if self.npcs_talked_to.len() >= 6 {
            self.try_unlock(AchievementId::Chatterbox);
        }
    }

    pub fn on_item_pickup(&mut self, inventory_unique_count: usize, inventory_full: bool) {
        self.try_unlock(AchievementId::FirstPickup);
        if inventory_unique_count >= 5 {
            self.try_unlock(AchievementId::Hoarder);
        }
        if inventory_full {
            self.try_unlock(AchievementId::FullPockets);
        }
    }

    pub fn on_cook(&mut self, dish: crate::inventory::Item) {
        self.dishes_cooked += 1;
        if !self.unique_recipes_cooked.contains(&dish) {
            self.unique_recipes_cooked.push(dish);
        }
        self.try_unlock(AchievementId::BabyChef);
        if self.dishes_cooked >= 3 {
            self.try_unlock(AchievementId::LineCook);
        }
        if self.unique_recipes_cooked.len() >= 5 {
            self.try_unlock(AchievementId::MasterChef);
        }
        // Speed cooker check
        let elapsed = get_time() - self.game_start_time;
        if elapsed < 30.0 {
            self.try_unlock(AchievementId::SpeedCooker);
        }
    }

    pub fn on_quest_start(&mut self) {
        self.try_unlock(AchievementId::QuestAccepted);
    }

    pub fn on_quest_complete(&mut self, completed_count: usize) {
        if completed_count >= 3 {
            self.try_unlock(AchievementId::Halfway);
        }
        if completed_count >= 5 {
            self.try_unlock(AchievementId::Savior);
        }
    }

    pub fn on_fragment_get(&mut self, total_fragments: u32) {
        self.try_unlock(AchievementId::FragmentFinder);
        if total_fragments >= 5 {
            self.try_unlock(AchievementId::AllFragments);
        }
    }

    pub fn on_aura_change(&mut self, aura: i32) {
        if aura >= 10 {
            self.try_unlock(AchievementId::AuraRising);
        }
        if aura >= 50 {
            self.try_unlock(AchievementId::AuraMaxxing);
        }
    }

    pub fn on_locked_door(&mut self) {
        self.try_unlock(AchievementId::DoorKnocker);
    }
}

// ---------------------------------------------------------------------------
// Toast drawing (called from ui.rs)
// ---------------------------------------------------------------------------

/// Draw the current achievement toast. Small, top-center, slides in/out.
pub fn draw_achievement_toast(tracker: &AchievementTracker) {
    if let Some((name, desc, time_remaining)) = tracker.toast_queue.first() {
        let sw = screen_width();

        // Slide in/out animation
        let slide = if *time_remaining > 2.5 {
            // Sliding in (0.0 -> 1.0 over 0.5s)
            (3.0 - time_remaining) / 0.5
        } else if *time_remaining < 0.0 {
            // Fading out
            1.0 + time_remaining * 2.0 // 1.0 -> 0.0
        } else {
            1.0 // Fully visible
        }
        .clamp(0.0, 1.0);

        let toast_w = 280.0;
        let toast_h = 52.0;
        let toast_x = (sw - toast_w) / 2.0;
        let toast_y = -toast_h + slide * (toast_h + 8.0); // slides down from top

        let alpha = slide;

        // Background
        draw_rectangle(
            toast_x,
            toast_y,
            toast_w,
            toast_h,
            Color::new(0.08, 0.08, 0.12, 0.9 * alpha),
        );
        // Gold border
        draw_rectangle_lines(
            toast_x,
            toast_y,
            toast_w,
            toast_h,
            2.0,
            Color::new(1.0, 0.85, 0.0, 0.8 * alpha),
        );

        // Star icon
        let star_x = toast_x + 20.0;
        let star_y = toast_y + toast_h / 2.0;
        draw_circle(star_x, star_y, 10.0, Color::new(1.0, 0.85, 0.0, alpha));
        draw_text(
            "*",
            star_x - 5.0,
            star_y + 6.0,
            18.0,
            Color::new(0.1, 0.08, 0.0, alpha),
        );

        // Text
        draw_text(
            name,
            toast_x + 38.0,
            toast_y + 20.0,
            16.0,
            Color::new(1.0, 0.9, 0.3, alpha),
        );
        draw_text(
            desc,
            toast_x + 38.0,
            toast_y + 38.0,
            11.0,
            Color::new(0.8, 0.8, 0.8, alpha * 0.9),
        );

        // XP indicator on the right
        let level = level_from_xp(tracker.total_xp);
        let lv_text = format!("Lv{}", level);
        draw_text(
            &lv_text,
            toast_x + toast_w - 40.0,
            toast_y + 20.0,
            14.0,
            Color::new(0.5, 0.9, 1.0, alpha),
        );
    }
}

/// Draw small level indicator in the HUD
pub fn draw_level_badge(tracker: &AchievementTracker, x: f32, y: f32) {
    let level = tracker.level();
    let (current_xp, needed_xp) = xp_for_next_level(tracker.total_xp);
    let title = level_title(level);

    // Badge background
    draw_rectangle(x, y, 130.0, 32.0, Color::new(0.08, 0.08, 0.12, 0.8));
    draw_rectangle_lines(x, y, 130.0, 32.0, 1.0, Color::new(0.5, 0.4, 0.2, 0.6));

    // Level number
    let lv_text = format!("Lv{}", level);
    draw_text(&lv_text, x + 4.0, y + 14.0, 14.0, COLOR_AURA_TEXT);

    // Title
    draw_text(
        title,
        x + 32.0,
        y + 14.0,
        10.0,
        Color::new(0.8, 0.8, 0.8, 1.0),
    );

    // XP bar
    let bar_x = x + 4.0;
    let bar_y = y + 20.0;
    let bar_w = 122.0;
    let bar_h = 6.0;
    let fill_pct = if needed_xp > 0 {
        current_xp as f32 / needed_xp as f32
    } else {
        1.0
    };
    draw_rectangle(bar_x, bar_y, bar_w, bar_h, Color::new(0.2, 0.2, 0.25, 1.0));
    draw_rectangle(
        bar_x,
        bar_y,
        bar_w * fill_pct,
        bar_h,
        Color::new(0.4, 0.8, 1.0, 0.8),
    );
    draw_rectangle_lines(
        bar_x,
        bar_y,
        bar_w,
        bar_h,
        0.5,
        Color::new(0.4, 0.4, 0.5, 0.5),
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_leveling() {
        assert_eq!(level_from_xp(0), 1);
        assert_eq!(level_from_xp(19), 1);
        assert_eq!(level_from_xp(20), 2);
        assert_eq!(level_from_xp(39), 2);
        assert_eq!(level_from_xp(40), 3);
        assert_eq!(level_from_xp(100), 6);
    }

    #[test]
    fn test_xp_for_next_level() {
        assert_eq!(xp_for_next_level(0), (0, 20));
        assert_eq!(xp_for_next_level(10), (10, 20));
        assert_eq!(xp_for_next_level(20), (0, 20));
        assert_eq!(xp_for_next_level(25), (5, 20));
    }
}
