use macroquad::prelude::*;

/// A single beat in the intro sequence
struct IntroBeat {
    speaker: &'static str,
    text: &'static str,
    speaker_x: f32, // 0.0-1.0 screen fraction
    speaker_y: f32,
    bubble_side: BubbleSide,
    duration: f32, // how long before auto-advance (or skip with key)
    scene_bg: Color,
}

#[derive(Clone, Copy)]
enum BubbleSide {
    Left,
    Right,
    Center,
}

fn intro_beats() -> Vec<IntroBeat> {
    vec![
        IntroBeat {
            speaker: "",
            text: "",
            speaker_x: 0.5, speaker_y: 0.5,
            bubble_side: BubbleSide::Center,
            duration: 2.0,
            scene_bg: Color::new(0.02, 0.02, 0.05, 1.0),
        },
        IntroBeat {
            speaker: "Narrator",
            text: "In the land of Flavortown, food was everything.\nEvery dish had soul. Every meal had rizz.",
            speaker_x: 0.5, speaker_y: 0.3,
            bubble_side: BubbleSide::Center,
            duration: 4.0,
            scene_bg: Color::new(0.05, 0.03, 0.08, 1.0),
        },
        IntroBeat {
            speaker: "Narrator",
            text: "But then... Emperor Brainrot appeared.\nHe cursed ALL food to taste like\nunseasoned boiled chicken.",
            speaker_x: 0.5, speaker_y: 0.3,
            bubble_side: BubbleSide::Center,
            duration: 4.5,
            scene_bg: Color::new(0.08, 0.02, 0.02, 1.0),
        },
        IntroBeat {
            speaker: "Emperor Brainrot",
            text: "MWAHAHAHA! My sigma grindset\ncannot be stopped! All food is now\nMID! FOREVER!",
            speaker_x: 0.7, speaker_y: 0.55,
            bubble_side: BubbleSide::Right,
            duration: 4.0,
            scene_bg: Color::new(0.10, 0.02, 0.05, 1.0),
        },
        IntroBeat {
            speaker: "Emperor Brainrot",
            text: "I tore up the only recipe that\ncould stop me - the Legendary Gyatt Stew!\nThe fragments are scattered across\nthe land! No one can save Flavortown!",
            speaker_x: 0.7, speaker_y: 0.55,
            bubble_side: BubbleSide::Right,
            duration: 5.0,
            scene_bg: Color::new(0.10, 0.02, 0.05, 1.0),
        },
        IntroBeat {
            speaker: "Naya",
            text: "Wait! I know someone who can help.\nA young chef with the power of\nTotal Concentration Cooking!\nTheir name... is Chef Rizz.",
            speaker_x: 0.3, speaker_y: 0.55,
            bubble_side: BubbleSide::Left,
            duration: 5.0,
            scene_bg: Color::new(0.03, 0.05, 0.10, 1.0),
        },
        IntroBeat {
            speaker: "Mr. Bussin",
            text: "Chef Rizz! You're our only hope!\nGather the 5 recipe fragments,\ncollect ingredients, and cook\nthe Legendary Gyatt Stew!\n\nFlavortown is counting on you!",
            speaker_x: 0.3, speaker_y: 0.55,
            bubble_side: BubbleSide::Left,
            duration: 5.5,
            scene_bg: Color::new(0.03, 0.03, 0.08, 1.0),
        },
        IntroBeat {
            speaker: "Naya",
            text: "Remember: pick up ingredients,\ncook at stations, talk to everyone.\nYou've got this. Like Tanjiro said:\n'The bond between Naya and food\ncan never be severed by brainrot!'",
            speaker_x: 0.3, speaker_y: 0.55,
            bubble_side: BubbleSide::Left,
            duration: 5.5,
            scene_bg: Color::new(0.03, 0.05, 0.10, 1.0),
        },
    ]
}

/// Intro cutscene state
pub struct IntroState {
    pub active: bool,
    pub beat_index: usize,
    pub beat_timer: f32,
    pub char_reveal: f32, // typewriter: how many chars to show
    pub total_elapsed: f32,
    beats: Vec<IntroBeat>,
}

impl IntroState {
    pub fn new() -> Self {
        Self {
            active: false,
            beat_index: 0,
            beat_timer: 0.0,
            char_reveal: 0.0,
            total_elapsed: 0.0,
            beats: intro_beats(),
        }
    }

