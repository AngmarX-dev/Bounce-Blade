#![allow(dead_code)]

mod diagnostics;
mod audio;
mod level;
mod visual_style;
mod ui;

use ui::{Action as UiAction, Modal, UiState};

use level::{load_campaign, Hazard, Level};
use macroquad::prelude::*;
use visual_style::{BG, CYAN, GOLD, PINK, RED};

#[derive(Clone, Copy, PartialEq)]
enum Screen {
    Menu,
    Playing,
    Paused,
    Lost,
    Won,
    CampaignComplete,
}

#[derive(Clone, Copy)]
struct Enemy {
    p: Vec2,
    hp: u8,
    alive: bool,
    phase: f32,
}

#[derive(Clone, Copy)]
struct CrateTarget {
    p: Vec2,
    alive: bool,
}

#[derive(Clone)]
struct HazardState {
    kind: String,
    p: Vec2,
    size: Vec2,
    active: bool,
    phase: f32,
}

struct Art {
    blade: Texture2D,
    drone: Texture2D,
    shield: Texture2D,
    crate_box: Texture2D,
    portal: Texture2D,
    core: Texture2D,
    arena_overlay: Texture2D,
}

fn load_art() -> Art {
    let load = |bytes: &[u8]| {
        let texture = Texture2D::from_file_with_format(bytes, Some(ImageFormat::Png));
        texture.set_filter(FilterMode::Linear);
        texture
    };
    Art {
        blade: load(include_bytes!(concat!(env!("OUT_DIR"), "/blade.png"))),
        drone: load(include_bytes!(concat!(env!("OUT_DIR"), "/drone.png"))),
        shield: load(include_bytes!(concat!(env!("OUT_DIR"), "/shield.png"))),
        crate_box: load(include_bytes!(concat!(env!("OUT_DIR"), "/crate.png"))),
        portal: load(include_bytes!(concat!(env!("OUT_DIR"), "/portal.png"))),
        core: load(include_bytes!(concat!(env!("OUT_DIR"), "/core.png"))),
        arena_overlay: load(include_bytes!(concat!(env!("OUT_DIR"), "/arena_overlay.png"))),
    }
}

fn draw_sprite(texture: &Texture2D, center: Vec2, size: Vec2, rotation: f32) {
    draw_texture_ex(
        texture,
        center.x - size.x * 0.5,
        center.y - size.y * 0.5,
        WHITE,
        DrawTextureParams {
            dest_size: Some(size),
            rotation,
            pivot: Some(center),
            ..Default::default()
        },
    );
}

struct Game {
    screen: Screen,
    campaign: Vec<Level>,
    level: Option<Level>,
    blade: Vec2,
    spawn: Vec2,
    velocity: Vec2,
    shield_y: f32,
    exit: Vec2,
    switch: Vec2,
    switch_active: bool,
    enemies: Vec<Enemy>,
    crates: Vec<CrateTarget>,
    hazards: Vec<HazardState>,
    bounces_left: i32,
    score: u32,
    best_score: u32,
    kills: u32,
    stage: u32,
    lives: u8,
    combo: u32,
    trail: Vec<Vec2>,
    time: f32,
    teleport_cooldown: f32,
}

impl Game {
    fn new() -> Self {
        Self {
            screen: Screen::Menu,
            campaign: load_campaign().expect("failed to load embedded 100-level campaign data"),
            level: None,
            blade: vec2(180.0, 360.0),
            spawn: vec2(180.0, 360.0),
            velocity: vec2(450.0, 140.0),
            shield_y: 360.0,
            exit: vec2(1100.0, 120.0),
            switch: vec2(950.0, 540.0),
            switch_active: true,
            enemies: Vec::new(),
            crates: Vec::new(),
            hazards: Vec::new(),
            bounces_left: 8,
            score: 0,
            best_score: 0,
            kills: 0,
            stage: 1,
            lives: 3,
            combo: 0,
            trail: Vec::new(),
            time: 0.0,
            teleport_cooldown: 0.0,
        }
    }

