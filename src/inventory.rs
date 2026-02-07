use macroquad::prelude::*;

use crate::constants::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Item {
    // Ingredients
    Tomato,
    Herb,
    Fish,
    Flour,
    Mushroom,
    Cheese,
    Egg,
    Sugar,
    // Cooked dishes
    BasicSandwich,
    FreshSalad,
    GrilledFish,
    MushroomSoup,
    LegendaryGyattStew,
    // Quest fragments
    RecipeFragment,
}

impl Item {
    pub fn display_name(&self) -> &'static str {
        match self {
            Item::Tomato => "Tomato",
            Item::Herb => "Herb",
            Item::Fish => "Fish",
            Item::Flour => "Flour",
            Item::Mushroom => "Mushroom",
            Item::Cheese => "Cheese",
            Item::Egg => "Egg",
            Item::Sugar => "Sugar",
            Item::BasicSandwich => "Basic Sandwich",
            Item::FreshSalad => "Fresh Salad",
            Item::GrilledFish => "Grilled Fish",
            Item::MushroomSoup => "Mushroom Soup",
            Item::LegendaryGyattStew => "Legendary Gyatt Stew",
            Item::RecipeFragment => "Recipe Fragment",
        }
    }

    pub fn color(&self) -> Color {
        match self {
            Item::Tomato => RED,
            Item::Herb => GREEN,
            Item::Fish => Color::new(0.40, 0.60, 0.90, 1.0),
            Item::Flour => Color::new(0.95, 0.92, 0.80, 1.0),
            Item::Mushroom => COLOR_MUSHROOM,
            Item::Cheese => YELLOW,
            Item::Egg => Color::new(0.95, 0.90, 0.80, 1.0),
            Item::Sugar => WHITE,
            Item::BasicSandwich => Color::new(0.85, 0.70, 0.40, 1.0),
            Item::FreshSalad => Color::new(0.40, 0.85, 0.30, 1.0),
            Item::GrilledFish => Color::new(0.70, 0.50, 0.30, 1.0),
            Item::MushroomSoup => Color::new(0.60, 0.45, 0.70, 1.0),
            Item::LegendaryGyattStew => Color::new(1.0, 0.85, 0.0, 1.0),
            Item::RecipeFragment => Color::new(1.0, 1.0, 0.6, 1.0),
        }
    }

    pub fn icon_char(&self) -> &'static str {
        match self {
            Item::Tomato => "T",
            Item::Herb => "H",
            Item::Fish => "F",
            Item::Flour => "W",
            Item::Mushroom => "M",
            Item::Cheese => "C",
            Item::Egg => "E",
            Item::Sugar => "S",
            Item::BasicSandwich => "BW",
            Item::FreshSalad => "SL",
            Item::GrilledFish => "GF",
            Item::MushroomSoup => "MS",
            Item::LegendaryGyattStew => "!!",
            Item::RecipeFragment => "RF",
        }
    }

    pub fn is_dish(&self) -> bool {
        matches!(
            self,
            Item::BasicSandwich
                | Item::FreshSalad
                | Item::GrilledFish
                | Item::MushroomSoup
                | Item::LegendaryGyattStew
        )
    }
}