    pub fn start(&mut self) {
        self.active = true;
        self.beat_index = 0;
        self.beat_timer = 0.0;
        self.char_reveal = 0.0;
        self.total_elapsed = 0.0;
        self.beats = intro_beats();
    }

    pub fn is_done(&self) -> bool {
        self.beat_index >= self.beats.len()
    }

    /// Returns true when intro is complete
    pub fn update(&mut self, dt: f32) -> bool {
        if !self.active || self.is_done() {
            self.active = false;
            return true;
        }

        self.total_elapsed += dt;
        self.beat_timer += dt;
        self.char_reveal += dt * 35.0; // ~35 chars per second typewriter

        let beat = &self.beats[self.beat_index];
        let text_len = beat.text.len() as f32;
        let text_done = self.char_reveal >= text_len;

        // Skip / advance
        if is_key_pressed(KeyCode::E)
            || is_key_pressed(KeyCode::Enter)
            || is_key_pressed(KeyCode::Space)
        {
            if !text_done {
                // Reveal all text instantly
                self.char_reveal = text_len + 1.0;
            } else {
                // Advance to next beat
                self.advance();
            }
            return false;
        }

        // Auto-advance after duration (only if text is fully revealed)
        if text_done && self.beat_timer >= beat.duration {
            self.advance();
        }

        false
    }

    fn advance(&mut self) {
        self.beat_index += 1;
        self.beat_timer = 0.0;
        self.char_reveal = 0.0;
    }

    pub fn draw(&self) {
        if !self.active || self.is_done() {
            return;
        }

        let sw = screen_width();
        let sh = screen_height();
        let beat = &self.beats[self.beat_index];

        // Scene background with fade
        let fade_in = (self.beat_timer / 0.5).min(1.0);
        let bg = Color::new(beat.scene_bg.r, beat.scene_bg.g, beat.scene_bg.b, fade_in);
        clear_background(Color::new(0.02, 0.02, 0.04, 1.0));
        draw_rectangle(0.0, 0.0, sw, sh, bg);

        // Stars / particles in background
        let t = self.total_elapsed;
        for i in 0..20 {
            let sx = ((i as f32 * 47.3 + t * 5.0) % sw as f32).abs();
            let sy = ((i as f32 * 31.7 + t * 2.0) % sh as f32).abs();
            let brightness = 0.2 + ((t * 0.8 + i as f32 * 0.5).sin().abs() * 0.3);
            draw_circle(sx, sy, 1.0, Color::new(1.0, 1.0, 1.0, brightness));
        }

        // Draw speaker character silhouette
        let char_x = sw * beat.speaker_x;
        let char_y = sh * beat.speaker_y;
        self.draw_speaker_silhouette(beat.speaker, char_x, char_y, t, fade_in);

        // Draw speech bubble with typewriter text
        if !beat.text.is_empty() {
            let revealed_chars = self.char_reveal as usize;
            let visible_text: String = beat.text.chars().take(revealed_chars).collect();

            let bubble_x = match beat.bubble_side {
                BubbleSide::Left => sw * 0.05,
                BubbleSide::Right => sw * 0.40,
                BubbleSide::Center => sw * 0.15,
            };
            let bubble_y = sh * 0.15;
            let bubble_w = sw * 0.55;

            let lines: Vec<&str> = visible_text.split('\n').collect();
            let bubble_h = 40.0 + lines.len() as f32 * 18.0;

            self.draw_speech_bubble(
                bubble_x,
                bubble_y,
                bubble_w,
                bubble_h,
                beat.speaker,
                &visible_text,
                beat.bubble_side,
                char_x,
                char_y,
                fade_in,
            );
        }

        // Skip hint
        let hint_alpha = 0.4 + (t * 2.0).sin().abs() * 0.3;
        draw_text(
            "[E/Enter] Continue    [Hold to skip]",
            sw / 2.0 - 120.0,
            sh - 25.0,
            13.0,
            Color::new(0.6, 0.6, 0.6, hint_alpha),
        );

        // Progress dots
        let dot_x_start = sw / 2.0 - (self.beats.len() as f32 * 8.0);
        for i in 0..self.beats.len() {
            let dx = dot_x_start + i as f32 * 16.0;
            let dy = sh - 50.0;
            let color = if i < self.beat_index {
                Color::new(1.0, 0.85, 0.0, 0.8)
            } else if i == self.beat_index {
                Color::new(1.0, 1.0, 1.0, 0.9)
            } else {
                Color::new(0.4, 0.4, 0.4, 0.5)
            };
            draw_circle(dx, dy, 3.0, color);
        }
    }

