#![allow(dead_code)]

mod audio;
mod diagnostics;
mod ui;
mod visual_style;

use audio::SoundBank;
use macroquad::prelude::*;
use ui::{Action as UiAction, Modal, UiState};
use visual_style::{BG, CYAN, GOLD};

#[derive(Clone, Copy)]
struct Enemy {
    p: Vec2,
    velocity: Vec2,
    radius: f32,
    hp: u8,
    max_hp: u8,
    alive: bool,
    hit_flash: f32,
}

#[derive(Clone, Copy)]
struct Particle {
    p: Vec2,
    velocity: Vec2,
    life: f32,
    max_life: f32,
    radius: f32,
    color: Color,
}

struct Blade {
    p: Vec2,
    velocity: Vec2,
    radius: f32,
    angle: f32,
    held: bool,
    active: bool,
    launch_timer: f32,
    trail: Vec<Vec2>,
}

struct Art {
    blade: Texture2D,
    drone: Texture2D,
    shield: Texture2D,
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

#[derive(Clone, Copy, PartialEq, Eq)]
enum Screen {
    Menu,
    Playing,
    Paused,
    Lost,
    Won,
}

struct Game {
    screen: Screen,
    stage: u32,
    score: u32,
    best_score: u32,
    lives: u8,
    kills: u32,
    total_enemies: u32,
    time_elapsed: f32,
    blade: Blade,
    shield_x: f32,
    shield_y: f32,
    shield_height: f32,
    pointer_y: f32,
    enemies: Vec<Enemy>,
    particles: Vec<Particle>,
}

impl Game {
    fn new() -> Self {
        Self {
            screen: Screen::Menu,
            stage: 1,
            score: 0,
            best_score: 0,
            lives: 3,
            kills: 0,
            total_enemies: 0,
            time_elapsed: 0.0,
            blade: Blade {
                p: vec2(80.0, 360.0),
                velocity: Vec2::ZERO,
                radius: 14.0,
                angle: 0.0,
                held: true,
                active: false,
                launch_timer: 1.0,
                trail: Vec::new(),
            },
            shield_x: 40.0,
            shield_y: 360.0,
            shield_height: 120.0,
            pointer_y: 360.0,
            enemies: Vec::new(),
            particles: Vec::new(),
        }
    }

    fn start(&mut self, stage: u32) {
        self.stage = stage.max(1);
        self.screen = Screen::Playing;
        self.score = 0;
        self.lives = 3;
        self.kills = 0;
        self.time_elapsed = 0.0;
        self.particles.clear();
        self.enemies.clear();

        let width = screen_width();
        let height = screen_height();
        self.shield_y = height * 0.5;
        self.pointer_y = self.shield_y;

        let count = enemies_for_stage(self.stage);
        let hp = enemy_hp_for_stage(self.stage);
        for _ in 0..count {
            self.enemies.push(Enemy {
                p: vec2(
                    rand::gen_range(width * 0.40, width * 0.90),
                    rand::gen_range(100.0_f32.min(height * 0.25), (height - 100.0).max(height * 0.75)),
                ),
                velocity: vec2(rand::gen_range(-50.0, 50.0), rand::gen_range(-50.0, 50.0)),
                radius: 22.0,
                hp,
                max_hp: hp,
                alive: true,
                hit_flash: 0.0,
            });
        }
        self.total_enemies = self.enemies.len() as u32;
        self.hold_blade(1.0);
    }

    fn hold_blade(&mut self, delay: f32) {
        self.blade.p = vec2(80.0, self.shield_y);
        self.blade.velocity = Vec2::ZERO;
        self.blade.held = true;
        self.blade.active = false;
        self.blade.launch_timer = delay;
        self.blade.trail.clear();
    }

    fn launch_blade(&mut self) {
        let alive: Vec<usize> = self.enemies.iter().enumerate()
            .filter(|(_, enemy)| enemy.alive)
            .map(|(index, _)| index)
            .collect();
        if alive.is_empty() {
            self.screen = Screen::Won;
            return;
        }
        let target_index = alive[rand::gen_range(0, alive.len())];
        let target = self.enemies[target_index].p;
        let direction = (target - self.blade.p).normalize_or_zero();
        self.blade.velocity = direction * 800.0;
        self.blade.held = false;
        self.blade.active = true;
    }

