use macroquad::prelude::*;
use std::cell::RefCell;

thread_local! {
    static GAME_FONT: RefCell<Option<Font>> = const { RefCell::new(None) };
}

pub fn set_font(font: Font) {
    GAME_FONT.with(|slot| *slot.borrow_mut() = Some(font));
}

pub fn measure_game_text(value: &str, size: f32) -> TextDimensions {
    GAME_FONT.with(|slot| {
        let font = slot.borrow();
        measure_text(value, font.as_ref(), size.round().max(1.0) as u16, 1.0)
    })
}

pub fn draw_game_text(value: &str, x: f32, y: f32, size: f32, color: Color) {
    GAME_FONT.with(|slot| {
        let font = slot.borrow();
        if let Some(font) = font.as_ref() {
            draw_text_ex(value, x, y, TextParams {
                font: Some(font),
                font_size: size.round().max(1.0) as u16,
                font_scale: 1.0,
                font_scale_aspect: 1.0,
                color,
                ..Default::default()
            });
        } else {
            draw_text(value, x, y, size, color);
        }
    });
}
use crate::visual_style::{BG, CYAN, GOLD, PINK, RED};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Modal {
    None,
    StageSelect,
    Settings,
    ConfirmExit,
    Shop,
    Challenge,
    Pause,
    Victory,
    Defeat,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    None,
    Play(u32),
    Resume,
    Restart,
    Quit,
    Next,
    Exit,
}

pub struct UiState {
    pub modal: Modal,
    pub sfx_enabled: bool,
    pub master_volume: f32,
    pub notice: f32,
    pub result_elapsed: f32,
}

impl Default for UiState {
    fn default() -> Self {
        Self {
            modal: Modal::None,
            sfx_enabled: true,
            master_volume: 0.75,
            notice: 0.0,
            result_elapsed: 0.0,
        }
    }
}

fn panel(x: f32, y: f32, w: f32, h: f32, accent: Color) {
    let fill=Color::new(0.015,0.045,0.085,0.91);
    let edge=Color::new(accent.r,accent.g,accent.b,0.72);
    let cut=12.0;
    draw_rectangle(x,y,w,h,fill);
    draw_triangle(vec2(x,y),vec2(x+cut,y),vec2(x,y+cut),BG);
    draw_triangle(vec2(x+w,y),vec2(x+w-cut,y),vec2(x+w,y+cut),BG);
    draw_triangle(vec2(x,y+h),vec2(x+cut,y+h),vec2(x,y+h-cut),BG);
    draw_triangle(vec2(x+w,y+h),vec2(x+w-cut,y+h),vec2(x+w,y+h-cut),BG);
    draw_line(x+cut,y,x+w-cut,y,1.5,edge);
    draw_line(x+w-cut,y,x+w,y+cut,1.5,edge);
    draw_line(x+w,y+cut,x+w,y+h-cut,1.5,edge);
    draw_line(x+w,y+h-cut,x+w-cut,y+h,1.5,edge);
    draw_line(x+w-cut,y+h,x+cut,y+h,1.5,edge);
    draw_line(x+cut,y+h,x,y+h-cut,1.5,edge);
    draw_line(x,y+h-cut,x,y+cut,1.5,edge);
    draw_line(x,y+cut,x+cut,y,1.5,edge);
    draw_rectangle(x+12.0,y+9.0,w-24.0,2.0,Color::new(accent.r,accent.g,accent.b,0.55));
}

fn text_center(label: &str, rect: Rect, size: f32, color: Color) {
    let m = measure_game_text(label, size);
    draw_game_text(label, rect.x + (rect.w - m.width) * 0.5, rect.y + (rect.h + m.height) * 0.5 - 3.0, size, color);
}

