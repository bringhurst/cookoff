use macroquad::prelude::*;

/// A dramatic in-game cutscene moment that zooms the camera in,
/// shows speech bubbles with wild text, letterbox bars, screen effects,
/// then zooms back out. Meant to feel chaotic and "NO TIME TO EXPLAIN."

#[derive(Clone)]
pub struct CutsceneBeat {
    pub speaker: String,
    pub text: String,
    pub duration: f32,
    pub shake: f32,           // screen shake intensity (0.0 = none)
    pub zoom_target: f32,     // camera zoom (1.0 = normal, 2.0 = close)
    pub flash: bool,          // white flash at start of beat
    pub dramatic_lines: bool, // show speed lines
}

pub struct CutscenePlayer {
    pub active: bool,
    beats: Vec<CutsceneBeat>,
    current_beat: usize,
    beat_timer: f32,
    char_reveal: f32,
    flash_timer: f32,
    /// World-space position to zoom toward (NPC or player)
    pub focus_x: f32,
    pub focus_y: f32,
    /// Callback zoom value for the camera system to read
    pub camera_zoom: f32,
    pub camera_target: Vec2,
}

impl CutscenePlayer {
    pub fn new() -> Self {
        Self {
            active: false,
            beats: Vec::new(),
            current_beat: 0,
            beat_timer: 0.0,
            char_reveal: 0.0,
            flash_timer: 0.0,
            focus_x: 0.0,
            focus_y: 0.0,
            camera_zoom: 1.0,
            camera_target: Vec2::ZERO,
        }
    }

    /// Start a cutscene with the given beats, focused on a world position.
    pub fn start(&mut self, beats: Vec<CutsceneBeat>, focus_x: f32, focus_y: f32) {
        self.active = true;
        self.beats = beats;
        self.current_beat = 0;
        self.beat_timer = 0.0;
        self.char_reveal = 0.0;
        self.flash_timer = 0.0;
        self.focus_x = focus_x;
        self.focus_y = focus_y;
        self.camera_zoom = 1.0;
    }

    pub fn is_done(&self) -> bool {
        !self.active || self.current_beat >= self.beats.len()
    }

    /// Update. Returns true when cutscene finishes.
    pub fn update(&mut self, dt: f32) -> bool {
        if !self.active {
            return true;
        }
        if self.current_beat >= self.beats.len() {
            self.active = false;
            self.camera_zoom = 1.0;
            return true;
        }

        // Copy values from beat to avoid borrow conflict with self.advance()
        let beat_zoom = self.beats[self.current_beat].zoom_target;
        let beat_text_len = self.beats[self.current_beat].text.len() as f32;
        let beat_duration = self.beats[self.current_beat].duration;

        self.beat_timer += dt;
        self.char_reveal += dt * 45.0; // fast typewriter
        self.flash_timer -= dt;

        // Lerp camera zoom toward target
        self.camera_zoom += (beat_zoom - self.camera_zoom) * dt * 4.0;

        // Lerp camera target toward focus
        let target = vec2(self.focus_x, self.focus_y);
        self.camera_target += (target - self.camera_target) * dt * 5.0;

        let text_done = self.char_reveal >= beat_text_len;

        // Advance on key press
        if is_key_pressed(KeyCode::E)
            || is_key_pressed(KeyCode::Enter)
            || is_key_pressed(KeyCode::Space)
        {
            if !text_done {
                self.char_reveal = beat_text_len + 1.0;
            } else {
                self.advance();
                if self.current_beat >= self.beats.len() {
                    self.active = false;
                    self.camera_zoom = 1.0;
                    return true;
                }
            }
        }

        // Auto-advance if text is done and timer exceeded
        if text_done && self.beat_timer >= beat_duration {
            self.advance();
            if self.current_beat >= self.beats.len() {
                self.active = false;
                self.camera_zoom = 1.0;
                return true;
            }
        }

        false
    }

    fn advance(&mut self) {
        self.current_beat += 1;
        self.beat_timer = 0.0;
        self.char_reveal = 0.0;
        if self.current_beat < self.beats.len() && self.beats[self.current_beat].flash {
            self.flash_timer = 0.15;
        }
    }

