use crate::inventory::{Inventory, Item};
use crate::world::Area;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QuestState {
    NotStarted,
    Active,
    ReadyToTurnIn,
    Completed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QuestId {
    TutorialSandwich,
    SoggyGardenSalad,
    SusMarketFish,
    ForestMushroomSoup,
    FinalStew,
}

#[derive(Debug, Clone)]
pub struct Quest {
    pub id: QuestId,
    pub name: &'static str,
    pub description: &'static str,
    pub state: QuestState,
    pub area: Area,
    pub start_dialogue: &'static str,
    pub active_dialogue: &'static str,
    pub turn_in_dialogue: &'static str,
    pub complete_dialogue: &'static str,
    pub required_item: Item,
    pub required_count: u32,
    pub reward_fragments: u32,
    pub aura_reward: i32,
}

pub fn create_quests() -> Vec<Quest> {
    vec![
        Quest {
            id: QuestId::TutorialSandwich,
            name: "Prove You're Not Mid",
            description: "Cook a Basic Sandwich (Flour + Cheese)",
            state: QuestState::NotStarted,
            area: Area::FlavortownSquare,
            start_dialogue: "Yo Chef Rizz! Emperor Brainrot cursed all the food!\nEverything tastes like unseasoned chicken now...\nA warrior named Naya said you have the power of\n'Total Concentration Cooking' - so prove it!\n\nCook me a Basic Sandwich! Grab the Flour and\nCheese from the grass patches, then use the\ncooking station (the stove with flames).\n\n[Walk over items to pick up, C near stove to cook]",
            active_dialogue: "Still waiting on that sandwich fam.\nGrab Flour and Cheese, then hit the cooking station.\nCheck your quest tracker (top-right) for progress!\nDon't be mid about it.",
            turn_in_dialogue: "YO IS THAT A SANDWICH?! Hand it over!",
            complete_dialogue: "That's bussin! You're fr fr the real deal.\nNow listen... Emperor Brainrot tore up the recipe\nfor the Legendary Gyatt Stew - like a Horcrux\nbut for flavor. You gotta find all 5 fragments!\n\nNaya believes in you. So do I.\n\n+10 AURA",
            required_item: Item::BasicSandwich,
            required_count: 1,
            reward_fragments: 1,
            aura_reward: 10,
        },
        Quest {
            id: QuestId::SoggyGardenSalad,
            name: "The Soggy Garden Showdown",
            description: "Cook a Fresh Salad (2 Tomato + 1 Herb)",
            state: QuestState::NotStarted,
            area: Area::SoggyGarden,
            start_dialogue: "Welcome to the Soggy Garden! I'm Grandma W.\nThat Skibidi Chef Sal A. Mander burnt everything!\nHe's like a Demon but for vegetables.\n\nCook a Fresh Salad to defeat him!\nYou'll need 2 Tomatoes and 1 Herb.\nThey're scattered around the garden patches.\n\nBack in my day we didn't need recipes.\nWe just had aura. Like Dumbledore.",
            active_dialogue: "Need 2 Tomatoes and an Herb, child.\nThey grow in the garden patches - the glowing\nitems on the ground. Walk over them!\nWatch out for the swampy bits!",
            turn_in_dialogue: "A FRESH SALAD?! Sal A. Mander could never!\nLet me see that!",
            complete_dialogue: "Sal A. Mander just FAINTED from the freshness!\nHe dropped a recipe fragment! W!\nThat salad used Breath of the Garden style.\nNaya would be proud.\n\nOnly in Ohio would a salad defeat a salamander.\n - Ohio Steve\n\n+15 AURA",
            required_item: Item::FreshSalad,
            required_count: 1,
            reward_fragments: 1,
            aura_reward: 15,
        },
        Quest {
            id: QuestId::SusMarketFish,
            name: "The Sus Market Deal",
            description: "Cook Grilled Fish (1 Fish + 1 Herb)",
            state: QuestState::NotStarted,
            area: Area::SusMarket,
            start_dialogue: "Only in Ohio would a market sell fake fish.\nI'm Ohio Steve and I've seen it all.\nThis place is more cursed than the Upside Down.\n\nBut I've NEVER had a good Grilled Fish.\nCook one and maybe I'll share a secret.\nYou need 1 Fish and 1 Herb.\n\nThe real fish is hiding among the stalls.\nLook for the glowing pickup near the stalls.",
            active_dialogue: "Still looking for that fish and herb?\nThe vendors here are literally 1984.\nLook for glowing items between the stalls!\nYour quest tracker shows what you still need.",
            turn_in_dialogue: "Wait... is that REAL Grilled Fish?\nIn THIS economy?!",
            complete_dialogue: "Okay that's bussin fr fr. I can't even lie.\nHere's a recipe fragment I found in Ohio.\nDon't ask how. It's like a Portkey but for flavor.\n\nNaya says hi btw. She's watching from\nthe other side of the screen.\n\n+20 AURA",
            required_item: Item::GrilledFish,
            required_count: 1,
            reward_fragments: 1,
            aura_reward: 20,
        },
        Quest {
            id: QuestId::ForestMushroomSoup,
            name: "Default Skin Dan's Cookoff",
            description: "Cook Mushroom Soup (3 Mushrooms)",
            state: QuestState::NotStarted,
            area: Area::FortniteForest,
            start_dialogue: "YOU DARE ENTER MY FOREST?!\nI'm Default Skin Dan, the greatest Skibidi Chef!\nThis forest is my Demogorgon lair!\n\nI challenge you to a COOKOFF!\nCook a Mushroom Soup if you can!\nYou need 3 Mushrooms from the forest clearings.\n\nYou'll never find enough mushrooms!\n*does the griddy*",
            active_dialogue: "Still gathering mushrooms? LOL.\nThere are 4 mushrooms hidden in the forest\nclearings. You only need 3!\nCouldn't be me. *cranks 90s*",
            turn_in_dialogue: "WHAT?! You actually made Mushroom Soup?!\nNo way... NO WAY...",
            complete_dialogue: "I... I can't believe it.\nYou used Hinokami Kagura: Mushroom Soup Form!\n*rage quits*\n*drops recipe fragment*\n\nDefault Skin Dan has left the game.\nNaya sends a GG from the real world.\n\n+25 AURA",
            required_item: Item::MushroomSoup,
            required_count: 1,
            reward_fragments: 1,
            aura_reward: 25,
        },
        Quest {
            id: QuestId::FinalStew,
            name: "The Legendary Gyatt Stew",
            description: "Cook the stew that saves Flavortown!",
            state: QuestState::NotStarted,
            area: Area::BrainrotKitchen,
            start_dialogue: "SO... you made it to my kitchen.\nI am EMPEROR BRAINROT.\nMy sigma grindset cannot be stopped!\n\nI cursed all food to taste like water with ice.\nLike Voldemort but for flavor!\n\n...unless you have all 5 recipe fragments\nand the ingredients for the Legendary Gyatt Stew.\n\nWhich you DON'T. Right? ...RIGHT?!",
            active_dialogue: "You're still here?! Go away!\nThis kitchen is for sigma males only!\nYou need ALL of these (check quest tracker):\n1 Tomato + 1 Fish + 1 Mushroom + 1 Herb\nPlus all 5 Recipe Fragments!\nGather them from around the kitchen!",
            turn_in_dialogue: "WAIT... IS THAT... THE LEGENDARY GYATT STEW?!\nIMPOSSIBLE!",
            complete_dialogue: "I... *takes a bite*\n\n...\n\nThis goes hard. This goes INCREDIBLY hard.\nIt's like... Eleven's waffles meet Tanjiro's\nrice balls meet Hogwarts feast day.\n\nFine. You win. The curse is broken.\nAll food in Flavortown has flavor again.\nNaya was right about you all along.\n\n*Emperor Brainrot does an emote and vanishes*\n\nGG CHEF RIZZ! YOU SAVED FLAVORTOWN!\n\n+100 AURA",
            required_item: Item::LegendaryGyattStew,
            required_count: 1,
            reward_fragments: 0,
            aura_reward: 100,
        },
    ]
}

/// Get the currently active quest, if any.
pub fn active_quest(quests: &[Quest]) -> Option<&Quest> {
    quests
        .iter()
        .find(|q| q.state == QuestState::Active || q.state == QuestState::ReadyToTurnIn)
        .or_else(|| {
            // Show next not-started quest as a hint
            quests.iter().find(|q| q.state == QuestState::NotStarted)
        })
}

/// Get the recipe ingredients needed for a quest's required dish.
/// Returns a list of (Item, count_needed) pairs.
pub fn quest_recipe_ingredients(quest: &Quest) -> Vec<(Item, u32)> {
    use crate::recipe::all_recipes;
    let recipes = all_recipes();
    if let Some(recipe) = recipes.iter().find(|r| r.result == quest.required_item) {
        recipe.ingredients.clone()
    } else {
        vec![(quest.required_item, quest.required_count)]
    }
}

/// Returns the index of the currently active (or next not-started) quest.
pub fn current_quest_index(quests: &[Quest]) -> usize {
    // Find first active
    if let Some(i) = quests
        .iter()
        .position(|q| q.state == QuestState::Active || q.state == QuestState::ReadyToTurnIn)
    {
        return i;
    }
    // Find first not started
    if let Some(i) = quests
        .iter()
        .position(|q| q.state == QuestState::NotStarted)
    {
        return i;
    }
    // All done
    quests.len().saturating_sub(1)
}

/// Check if quest requirements are met and update state
pub fn update_quest_states(quests: &mut [Quest], inventory: &Inventory) {
    for quest in quests.iter_mut() {
        if quest.state == QuestState::Active
            && inventory.has_item(quest.required_item, quest.required_count)
        {
            quest.state = QuestState::ReadyToTurnIn;
        }
        // If they used the item for something else, revert
        if quest.state == QuestState::ReadyToTurnIn
            && !inventory.has_item(quest.required_item, quest.required_count)
        {
            quest.state = QuestState::Active;
        }
    }
}

/// Returns which areas are unlocked based on quest progress.
pub fn unlocked_areas(quests: &[Quest]) -> Vec<Area> {
    let mut areas = vec![Area::FlavortownSquare];

    let completed: Vec<QuestId> = quests
        .iter()
        .filter(|q| q.state == QuestState::Completed)
        .map(|q| q.id)
        .collect();

    if completed.contains(&QuestId::TutorialSandwich) {
        areas.push(Area::SoggyGarden);
    }
    if completed.contains(&QuestId::SoggyGardenSalad) {
        areas.push(Area::SusMarket);
    }
    if completed.contains(&QuestId::SusMarketFish) {
        areas.push(Area::FortniteForest);
    }
    if completed.contains(&QuestId::ForestMushroomSoup) {
        areas.push(Area::BrainrotKitchen);
    }

    areas
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_quest_progression() {
        let mut quests = create_quests();
        let mut inv = Inventory::new();

        assert_eq!(current_quest_index(&quests), 0);
        assert_eq!(quests[0].state, QuestState::NotStarted);

        // Start tutorial
        quests[0].state = QuestState::Active;
        assert_eq!(current_quest_index(&quests), 0);

        // Add sandwich
        inv.add_item(Item::BasicSandwich, 1);
        update_quest_states(&mut quests, &inv);
        assert_eq!(quests[0].state, QuestState::ReadyToTurnIn);
    }

    #[test]
    fn test_unlocked_areas() {
        let mut quests = create_quests();
        let areas = unlocked_areas(&quests);
        assert_eq!(areas.len(), 1);

        quests[0].state = QuestState::Completed;
        let areas = unlocked_areas(&quests);
        assert_eq!(areas.len(), 2);
        assert!(areas.contains(&Area::SoggyGarden));
    }
}