/// Draw a detailed procedural sprite for an item.
/// `cx, cy` = center position, `s` = half-size (radius-ish).
pub fn draw_item_sprite(item: Item, cx: f32, cy: f32, s: f32) {
    match item {
        Item::Tomato => {
            // Body
            draw_circle(cx, cy + s * 0.1, s * 0.85, RED);
            draw_circle(
                cx,
                cy + s * 0.05,
                s * 0.75,
                Color::new(0.90, 0.15, 0.10, 1.0),
            );
            // Highlight
            draw_circle(
                cx - s * 0.25,
                cy - s * 0.2,
                s * 0.2,
                Color::new(1.0, 0.5, 0.4, 0.6),
            );
            // Stem
            draw_rectangle(
                cx - s * 0.08,
                cy - s * 0.85,
                s * 0.16,
                s * 0.35,
                Color::new(0.2, 0.55, 0.1, 1.0),
            );
            // Leaf
            draw_triangle(
                vec2(cx, cy - s * 0.55),
                vec2(cx + s * 0.45, cy - s * 0.9),
                vec2(cx + s * 0.15, cy - s * 0.75),
                Color::new(0.25, 0.65, 0.15, 1.0),
            );
            draw_triangle(
                vec2(cx, cy - s * 0.55),
                vec2(cx - s * 0.4, cy - s * 0.85),
                vec2(cx - s * 0.1, cy - s * 0.75),
                Color::new(0.25, 0.65, 0.15, 1.0),
            );
        }
        Item::Herb => {
            // Stem
            draw_line(
                cx,
                cy + s * 0.7,
                cx,
                cy - s * 0.3,
                2.0,
                Color::new(0.15, 0.50, 0.10, 1.0),
            );
            // Leaves along stem
            for i in 0..4 {
                let ly = cy + s * 0.4 - i as f32 * s * 0.3;
                let side = if i % 2 == 0 { 1.0 } else { -1.0 };
                draw_triangle(
                    vec2(cx, ly),
                    vec2(cx + side * s * 0.5, ly - s * 0.15),
                    vec2(cx + side * s * 0.1, ly - s * 0.3),
                    Color::new(0.20, 0.70, 0.15, 1.0),
                );
            }
            // Top leaf
            draw_triangle(
                vec2(cx, cy - s * 0.3),
                vec2(cx - s * 0.2, cy - s * 0.8),
                vec2(cx + s * 0.2, cy - s * 0.8),
                Color::new(0.25, 0.75, 0.20, 1.0),
            );
        }
        Item::Fish => {
            // Body (oval)
            let bw = s * 0.9;
            let bh = s * 0.5;
            draw_ellipse(
                cx - s * 0.05,
                cy,
                bw,
                bh,
                0.0,
                Color::new(0.40, 0.65, 0.90, 1.0),
            );
            draw_ellipse(
                cx - s * 0.05,
                cy - bh * 0.1,
                bw * 0.9,
                bh * 0.7,
                0.0,
                Color::new(0.55, 0.75, 0.95, 1.0),
            );
            // Tail
            draw_triangle(
                vec2(cx + bw * 0.75, cy),
                vec2(cx + bw * 1.2, cy - s * 0.4),
                vec2(cx + bw * 1.2, cy + s * 0.4),
                Color::new(0.35, 0.55, 0.85, 1.0),
            );
            // Eye
            draw_circle(cx - s * 0.4, cy - s * 0.1, s * 0.15, WHITE);
            draw_circle(cx - s * 0.4, cy - s * 0.1, s * 0.08, BLACK);
            // Mouth
            draw_line(
                cx - s * 0.75,
                cy + s * 0.05,
                cx - s * 0.55,
                cy + s * 0.1,
                1.5,
                Color::new(0.3, 0.45, 0.7, 1.0),
            );
            // Top fin
            draw_triangle(
                vec2(cx - s * 0.1, cy - bh),
                vec2(cx + s * 0.15, cy - bh - s * 0.3),
                vec2(cx + s * 0.3, cy - bh),
                Color::new(0.30, 0.50, 0.80, 1.0),
            );
        }
        Item::Flour => {
            // Bag body
            let bw = s * 0.7;
            let bh = s * 0.8;
            draw_rectangle(
                cx - bw,
                cy - bh * 0.5,
                bw * 2.0,
                bh * 1.2,
                Color::new(0.90, 0.85, 0.70, 1.0),
            );
            // Bag top (cinched)
            draw_triangle(
                vec2(cx - bw, cy - bh * 0.5),
                vec2(cx, cy - bh),
                vec2(cx + bw, cy - bh * 0.5),
                Color::new(0.88, 0.82, 0.68, 1.0),
            );
            // Tie at top
            draw_circle(
                cx,
                cy - bh * 0.75,
                s * 0.12,
                Color::new(0.65, 0.45, 0.25, 1.0),
            );
            // Label
            draw_rectangle(cx - bw * 0.6, cy - s * 0.15, bw * 1.2, s * 0.5, WHITE);
            draw_text(
                "FLOUR",
                cx - bw * 0.5,
                cy + s * 0.2,
                s * 0.65,
                Color::new(0.3, 0.2, 0.1, 1.0),
            );
            // Stripe
            draw_line(
                cx - bw,
                cy + bh * 0.4,
                cx + bw,
                cy + bh * 0.4,
                1.0,
                Color::new(0.75, 0.70, 0.55, 1.0),
            );
        }
        Item::Mushroom => {
            // Stem
            draw_rectangle(
                cx - s * 0.2,
                cy,
                s * 0.4,
                s * 0.65,
                Color::new(0.90, 0.85, 0.75, 1.0),
            );
            draw_rectangle(
                cx - s * 0.15,
                cy + s * 0.1,
                s * 0.3,
                s * 0.5,
                Color::new(0.85, 0.80, 0.70, 1.0),
            );
            // Cap
            draw_circle(
                cx,
                cy - s * 0.05,
                s * 0.65,
                Color::new(0.80, 0.20, 0.15, 1.0),
            );
            draw_circle(
                cx,
                cy - s * 0.15,
                s * 0.55,
                Color::new(0.85, 0.25, 0.18, 1.0),
            );
            // Spots on cap
            draw_circle(
                cx - s * 0.25,
                cy - s * 0.2,
                s * 0.12,
                Color::new(1.0, 0.90, 0.85, 1.0),
            );
            draw_circle(
                cx + s * 0.2,
                cy - s * 0.35,
                s * 0.1,
                Color::new(1.0, 0.90, 0.85, 1.0),
            );
            draw_circle(
                cx + s * 0.05,
                cy - s * 0.1,
                s * 0.08,
                Color::new(1.0, 0.90, 0.85, 1.0),
            );
            // Underside lines
            draw_line(
                cx - s * 0.3,
                cy + s * 0.02,
                cx - s * 0.15,
                cy + s * 0.02,
                1.0,
                Color::new(0.75, 0.70, 0.60, 1.0),
            );
            draw_line(
                cx + s * 0.15,
                cy + s * 0.02,
                cx + s * 0.3,
                cy + s * 0.02,
                1.0,
                Color::new(0.75, 0.70, 0.60, 1.0),
            );
        }
        Item::Cheese => {
            // Wedge shape
            draw_triangle(
                vec2(cx - s * 0.8, cy + s * 0.5),
                vec2(cx + s * 0.8, cy + s * 0.5),
                vec2(cx + s * 0.4, cy - s * 0.6),
                Color::new(1.0, 0.85, 0.15, 1.0),
            );
            // Side face
            draw_triangle(
                vec2(cx - s * 0.8, cy + s * 0.5),
                vec2(cx + s * 0.4, cy - s * 0.6),
                vec2(cx - s * 0.3, cy - s * 0.3),
                Color::new(0.95, 0.78, 0.10, 1.0),
            );
            // Holes
            draw_circle(
                cx,
                cy + s * 0.15,
                s * 0.15,
                Color::new(0.90, 0.72, 0.08, 1.0),
            );
            draw_circle(
                cx + s * 0.35,
                cy + s * 0.05,
                s * 0.1,
                Color::new(0.90, 0.72, 0.08, 1.0),
            );
            draw_circle(
                cx - s * 0.2,
                cy + s * 0.3,
                s * 0.08,
                Color::new(0.90, 0.72, 0.08, 1.0),
            );
        }
        Item::Egg => {
            // Egg shape (circle stretched vertically)
            draw_ellipse(
                cx,
                cy + s * 0.05,
                s * 0.55,
                s * 0.7,
                0.0,
                Color::new(0.95, 0.92, 0.85, 1.0),
            );
            draw_ellipse(
                cx,
                cy,
                s * 0.5,
                s * 0.65,
                0.0,
                Color::new(0.98, 0.95, 0.90, 1.0),
            );
            // Highlight
            draw_ellipse(
                cx - s * 0.15,
                cy - s * 0.2,
                s * 0.15,
                s * 0.2,
                0.0,
                Color::new(1.0, 1.0, 1.0, 0.5),
            );
        }
        Item::Sugar => {
            // Cube/bag shape
            let bw = s * 0.6;
            let bh = s * 0.7;
            draw_rectangle(cx - bw, cy - bh * 0.4, bw * 2.0, bh * 1.2, WHITE);
            draw_rectangle(
                cx - bw,
                cy - bh * 0.4,
                bw * 2.0,
                bh * 1.2,
                Color::new(0.92, 0.92, 0.95, 1.0),
            );
            // Top fold
            draw_triangle(
                vec2(cx - bw, cy - bh * 0.4),
                vec2(cx, cy - bh * 0.8),
                vec2(cx + bw, cy - bh * 0.4),
                Color::new(0.88, 0.88, 0.92, 1.0),
            );
            // Label
            draw_text(
                "S",
                cx - s * 0.2,
                cy + s * 0.25,
                s * 1.0,
                Color::new(0.3, 0.3, 0.8, 1.0),
            );
            // Sparkles
            draw_circle(
                cx + s * 0.3,
                cy - s * 0.5,
                s * 0.06,
                Color::new(1.0, 1.0, 1.0, 0.8),
            );
            draw_circle(
                cx - s * 0.4,
                cy - s * 0.3,
                s * 0.05,
                Color::new(1.0, 1.0, 1.0, 0.7),
            );
        }
        Item::BasicSandwich => {
            // Bottom bread
            draw_rectangle(
                cx - s * 0.7,
                cy + s * 0.2,
                s * 1.4,
                s * 0.3,
                Color::new(0.85, 0.68, 0.35, 1.0),
            );
            // Lettuce
            draw_rectangle(
                cx - s * 0.65,
                cy + s * 0.05,
                s * 1.3,
                s * 0.2,
                Color::new(0.35, 0.80, 0.25, 1.0),
            );
            // Cheese slice
            draw_rectangle(
                cx - s * 0.6,
                cy - s * 0.1,
                s * 1.3,
                s * 0.18,
                Color::new(1.0, 0.85, 0.15, 1.0),
            );
            // Meat
            draw_rectangle(
                cx - s * 0.6,
                cy - s * 0.28,
                s * 1.2,
                s * 0.2,
                Color::new(0.75, 0.35, 0.25, 1.0),
            );
            // Top bread
            draw_ellipse(
                cx,
                cy - s * 0.45,
                s * 0.75,
                s * 0.35,
                0.0,
                Color::new(0.90, 0.72, 0.38, 1.0),
            );
            draw_ellipse(
                cx,
                cy - s * 0.5,
                s * 0.65,
                s * 0.25,
                0.0,
                Color::new(0.92, 0.76, 0.42, 1.0),
            );
            // Sesame seeds
            draw_circle(
                cx - s * 0.2,
                cy - s * 0.55,
                s * 0.04,
                Color::new(1.0, 0.95, 0.80, 1.0),
            );
            draw_circle(
                cx + s * 0.15,
                cy - s * 0.52,
                s * 0.04,
                Color::new(1.0, 0.95, 0.80, 1.0),
            );
        }
        Item::FreshSalad => {
            // Bowl
            draw_ellipse(
                cx,
                cy + s * 0.2,
                s * 0.8,
                s * 0.45,
                0.0,
                Color::new(0.85, 0.82, 0.75, 1.0),
            );
            draw_ellipse(
                cx,
                cy + s * 0.25,
                s * 0.7,
                s * 0.35,
                0.0,
                Color::new(0.80, 0.77, 0.70, 1.0),
            );
            // Salad greens piled high
            draw_ellipse(
                cx,
                cy - s * 0.1,
                s * 0.7,
                s * 0.4,
                0.0,
                Color::new(0.35, 0.78, 0.25, 1.0),
            );
            // Tomato bits
            draw_circle(cx - s * 0.25, cy - s * 0.15, s * 0.12, RED);
            draw_circle(cx + s * 0.3, cy + s * 0.0, s * 0.1, RED);
            // Herb sprinkle
            draw_circle(
                cx + s * 0.1,
                cy - s * 0.2,
                s * 0.06,
                Color::new(0.15, 0.55, 0.10, 1.0),
            );
            draw_circle(
                cx - s * 0.15,
                cy - s * 0.05,
                s * 0.05,
                Color::new(0.15, 0.55, 0.10, 1.0),
            );
        }
        Item::GrilledFish => {
            // Plate
            draw_ellipse(
                cx,
                cy + s * 0.15,
                s * 0.85,
                s * 0.5,
                0.0,
                Color::new(0.90, 0.88, 0.82, 1.0),
            );
            draw_ellipse(
                cx,
                cy + s * 0.18,
                s * 0.75,
                s * 0.4,
                0.0,
                Color::new(0.85, 0.82, 0.76, 1.0),
            );
            // Grilled fish body
            draw_ellipse(
                cx - s * 0.05,
                cy,
                s * 0.6,
                s * 0.3,
                0.0,
                Color::new(0.72, 0.52, 0.28, 1.0),
            );
            // Grill marks
            for i in 0..3 {
                let gx = cx - s * 0.3 + i as f32 * s * 0.25;
                draw_line(
                    gx,
                    cy - s * 0.15,
                    gx + s * 0.1,
                    cy + s * 0.15,
                    2.0,
                    Color::new(0.35, 0.22, 0.10, 1.0),
                );
            }
            // Tail
            draw_triangle(
                vec2(cx + s * 0.5, cy),
                vec2(cx + s * 0.8, cy - s * 0.2),
                vec2(cx + s * 0.8, cy + s * 0.2),
                Color::new(0.65, 0.45, 0.22, 1.0),
            );
            // Lemon wedge
            draw_circle(
                cx - s * 0.45,
                cy + s * 0.15,
                s * 0.15,
                Color::new(1.0, 0.95, 0.30, 1.0),
            );
        }
        Item::MushroomSoup => {
            // Bowl
            draw_ellipse(
                cx,
                cy + s * 0.2,
                s * 0.8,
                s * 0.5,
                0.0,
                Color::new(0.82, 0.78, 0.70, 1.0),
            );
            // Soup surface
            draw_ellipse(
                cx,
                cy + s * 0.05,
                s * 0.7,
                s * 0.35,
                0.0,
                Color::new(0.65, 0.45, 0.65, 1.0),
            );
            draw_ellipse(
                cx,
                cy,
                s * 0.6,
                s * 0.3,
                0.0,
                Color::new(0.70, 0.50, 0.70, 1.0),
            );
            // Mushroom slice floating
            draw_ellipse(
                cx + s * 0.1,
                cy - s * 0.05,
                s * 0.18,
                s * 0.1,
                0.0,
                Color::new(0.85, 0.78, 0.68, 1.0),
            );
            draw_ellipse(
                cx - s * 0.2,
                cy + s * 0.05,
                s * 0.12,
                s * 0.07,
                0.0,
                Color::new(0.85, 0.78, 0.68, 1.0),
            );
            // Steam wisps
            let t = get_time() as f32;
            for i in 0..3 {
                let sx = cx - s * 0.3 + i as f32 * s * 0.3;
                let sy = cy - s * 0.4 - (t * 2.0 + i as f32).sin().abs() * s * 0.3;
                let alpha = 0.3 - (t * 1.5 + i as f32).sin().abs() * 0.15;
                draw_circle(sx, sy, s * 0.08, Color::new(0.9, 0.9, 0.95, alpha));
            }
        }
        Item::LegendaryGyattStew => {
            // Golden bowl
            draw_ellipse(
                cx,
                cy + s * 0.2,
                s * 0.85,
                s * 0.55,
                0.0,
                Color::new(0.85, 0.70, 0.15, 1.0),
            );
            draw_ellipse(
                cx,
                cy + s * 0.25,
                s * 0.75,
                s * 0.45,
                0.0,
                Color::new(0.80, 0.65, 0.10, 1.0),
            );
            // Stew surface (rich golden)
            draw_ellipse(
                cx,
                cy + s * 0.05,
                s * 0.7,
                s * 0.35,
                0.0,
                Color::new(0.92, 0.75, 0.15, 1.0),
            );
            draw_ellipse(
                cx,
                cy,
                s * 0.6,
                s * 0.3,
                0.0,
                Color::new(0.95, 0.80, 0.20, 1.0),
            );
            // Sparkle particles
            let t = get_time() as f32;
            for i in 0..5 {
                let angle = t * 2.0 + i as f32 * 1.26;
                let dist = s * 0.3 + (t + i as f32).sin() * s * 0.15;
                let sx = cx + angle.cos() * dist;
                let sy = cy - s * 0.2 + angle.sin() * dist * 0.5
                    - (t * 3.0 + i as f32 * 0.7).sin().abs() * s * 0.4;
                let sparkle_s = s * 0.06 + (t * 4.0 + i as f32).sin().abs() * s * 0.04;
                draw_circle(sx, sy, sparkle_s, Color::new(1.0, 1.0, 0.6, 0.8));
            }
            // Steam (big, magical)
            for i in 0..4 {
                let sx = cx - s * 0.3 + i as f32 * s * 0.2;
                let sy = cy - s * 0.5 - (t * 1.5 + i as f32 * 0.8).sin().abs() * s * 0.4;
                let alpha = 0.35 - (t * 1.2 + i as f32).sin().abs() * 0.2;
                draw_circle(sx, sy, s * 0.1, Color::new(1.0, 0.95, 0.7, alpha));
            }
        }
        Item::RecipeFragment => {
            // Torn parchment
            let pw = s * 0.65;
            let ph = s * 0.8;
            draw_rectangle(
                cx - pw,
                cy - ph * 0.6,
                pw * 2.0,
                ph * 1.2,
                Color::new(0.95, 0.90, 0.75, 1.0),
            );
            // Torn right edge
            for i in 0..5 {
                let ty = cy - ph * 0.5 + i as f32 * ph * 0.3;
                let tx = cx + pw - s * 0.05;
                let jag = ((i as f32 * 7.3).sin() * s * 0.15).abs();
                draw_triangle(
                    vec2(tx, ty),
                    vec2(tx + jag, ty + ph * 0.15),
                    vec2(tx, ty + ph * 0.3),
                    Color::new(0.95, 0.90, 0.75, 1.0),
                );
            }
            // Writing lines
            for i in 0..4 {
                let ly = cy - ph * 0.3 + i as f32 * ph * 0.22;
                let lw = pw * 1.2 - i as f32 * s * 0.15;
                draw_line(
                    cx - pw * 0.7,
                    ly,
                    cx - pw * 0.7 + lw,
                    ly,
                    1.0,
                    Color::new(0.4, 0.3, 0.15, 0.6),
                );
            }
            // Glow
            let t = get_time() as f32;
            let glow_alpha = 0.15 + (t * 2.5).sin().abs() * 0.15;
            draw_circle(cx, cy, s * 0.9, Color::new(1.0, 1.0, 0.5, glow_alpha));
        }
    }
}