    /// Draw the cutscene overlay (letterbox, speech bubble, effects).
    /// This is drawn in screen-space AFTER the world and characters.
    pub fn draw(&self) {
        if !self.active || self.current_beat >= self.beats.len() {
            return;
        }

        let sw = screen_width();
        let sh = screen_height();
        let beat = &self.beats[self.current_beat];
        let t = get_time() as f32;

        // Letterbox bars (cinematic)
        let bar_h = 40.0;
        let bar_alpha = (self.beat_timer / 0.3).min(1.0) * 0.85;
        draw_rectangle(0.0, 0.0, sw, bar_h, Color::new(0.0, 0.0, 0.0, bar_alpha));
        draw_rectangle(
            0.0,
            sh - bar_h,
            sw,
            bar_h,
            Color::new(0.0, 0.0, 0.0, bar_alpha),
        );

        // Screen shake offset (applied via drawing offset since camera is world-space)
        let shake_x = if beat.shake > 0.0 {
            (t * 30.0).sin() * beat.shake * (1.0 - (self.beat_timer / beat.duration).min(1.0))
        } else {
            0.0
        };
        let shake_y = if beat.shake > 0.0 {
            (t * 37.0).cos() * beat.shake * (1.0 - (self.beat_timer / beat.duration).min(1.0))
        } else {
            0.0
        };

        // Dramatic speed lines
        if beat.dramatic_lines {
            let line_alpha = 0.15 + (t * 5.0).sin().abs() * 0.1;
            let cx = sw / 2.0 + shake_x;
            let cy = sh / 2.0 + shake_y;
            for i in 0..16 {
                let angle = i as f32 * std::f32::consts::PI / 8.0 + t * 0.5;
                let inner = 100.0 + (t * 3.0 + i as f32).sin() * 20.0;
                let outer = 500.0;
                let x1 = cx + angle.cos() * inner;
                let y1 = cy + angle.sin() * inner;
                let x2 = cx + angle.cos() * outer;
                let y2 = cy + angle.sin() * outer;
                draw_line(x1, y1, x2, y2, 2.0, Color::new(1.0, 1.0, 1.0, line_alpha));
            }
        }

        // White flash
        if self.flash_timer > 0.0 {
            let flash_a = (self.flash_timer / 0.15).min(1.0);
            draw_rectangle(0.0, 0.0, sw, sh, Color::new(1.0, 1.0, 1.0, flash_a * 0.7));
        }

        // Speech bubble - big, dramatic, center-bottom above letterbox
        let revealed = self.char_reveal as usize;
        let visible: String = beat.text.chars().take(revealed).collect();
        let lines: Vec<&str> = visible.split('\n').collect();

        let bubble_w = (sw * 0.7).min(500.0);
        let bubble_h = 45.0 + lines.len() as f32 * 20.0;
        let bubble_x = (sw - bubble_w) / 2.0 + shake_x;
        let bubble_y = sh - bar_h - bubble_h - 15.0 + shake_y;

        // Bubble background
        let bg = Color::new(0.0, 0.0, 0.0, 0.88);
        draw_rectangle(bubble_x + 4.0, bubble_y, bubble_w - 8.0, bubble_h, bg);
        draw_rectangle(bubble_x, bubble_y + 4.0, bubble_w, bubble_h - 8.0, bg);
        for (corner_x, corner_y) in [
            (bubble_x + 4.0, bubble_y + 4.0),
            (bubble_x + bubble_w - 4.0, bubble_y + 4.0),
            (bubble_x + 4.0, bubble_y + bubble_h - 4.0),
            (bubble_x + bubble_w - 4.0, bubble_y + bubble_h - 4.0),
        ] {
            draw_circle(corner_x, corner_y, 4.0, bg);
        }

        // Dramatic colored border based on speaker
        let border_color = match beat.speaker.as_str() {
            s if s.contains("Brainrot") => Color::new(0.9, 0.15, 0.1, 0.9),
            s if s.contains("Naya") => Color::new(0.3, 0.5, 1.0, 0.9),
            s if s.contains("Bussin") => Color::new(0.5, 0.7, 0.9, 0.9),
            s if s.contains("Grandma") => Color::new(0.8, 0.5, 0.7, 0.9),
            s if s.contains("Ohio") => Color::new(0.9, 0.6, 0.2, 0.9),
            s if s.contains("Sal") => Color::new(1.0, 0.4, 0.1, 0.9),
            s if s.contains("Dan") => Color::new(0.6, 0.6, 0.65, 0.9),
            _ => Color::new(1.0, 0.85, 0.0, 0.9),
        };
        draw_rectangle_lines(
            bubble_x + 2.0,
            bubble_y + 2.0,
            bubble_w - 4.0,
            bubble_h - 4.0,
            2.5,
            border_color,
        );

        // Speaker name (big, colored)
        if !beat.speaker.is_empty() {
            draw_text(
                &beat.speaker,
                bubble_x + 14.0,
                bubble_y + 20.0,
                17.0,
                border_color,
            );
        }

        // Text
        let text_start_y = if beat.speaker.is_empty() {
            bubble_y + 24.0
        } else {
            bubble_y + 38.0
        };
        for (i, line) in lines.iter().enumerate() {
            draw_text(
                line,
                bubble_x + 14.0,
                text_start_y + i as f32 * 20.0,
                16.0,
                WHITE,
            );
        }

        // Skip hint (subtle, bottom bar)
        let blink = (t * 3.0).sin() > 0.0;
        if blink {
            draw_text(
                "[E] >>",
                sw - 70.0,
                sh - bar_h + 25.0,
                14.0,
                Color::new(0.6, 0.6, 0.6, 0.7),
            );
        }
    }
}

