#![allow(dead_code)]
mod level;
mod audio;

use macroquad::prelude::*;
const BG:Color=Color::new(0.025,0.035,0.075,1.0);
const CYAN:Color=Color::new(0.20,0.92,1.0,1.0);
const GOLD:Color=Color::new(1.0,0.72,0.25,1.0);
const PINK:Color=Color::new(1.0,0.25,0.68,1.0);
#[derive(Clone,Copy,PartialEq)] enum Screen{Menu,Playing,Paused,Lost,Won}
#[derive(Clone,Copy)] struct Enemy{p:Vec2,hp:u8,alive:bool,phase:f32}
struct Game{screen:Screen,blade:Vec2,vel:Vec2,shield:f32,enemies:Vec<Enemy>,score:u32,stage:u32,lives:u8,combo:u32,trail:Vec<Vec2>,time:f32}
impl Game{
 fn new()->Self{Self{screen:Screen::Menu,blade:vec2(180.,360.),vel:vec2(450.,140.),shield:360.,enemies:vec![],score:0,stage:1,lives:3,combo:0,trail:vec![],time:0.}}
 fn wave(&mut self){self.enemies.clear();let cols=8+(self.stage.min(3)as usize);let rows=3+(self.stage/4).min(2)as usize;for y in 0..rows{for x in 0..cols{self.enemies.push(Enemy{p:vec2(screen_width()*0.43+x as f32*58.,115.+y as f32*66.),hp:if self.stage>4&&(x+y)%4==0{2}else{1},alive:true,phase:(y*cols+x)as f32});}}}
 fn launch(&mut self){self.blade=vec2(180.,self.shield);self.vel=vec2(450.+self.stage as f32*12.,145.);self.trail.clear();}
 fn start(&mut self){self.screen=Screen::Playing;self.lives=3;self.combo=0;self.wave();self.launch();}
 fn update(&mut self,dt:f32){self.time+=dt;if self.screen!=Screen::Playing{return;}let h=screen_height();let w=screen_width();let(_,py)=mouse_position();if is_mouse_button_down(MouseButton::Left)||is_mouse_button_down(MouseButton::Right){self.shield=py.clamp(64.,h-64.);}if is_key_down(KeyCode::Up)||is_key_down(KeyCode::W){self.shield-=520.*dt;}if is_key_down(KeyCode::Down)||is_key_down(KeyCode::S){self.shield+=520.*dt;}self.shield=self.shield.clamp(64.,h-64.);
 self.trail.push(self.blade);if self.trail.len()>12{self.trail.remove(0);}self.blade+=self.vel*dt;
 if self.blade.y<34.||self.blade.y>h-34.{self.vel.y=-self.vel.y;self.blade.y=self.blade.y.clamp(34.,h-34.);}if self.blade.x>w-28.{self.vel.x=-self.vel.x.abs();}
 if self.vel.x<0.&&self.blade.x<86.{if(self.blade.y-self.shield).abs()<67.{self.vel.x=self.vel.x.abs()*1.035;self.vel.y+=(self.blade.y-self.shield)*2.;self.combo+=1;self.score+=25+self.combo*3;self.blade.x=88.;}else if self.blade.x<20.{self.lives=self.lives.saturating_sub(1);self.combo=0;if self.lives==0{self.screen=Screen::Lost;}else{self.launch();}}}
 for e in self.enemies.iter_mut().filter(|e|e.alive){let target=e.p+vec2(0.,(self.time*1.2+e.phase).sin()*3.);if self.blade.distance(target)<32.{e.hp=e.hp.saturating_sub(1);if e.hp==0{e.alive=false;self.score+=100+self.combo*5;}self.combo+=1;self.vel.x=-self.vel.x;self.vel.y+=(self.blade.y-target.y)*1.4;self.blade.x+=self.vel.x.signum()*8.;break;}}
 if self.enemies.iter().all(|e|!e.alive){self.screen=Screen::Won;}
 }
 fn draw(&self){let w=screen_width();let h=screen_height();clear_background(BG);for i in 0..(w/54.)as i32+1{draw_line(i as f32*54.,0.,i as f32*54.,h,1.,Color::new(0.12,0.30,0.42,0.15));}for i in 0..(h/54.)as i32+1{draw_line(0.,i as f32*54.,w,i as f32*54.,1.,Color::new(0.12,0.30,0.42,0.15));}draw_circle(w*0.78,h*0.25,180.,Color::new(0.,0.55,0.8,0.10+(self.time*0.8).sin().abs()*0.08));
 match self.screen{Screen::Menu=>{center("BOUNCE",h*0.30,72.,WHITE);center("BLADE",h*0.42,72.,CYAN);center("R E F O R G E D",h*0.50,22.,GOLD);button("START GAME",h*0.68);center("WASD / ARROWS  •  DRAG TO MOVE SHIELD",h-42.,18.,GRAY);}
 _=>{draw_line(66.,34.,66.,h-34.,3.,Color::new(0.2,0.7,0.9,0.35));draw_rectangle(51.,self.shield-48.,11.,96.,CYAN);draw_circle(56.,self.shield,27.,Color::new(0.1,0.8,1.,0.12));for(i,p)in self.trail.iter().enumerate(){draw_circle(p.x,p.y,5.+i as f32*0.45,Color::new(0.2,0.85,1.,(i as f32+1.)/self.trail.len().max(1)as f32*0.28));}draw_circle(self.blade.x,self.blade.y,23.,Color::new(0.,0.8,1.,0.13));draw_circle(self.blade.x,self.blade.y,12.,WHITE);draw_circle(self.blade.x,self.blade.y,6.,CYAN);draw_line(self.blade.x-20.,self.blade.y+20.,self.blade.x+20.,self.blade.y-20.,3.,GOLD);
 for e in self.enemies.iter().filter(|e|e.alive){let y=e.p.y+(self.time*1.2+e.phase).sin()*3.;let c=if e.hp>1{PINK}else{GOLD};draw_circle(e.p.x,y,27.,Color::new(c.r,c.g,c.b,0.12));draw_circle(e.p.x,y,19.,c);draw_circle(e.p.x-5.,y-4.,3.,BG);draw_circle(e.p.x+5.,y-4.,3.,BG);}
 draw_text(&format!("SCORE {:06}",self.score),28.,34.,24.,WHITE);center(&format!("SECTOR {:02}",self.stage),34.,22.,CYAN);draw_text(&format!("LIVES {}",self.lives),w-145.,34.,22.,PINK);draw_text(&format!("COMBO x{}",self.combo),28.,h-24.,19.,GOLD);
 if self.screen!=Screen::Playing{let(title,sub)=match self.screen{Screen::Paused=>("PAUSED","Tap / P to resume"),Screen::Lost=>("BLADE LOST","Tap / ENTER to retry"),Screen::Won=>("SECTOR CLEARED","Tap / ENTER for next sector"),_=>("","")};draw_rectangle(0.,0.,w,h,Color::new(0.01,0.02,0.05,0.78));center(title,h*0.46,48.,CYAN);center(sub,h*0.55,21.,WHITE);}
 }}
}
}