    fn draw_speaker_silhouette(&self, speaker: &str, x: f32, y: f32, t: f32, alpha: f32) {
        let bob = (t * 1.5).sin() * 3.0;
        let a = alpha * 0.9;

        match speaker {
            "Emperor Brainrot" => {
                // Large menacing silhouette
                // Cape
                draw_triangle(
                    vec2(x - 20.0, y - 10.0),
                    vec2(x + 20.0, y - 10.0),
                    vec2(x, y + 40.0),
                    Color::new(0.4, 0.05, 0.1, a * 0.8),
                );
                // Body
                draw_rectangle(
                    x - 15.0,
                    y - 10.0 + bob,
                    30.0,
                    30.0,
                    Color::new(0.3, 0.08, 0.35, a),
                );
                // Head
                draw_circle(x, y - 18.0 + bob, 12.0, Color::new(0.6, 0.4, 0.3, a));
                // Crown
                for i in 0..5 {
                    let px = x - 10.0 + i as f32 * 5.0;
                    draw_triangle(
                        vec2(px, y - 28.0 + bob),
                        vec2(px + 2.5, y - 36.0 + bob),
                        vec2(px + 5.0, y - 28.0 + bob),
                        Color::new(1.0, 0.85, 0.0, a),
                    );
                }
                // Spiral eyes
                draw_circle(x - 4.0, y - 19.0 + bob, 3.0, Color::new(0.9, 0.8, 0.0, a));
                draw_circle(x + 4.0, y - 19.0 + bob, 3.0, Color::new(0.9, 0.8, 0.0, a));
            }
            "Naya" => {
                // Silhouette of a girl with determination
                // Body
                draw_rectangle(
                    x - 10.0,
                    y - 5.0 + bob,
                    20.0,
                    25.0,
                    Color::new(0.2, 0.4, 0.7, a),
                );
                // Head
                draw_circle(x, y - 12.0 + bob, 9.0, Color::new(0.85, 0.68, 0.55, a));
                // Hair (long, flowing)
                draw_rectangle(
                    x - 10.0,
                    y - 18.0 + bob,
                    20.0,
                    12.0,
                    Color::new(0.15, 0.10, 0.08, a),
                );
                draw_rectangle(
                    x - 11.0,
                    y - 8.0 + bob,
                    5.0,
                    20.0,
                    Color::new(0.15, 0.10, 0.08, a),
                );
                draw_rectangle(
                    x + 6.0,
                    y - 8.0 + bob,
                    5.0,
                    20.0,
                    Color::new(0.15, 0.10, 0.08, a),
                );
                // Eyes (determined, bright)
                draw_circle(x - 3.0, y - 13.0 + bob, 2.0, Color::new(0.9, 0.5, 0.3, a));
                draw_circle(x + 3.0, y - 13.0 + bob, 2.0, Color::new(0.9, 0.5, 0.3, a));
                // Smile
                draw_line(
                    x - 2.0,
                    y - 8.5 + bob,
                    x + 2.0,
                    y - 8.5 + bob,
                    1.0,
                    Color::new(0.7, 0.35, 0.3, a),
                );
                // Sparkle near her (magical feel)
                let sparkle_a = (t * 3.0).sin().abs() * a;
                draw_circle(
                    x + 18.0,
                    y - 20.0 + bob,
                    2.0,
                    Color::new(1.0, 0.9, 0.5, sparkle_a),
                );
                draw_circle(
                    x - 16.0,
                    y - 5.0 + bob,
                    1.5,
                    Color::new(0.5, 0.8, 1.0, sparkle_a * 0.7),
                );
            }
            "Mr. Bussin" => {
                // Fridge silhouette
                draw_rectangle(
                    x - 12.0,
                    y - 15.0 + bob,
                    24.0,
                    35.0,
                    Color::new(0.6, 0.6, 0.65, a),
                );
                draw_line(
                    x - 12.0,
                    y + 2.0 + bob,
                    x + 12.0,
                    y + 2.0 + bob,
                    1.5,
                    Color::new(0.4, 0.4, 0.45, a),
                );
                draw_rectangle(
                    x + 6.0,
                    y - 8.0 + bob,
                    3.0,
                    6.0,
                    Color::new(0.4, 0.4, 0.45, a),
                );
                // Googly eyes
                draw_circle(x - 5.0, y - 20.0 + bob, 4.0, Color::new(1.0, 1.0, 1.0, a));
                draw_circle(x + 5.0, y - 20.0 + bob, 4.0, Color::new(1.0, 1.0, 1.0, a));
                draw_circle(x - 4.0, y - 20.0 + bob, 2.0, Color::new(0.0, 0.0, 0.0, a));
                draw_circle(x + 6.0, y - 20.0 + bob, 2.0, Color::new(0.0, 0.0, 0.0, a));
            }
            "Narrator" => {
                // Just a subtle glow
                let glow = (t * 1.0).sin().abs() * 0.2;
                draw_circle(x, y + bob, 30.0, Color::new(0.5, 0.4, 0.8, glow * a));
            }
            _ => {}
        }
    }