    fn load_stage(&mut self) {
        self.enemies.clear();
        self.crates.clear();
        self.hazards.clear();
        let width = screen_width();
        let height = screen_height();

        if let Some(level) = self.campaign.get(self.stage.saturating_sub(1) as usize).cloned() {
            self.spawn = vec2(level.player_spawn.x * width, level.player_spawn.y * height);
            self.exit = vec2(level.exit.x * width, level.exit.y * height);
            self.switch = vec2(level.switch.x * width, level.switch.y * height);
            self.bounces_left = level.max_bounces as i32;
            self.switch_active = !level.requires_switch;

            self.enemies = level
                .enemies
                .iter()
                .enumerate()
                .map(|(index, point)| Enemy {
                    p: vec2(point.x * width, point.y * height),
                    hp: 1,
                    alive: true,
                    phase: index as f32 * 0.7,
                })
                .collect();

            self.crates = level
                .crates
                .iter()
                .map(|point| CrateTarget {
                    p: vec2(point.x * width, point.y * height),
                    alive: true,
                })
                .collect();

            self.hazards = level
                .hazards
                .iter()
                .enumerate()
                .map(|(index, hazard): (usize, &Hazard)| HazardState {
                    kind: hazard.kind.to_ascii_lowercase(),
                    p: vec2(hazard.x * width, hazard.y * height),
                    size: vec2(hazard.width * width, hazard.height * height),
                    active: true,
                    phase: index as f32 * 1.7,
                })
                .collect();
            self.level = Some(level);
        } else {
            self.level = None;
            self.spawn = vec2(180.0, height * 0.5);
            self.exit = vec2(width * 0.86, height * 0.2);
            self.switch = vec2(width * 0.76, height * 0.76);
            self.switch_active = true;
            self.bounces_left = 8;
            let cols = 8 + self.stage.min(3) as usize;
            let rows = 3 + (self.stage / 4).min(2) as usize;
            for y in 0..rows {
                for x in 0..cols {
                    self.enemies.push(Enemy {
                        p: vec2(width * 0.43 + x as f32 * 58.0, 115.0 + y as f32 * 66.0),
                        hp: if self.stage > 4 && (x + y) % 4 == 0 { 2 } else { 1 },
                        alive: true,
                        phase: (y * cols + x) as f32,
                    });
                }
            }
        }
        self.shield_y = self.spawn.y;
    }

    fn launch(&mut self) {
        self.blade = self.spawn;
        let speed = 440.0 + self.stage as f32 * 10.0;
        self.velocity = vec2(speed, 145.0);
        self.trail.clear();
    }

    fn start(&mut self) {
        if self.stage as usize > self.campaign.len() && !self.campaign.is_empty() {
            self.screen = Screen::CampaignComplete;
            return;
        }
        self.screen = Screen::Playing;
        self.score = 0;
        self.kills = 0;
        self.lives = 3;
        self.combo = 0;
        self.load_stage();
        self.launch();
    }

    fn spend_bounce(&mut self) {
        self.bounces_left -= 1;
        if self.bounces_left < 0 {
            self.screen = Screen::Lost;
        }
    }

    fn lose_life(&mut self) {
        self.lives = self.lives.saturating_sub(1);
        self.combo = 0;
        if self.lives == 0 {
            self.screen = Screen::Lost;
        } else {
            self.launch();
        }
    }

    fn exit_is_unlocked(&self) -> bool {
        let Some(level) = &self.level else {
            return self.enemies.iter().all(|enemy| !enemy.alive);
        };
        let targets_remaining = self.enemies.iter().any(|enemy| enemy.alive)
            || self.crates.iter().any(|target| target.alive);
        (!level.requires_all_targets || !targets_remaining)
            && (!level.requires_switch || self.switch_active)
    }

