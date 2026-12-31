use macroquad::prelude::*;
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
}

impl Default for UiState {
    fn default() -> Self {
        Self {
            modal: Modal::None,
            sfx_enabled: true,
            master_volume: 0.75,
            notice: 0.0,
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
    let m = measure_text(label, None, size as u16, 1.0);
    draw_text(label, rect.x + (rect.w - m.width) * 0.5, rect.y + (rect.h + m.height) * 0.5 - 3.0, size, color);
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
    draw_text(value, x, y, size, color);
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

pub fn draw_main_menu(ui: &UiState, stage: u32, best_score: u32) {
    let w = screen_width();
    let h = screen_height();
    let sx = w / 1280.0;
    let sy = h / 720.0;
    let s = sx.min(sy);
    let ox = (w - 1280.0 * s) * 0.5;
    let oy = (h - 720.0 * s) * 0.5;
    let p = |x: f32, y: f32, rw: f32, rh: f32| Rect::new(ox + x * s, oy + y * s, rw * s, rh * s);

    draw_rectangle(0.0, 0.0, w, h, Color::new(0.015, 0.025, 0.055, 0.40));
    for x in 0..18 {
        for y in 0..10 {
            let xx = ox + x as f32 * 76.0 * s;
            let yy = oy + y as f32 * 76.0 * s;
            draw_circle_lines(xx, yy, 28.0 * s, 1.0, Color::new(0.05, 0.55, 0.68, 0.08));
        }
    }

    panel(p(28.0, 22.0, 330.0, 104.0).x, p(28.0, 22.0, 330.0, 104.0).y, 330.0*s, 104.0*s, CYAN);
    avatar(ox + 76.0*s, oy + 73.0*s);
    label("Xyra77", ox + 120.0*s, oy + 57.0*s, 25.0*s, WHITE);
    label("COMMANDER", ox + 120.0*s, oy + 82.0*s, 14.0*s, CYAN);
    draw_rectangle(ox + 120.0*s, oy + 96.0*s, 190.0*s, 5.0*s, Color::new(0.10,0.20,0.26,1.0));
    draw_rectangle(ox + 120.0*s, oy + 96.0*s, 122.0*s, 5.0*s, GOLD);

    panel(ox + 865.0*s, oy + 22.0*s, 386.0*s, 104.0*s, CYAN);
    label("ENERGY", ox + 888.0*s, oy + 53.0*s, 13.0*s, GRAY);
    lightning(ox+888.0*s,oy+63.0*s,s,CYAN);
    label("23", ox + 912.0*s, oy + 84.0*s, 24.0*s, CYAN);
    label("CRYSTALS", ox + 1002.0*s, oy + 53.0*s, 13.0*s, GRAY);
    diamond(ox+1004.0*s,oy+65.0*s,s,GOLD);
    label("135", ox + 1028.0*s, oy + 84.0*s, 24.0*s, GOLD);
    button("+", p(1125.0, 43.0, 42.0, 42.0), CYAN, false);
    button("SHOP", p(1173.0, 43.0, 68.0, 42.0), GOLD, false);
    cart(ox+1177.0*s,oy+55.0*s,s,GOLD);

    panel(ox + 28.0*s, oy + 151.0*s, 305.0*s, 145.0*s, PINK);
    label("DEAD ORBIT", ox + 50.0*s, oy + 188.0*s, 23.0*s, WHITE);
    button("▶  CHALLENGE", p(48.0, 205.0, 260.0, 42.0), PINK, false);
    label("08d 23h 15m", ox + 185.0*s, oy + 280.0*s, 15.0*s, CYAN);

    panel(ox + 28.0*s, oy + 311.0*s, 305.0*s, 164.0*s, CYAN);
    label("TASKS", ox + 50.0*s, oy + 346.0*s, 20.0*s, CYAN);
    label("Achieve a 3-match win streak", ox + 50.0*s, oy + 380.0*s, 14.0*s, WHITE);
    draw_rectangle(ox + 50.0*s, oy + 391.0*s, 255.0*s, 5.0*s, Color::new(0.08,0.17,0.23,1.0));
    draw_rectangle(ox + 50.0*s, oy + 391.0*s, 168.0*s, 5.0*s, CYAN);
    label("Eliminate multiple targets with", ox + 50.0*s, oy + 425.0*s, 13.0*s, WHITE);
    label("explosives (x10)", ox + 50.0*s, oy + 443.0*s, 13.0*s, WHITE);
    draw_rectangle(ox + 50.0*s, oy + 454.0*s, 255.0*s, 5.0*s, Color::new(0.08,0.17,0.23,1.0));
    draw_rectangle(ox + 50.0*s, oy + 454.0*s, 255.0*s, 5.0*s, GOLD);

    panel(ox + 28.0*s, oy + 490.0*s, 305.0*s, 196.0*s, GOLD);
    label("▶  SEASON 4", ox + 50.0*s, oy + 530.0*s, 18.0*s, GOLD);
    label("New enemies. Unstable tech.", ox + 50.0*s, oy + 568.0*s, 16.0*s, WHITE);
    label("Classified operations.", ox + 50.0*s, oy + 594.0*s, 16.0*s, WHITE);
    label("Adapt or be erased.", ox + 50.0*s, oy + 620.0*s, 16.0*s, WHITE);

    let cx = ox + 640.0*s;
    let cy = oy + 375.0*s;
    draw_circle(cx, cy, 150.0*s, Color::new(0.0,0.45,0.65,0.06));
    draw_circle_lines(cx, cy, 150.0*s, 2.0*s, Color::new(0.1,0.8,0.95,0.12));
    draw_circle_lines(cx, cy, 115.0*s, 1.0*s, Color::new(0.1,0.8,0.95,0.10));
    avatar(cx, cy - 18.0*s);

    panel(ox + 865.0*s, oy + 151.0*s, 386.0*s, 205.0*s, CYAN);
    draw_circle(ox + 900.0*s, oy + 188.0*s, 13.0*s, GOLD);
    text_center("!", Rect::new(ox + 887.0*s, oy + 175.0*s, 26.0*s, 26.0*s), 19.0*s, BG);
    label("HIGH-LEVEL PROTOCOL ENGAGED.", ox + 926.0*s, oy + 190.0*s, 14.0*s, WHITE);
    label("Command authority confirmed.", ox + 926.0*s, oy + 216.0*s, 14.0*s, WHITE);
    label("Ready for tasking.", ox + 926.0*s, oy + 242.0*s, 14.0*s, WHITE);
    label("APEX", ox + 926.0*s, oy + 294.0*s, 30.0*s, CYAN);
    label("PARAGON", ox + 926.0*s, oy + 326.0*s, 17.0*s, GOLD);

    button("STAGE SELECT", p(865.0, 380.0, 386.0, 54.0), CYAN, false);
    button("SETTINGS", p(865.0, 444.0, 386.0, 54.0), CYAN, false);
    button("▶  PLAY", p(865.0, 508.0, 386.0, 68.0), GOLD, true);
    label(&format!("CURRENT STAGE {:02}   •   BEST SCORE {}", stage, best_score), ox + 865.0*s, oy + 620.0*s, 14.0*s, GRAY);

    if ui.notice > 0.0 {
        panel(ox + 460.0*s, oy + 620.0*s, 360.0*s, 48.0*s, GOLD);
        text_center("FEATURE ACCESS NOT AVAILABLE", p(460.0, 620.0, 360.0, 48.0), 14.0*s, GOLD);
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

pub fn draw_modal(modal: Modal, stage: u32, score: u32, kills: u32, best: u32, clear_time: f32, ui: &UiState) {
    if modal == Modal::None { return; }
    let w = screen_width();
    let h = screen_height();
    draw_rectangle(0.0, 0.0, w, h, Color::new(0.005,0.012,0.025,0.82));
    let mw = (w * 0.78).min(760.0);
    let mh = match modal { Modal::StageSelect => 500.0, Modal::Settings => 430.0, Modal::Challenge => 420.0, Modal::Victory | Modal::Defeat => 470.0, _ => 360.0 };
    let x = (w-mw)*0.5;
    let y = (h-mh)*0.5;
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
                let tw=measure_text(&val,None,18,1.0).width;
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
            if inside(x+mw*0.5-175.0,y+mh-82.0,165.0,65.0) {ui.modal=Modal::None;return Action::Restart;}
            if inside(x+mw*0.5+10.0,y+mh-82.0,165.0,65.0) {ui.modal=Modal::None;return Action::Next;}
        }
        Modal::Defeat => {
            if inside(x+mw*0.5-175.0,y+mh-82.0,165.0,65.0) {ui.modal=Modal::None;return Action::Restart;}
            if inside(x+mw*0.5+10.0,y+mh-82.0,165.0,65.0) {ui.modal=Modal::None;return Action::Quit;}
        }
        Modal::None => {
            let sx=w/1280.0; let sy=h/720.0; let s=sx.min(sy);
            let ox=(w-1280.0*s)*0.5; let oy=(h-720.0*s)*0.5;
            let b=|bx:f32,by:f32,bw:f32,bh:f32| inside(ox+bx*s,oy+by*s,bw*s,bh*s);
            if b(1173.0,43.0,68.0,42.0) || b(1125.0,43.0,42.0,42.0) {ui.modal=Modal::Shop;}
            else if b(48.0,205.0,260.0,42.0) {ui.modal=Modal::Challenge;}
            else if b(865.0,380.0,386.0,54.0) {ui.modal=Modal::StageSelect;}
            else if b(865.0,444.0,386.0,54.0) {ui.modal=Modal::Settings;}
            else if b(865.0,508.0,386.0,68.0) {return Action::Play(stage.max(1));}
        }
    }
    Action::None
}

pub fn request_pause(ui: &mut UiState) { ui.modal=Modal::Pause; }
pub fn request_victory(ui: &mut UiState) { ui.modal=Modal::Victory; }
pub fn request_defeat(ui: &mut UiState) { ui.modal=Modal::Defeat; }
pub fn request_exit(ui: &mut UiState) { ui.modal=Modal::ConfirmExit; }