#[derive(Debug, Clone)]
pub struct InventorySlot {
    pub item: Item,
    pub count: u32,
}

#[derive(Debug, Clone)]
pub struct Inventory {
    pub slots: Vec<InventorySlot>,
    pub selected: usize,
}

impl Inventory {
    pub fn new() -> Self {
        Self {
            slots: Vec::new(),
            selected: 0,
        }
    }

    pub fn add_item(&mut self, item: Item, count: u32) -> bool {
        // Try to stack
        for slot in &mut self.slots {
            if slot.item == item {
                slot.count += count;
                return true;
            }
        }
        // New slot
        if self.slots.len() < MAX_INVENTORY_SLOTS {
            self.slots.push(InventorySlot { item, count });
            true
        } else {
            false // Full
        }
    }

    pub fn remove_item(&mut self, item: Item, count: u32) -> bool {
        if let Some(idx) = self.slots.iter().position(|s| s.item == item) {
            if self.slots[idx].count >= count {
                self.slots[idx].count -= count;
                if self.slots[idx].count == 0 {
                    self.slots.remove(idx);
                    if self.selected >= self.slots.len() && self.selected > 0 {
                        self.selected -= 1;
                    }
                }
                return true;
            }
        }
        false
    }

    pub fn has_item(&self, item: Item, count: u32) -> bool {
        self.slots
            .iter()
            .any(|s| s.item == item && s.count >= count)
    }