    fn update(&mut self, dt: f32) {
        self.time += dt;
        self.teleport_cooldown = (self.teleport_cooldown - dt).max(0.0);
        if self.screen != Screen::Playing {
            return;
        }

        let width = screen_width();
        let height = screen_height();
        let (_, pointer_y) = mouse_position();
        if is_mouse_button_down(MouseButton::Left) || is_mouse_button_down(MouseButton::Right) {
            self.shield_y = pointer_y.clamp(64.0, height - 64.0);
        }
        if is_key_down(KeyCode::Up) || is_key_down(KeyCode::W) {
            self.shield_y -= 520.0 * dt;
        }
        if is_key_down(KeyCode::Down) || is_key_down(KeyCode::S) {
            self.shield_y += 520.0 * dt;
        }
        self.shield_y = self.shield_y.clamp(64.0, height - 64.0);

        self.trail.push(self.blade);
        if self.trail.len() > 14 {
            self.trail.remove(0);
        }
        self.blade += self.velocity * dt;

        if self.blade.y < 34.0 || self.blade.y > height - 34.0 {
            self.velocity.y = -self.velocity.y;
            self.blade.y = self.blade.y.clamp(34.0, height - 34.0);
            self.spend_bounce();
        }
        if self.blade.x > width - 28.0 {
            self.velocity.x = -self.velocity.x.abs();
            self.blade.x = width - 29.0;
            self.spend_bounce();
        }

        if self.velocity.x < 0.0 && self.blade.x < 86.0 {
            if (self.blade.y - self.shield_y).abs() < 67.0 {
                self.velocity.x = self.velocity.x.abs() * 1.035;
                self.velocity.y += (self.blade.y - self.shield_y) * 2.0;
                self.combo += 1;
                self.score += 25 + self.combo * 3;
                self.blade.x = 88.0;
                self.spend_bounce();
            } else if self.blade.x < 20.0 {
                self.lose_life();
                return;
            }
        }

        let mut enemy_hit = false;
        for enemy in self.enemies.iter_mut().filter(|enemy| enemy.alive) {
            let target = enemy.p + vec2(0.0, (self.time * 1.2 + enemy.phase).sin() * 3.0);
            if self.blade.distance(target) < 32.0 {
                enemy.hp = enemy.hp.saturating_sub(1);
                if enemy.hp == 0 {
                    enemy.alive = false;
                    self.kills += 1;
                    self.score += 100 + self.combo * 5;
                    self.best_score = self.best_score.max(self.score);
                }
                self.combo += 1;
                self.velocity.x = -self.velocity.x;
                self.velocity.y += (self.blade.y - target.y) * 1.4;
                self.blade.x += self.velocity.x.signum() * 8.0;
                enemy_hit = true;
                break;
            }
        }
        if enemy_hit {
            self.spend_bounce();
        }

        let mut crate_hit = false;
        for target in self.crates.iter_mut().filter(|target| target.alive) {
            if self.blade.distance(target.p) < 30.0 {
                target.alive = false;
                self.score += 75 + self.combo * 4;
                self.combo += 1;
                self.velocity.x = -self.velocity.x;
                crate_hit = true;
                break;
            }
        }
        if crate_hit {
            self.spend_bounce();
        }

        if !self.switch_active && self.blade.distance(self.switch) < 30.0 {
            self.switch_active = true;
            self.score += 50;
        }

        // Moving hazards oscillate around their authored campaign coordinates.
        for hazard in self.hazards.iter_mut().filter(|h| h.kind == "moving_hazard" && h.active) {
            hazard.p.y += (self.time * 1.4 + hazard.phase).cos() * 18.0 * dt;
        }

        // Power-ups are collected once and reward an extra ricochet.
        for hazard in self.hazards.iter_mut().filter(|h| h.kind == "power_up" && h.active) {
            if self.blade.distance(hazard.p) < 30.0 {
                hazard.active = false;
                self.bounces_left += 2;
                self.score += 150;
                self.combo += 1;
            }
        }

        // Teleporters are paired in campaign order. A short lockout prevents
        // immediate bounce-back when the destination overlaps the entry radius.
        if self.teleport_cooldown <= 0.0 {
            if let Some(entry) = self.hazards.iter().position(|h| h.kind == "teleporter" && h.active && self.blade.distance(h.p) < 30.0) {
                let exits: Vec<usize> = self.hazards.iter().enumerate()
                    .filter(|(_, h)| h.kind == "teleporter" && h.active)
                    .map(|(index, _)| index).collect();
                if exits.len() > 1 {
                    let next = exits.iter().position(|index| *index == entry).map(|i| (i + 1) % exits.len()).unwrap_or(0);
                    self.blade = self.hazards[exits[next]].p;
                    self.velocity = vec2(-self.velocity.x, self.velocity.y);
                    self.teleport_cooldown = 0.8;
                    self.trail.clear();
                }
            }
        }

        let hazard_hit = self.hazards.iter().any(|hazard| {
            if !hazard.active || hazard.kind == "teleporter" || hazard.kind == "power_up" {
                return false;
            }
            let half = hazard.size * 0.5 + vec2(12.0, 12.0);
            (self.blade.x - hazard.p.x).abs() < half.x
                && (self.blade.y - hazard.p.y).abs() < half.y
        });
        if hazard_hit {
            self.lose_life();
            return;
        }

        if self.exit_is_unlocked() && self.blade.distance(self.exit) < 34.0 {
            self.screen = Screen::Won;
        }
        if self.bounces_left < 0 {
            self.screen = Screen::Lost;
        }
    }