fn button(label: &str, rect: Rect, accent: Color, primary: bool) {
    let fill = if primary { Color::new(0.02, 0.28, 0.37, 0.96) } else { Color::new(0.02, 0.10, 0.16, 0.96) };
    let cut=8.0;
    draw_rectangle(rect.x,rect.y,rect.w,rect.h,fill);
    draw_triangle(vec2(rect.x,rect.y),vec2(rect.x+cut,rect.y),vec2(rect.x,rect.y+cut),BG);
    draw_triangle(vec2(rect.x+rect.w,rect.y+rect.h),vec2(rect.x+rect.w-cut,rect.y+rect.h),vec2(rect.x+rect.w,rect.y+rect.h-cut),BG);
    draw_line(rect.x+cut,rect.y,rect.x+rect.w,rect.y,if primary {2.5}else{1.4},accent);
    draw_line(rect.x+rect.w,rect.y,rect.x+rect.w,rect.y+rect.h-cut,if primary {2.5}else{1.4},accent);
    draw_line(rect.x+rect.w,rect.y+rect.h-cut,rect.x+rect.w-cut,rect.y+rect.h,if primary {2.5}else{1.4},accent);
    draw_line(rect.x+rect.w-cut,rect.y+rect.h,rect.x,rect.y+rect.h,if primary {2.5}else{1.4},accent);
    draw_line(rect.x,rect.y+rect.h,rect.x,rect.y+cut,if primary {2.5}else{1.4},accent);
    draw_line(rect.x,rect.y+cut,rect.x+cut,rect.y,if primary {2.5}else{1.4},accent);
    draw_rectangle(rect.x+5.0,rect.y+5.0,3.0,rect.h-10.0,accent);
    text_center(label,rect,19.0,if primary {WHITE}else{accent});
}

fn label(value: &str, x: f32, y: f32, size: f32, color: Color) {
    draw_game_text(value, x, y, size, color);
}

fn avatar(x: f32, y: f32) {
    draw_circle(x, y, 28.0, Color::new(0.02, 0.20, 0.28, 1.0));
    draw_circle_lines(x, y, 28.0, 2.0, CYAN);
    draw_circle(x, y - 8.0, 8.0, Color::new(0.45, 0.83, 0.90, 1.0));
    draw_ellipse(x, y + 13.0, 15.0, 10.0, 0.0, Color::new(0.45, 0.83, 0.90, 1.0));
}

fn lightning(x: f32, y: f32, s: f32, color: Color) {
    draw_triangle(vec2(x+8.0*s,y),vec2(x+18.0*s,y),vec2(x+7.0*s,y+13.0*s),color);
    draw_triangle(vec2(x+7.0*s,y+13.0*s),vec2(x+17.0*s,y+13.0*s),vec2(x+2.0*s,y+27.0*s),color);
}
fn diamond(x: f32, y: f32, s: f32, color: Color) {
    let top=vec2(x+8.0*s,y); let right=vec2(x+16.0*s,y+9.0*s);
    let bottom=vec2(x+8.0*s,y+18.0*s); let left=vec2(x,y+9.0*s);
    draw_triangle(top,right,bottom,color); draw_triangle(top,bottom,left,color);
}
fn cart(x: f32, y: f32, s: f32, color: Color) {
    draw_line(x,y,x+5.0*s,y,2.0*s,color);
    draw_line(x+5.0*s,y,x+9.0*s,y+16.0*s,2.0*s,color);
    draw_line(x+9.0*s,y+16.0*s,x+25.0*s,y+16.0*s,2.0*s,color);
    draw_line(x+9.0*s,y+16.0*s,x+7.0*s,y+6.0*s,2.0*s,color);
    draw_line(x+7.0*s,y+6.0*s,x+27.0*s,y+6.0*s,2.0*s,color);
    draw_circle(x+12.0*s,y+22.0*s,2.5*s,color);
    draw_circle(x+23.0*s,y+22.0*s,2.5*s,color);
}
fn heart(x: f32, y: f32, s: f32, color: Color) {
    draw_circle(x-4.0*s,y-2.0*s,5.0*s,color);
    draw_circle(x+4.0*s,y-2.0*s,5.0*s,color);
    draw_triangle(vec2(x-9.0*s,y),vec2(x+9.0*s,y),vec2(x,y+12.0*s),color);
}