    fn draw_speech_bubble(
        &self,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        speaker: &str,
        text: &str,
        side: BubbleSide,
        char_x: f32,
        char_y: f32,
        alpha: f32,
    ) {
        let a = alpha;

        // Bubble background (rounded-ish with white fill)
        let bg_color = Color::new(1.0, 1.0, 1.0, 0.95 * a);
        let border_color = Color::new(0.2, 0.2, 0.25, 0.9 * a);

        // Main bubble rect
        draw_rectangle(x + 4.0, y, w - 8.0, h, bg_color);
        draw_rectangle(x, y + 4.0, w, h - 8.0, bg_color);
        // Corner circles for rounded look
        for (cx, cy) in [
            (x + 4.0, y + 4.0),
            (x + w - 4.0, y + 4.0),
            (x + 4.0, y + h - 4.0),
            (x + w - 4.0, y + h - 4.0),
        ] {
            draw_circle(cx, cy, 4.0, bg_color);
        }

        // Border
        draw_rectangle_lines(x + 2.0, y + 2.0, w - 4.0, h - 4.0, 2.0, border_color);

        // Speech bubble tail/pointer toward the character
        let tail_x = match side {
            BubbleSide::Left => x + 40.0,
            BubbleSide::Right => x + w - 40.0,
            BubbleSide::Center => x + w / 2.0,
        };
        let tail_y = y + h;
        let tail_target_x = char_x.clamp(tail_x - 30.0, tail_x + 30.0);
        let tail_target_y = (char_y - 25.0).max(tail_y + 5.0);

        draw_triangle(
            vec2(tail_x - 8.0, tail_y - 2.0),
            vec2(tail_x + 8.0, tail_y - 2.0),
            vec2(tail_target_x, tail_target_y),
            bg_color,
        );
        // Tail border lines
        draw_line(
            tail_x - 8.0,
            tail_y - 2.0,
            tail_target_x,
            tail_target_y,
            2.0,
            border_color,
        );
        draw_line(
            tail_x + 8.0,
            tail_y - 2.0,
            tail_target_x,
            tail_target_y,
            2.0,
            border_color,
        );

        // Speaker name tag
        if !speaker.is_empty() {
            let name_color = match speaker {
                "Emperor Brainrot" => Color::new(0.7, 0.1, 0.1, a),
                "Naya" => Color::new(0.2, 0.4, 0.8, a),
                "Mr. Bussin" => Color::new(0.3, 0.3, 0.5, a),
                _ => Color::new(0.4, 0.3, 0.5, a),
            };
            draw_text(speaker, x + 12.0, y + 18.0, 15.0, name_color);
            draw_line(
                x + 10.0,
                y + 22.0,
                x + 10.0 + speaker.len() as f32 * 7.5,
                y + 22.0,
                1.0,
                name_color,
            );
        }

        // Text (typewriter revealed)
        let text_color = Color::new(0.1, 0.1, 0.15, a);
        let text_y_start = if speaker.is_empty() {
            y + 20.0
        } else {
            y + 36.0
        };
        let lines: Vec<&str> = text.split('\n').collect();
        for (i, line) in lines.iter().enumerate() {
            draw_text(
                line,
                x + 14.0,
                text_y_start + i as f32 * 18.0,
                15.0,
                text_color,
            );
        }
    }
}