    fn draw(&self, background: &Texture2D, art: &Art, ui_state: &UiState) {
        let width = screen_width();
        let height = screen_height();
        clear_background(BG);
        draw_texture_ex(background, 0.0, 0.0, WHITE, DrawTextureParams { dest_size: Some(vec2(width, height)), ..Default::default() });

        for x in 0..(width / 54.0) as i32 + 1 {
            draw_line(x as f32 * 54.0, 0.0, x as f32 * 54.0, height, 1.0, Color::new(0.12, 0.30, 0.42, 0.15));
        }
        for y in 0..(height / 54.0) as i32 + 1 {
            draw_line(0.0, y as f32 * 54.0, width, y as f32 * 54.0, 1.0, Color::new(0.12, 0.30, 0.42, 0.15));
        }
        draw_texture_ex(
            &art.arena_overlay,
            0.0,
            0.0,
            WHITE,
            DrawTextureParams { dest_size: Some(vec2(width, height)), ..Default::default() },
        );
        draw_circle(width * 0.78, height * 0.25, 180.0, Color::new(0.0, 0.55, 0.8, 0.10 + (self.time * 0.8).sin().abs() * 0.08));

        match self.screen {
            Screen::Menu => {
                ui::draw_main_menu(ui_state, self.stage, self.best_score);
            }
            _ => {
                draw_line(66.0, 34.0, 66.0, height - 34.0, 5.0, Color::new(0.10, 0.46, 0.62, 0.32));
                draw_line(70.0, 34.0, 70.0, height - 34.0, 1.0, Color::new(0.35, 0.88, 1.0, 0.45));
                draw_ellipse(68.0, self.shield_y + 42.0, 28.0, 8.0, 0.0, Color::new(0.0, 0.0, 0.0, 0.34));
                draw_circle(68.0, self.shield_y, 44.0, Color::new(0.08, 0.72, 1.0, 0.08));
                draw_sprite(&art.shield, vec2(68.0, self.shield_y), vec2(58.0, 132.0), 0.0);

                for hazard in &self.hazards {
                    if !hazard.active { continue; }
                    if hazard.kind == "teleporter" {
                        draw_circle(hazard.p.x, hazard.p.y, 40.0, Color::new(0.55, 0.18, 1.0, 0.09));
                        draw_ellipse(hazard.p.x, hazard.p.y + 25.0, 28.0, 7.0, 0.0, Color::new(0.0, 0.0, 0.0, 0.35));
                        draw_sprite(&art.portal, hazard.p, vec2(66.0, 66.0), self.time * 0.55);
                    } else if hazard.kind == "power_up" {
                        draw_circle(hazard.p.x, hazard.p.y, 32.0, Color::new(1.0, 0.68, 0.16, 0.10));
                        draw_sprite(&art.core, hazard.p, vec2(48.0, 48.0), self.time * 0.8);
                    } else {
                        let color = if hazard.kind == "spikes" || hazard.kind == "laser" { RED } else { PINK };
                        draw_rectangle(hazard.p.x - hazard.size.x * 0.5, hazard.p.y - hazard.size.y * 0.5, hazard.size.x, hazard.size.y.max(5.0), Color::new(color.r, color.g, color.b, 0.45));
                    }
                }
                for target in self.crates.iter().filter(|target| target.alive) {
                    draw_ellipse(target.p.x + 3.0, target.p.y + 20.0, 22.0, 7.0, 0.0, Color::new(0.0, 0.0, 0.0, 0.34));
                    draw_sprite(&art.crate_box, target.p, vec2(46.0, 46.0), 0.0);
                }

                draw_circle(self.exit.x, self.exit.y, 30.0, Color::new(0.1, 0.9, 1.0, 0.12));
                draw_circle_lines(self.exit.x, self.exit.y, 22.0, 3.0, if self.exit_is_unlocked() { CYAN } else { GRAY });
                draw_circle(self.switch.x, self.switch.y, 22.0, if self.switch_active { GOLD } else { PINK });

                for (index, point) in self.trail.iter().enumerate() {
                    let alpha = (index as f32 + 1.0) / self.trail.len().max(1) as f32 * 0.28;
                    draw_circle(point.x, point.y, 5.0 + index as f32 * 0.45, Color::new(0.2, 0.85, 1.0, alpha));
                }
                draw_circle(self.blade.x, self.blade.y, 34.0, Color::new(0.05, 0.78, 1.0, 0.10));
                draw_ellipse(self.blade.x + 4.0, self.blade.y + 18.0, 18.0, 5.0, 0.0, Color::new(0.0, 0.0, 0.0, 0.36));
                draw_sprite(&art.blade, self.blade, vec2(56.0, 56.0), self.time * 9.0);

                for enemy in self.enemies.iter().filter(|enemy| enemy.alive) {
                    let y = enemy.p.y + (self.time * 1.2 + enemy.phase).sin() * 3.0;
                    let color = if enemy.hp > 1 { PINK } else { GOLD };
                    draw_circle(enemy.p.x, y, 34.0, Color::new(color.r, color.g, color.b, 0.08));
                    draw_ellipse(enemy.p.x + 3.0, y + 23.0, 23.0, 7.0, 0.0, Color::new(0.0, 0.0, 0.0, 0.34));
                    draw_sprite(&art.drone, vec2(enemy.p.x, y), vec2(58.0, 58.0), (self.time * 0.35 + enemy.phase * 0.08).sin() * 0.08);
                    if enemy.hp > 1 {
                        draw_circle_lines(enemy.p.x, y, 29.0, 2.0, color);
                    }
                }

                ui::draw_hud(self.stage, self.score, self.lives, width);
                draw_text(&format!("BOUNCES {}", self.bounces_left), 28.0, height - 48.0, 18.0, GOLD);
                draw_text(&format!("COMBO x{}", self.combo), 28.0, height - 24.0, 19.0, GOLD);

                // Pause, victory and defeat are rendered by the shared reference UI layer.
            }
        }
    }
}