fn menu_transform() -> (f32, f32, f32) {
    let w = screen_width();
    let h = screen_height();
    // Match the reference's centered, max-width 1400px screen instead of
    // stretching a 1280px layout across ultrawide/high-resolution displays.
    let s = (h / 720.0).min(w.min(1400.0) / 1280.0);
    ((w - 1280.0 * s) * 0.5, (h - 720.0 * s) * 0.5, s)
}

fn menu_button(label: &str, rect: Rect, primary: bool) {
    let fill = if primary {
        CYAN
    } else {
        Color::new(0.025, 0.085, 0.14, 0.94)
    };
    let edge = if primary { CYAN } else { Color::new(0.0, 0.60, 0.70, 0.95) };
    draw_rectangle(rect.x, rect.y, rect.w, rect.h, fill);
    draw_rectangle_lines(rect.x, rect.y, rect.w, rect.h, 1.5, edge);
    let cut = if primary { 18.0 } else { 12.0 };
    draw_triangle(
        vec2(rect.x, rect.y),
        vec2(rect.x + cut, rect.y),
        vec2(rect.x, rect.y + cut),
        BG,
    );
    draw_triangle(
        vec2(rect.x + rect.w, rect.y + rect.h),
        vec2(rect.x + rect.w - cut, rect.y + rect.h),
        vec2(rect.x + rect.w, rect.y + rect.h - cut),
        BG,
    );
    text_center(
        label,
        rect,
        if primary { 25.0 } else { 20.0 },
        if primary { BG } else { WHITE },
    );
}