    fn burst(&mut self, position: Vec2, color: Color) {
        for _ in 0..10 {
            let angle = rand::gen_range(0.0, std::f32::consts::TAU);
            let speed = rand::gen_range(100.0, 300.0);
            let lifetime = rand::gen_range(0.5, 1.0);
            self.particles.push(Particle {
                p: position,
                velocity: vec2(angle.cos(), angle.sin()) * speed,
                life: lifetime,
                max_life: lifetime,
                radius: rand::gen_range(2.0, 5.0),
                color,
            });
        }
    }

    fn lose_life(&mut self) {
        self.lives = self.lives.saturating_sub(1);
        if self.lives == 0 {
            self.screen = Screen::Lost;
        } else {
            self.hold_blade(1.2);
        }
    }

    fn update(&mut self, dt: f32) -> GameEvent {
        if self.screen != Screen::Playing {
            return GameEvent::None;
        }

        self.time_elapsed += dt;
        let width = screen_width();
        let height = screen_height();
        let (_, pointer_y) = mouse_position();
        self.pointer_y = pointer_y;
        self.shield_y += (self.pointer_y - self.shield_y) * (dt * 15.0).min(1.0);
        self.shield_y = self.shield_y.clamp(self.shield_height * 0.5, height - self.shield_height * 0.5);

        for particle in &mut self.particles {
            particle.p += particle.velocity * dt;
            particle.life -= dt;
        }
        self.particles.retain(|particle| particle.life > 0.0);

        for enemy in self.enemies.iter_mut().filter(|enemy| enemy.alive) {
            enemy.hit_flash = (enemy.hit_flash - dt * 3.0).max(0.0);
            enemy.p += enemy.velocity * dt;
            if enemy.p.x < width * 0.30 || enemy.p.x > width - 40.0 {
                enemy.velocity.x = -enemy.velocity.x;
            }
            if enemy.p.y < 60.0 || enemy.p.y > height - 60.0 {
                enemy.velocity.y = -enemy.velocity.y;
            }
        }

        if self.blade.held {
            self.blade.launch_timer -= dt;
            self.blade.p = vec2(80.0, self.shield_y);
            self.blade.angle += dt * 5.0;
            if self.blade.launch_timer <= 0.0 {
                self.launch_blade();
                return GameEvent::Launch;
            }
            return GameEvent::None;
        }

        self.blade.p += self.blade.velocity * dt;
        self.blade.angle += dt * 20.0;
        self.blade.trail.push(self.blade.p);
        if self.blade.trail.len() > 20 {
            self.blade.trail.remove(0);
        }

        if self.blade.p.y < self.blade.radius {
            self.blade.p.y = self.blade.radius;
            self.blade.velocity.y = -self.blade.velocity.y;
        }
        if self.blade.p.y > height - self.blade.radius {
            self.blade.p.y = height - self.blade.radius;
            self.blade.velocity.y = -self.blade.velocity.y;
        }
        if self.blade.p.x > width - self.blade.radius {
            self.blade.p.x = width - self.blade.radius;
            self.blade.velocity.x = -self.blade.velocity.x;
        }

        let mut event = GameEvent::None;
        let mut burst_events: Vec<(Vec2, Color)> = Vec::new();
        for enemy in self.enemies.iter_mut().filter(|enemy| enemy.alive) {
            let delta = self.blade.p - enemy.p;
            let collision_distance = self.blade.radius + enemy.radius;
            if delta.length_squared() < collision_distance * collision_distance {
                let normal = delta.normalize_or_zero();
                self.blade.p = enemy.p + normal * collision_distance;
                self.blade.velocity.x *= -1.05;
                enemy.hp = enemy.hp.saturating_sub(1);
                enemy.hit_flash = 1.0;
                burst_events.push((enemy.p, CYAN));
                if enemy.hp == 0 {
                    enemy.alive = false;
                    self.kills += 1;
                    self.score += 100;
                    self.best_score = self.best_score.max(self.score);
                    burst_events.push((enemy.p, GOLD));
                }
                event = GameEvent::Hit;
                break;
            }
        }
        for (position, color) in burst_events {
            self.burst(position, color);
        }
        if self.kills >= self.total_enemies {
            self.screen = Screen::Won;
            return GameEvent::Win;
        }

        if self.blade.p.x - self.blade.radius < self.shield_x + 20.0 && self.blade.velocity.x < 0.0 {
            if (self.blade.p.y - self.shield_y).abs() < self.shield_height * 0.5 + self.blade.radius {
                self.blade.held = true;
                self.blade.active = false;
                self.blade.launch_timer = 0.6;
                self.blade.trail.clear();
                self.score += 50;
                self.best_score = self.best_score.max(self.score);
                self.burst(vec2(self.shield_x + 20.0, self.shield_y), Color::new(0.1, 1.0, 0.45, 1.0));
                return GameEvent::Catch;
            } else if self.blade.p.x < -50.0 {
                self.lose_life();
                return if self.screen == Screen::Lost { GameEvent::Lose } else { GameEvent::Miss };
            }
        }

        event
    }