    pub fn count_of(&self, item: Item) -> u32 {
        self.slots
            .iter()
            .find(|s| s.item == item)
            .map_or(0, |s| s.count)
    }

    pub fn fragment_count(&self) -> u32 {
        self.count_of(Item::RecipeFragment)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_add_and_remove() {
        let mut inv = Inventory::new();
        assert!(inv.add_item(Item::Tomato, 2));
        assert!(inv.has_item(Item::Tomato, 2));
        assert!(!inv.has_item(Item::Tomato, 3));
        assert!(inv.remove_item(Item::Tomato, 1));
        assert_eq!(inv.count_of(Item::Tomato), 1);
        assert!(inv.remove_item(Item::Tomato, 1));
        assert_eq!(inv.slots.len(), 0);
    }

    #[test]
    fn test_inventory_full() {
        let mut inv = Inventory::new();
        let items = [
            Item::Tomato,
            Item::Herb,
            Item::Fish,
            Item::Flour,
            Item::Mushroom,
            Item::Cheese,
            Item::Egg,
            Item::Sugar,
            Item::BasicSandwich,
            Item::FreshSalad,
        ];
        for item in &items {
            assert!(inv.add_item(*item, 1));
        }
        assert!(!inv.add_item(Item::GrilledFish, 1));
    }

    #[test]
    fn test_stacking() {
        let mut inv = Inventory::new();
        inv.add_item(Item::Tomato, 1);
        inv.add_item(Item::Tomato, 3);
        assert_eq!(inv.count_of(Item::Tomato), 4);
        assert_eq!(inv.slots.len(), 1);
    }
}