pub fn draw_main_menu(ui: &UiState, _stage: u32, _best_score: u32) {
    let w = screen_width();
    let h = screen_height();
    let (ox, oy, s) = menu_transform();
    let p = |x: f32, y: f32, rw: f32, rh: f32| {
        Rect::new(ox + x * s, oy + y * s, rw * s, rh * s)
    };
    let px = |x: f32| ox + x * s;
    let py = |y: f32| oy + y * s;

    // Reference background and restrained hexagonal overlay.
    draw_rectangle(0.0, 0.0, w, h, Color::new(0.008, 0.025, 0.045, 0.96));
    for x in 0..19 {
        for y in 0..12 {
            let xx = px(x as f32 * 76.0);
            let yy = py(y as f32 * 62.0);
            draw_circle_lines(xx, yy, 28.0 * s, 1.0 * s, Color::new(0.0, 0.75, 0.88, 0.055));
        }
    }

    // Top HUD: player identity on the left, resources and shop on the right.
    avatar(px(96.0), py(64.0));
    label("Xyra77", px(144.0), py(58.0), 25.0 * s, WHITE);
    label("COMMANDER", px(144.0), py(79.0), 13.0 * s, Color::new(0.42, 0.62, 0.72, 1.0));
    draw_rectangle(px(144.0), py(88.0), 200.0 * s, 6.0 * s, Color::new(0.05, 0.15, 0.21, 1.0));
    draw_rectangle(px(144.0), py(88.0), 150.0 * s, 6.0 * s, GOLD);

    lightning(px(790.0), py(42.0), s, CYAN);
    label("23", px(818.0), py(72.0), 23.0 * s, CYAN);
    diamond(px(916.0), py(47.0), s, GOLD);
    label("135", px(940.0), py(72.0), 23.0 * s, GOLD);
    label("+", px(1047.0), py(72.0), 29.0 * s, CYAN);

    let shop = p(1080.0, 40.0, 136.0, 48.0);
    draw_rectangle(shop.x, shop.y, shop.w, shop.h, Color::new(0.0, 0.94, 1.0, 0.045));
    draw_rectangle_lines(shop.x, shop.y, shop.w, shop.h, 1.5 * s, CYAN);
    cart(px(1092.0), py(51.0), 0.82 * s, CYAN);
    label("SHOP", px(1125.0), py(70.0), 17.0 * s, CYAN);

    // Left column: three separate panels with the same compact proportions
    // and vertical rhythm as .left-panels in the supplied HTML.
    let left_x = 64.0;
    let left_w = 380.0;
    panel(px(left_x), py(194.0), left_w * s, 120.0 * s, PINK);
    label("Dead Orbit", px(88.0), py(239.0), 27.0 * s, WHITE);
    label("▶  CHALLENGE", px(88.0), py(266.0), 14.0 * s, GOLD);
    label("08d 23h 15m", px(310.0), py(299.0), 13.0 * s, CYAN);

    panel(px(left_x), py(338.0), left_w * s, 160.0 * s, CYAN);
    label("TASKS", px(88.0), py(371.0), 14.0 * s, Color::new(0.42, 0.62, 0.72, 1.0));
    label("Achieve a 3-match win streak", px(88.0), py(405.0), 15.0 * s, WHITE);
    draw_rectangle(px(88.0), py(416.0), 332.0 * s, 4.0 * s, Color::new(0.04, 0.13, 0.19, 1.0));
    draw_rectangle(px(88.0), py(416.0), 219.0 * s, 4.0 * s, CYAN);
    label("Eliminate multiple targets with", px(88.0), py(451.0), 14.0 * s, WHITE);
    label("explosives (x10)", px(88.0), py(469.0), 14.0 * s, WHITE);
    draw_rectangle(px(88.0), py(479.0), 332.0 * s, 4.0 * s, Color::new(0.04, 0.13, 0.19, 1.0));
    draw_rectangle(px(88.0), py(479.0), 332.0 * s, 4.0 * s, GOLD);

    panel(px(left_x), py(522.0), left_w * s, 110.0 * s, GOLD);
    label("▶  SEASON 4", px(88.0), py(557.0), 15.0 * s, GOLD);
    label("New enemies. Unstable tech.", px(88.0), py(582.0), 17.0 * s, WHITE);
    label("Classified operations.", px(88.0), py(603.0), 17.0 * s, WHITE);
    label("Adapt or be erased.", px(88.0), py(624.0), 17.0 * s, WHITE);

    // Quiet central profile silhouette, as in the HTML flex middle section.
    let cx = px(640.0);
    let cy = py(408.0);
    draw_circle(cx, cy, 104.0 * s, Color::new(0.0, 0.55, 0.72, 0.035));
    draw_circle_lines(cx, cy, 104.0 * s, 1.5 * s, Color::new(0.0, 0.75, 0.88, 0.075));
    draw_circle(cx, cy - 24.0 * s, 29.0 * s, Color::new(0.40, 0.72, 0.82, 0.10));
    draw_ellipse(cx, cy + 48.0 * s, 57.0 * s, 38.0 * s, 0.0, Color::new(0.40, 0.72, 0.82, 0.08));

    // Right column: compact Apex panel followed by the original 260px action
    // buttons; avoid the oversized full-width controls that caused collisions.
    panel(px(836.0), py(232.0), 380.0 * s, 100.0 * s, CYAN);
    draw_circle(px(868.0), py(265.0), 14.0 * s, GOLD);
    text_center("!", p(854.0, 251.0, 28.0, 28.0), 20.0 * s, BG);
    label("High-Level Protocol", px(892.0), py(260.0), 13.0 * s, WHITE);
    label("Engaged. Command authority", px(892.0), py(279.0), 13.0 * s, WHITE);
    label("confirmed. Ready for tasking.", px(892.0), py(298.0), 13.0 * s, WHITE);
    label("Apex", px(1110.0), py(269.0), 25.0 * s, WHITE);
    label("PARAGON", px(1092.0), py(293.0), 13.0 * s, GOLD);

    menu_button("STAGE SELECT", p(956.0, 364.0, 260.0, 58.0), false);
    menu_button("SETTINGS", p(956.0, 438.0, 260.0, 58.0), false);
    menu_button("▶  PLAY", p(956.0, 512.0, 260.0, 72.0), true);

    if ui.notice > 0.0 {
        let notice = p(460.0, 650.0, 360.0, 42.0);
        panel(notice.x, notice.y, notice.w, notice.h, GOLD);
        text_center("FEATURE ACCESS NOT AVAILABLE", notice, 13.0 * s, GOLD);
    }
}
pub fn draw_hud(stage: u32, score: u32, lives: u8, width: f32) {
    panel(20.0, 16.0, 320.0, 60.0, CYAN);
    label("STAGE", 38.0, 40.0, 12.0, GRAY);
    label(&format!("{:02}", stage), 38.0, 64.0, 22.0, CYAN);
    label("SCORE", 132.0, 40.0, 12.0, GRAY);
    label(&format!("{}", score), 132.0, 64.0, 22.0, WHITE);
    label("LIVES", 248.0, 40.0, 12.0, GRAY);
    for i in 0..3 {
        let c = if i < lives as i32 { GOLD } else { Color::new(0.22,0.30,0.36,1.0) };
        heart(265.0 + i as f32*20.0, 52.0, 0.72, c);
    }
    draw_circle(width - 40.0, 40.0, 25.0, Color::new(0.01,0.13,0.20,0.96));
    draw_circle_lines(width - 40.0, 40.0, 25.0, 2.0, CYAN);
    draw_rectangle(width - 49.0, 29.0, 5.0, 22.0, WHITE);
    draw_rectangle(width - 37.0, 29.0, 5.0, 22.0, WHITE);
}