    fn draw(&self, background: &Texture2D, art: &Art, ui_state: &UiState) {
        let width = screen_width();
        let height = screen_height();
        clear_background(BG);
        if self.screen == Screen::Menu {
            ui::draw_main_menu(ui_state, self.stage, self.best_score);
            return;
        }
        draw_texture_ex(
            background,
            0.0,
            0.0,
            WHITE,
            DrawTextureParams { dest_size: Some(vec2(width, height)), ..Default::default() },
        );
        for x in 0..(width / 50.0) as i32 + 1 {
            draw_line(x as f32 * 50.0, 0.0, x as f32 * 50.0, height, 1.0, Color::new(0.0, 0.94, 1.0, 0.045));
        }
        for y in 0..(height / 50.0) as i32 + 1 {
            draw_line(0.0, y as f32 * 50.0, width, y as f32 * 50.0, 1.0, Color::new(0.0, 0.94, 1.0, 0.045));
        }
        draw_texture_ex(
            &art.arena_overlay,
            0.0,
            0.0,
            WHITE,
            DrawTextureParams { dest_size: Some(vec2(width, height)), ..Default::default() },
        );

        draw_line(30.0, 0.0, 30.0, height, 4.0, Color::new(0.0, 0.75, 0.95, 0.35));
        draw_ellipse(self.shield_x + 3.0, self.shield_y + 65.0, 20.0, 7.0, 0.0, Color::new(0.0,0.0,0.0,0.4));
        draw_circle(self.shield_x, self.shield_y, 38.0, Color::new(0.0,0.75,1.0,0.08));
        draw_sprite(&art.shield, vec2(self.shield_x, self.shield_y), vec2(58.0, self.shield_height + 12.0), 0.0);

        for enemy in self.enemies.iter().filter(|enemy| enemy.alive) {
            let tint = if enemy.hit_flash > 0.0 { WHITE } else { WHITE };
            draw_circle(enemy.p.x, enemy.p.y, 34.0, Color::new(0.0,0.8,1.0,0.08));
            draw_ellipse(enemy.p.x + 3.0, enemy.p.y + 24.0, 22.0, 7.0, 0.0, Color::new(0.0,0.0,0.0,0.36));
            draw_sprite(&art.drone, enemy.p, vec2(58.0,58.0), 0.0);
            if enemy.max_hp > 1 {
                draw_circle_lines(enemy.p.x, enemy.p.y, 30.0, 2.0, if enemy.hp < enemy.max_hp { GOLD } else { CYAN });
                let value = enemy.hp.to_string();
                let m = ui::measure_game_text(&value, 16.0);
                ui::draw_game_text(&value, enemy.p.x-m.width*0.5, enemy.p.y+5.0, 16.0, tint);
            }
        }

        for particle in &self.particles {
            let alpha = (particle.life / particle.max_life).clamp(0.0, 1.0);
            draw_circle(particle.p.x, particle.p.y, particle.radius * alpha, Color::new(particle.color.r,particle.color.g,particle.color.b,alpha));
        }
        for (index, point) in self.blade.trail.iter().enumerate() {
            let alpha = (index + 1) as f32 / self.blade.trail.len().max(1) as f32 * 0.45;
            draw_circle(point.x, point.y, 3.0 + index as f32 * 0.45, Color::new(0.0,0.9,1.0,alpha));
        }
        draw_circle(self.blade.p.x, self.blade.p.y, 34.0, Color::new(0.0,0.8,1.0,0.10));
        draw_ellipse(self.blade.p.x + 4.0, self.blade.p.y + 18.0, 18.0, 5.0, 0.0, Color::new(0.0,0.0,0.0,0.38));
        draw_sprite(&art.blade, self.blade.p, vec2(56.0,56.0), self.blade.angle);

        ui::draw_hud(self.stage, self.score, self.lives, width);
        ui::draw_game_text(&format!("KILLS {:02}/{}", self.kills, self.total_enemies), 28.0, height-28.0, 18.0, GOLD);
        if self.screen == Screen::Paused {
            ui::draw_modal(Modal::Pause,self.stage,self.score,self.kills,self.best_score,self.time_elapsed,ui_state);
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum GameEvent { None, Launch, Hit, Catch, Miss, Win, Lose }

fn enemies_for_stage(stage: u32) -> u32 { 5 + stage * 2 }
fn enemy_hp_for_stage(stage: u32) -> u8 { (1 + stage / 3).min(u8::MAX as u32) as u8 }

#[cfg(test)]
mod reference_rule_tests {
    use super::{enemy_hp_for_stage, enemies_for_stage};

    #[test]
    fn stage_enemy_count_matches_reference_formula() {
        assert_eq!(enemies_for_stage(1), 7);
        assert_eq!(enemies_for_stage(5), 15);
        assert_eq!(enemies_for_stage(10), 25);
    }

    #[test]
    fn enemy_health_increases_every_three_stages() {
        assert_eq!(enemy_hp_for_stage(1), 1);
        assert_eq!(enemy_hp_for_stage(3), 2);
        assert_eq!(enemy_hp_for_stage(6), 3);
        assert_eq!(enemy_hp_for_stage(9), 4);
    }
}

fn conf() -> Conf {
    Conf {
        window_title: "Bounce Blade // Sci-Fi Console".into(),
        window_width: 1280,
        window_height: 720,
        high_dpi: true,
        sample_count: 4,
        ..Default::default()
    }
}


fn load_arena_background() -> Texture2D {
    match image::load_from_memory(include_bytes!("../assets/art/arena_background.jpg")) {
        Ok(decoded) => {
            let decoded = decoded.to_rgba8();
            let (width, height) = decoded.dimensions();
            diagnostics::log(&format!("arena background decoded: {}x{}", width, height));
            Texture2D::from_rgba8(width as u16, height as u16, decoded.as_raw())
        }
        Err(error) => {
            // Keep the game playable if a platform JPEG decoder rejects the bundled image.
            // This procedural fallback follows the same dark navy/cyan arena art direction.
            diagnostics::log(&format!("arena JPEG decode failed; using generated arena backdrop: {}", error));
            let (width, height) = (512u16, 512u16);
            let mut pixels = vec![0u8; width as usize * height as usize * 4];
            for y in 0..height as usize {
                for x in 0..width as usize {
                    let i = (y * width as usize + x) * 4;
                    let vertical = y as f32 / height as f32;
                    let glow = ((x as f32 - 350.0).powi(2) + (y as f32 - 210.0).powi(2)).sqrt();
                    let cyan = (1.0 - glow / 520.0).clamp(0.0, 1.0) * 10.0;
                    pixels[i] = (2.0 + vertical * 2.0 + cyan * 0.12) as u8;
                    pixels[i + 1] = (10.0 + vertical * 5.0 + cyan * 0.65) as u8;
                    pixels[i + 2] = (19.0 + vertical * 8.0 + cyan) as u8;
                    pixels[i + 3] = 255;
                }
            }
            Texture2D::from_rgba8(width, height, &pixels)
        }
    }
}

#[macroquad::main(conf)]
async fn main() {
    diagnostics::install_panic_hook();
    diagnostics::log("application entry reached; initializing game state");
    let font = load_ttf_font_from_bytes(include_bytes!(concat!(env!("OUT_DIR"), "/Oxanium-VF.ttf")))
        .expect("failed to load bundled Oxanium font");
    ui::set_font(font);
    diagnostics::log("Oxanium game font loaded");
    let art = load_art();
    diagnostics::log("SVG art textures loaded");
    let mut sounds = SoundBank::load().await;
    let background = load_arena_background();
    background.set_filter(FilterMode::Linear);
    let mut game = Game::new();
    let mut ui_state = UiState::default();
    let mut last_heartbeat = std::time::Instant::now();
    diagnostics::log("entering main event loop");

    loop {
        let dt = get_frame_time().min(0.05);
        ui::update_result_animation(&mut ui_state, dt);
        sounds.configure(ui_state.sfx_enabled, ui_state.master_volume);
        if last_heartbeat.elapsed() >= std::time::Duration::from_secs(5) {
            diagnostics::log(&format!("heartbeat: screen={:?}, stage={}, fps={}", game.screen as u8, game.stage, get_fps()));
            last_heartbeat = std::time::Instant::now();
        }

        match game.screen {
            Screen::Menu => {
                if is_key_pressed(KeyCode::Escape) { ui::request_exit(&mut ui_state); }
                if is_mouse_button_pressed(MouseButton::Left) {
                    let (x,y)=mouse_position();
                    match ui::click(&mut ui_state,vec2(x,y),game.stage) {
                        UiAction::Play(stage) => { game.start(stage); sounds.play_launch(); }
                        UiAction::Exit => break,
                        _ => {}
                    }
                }
                if ui_state.modal == Modal::None && (is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::Space)) {
                    game.start(game.stage);
                    sounds.play_launch();
                }
            }
            Screen::Playing => {
                if is_key_pressed(KeyCode::Escape) || is_key_pressed(KeyCode::P) {
                    game.screen=Screen::Paused;
                    ui::request_pause(&mut ui_state);
                }
                if is_mouse_button_pressed(MouseButton::Left) {
                    let (x,y)=mouse_position();
                    if x>=screen_width()-82.0 && y<=82.0 {
                        game.screen=Screen::Paused;
                        ui::request_pause(&mut ui_state);
                    }
                }
                match game.update(dt) {
                    GameEvent::Launch => sounds.play_launch(),
                    GameEvent::Hit => sounds.play_target_hit(),
                    GameEvent::Catch => sounds.play_ricochet(),
                    GameEvent::Win => { sounds.play_sector_clear(); ui::request_victory(&mut ui_state); }
                    GameEvent::Lose => { sounds.play_target_hit(); ui::request_defeat(&mut ui_state); }
                    _ => {}
                }
            }
            Screen::Paused => {
                if is_key_pressed(KeyCode::Escape) || is_key_pressed(KeyCode::P) {
                    game.screen=Screen::Playing;
                    ui_state.modal=Modal::None;
                }
                if is_mouse_button_pressed(MouseButton::Left) {
                    let (x,y)=mouse_position();
                    match ui::click(&mut ui_state,vec2(x,y),game.stage) {
                        UiAction::Resume => game.screen=Screen::Playing,
                        UiAction::Restart => { game.start(game.stage); sounds.play_launch(); }
                        UiAction::Quit => { game.screen=Screen::Menu; ui_state.modal=Modal::None; }
                        _ => {}
                    }
                }
            }
            Screen::Won | Screen::Lost => {
                if is_key_pressed(KeyCode::Enter) && ui_state.result_elapsed >= 3.47 {
                    let next=game.screen==Screen::Won;
                    let stage=if next {game.stage+1} else {game.stage};
                    game.start(stage);
                    ui_state.modal=Modal::None;
                    sounds.play_launch();
                }
                if is_mouse_button_pressed(MouseButton::Left) {
                    let (x,y)=mouse_position();
                    match ui::click(&mut ui_state,vec2(x,y),game.stage) {
                        UiAction::Restart => { game.start(game.stage); sounds.play_launch(); }
                        UiAction::Next => { game.start(game.stage+1); sounds.play_launch(); }
                        UiAction::Quit => { game.screen=Screen::Menu; ui_state.modal=Modal::None; }
                        _ => {}
                    }
                }
            }
        }

        if ui_state.notice>0.0 { ui_state.notice=(ui_state.notice-dt).max(0.0); }
        game.draw(&background,&art,&ui_state);
        if game.screen==Screen::Menu && ui_state.modal!=Modal::None {
            ui::draw_modal(ui_state.modal,game.stage,game.score,game.kills,game.best_score,game.time_elapsed,&ui_state);
        } else if game.screen==Screen::Won {
            ui::draw_modal(Modal::Victory,game.stage,game.score,game.kills,game.best_score,game.time_elapsed,&ui_state);
        } else if game.screen==Screen::Lost {
            ui::draw_modal(Modal::Defeat,game.stage,game.score,game.kills,game.best_score,game.time_elapsed,&ui_state);
        }
        next_frame().await;
    }
}