// ---------------------------------------------------------------------------
// Pre-built cutscenes for game events
// ---------------------------------------------------------------------------

/// Cutscene when entering a new area for the first time.
pub fn area_entrance_cutscene(area_name: &str) -> Vec<CutsceneBeat> {
    let text = match area_name {
        "The Soggy Garden" => vec![
            CutsceneBeat {
                speaker: "Chef Rizz".into(),
                text: "Whoa... this place smells like burnt toast\nand sadness. NO TIME TO EXPLAIN -\nI need to cook something FAST!".into(),
                duration: 3.5, shake: 0.0, zoom_target: 1.6, flash: true, dramatic_lines: false,
            },
        ],
        "The Sus Market" => vec![
            CutsceneBeat {
                speaker: "Chef Rizz".into(),
                text: "This market is... sus.\nEverything looks fake.\nIs that a fish or a cardboard cutout??".into(),
                duration: 3.5, shake: 0.0, zoom_target: 1.5, flash: true, dramatic_lines: false,
            },
            CutsceneBeat {
                speaker: "Ohio Steve".into(),
                text: "Only in Ohio, kid. Only. In. Ohio.".into(),
                duration: 2.5, shake: 2.0, zoom_target: 1.8, flash: false, dramatic_lines: true,
            },
        ],
        "The Fortnite Forest" => vec![
            CutsceneBeat {
                speaker: "Chef Rizz".into(),
                text: "Why do I hear boss music?".into(),
                duration: 2.0, shake: 0.0, zoom_target: 1.4, flash: true, dramatic_lines: false,
            },
            CutsceneBeat {
                speaker: "Default Skin Dan".into(),
                text: "WELCOME TO MY FOREST!\nNO TIME TO EXPLAIN!\n*does the griddy aggressively*".into(),
                duration: 3.5, shake: 4.0, zoom_target: 2.0, flash: true, dramatic_lines: true,
            },
        ],
        "Emperor Brainrot's Kitchen" => vec![
            CutsceneBeat {
                speaker: "Chef Rizz".into(),
                text: "This is it. The final kitchen.\nI can feel the brainrot from here...".into(),
                duration: 3.0, shake: 0.0, zoom_target: 1.3, flash: false, dramatic_lines: false,
            },
            CutsceneBeat {
                speaker: "Emperor Brainrot".into(),
                text: "YOU DARE ENTER MY KITCHEN?!\nMY SIGMA GRINDSET IS ABSOLUTE!\nTHIS FOOD WILL STAY MID... FOREVER!".into(),
                duration: 4.0, shake: 6.0, zoom_target: 2.2, flash: true, dramatic_lines: true,
            },
            CutsceneBeat {
                speaker: "Naya (whispering)".into(),
                text: "You can do this, Chef Rizz.\nTotal Concentration... Cooking Form!\nGather the ingredients. Cook the stew.\nSave Flavortown. I believe in you.".into(),
                duration: 4.5, shake: 0.0, zoom_target: 1.5, flash: false, dramatic_lines: false,
            },
        ],
        _ => vec![],
    };
    text
}