fn draw_result_fireworks(elapsed: f32, won: bool) {
    let w = screen_width();
    let h = screen_height();
    let flash = (1.0 - elapsed / 0.85).clamp(0.0, 1.0);
    draw_rectangle(0.0, 0.0, w, h, Color::new(0.72, 0.90, 1.0, flash * 0.12));

    let colors = if won {
        [GOLD, CYAN, WHITE]
    } else {
        [RED, PINK, WHITE]
    };
    let centers = [
        vec2(w * 0.32, h * 0.34),
        vec2(w * 0.68, h * 0.30),
        vec2(w * 0.50, h * 0.48),
    ];
    for (burst_index, center) in centers.iter().enumerate() {
        let age = (elapsed - burst_index as f32 * 0.12).max(0.0);
        let radius = 18.0 + age * 150.0;
        let alpha = (1.0 - age / 0.82).clamp(0.0, 1.0);
        let color = colors[burst_index];
        draw_circle(center.x, center.y, (1.0 - age / 0.85).max(0.0) * 15.0, Color::new(color.r, color.g, color.b, alpha * 0.55));
        draw_circle_lines(center.x, center.y, radius, 2.2 * alpha, Color::new(color.r, color.g, color.b, alpha));
        for ray in 0..18 {
            let angle = ray as f32 * std::f32::consts::TAU / 18.0 + burst_index as f32 * 0.17;
            let inner = radius * 0.48;
            let outer = radius + (ray % 3) as f32 * 7.0;
            let from = *center + vec2(angle.cos(), angle.sin()) * inner;
            let to = *center + vec2(angle.cos(), angle.sin()) * outer;
            draw_line(from.x, from.y, to.x, to.y, if ray % 3 == 0 { 2.4 } else { 1.4 }, Color::new(color.r, color.g, color.b, alpha));
            draw_circle(to.x, to.y, 2.0 + (ray % 3) as f32, Color::new(1.0, 1.0, 1.0, alpha));
        }
    }
}