fn center(text: &str, y: f32, size: f32, color: Color) {
    let width = measure_text(text, None, size as u16, 1.0).width;
    draw_text(text, screen_width() * 0.5 - width * 0.5, y, size, color);
}

fn button(text: &str, y: f32) {
    let x = screen_width() * 0.5 - 140.0;
    draw_rectangle(x, y - 34.0, 280.0, 68.0, Color::new(0.04, 0.25, 0.34, 0.95));
    draw_rectangle_lines(x, y - 34.0, 280.0, 68.0, 2.0, CYAN);
    center(text, y + 9.0, 26.0, WHITE);
}

fn conf() -> Conf {
    Conf {
        window_title: "Bounce Blade: Reforged".into(),
        window_width: 1280,
        window_height: 720,
        high_dpi: true,
        sample_count: 4,
        ..Default::default()
    }
}

#[macroquad::main(conf)]
async fn main() {
    diagnostics::install_panic_hook();
    diagnostics::log("application entry reached; initializing game state");
    let art = load_art();
    diagnostics::log("SVG art textures loaded");
    let mut game = Game::new();
    diagnostics::log(&format!("campaign loaded: {} levels", game.campaign.len()));
    let sounds = audio::SoundBank::load().await;
    diagnostics::log("audio initialization completed");
    let decoded_background = image::load_from_memory(include_bytes!("../assets/art/arena_background.jpg"))
        .expect("failed to decode bundled arena background")
        .to_rgba8();
    let (background_width, background_height) = decoded_background.dimensions();
    let background = Texture2D::from_rgba8(
        background_width as u16,
        background_height as u16,
        decoded_background.as_raw(),
    );
    background.set_filter(FilterMode::Linear);
    diagnostics::log(&format!("background texture initialized ({}x{})", background.width(), background.height()));
    let mut ui_state = UiState::default();
    let mut last_heartbeat = std::time::Instant::now();
    diagnostics::log("entering main event loop");

    loop {
        if last_heartbeat.elapsed() >= std::time::Duration::from_secs(5) {
            diagnostics::log(&format!(
                "heartbeat: screen={:?}, level={}, fps={}, size={}x{}",
                match game.screen {
                    Screen::Menu => "menu",
                    Screen::Playing => "playing",
                    Screen::Paused => "paused",
                    Screen::Lost => "lost",
                    Screen::Won => "won",
                    Screen::CampaignComplete => "campaign_complete",
                },
                game.stage,
                get_fps(),
                screen_width() as u32,
                screen_height() as u32
            ));
            last_heartbeat = std::time::Instant::now();
        }
        let dt = get_frame_time().min(0.033);
        if game.screen == Screen::Menu {
            if is_key_pressed(KeyCode::Escape) { ui::request_exit(&mut ui_state); }
            if is_mouse_button_pressed(MouseButton::Left) {
                let (x, y) = mouse_position();
                match ui::click(&mut ui_state, vec2(x, y), game.stage) {
                    UiAction::Play(stage) => { game.stage = stage; game.start(); sounds.play_launch(); }
                    UiAction::Exit => break,
                    _ => {}
                }
            }
            if ui_state.modal == Modal::None && (is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::Space)) {
                game.start();
                sounds.play_launch();
            }
        } else if game.screen == Screen::Playing {
            if is_key_pressed(KeyCode::Escape) || is_key_pressed(KeyCode::P) {
                game.screen = Screen::Paused;
                ui::request_pause(&mut ui_state);
            }
            if is_mouse_button_pressed(MouseButton::Left) {
                let (x, y) = mouse_position();
                if x >= screen_width() - 82.0 && y <= 82.0 {
                    game.screen = Screen::Paused;
                    ui::request_pause(&mut ui_state);
                }
            }
            let previous_score = game.score;
            let previous_screen = game.screen;
            game.update(dt);
            if game.score > previous_score {
                if game.score - previous_score >= 75 { sounds.play_target_hit(); }
                else { sounds.play_ricochet(); }
            }
            if previous_screen == Screen::Playing && game.screen == Screen::Won {
                sounds.play_sector_clear();
                ui::request_victory(&mut ui_state);
            }
            if previous_screen == Screen::Playing && game.screen == Screen::Lost {
                ui::request_defeat(&mut ui_state);
            }
        } else if game.screen == Screen::Paused {
            if is_key_pressed(KeyCode::Escape) || is_key_pressed(KeyCode::P) {
                game.screen = Screen::Playing;
                ui_state.modal = Modal::None;
            }
            if is_mouse_button_pressed(MouseButton::Left) {
                let (x, y) = mouse_position();
                match ui::click(&mut ui_state, vec2(x, y), game.stage) {
                    UiAction::Resume => game.screen = Screen::Playing,
                    UiAction::Restart => { game.start(); sounds.play_launch(); },
                    UiAction::Quit => { game.screen = Screen::Menu; ui_state.modal = Modal::None; },
                    _ => {}
                }
            }
        } else if game.screen == Screen::Lost || game.screen == Screen::Won {
            if is_key_pressed(KeyCode::Enter) {
                if game.screen == Screen::Won { game.stage += 1; }
                game.start();
                ui_state.modal = Modal::None;
                sounds.play_launch();
            }
            if is_mouse_button_pressed(MouseButton::Left) {
                let (x, y) = mouse_position();
                match ui::click(&mut ui_state, vec2(x, y), game.stage) {
                    UiAction::Restart => { game.start(); sounds.play_launch(); },
                    UiAction::Next => { game.stage += 1; game.start(); sounds.play_launch(); },
                    UiAction::Quit => { game.screen = Screen::Menu; ui_state.modal = Modal::None; },
                    _ => {}
                }
            }
        } else if game.screen == Screen::CampaignComplete {
            if is_mouse_button_pressed(MouseButton::Left) || is_key_pressed(KeyCode::Enter) {
                game.stage = 1;
                game.score = 0;
                game.screen = Screen::Menu;
                ui_state.modal = Modal::None;
            }
        }

        if ui_state.notice > 0.0 { ui_state.notice = (ui_state.notice - dt).max(0.0); }
        game.draw(&background, &art, &ui_state);
        if game.screen != Screen::Menu && ui_state.modal != Modal::None {
            ui::draw_modal(ui_state.modal, game.stage, game.score, game.kills, game.best_score, game.time, &ui_state);
        }
        next_frame().await;
    }
}