/// Cutscene when a quest is completed (boss defeated moment).
pub fn quest_complete_cutscene(quest_name: &str) -> Vec<CutsceneBeat> {
    match quest_name {
        "Prove You're Not Mid" => vec![
            CutsceneBeat {
                speaker: "Mr. Bussin".into(),
                text: "THAT SANDWICH!!\nIT'S... IT'S BUSSIN!!!\n*fridge door flies open in shock*".into(),
                duration: 3.0, shake: 3.0, zoom_target: 1.8, flash: true, dramatic_lines: true,
            },
            CutsceneBeat {
                speaker: "Mr. Bussin".into(),
                text: "NO TIME TO EXPLAIN -\nTake this recipe fragment and GO!\nFlavortown needs you in the Soggy Garden!\n(New area unlocked! Go right!)".into(),
                duration: 4.0, shake: 0.0, zoom_target: 1.4, flash: false, dramatic_lines: false,
            },
        ],
        "The Soggy Garden Showdown" => vec![
            CutsceneBeat {
                speaker: "Sal A. Mander".into(),
                text: "THAT SALAD... THE FRESHNESS...\nI CAN'T... I CAN'T HANDLE IT!\n*faints dramatically*".into(),
                duration: 3.0, shake: 5.0, zoom_target: 2.0, flash: true, dramatic_lines: true,
            },
            CutsceneBeat {
                speaker: "Grandma W".into(),
                text: "Ha! Like Nezuko protecting Tanjiro,\nthat salad protected all of flavor!\nTake the fragment, child. The market awaits.".into(),
                duration: 3.5, shake: 0.0, zoom_target: 1.5, flash: false, dramatic_lines: false,
            },
        ],
        "The Sus Market Deal" => vec![
            CutsceneBeat {
                speaker: "Ohio Steve".into(),
                text: "*single tear rolls down cheek*\nThat's the best thing I've ever eaten.\nAnd I've eaten EVERYTHING in Ohio.".into(),
                duration: 3.5, shake: 2.0, zoom_target: 1.8, flash: true, dramatic_lines: true,
            },
        ],
        "Default Skin Dan's Cookoff" => vec![
            CutsceneBeat {
                speaker: "Default Skin Dan".into(),
                text: "NO! IMPOSSIBLE!\nI WAS THE GREATEST SKIBIDI CHEF!\nHOW DID A SOUP DEFEAT ME?!".into(),
                duration: 3.0, shake: 6.0, zoom_target: 2.0, flash: true, dramatic_lines: true,
            },
            CutsceneBeat {
                speaker: "Default Skin Dan".into(),
                text: "*throws controller*\n*rage quits life*\n\nDefault Skin Dan has disconnected.".into(),
                duration: 3.0, shake: 3.0, zoom_target: 1.5, flash: true, dramatic_lines: false,
            },
        ],
        "The Legendary Gyatt Stew" => vec![
            CutsceneBeat {
                speaker: "Emperor Brainrot".into(),
                text: "WHAT IS THIS?! THE LEGENDARY...\nTHE LEGENDARY GYATT STEW?!\nTHAT'S IMPOSSIBLE! I DESTROYED THE RECIPE!".into(),
                duration: 3.5, shake: 8.0, zoom_target: 2.5, flash: true, dramatic_lines: true,
            },
            CutsceneBeat {
                speaker: "Emperor Brainrot".into(),
                text: "*takes one bite*\n\n...\n\nthis goes hard.".into(),
                duration: 3.5, shake: 0.0, zoom_target: 2.0, flash: true, dramatic_lines: false,
            },
            CutsceneBeat {
                speaker: "Naya".into(),
                text: "The curse is broken!\nAll food has flavor again!\nYou did it, Chef Rizz!\n\nFlavortown... is SAVED!".into(),
                duration: 4.0, shake: 3.0, zoom_target: 1.0, flash: true, dramatic_lines: true,
            },
        ],
        _ => vec![],
    }
}

/// Quick cutscene when cooking any dish.
pub fn cooking_cutscene(dish_name: &str) -> Vec<CutsceneBeat> {
    vec![CutsceneBeat {
        speaker: "Chef Rizz".into(),
        text: format!("TOTAL CONCENTRATION!\nCooking Form: {}!", dish_name),
        duration: 2.5,
        shake: 3.0,
        zoom_target: 1.8,
        flash: true,
        dramatic_lines: true,
    }]
}