pub fn draw_modal(modal: Modal, stage: u32, score: u32, kills: u32, best: u32, clear_time: f32, ui: &UiState) {
    if modal == Modal::None { return; }
    let is_result = matches!(modal, Modal::Victory | Modal::Defeat);
    let w = screen_width();
    let h = screen_height();
    if is_result {
        // Hold the arena for two seconds, then play a short celebratory firework
        // before revealing the result panel.
        if ui.result_elapsed < 2.0 { return; }
        if ui.result_elapsed < 2.85 {
            draw_result_fireworks(ui.result_elapsed - 2.0, modal == Modal::Victory);
            return;
        }
    }
    draw_rectangle(0.0, 0.0, w, h, Color::new(0.005,0.012,0.025,0.82));
    let mw = (w * 0.78).min(760.0);
    let mh = match modal { Modal::StageSelect => 500.0, Modal::Settings => 430.0, Modal::Challenge => 420.0, Modal::Victory | Modal::Defeat => 470.0, _ => 360.0 };
    let x = (w-mw)*0.5;
    let target_y = (h-mh)*0.5;
    let slide_progress = if is_result { ((ui.result_elapsed - 2.85) / 0.62).clamp(0.0, 1.0) } else { 1.0 };
    let eased_progress = 1.0 - (1.0 - slide_progress).powi(3);
    let y = target_y + (h - target_y + mh + 24.0) * (1.0 - eased_progress);
    let accent = if modal == Modal::Defeat { RED } else if modal == Modal::Victory { CYAN } else { CYAN };
    panel(x, y, mw, mh, accent);

    match modal {
        Modal::StageSelect => {
            label("SELECT STAGE", x+32.0, y+55.0, 30.0, CYAN);
            label("×", x+mw-50.0, y+52.0, 32.0, GRAY);
            let gap = 14.0;
            let cw = (mw - 64.0 - gap*4.0)/5.0;
            let ch = 150.0;
            for i in 0..10 {
                let col = i%5;
                let row = i/5;
                let cx = x+32.0+col as f32*(cw+gap);
                let cy = y+90.0+row as f32*(ch+gap);
                let unlocked = i < 5;
                let c = if unlocked { CYAN } else { GOLD };
                draw_rectangle(cx,cy,cw,ch,Color::new(0.02,0.12,0.18,0.95));
                draw_rectangle_lines(cx,cy,cw,ch,1.5,c);
                label(&format!("{:02}",i+1),cx+12.0,cy+25.0,16.0,c);
                text_center(if unlocked {"▶"} else {"LOCKED"},Rect::new(cx,cy+42.0,cw,40.0),if unlocked {26.0}else{14.0},c);
                if unlocked {
                    text_center("★★★",Rect::new(cx,cy+95.0,cw,30.0),16.0,GOLD);
                }
            }
            label(&format!("CURRENT STAGE {:02}", stage), x+32.0, y+mh-18.0, 14.0, GRAY);
        }
        Modal::Settings => {
            label("SETTINGS",x+34.0,y+58.0,30.0,CYAN);
            label("×",x+mw-50.0,y+52.0,32.0,GRAY);
            label("MASTER VOLUME",x+48.0,y+135.0,18.0,WHITE);
            draw_rectangle(x+48.0,y+155.0,mw-96.0,8.0,Color::new(0.1,0.2,0.25,1.0));
            draw_rectangle(x+48.0,y+155.0,(mw-96.0)*ui.master_volume,8.0,CYAN);
            draw_circle(x+48.0+(mw-96.0)*ui.master_volume,y+159.0,10.0,WHITE);
            button(if ui.sfx_enabled {"SOUND FX  ON"} else {"SOUND FX  OFF"},Rect::new(x+48.0,y+205.0,mw-96.0,54.0),GOLD,ui.sfx_enabled);
            label("Background music is not included in the supplied reference.",x+48.0,y+292.0,14.0,GRAY);
            button("BACK",Rect::new(x+mw-190.0,y+mh-82.0,140.0,48.0),CYAN,false);
        }
        Modal::ConfirmExit => {
            label("CONFIRM",x+34.0,y+60.0,30.0,CYAN);
            draw_circle(x+85.0,y+170.0,28.0,GOLD);
            text_center("!",Rect::new(x+57.0,y+142.0,56.0,56.0),32.0,BG);
            label("COMMAND OVERRIDE REQUIRED:",x+135.0,y+160.0,19.0,WHITE);
            label("APPROVE SESSION TERMINATION!",x+135.0,y+192.0,19.0,WHITE);
            button("EXIT",Rect::new(x+mw*0.5-165.0,y+mh-88.0,145.0,52.0),RED,false);
            button("CANCEL",Rect::new(x+mw*0.5+20.0,y+mh-88.0,145.0,52.0),CYAN,false);
        }
        Modal::Shop => {
            label("SHOP",x+34.0,y+60.0,30.0,CYAN);
            label("The reference shows the shop entry only.",x+42.0,y+150.0,19.0,WHITE);
            label("Purchases are disabled until a real item catalog exists.",x+42.0,y+185.0,16.0,GRAY);
            button("CLOSE",Rect::new(x+mw-190.0,y+mh-82.0,140.0,48.0),CYAN,false);
        }
        Modal::Challenge => {
            label("DEAD ORBIT // CHALLENGE",x+34.0,y+60.0,27.0,PINK);
            label("08d 23h 15m REMAINING",x+42.0,y+112.0,16.0,CYAN);
            label("Achieve a 3-match win streak",x+48.0,y+180.0,18.0,WHITE);
            label("Eliminate multiple targets with explosives (x10)",x+48.0,y+232.0,16.0,WHITE);
            button("BACK",Rect::new(x+mw-190.0,y+mh-82.0,140.0,48.0),CYAN,false);
        }
        Modal::Pause => {
            text_center("PAUSE",Rect::new(x,y+38.0,mw,55.0),32.0,CYAN);
            button("RESUME",Rect::new(x+mw*0.5-160.0,y+120.0,320.0,48.0),CYAN,false);
            button("RESTART",Rect::new(x+mw*0.5-160.0,y+185.0,320.0,48.0),GOLD,false);
            button("QUIT",Rect::new(x+mw*0.5-160.0,y+250.0,320.0,48.0),RED,false);
        }
        Modal::Victory | Modal::Defeat => {
            let won = modal == Modal::Victory;
            let title = if won {"VICTORY"} else {"DEFEAT"};
            text_center(if won {"★★★"} else {"★★☆"},Rect::new(x,y+24.0,mw,54.0),38.0,if won {GOLD}else{RED});
            text_center(title,Rect::new(x,y+82.0,mw,54.0),36.0,accent);
            let rows = [("Kills",kills),("Score",score), (if won {"Best Score"} else {"Clear Time"}, if won {best} else {clear_time as u32})];
            for (i,(name,value)) in rows.iter().enumerate() {
                let yy=y+158.0+i as f32*48.0;
                draw_rectangle(x+mw*0.18,yy,mw*0.64,38.0,Color::new(accent.r,accent.g,accent.b,0.09));
                draw_rectangle(x+mw*0.18,yy,3.0,38.0,accent);
                label(name,x+mw*0.21,yy+25.0,17.0,WHITE);
                let val = if !won && i==2 { format!("{}'{:02}\"", *value/60,*value%60) } else { value.to_string() };
                let tw=measure_game_text(&val,18.0).width;
                label(&val,x+mw*0.79-tw,yy+25.0,18.0,WHITE);
            }
            if won {
                button("RESTART",Rect::new(x+mw*0.5-165.0,y+mh-72.0,145.0,48.0),CYAN,false);
                button("NEXT",Rect::new(x+mw*0.5+20.0,y+mh-72.0,145.0,48.0),GOLD,true);
            } else {
                button("RESTART",Rect::new(x+mw*0.5-165.0,y+mh-72.0,145.0,48.0),RED,false);
                button("MENU",Rect::new(x+mw*0.5+20.0,y+mh-72.0,145.0,48.0),CYAN,false);
            }
        }
        Modal::None => {}
    }
}