fn center(s:&str,y:f32,size:f32,c:Color){let width=measure_text(s,None,size as u16,1.).width;draw_text(s,screen_width()*0.5-width*0.5,y,size,c);}
fn button(s:&str,y:f32){let x=screen_width()*0.5-115.;draw_rectangle(x,y-34.,230.,68.,Color::new(0.04,0.25,0.34,0.95));draw_rectangle_lines(x,y-34.,230.,68.,2.,CYAN);center(s,y+9.,28.0,WHITE);}
fn conf()->Conf{Conf{window_title:"Bounce Blade: Reforged".into(),window_width:1280,window_height:720,high_dpi:true,sample_count:4,..Default::default()}}
#[macroquad::main(conf)] async fn main(){let mut g=Game::new();let sounds=audio::SoundBank::load().await;loop{let dt=get_frame_time().min(0.033);if is_key_pressed(KeyCode::Escape)||is_key_pressed(KeyCode::P){g.screen=match g.screen{Screen::Playing=>Screen::Paused,Screen::Paused=>Screen::Playing,x=>x};}
 if g.screen==Screen::Menu{let(_,y)=mouse_position();if(is_mouse_button_pressed(MouseButton::Left)&&y>screen_height()*0.58&&y<screen_height()*0.8)||is_key_pressed(KeyCode::Enter)||is_key_pressed(KeyCode::Space){g.start();sounds.play_launch();}}
 else if g.screen==Screen::Paused{if is_mouse_button_pressed(MouseButton::Left){g.screen=Screen::Playing;}}
 else if g.screen==Screen::Lost{if is_mouse_button_pressed(MouseButton::Left)||is_key_pressed(KeyCode::Enter){g.start();sounds.play_launch();}}
 else if g.screen==Screen::Won{if is_mouse_button_pressed(MouseButton::Left)||is_key_pressed(KeyCode::Enter){g.stage+=1;g.start();sounds.play_launch();}}
 else{let old_score=g.score;let old_screen=g.screen;g.update(dt);if g.score>old_score{if g.score-old_score>=100{sounds.play_target_hit();}else{sounds.play_ricochet();}}if old_screen==Screen::Playing&&g.screen==Screen::Won{sounds.play_sector_clear();}}g.draw();next_frame().await;}}
