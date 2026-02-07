use crate::inventory::{Inventory, Item};

#[derive(Debug, Clone)]
pub struct Recipe {
    pub name: &'static str,
    pub ingredients: Vec<(Item, u32)>,
    pub result: Item,
    pub result_count: u32,
    pub description: &'static str,
    pub unlock_message: &'static str,
}

pub fn all_recipes() -> Vec<Recipe> {
    vec![
        Recipe {
            name: "Basic Sandwich",
            ingredients: vec![(Item::Flour, 1), (Item::Cheese, 1)],
            result: Item::BasicSandwich,
            result_count: 1,
            description: "Flour + Cheese = not mid",
            unlock_message: "You cooked a sandwich! +5 aura fr fr",
        },
        Recipe {
            name: "Fresh Salad",
            ingredients: vec![(Item::Tomato, 2), (Item::Herb, 1)],
            result: Item::FreshSalad,
            result_count: 1,
            description: "2 Tomato + Herb = bussin salad",
            unlock_message: "Salad so fresh it has rizz!",
        },
        Recipe {
            name: "Grilled Fish",
            ingredients: vec![(Item::Fish, 1), (Item::Herb, 1)],
            result: Item::GrilledFish,
            result_count: 1,
            description: "Fish + Herb = W dinner",
            unlock_message: "That fish is NOT mid. Ohio Steve approves.",
        },
        Recipe {
            name: "Mushroom Soup",
            ingredients: vec![(Item::Mushroom, 3)],
            result: Item::MushroomSoup,
            result_count: 1,
            description: "3 Mushroom = forest magic",
            unlock_message: "Default Skin Dan could never.",
        },
        Recipe {
            name: "Legendary Gyatt Stew",
            ingredients: vec![
                (Item::Tomato, 1),
                (Item::Fish, 1),
                (Item::Mushroom, 1),
                (Item::Herb, 1),
                (Item::RecipeFragment, 5),
            ],
            result: Item::LegendaryGyattStew,
            result_count: 1,
            description: "The ultimate dish. Requires all 5 recipe fragments.",
            unlock_message: "THE LEGENDARY GYATT STEW IS COMPLETE! GG!",
        },
    ]
}

/// Try to craft a recipe. Returns Some(result_item) on success, None if missing ingredients.
pub fn try_craft(inventory: &mut Inventory, recipe: &Recipe) -> Option<Item> {
    // Check all ingredients
    for (item, count) in &recipe.ingredients {
        if !inventory.has_item(*item, *count) {
            return None;
        }
    }
    // Remove ingredients
    for (item, count) in &recipe.ingredients {
        inventory.remove_item(*item, *count);
    }
    // Add result
    inventory.add_item(recipe.result, recipe.result_count);
    Some(recipe.result)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_craft_sandwich() {
        let mut inv = Inventory::new();
        inv.add_item(Item::Flour, 1);
        inv.add_item(Item::Cheese, 1);

        let recipes = all_recipes();
        let sandwich_recipe = &recipes[0];

        let result = try_craft(&mut inv, sandwich_recipe);
        assert_eq!(result, Some(Item::BasicSandwich));
        assert!(inv.has_item(Item::BasicSandwich, 1));
        assert!(!inv.has_item(Item::Flour, 1));
        assert!(!inv.has_item(Item::Cheese, 1));
    }

    #[test]
    fn test_craft_missing_ingredients() {
        let mut inv = Inventory::new();
        inv.add_item(Item::Flour, 1);
        // Missing cheese

        let recipes = all_recipes();
        let result = try_craft(&mut inv, &recipes[0]);
        assert_eq!(result, None);
        // Flour should still be there
        assert!(inv.has_item(Item::Flour, 1));
    }
}