pub fn click(ui: &mut UiState, point: Vec2, stage: u32) -> Action {
    let w=screen_width();
    let h=screen_height();
    let mw=(w*0.78).min(760.0);
    let mh=match ui.modal {Modal::StageSelect=>500.0,Modal::Settings=>430.0,Modal::Challenge=>420.0,Modal::Victory|Modal::Defeat=>470.0,_=>360.0};
    let x=(w-mw)*0.5;
    let y=(h-mh)*0.5;
    let inside=|rx:f32,ry:f32,rw:f32,rh:f32| point.x>=rx && point.x<=rx+rw && point.y>=ry && point.y<=ry+rh;
    match ui.modal {
        Modal::StageSelect => {
            if inside(x+mw-70.0,y+10.0,60.0,60.0) { ui.modal=Modal::None; return Action::None; }
            let gap=14.0; let cw=(mw-64.0-gap*4.0)/5.0; let ch=150.0;
            for i in 0..5 {
                let col=i%5; let row=i/5;
                let cx=x+32.0+col as f32*(cw+gap);
                let cy=y+90.0+row as f32*(ch+gap);
                if inside(cx,cy,cw,ch) { ui.modal=Modal::None; return Action::Play(i as u32+1); }
            }
        }
        Modal::Settings => {
            if inside(x+mw-210.0,y+mh-95.0,170.0,70.0) || inside(x+mw-70.0,y+10.0,60.0,60.0) {ui.modal=Modal::None;}
            else if inside(x+48.0,y+130.0,mw-96.0,50.0) {ui.master_volume=((point.x-(x+48.0))/(mw-96.0)).clamp(0.0,1.0);}
            else if inside(x+48.0,y+195.0,mw-96.0,75.0) {ui.sfx_enabled=!ui.sfx_enabled;}
        }
        Modal::ConfirmExit => {
            if inside(x+mw*0.5-175.0,y+mh-98.0,165.0,72.0) {ui.modal=Modal::None; return Action::Exit;}
            if inside(x+mw*0.5+10.0,y+mh-98.0,165.0,72.0) {ui.modal=Modal::None;}
        }
        Modal::Shop | Modal::Challenge => { if inside(x+mw-210.0,y+mh-95.0,170.0,70.0) || inside(x+mw-70.0,y+10.0,60.0,60.0) {ui.modal=Modal::None;} }
        Modal::Pause => {
            if inside(x+mw*0.5-170.0,y+112.0,340.0,62.0) {ui.modal=Modal::None;return Action::Resume;}
            if inside(x+mw*0.5-170.0,y+177.0,340.0,62.0) {ui.modal=Modal::None;return Action::Restart;}
            if inside(x+mw*0.5-170.0,y+242.0,340.0,62.0) {ui.modal=Modal::None;return Action::Quit;}
        }
        Modal::Victory => {
            if ui.result_elapsed < 3.47 { return Action::None; }
            if inside(x+mw*0.5-175.0,y+mh-82.0,165.0,65.0) {ui.modal=Modal::None;return Action::Restart;}
            if inside(x+mw*0.5+10.0,y+mh-82.0,165.0,65.0) {ui.modal=Modal::None;return Action::Next;}
        }
        Modal::Defeat => {
            if ui.result_elapsed < 1.62 { return Action::None; }
            if inside(x+mw*0.5-175.0,y+mh-82.0,165.0,65.0) {ui.modal=Modal::None;return Action::Restart;}
            if inside(x+mw*0.5+10.0,y+mh-82.0,165.0,65.0) {ui.modal=Modal::None;return Action::Quit;}
        }
        Modal::None => {
            let (ox, oy, s) = menu_transform();
            let b = |bx: f32, by: f32, bw: f32, bh: f32| {
                inside(ox + bx * s, oy + by * s, bw * s, bh * s)
            };
            if b(1040.0, 40.0, 176.0, 48.0) {
                ui.modal = Modal::Shop;
            } else if b(64.0, 194.0, 380.0, 120.0) {
                ui.modal = Modal::Challenge;
            } else if b(956.0, 364.0, 260.0, 58.0) {
                ui.modal = Modal::StageSelect;
            } else if b(956.0, 438.0, 260.0, 58.0) {
                ui.modal = Modal::Settings;
            } else if b(956.0, 512.0, 260.0, 72.0) {
                return Action::Play(stage.max(1));
            }
        }
    }
    Action::None
}

pub fn request_pause(ui: &mut UiState) { ui.modal=Modal::Pause; }
pub fn request_victory(ui: &mut UiState) { ui.modal=Modal::Victory; ui.result_elapsed=0.0; }
pub fn request_defeat(ui: &mut UiState) { ui.modal=Modal::Defeat; ui.result_elapsed=0.0; }
pub fn update_result_animation(ui: &mut UiState, dt: f32) {
    if matches!(ui.modal, Modal::Victory | Modal::Defeat) {
        ui.result_elapsed += dt.max(0.0);
    } else {
        ui.result_elapsed = 0.0;
    }
}
pub fn request_exit(ui: &mut UiState) { ui.modal=Modal::ConfirmExit; }
