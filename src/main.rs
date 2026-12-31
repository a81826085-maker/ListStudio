use macroquad::prelude::*;
use serde::Deserialize;
use std::{path::PathBuf, sync::mpsc::{self, Receiver}, thread};

const ASSET_MANIFEST: &str = "https://raw.githubusercontent.com/a81826085-maker/ListStudio/strike-force-mobile/game-assets/manifest.json";
const BG: Color = Color::new(0.035, 0.050, 0.065, 1.0);
const ORANGE: Color = Color::new(0.90, 0.31, 0.15, 1.0);
const PANEL: Color = Color::new(0.075, 0.095, 0.115, 0.96);

#[derive(Deserialize)]
struct AssetManifest { version: String, files: Vec<AssetFile> }
#[derive(Deserialize)]
struct AssetFile { path: String, url: String }

enum DownloadState { Idle, Running, Done(String), Failed(String) }

struct Bot { pos: Vec3, hp: f32, alive: bool, cooldown: f32, phase: f32 }
struct Game {
    menu: bool, paused: bool, settings_open: bool, english: bool, hp: f32, ammo: i32, reserve: i32, kills: i32,
    yaw: f32, pitch: f32, player: Vec3, bots: Vec<Bot>, fire_cd: f32, reload: f32,
    look_finger: Option<u64>, move_vec: Vec2, last_touch: Vec2,
    download_rx: Receiver<Result<String,String>>, download: DownloadState,
}
impl Game {
    fn new() -> Self {
        let (tx, rx) = mpsc::channel();
        thread::spawn(move || {
            let result = (|| -> Result<String,String> {
                let rt = tokio::runtime::Builder::new_multi_thread().enable_all().build().map_err(|e|e.to_string())?;
                rt.block_on(async {
                    let client = reqwest::Client::builder().timeout(std::time::Duration::from_secs(25)).build().map_err(|e|e.to_string())?;
                    let manifest: AssetManifest = client.get(ASSET_MANIFEST).send().await.map_err(|e|e.to_string())?.error_for_status().map_err(|e|e.to_string())?.json().await.map_err(|e|e.to_string())?;
                    let base = std::env::temp_dir().join("strike_force_assets");
                    std::fs::create_dir_all(&base).map_err(|e|e.to_string())?;
                    for item in &manifest.files {
                        let bytes = client.get(&item.url).send().await.map_err(|e|e.to_string())?.error_for_status().map_err(|e|e.to_string())?.bytes().await.map_err(|e|e.to_string())?;
                        let path = base.join(&item.path);
                        if let Some(parent) = path.parent() { std::fs::create_dir_all(parent).map_err(|e|e.to_string())?; }
                        std::fs::write(path, &bytes).map_err(|e|e.to_string())?;
                    }
                    Ok(format!("CONTENT PACK {} READY · {} FILES", manifest.version, manifest.files.len()))
                })
            })();
            let _ = tx.send(result);
        });
        Self { menu:true, paused:false, settings_open:false, english:false, hp:100.0, ammo:30, reserve:90, kills:0, yaw:0.0, pitch:0.0,
            player:vec3(0.0,1.7,17.0), bots:Self::bots(), fire_cd:0.0, reload:0.0,
            look_finger:None, move_vec:Vec2::ZERO, last_touch:Vec2::ZERO, download_rx:rx, download:DownloadState::Running }
    }
    fn bots() -> Vec<Bot> {
        [vec3(-12.,1.,-12.),vec3(12.,1.,-15.),vec3(-5.,1.,-22.),vec3(19.,1.,5.),vec3(-20.,1.,7.)]
            .iter().enumerate().map(|(i,p)|Bot{pos:*p,hp:100.,alive:true,cooldown:1.5+i as f32*0.35,phase:i as f32}).collect()
    }
    fn start(&mut self) {
        self.menu=false; self.paused=false; self.hp=100.; self.ammo=30; self.reserve=90; self.kills=0;
        self.player=vec3(0.,1.7,17.); self.yaw=0.; self.pitch=0.; self.bots=Self::bots();
    }
    fn update_download(&mut self) {
        if matches!(&self.download, DownloadState::Running) {
            if let Ok(result)=self.download_rx.try_recv() {
                self.download=match result {Ok(s)=>DownloadState::Done(s),Err(e)=>DownloadState::Failed(e)};
            }
        }
    }
    fn update(&mut self, dt:f32) {
        self.update_download();
        if self.menu || self.paused { return; }
        self.fire_cd=(self.fire_cd-dt).max(0.); self.reload=(self.reload-dt).max(0.);
        if self.reload==0. && self.ammo==0 { self.ammo=30.min(self.reserve); self.reserve-=self.ammo; }
        let forward=vec3(self.yaw.sin(),0.,-self.yaw.cos());
        let right=vec3(self.yaw.cos(),0.,self.yaw.sin());
        self.player+=(forward*self.move_vec.y+right*self.move_vec.x)*7.0*dt;
        self.player.x=self.player.x.clamp(-26.,26.); self.player.z=self.player.z.clamp(-26.,26.);
        for b in &mut self.bots {
            if !b.alive {continue;}
            let delta=self.player-b.pos; let dist=delta.length();
            if dist>4.0 {
                let dir=vec3(delta.x,0.,delta.z).normalize_or_zero();
                let strafe=vec3(dir.z,0.,-dir.x)*(b.phase+self.kills as f32).sin()*0.25;
                b.pos+=(dir*1.6+strafe)*dt;
            }
            b.cooldown-=dt;
            if dist<21. && b.cooldown<=0. {b.cooldown=2.1;if rand::gen_range(0,100)<24 {self.hp-=rand::gen_range(4.,9.);}}
        }
    }
    fn shoot(&mut self) {
        if self.fire_cd>0. || self.reload>0. || self.ammo<=0 {return;}
        self.fire_cd=0.16; self.ammo-=1;
        let dir=vec3(self.yaw.sin()*self.pitch.cos(),self.pitch.sin(),-self.yaw.cos()*self.pitch.cos());
        let mut hit=None; let mut nearest=999.;
        for (i,b) in self.bots.iter().enumerate() {
            if !b.alive {continue;}
            let target=b.pos+vec3(0.,0.9,0.); let d=target-self.player; let along=d.dot(dir);
            if along>0. && along<45. && (target-(self.player+dir*along)).length()<1.25 && along<nearest {nearest=along;hit=Some(i);}
        }
        if let Some(i)=hit {self.bots[i].hp-=35.;if self.bots[i].hp<=0. {self.bots[i].alive=false;self.kills+=1;}}
    }
    fn world(&self) {
        clear_background(Color::new(0.18,0.22,0.25,1.));
        let f=vec3(self.yaw.sin()*self.pitch.cos(),self.pitch.sin(),-self.yaw.cos()*self.pitch.cos());
        set_camera(&Camera3D{position:self.player,target:self.player+f,up:vec3(0.,1.,0.),fovy:76.,..Default::default()});
        draw_plane(Vec3::ZERO,vec2(58.,58.),None,Color::new(0.25,0.29,0.28,1.));
        draw_grid(58,1.,Color::new(0.45,0.48,0.44,0.28),Color::new(0.13,0.16,0.17,1.));
        let concrete=Color::new(0.32,0.36,0.38,1.); let rust=Color::new(0.45,0.19,0.14,1.); let blue=Color::new(0.12,0.25,0.32,1.);
        for (p,s,c) in [
            (vec3(-19.,2.,-17.),vec3(12.,4.,10.),concrete),(vec3(18.,2.,-19.),vec3(13.,4.,12.),concrete),
            (vec3(-19.,2.,15.),vec3(11.,4.,9.),Color::new(0.34,0.30,0.24,1.)),
            (vec3(-5.,1.3,-8.),vec3(9.,2.6,2.8),rust),(vec3(7.,1.3,-14.),vec3(8.,2.6,2.8),blue),
            (vec3(13.,1.3,5.),vec3(8.,2.6,2.8),rust),(vec3(-8.,1.3,9.),vec3(7.,2.6,2.8),blue),
            (vec3(0.,2.,-29.),vec3(58.,4.,1.),concrete),(vec3(0.,2.,29.),vec3(58.,4.,1.),concrete),
            (vec3(-29.,2.,0.),vec3(1.,4.,58.),concrete),(vec3(29.,2.,0.),vec3(1.,4.,58.),concrete)
        ] {draw_cube(p,s,None,c);}
        for b in &self.bots {if b.alive {draw_cube(b.pos+vec3(0.,0.85,0.),vec3(0.7,1.7,0.55),None,ORANGE);draw_cube(b.pos+vec3(0.,1.8,0.),vec3(0.5,0.4,0.5),None,Color::new(0.64,0.52,0.42,1.));}}
        set_default_camera();
        self.hud();
    }
    fn hud(&self) {
        let w=screen_width();let h=screen_height();
        draw_rectangle(0.,0.,w,38.,Color::new(0.02,0.03,0.04,0.82));
        draw_text("STRIKE FORCE",16.,26.,18.,WHITE);
        draw_text(&format!("HOSTILES  {}",self.bots.iter().filter(|b|b.alive).count()),w-145.,26.,16.,ORANGE);
        draw_circle(w*0.5,h*0.5,2.,WHITE);draw_line(w*0.5-10.,h*0.5,w*0.5-4.,h*0.5,2.,WHITE);draw_line(w*0.5+4.,h*0.5,w*0.5+10.,h*0.5,2.,WHITE);
        draw_rectangle(14.,h-62.,150.,46.,PANEL);draw_text(&format!("HP  {:03.0}",self.hp),26.,h-31.,21.,if self.hp>30.{GREEN}else{RED});
        draw_rectangle(w-164.,h-62.,150.,46.,PANEL);draw_text(&format!("{:02} / {:03}",self.ammo,self.reserve),w-148.,h-31.,22.,WHITE);
        draw_text(&format!("ELIMINATIONS  {}",self.kills),w*0.5-70.,h-22.,16.,WHITE);
        // Touch controls
        draw_circle(62.,h-104.,34.,Color::new(0.05,0.07,0.08,0.34));draw_circle(62.+self.move_vec.x*18.,h-104.-self.move_vec.y*18.,13.,Color::new(0.75,0.78,0.8,0.48));
        draw_circle(w-58.,h-91.,28.,Color::new(0.9,0.31,0.15,0.42));draw_text("FIRE",w-76.,h-86.,12.,WHITE);
        draw_circle(w-111.,h-54.,19.,Color::new(0.2,0.35,0.45,0.55));draw_text("R",w-116.,h-48.,14.,WHITE);
        draw_text("DRAG RIGHT SIDE TO AIM",w*0.5-92.,h-16.,12.,Color::new(0.8,0.83,0.86,0.75));
    }
}

fn panel_button(label:&str,x:f32,y:f32,w:f32,h:f32,primary:bool)->bool {
    let r=Rect::new(x,y,w,h);let hover=r.contains(mouse_position().into());
    draw_rectangle(x,y,w,h,if primary {if hover {Color::new(1.,0.4,0.2,1.)}else{ORANGE}} else {Color::new(0.1,0.14,0.17,1.)});
    draw_rectangle_lines(x,y,w,h,1.,Color::new(0.38,0.43,0.46,1.));
    draw_text(label,x+20.,y+h*0.66,18.,WHITE);
    is_mouse_button_pressed(MouseButton::Left)&&hover || touches().iter().any(|t|t.phase==TouchPhase::Started && r.contains(t.position))
}
fn menu(g:&mut Game) -> bool {
    let w=screen_width();let h=screen_height();clear_background(BG);
    // graphic industrial silhouette
    draw_rectangle(0.,h*0.52,w,h*0.48,Color::new(0.07,0.10,0.12,1.));
    for i in 0..10 {let x=i as f32*w/9.;draw_rectangle(x,h*0.48+(i%3) as f32*12.,w*0.055,h*0.52,Color::new(0.11,0.15,0.17,1.));draw_rectangle(x+8.,h*0.55,4.,h*0.15,Color::new(0.75,0.25,0.13,0.8));}
    draw_rectangle(0.,0.,w,h,Color::new(0.015,0.025,0.035,0.28));
    draw_text("FOX TACTICAL DIVISION  /  ONLINE CONTENT",34.,42.,14.,Color::new(0.78,0.39,0.24,1.));
    draw_text("STRIKE",34.,h*0.29,64.,WHITE);draw_text("FORCE",34.,h*0.29+61.,64.,ORANGE);
    draw_text("MOBILE TACTICAL FPS",39.,h*0.29+93.,17.,Color::new(0.69,0.75,0.78,1.));
    let bx=38.;let by=h*0.52;
    let play=panel_button(if g.english {"DEPLOY / START MATCH"} else {"В БОЙ / НАЧАТЬ МАТЧ"},bx,by,260.,44.,true);
    panel_button(if g.english {"OPERATORS / SOON"} else {"ОПЕРАТОРЫ / СКОРО"},bx,by+54.,260.,38.,false);
    if panel_button(if g.english {"SETTINGS"} else {"НАСТРОЙКИ"},bx,by+102.,260.,38.,false) { g.settings_open=!g.settings_open; }
    if g.settings_open {
        draw_rectangle(bx,by+151.,280.,82.,PANEL);
        draw_text(if g.english {"LANGUAGE"} else {"ЯЗЫК"},bx+12.,by+177.,15.,WHITE);
        if panel_button(if g.english {"ENGLISH"} else {"РУССКИЙ"},bx+112.,by+158.,150.,32.,true) { g.english=!g.english; }
    }
    let status=match &g.download {DownloadState::Idle=>"CONTENT: NOT STARTED".to_string(),DownloadState::Running=>"DOWNLOADING GAME CONTENT FROM GITHUB...".to_string(),DownloadState::Done(s)=>s.clone(),DownloadState::Failed(e)=>format!("CONTENT SERVER UNAVAILABLE: {}",e.chars().take(55).collect::<String>())};
    draw_text(&status,38.,h-28.,13.,Color::new(0.65,0.72,0.75,1.));
    draw_text("BUILD 0.1.0  ·  ANDROID",w-205.,h-28.,13.,Color::new(0.48,0.55,0.59,1.));
    play
}
#[macroquad::main("STRIKE FORCE")]
async fn main() {
    let mut g=Game::new();
    loop {
        let dt=get_frame_time().min(0.05);
        if g.menu {
            if menu(&g) {g.start();}
        } else if g.paused {
            clear_background(BG);draw_text("PAUSED",40.,90.,48.,WHITE);
            if panel_button("RESUME",40.,125.,220.,50.,true){g.paused=false;}
            if panel_button("MAIN MENU",40.,188.,220.,50.,false){g.menu=true;g.paused=false;}
        } else {
            // Mobile touch: left half is virtual movement, right half is look.
            g.move_vec=Vec2::ZERO;
            for t in touches() {
                let p=t.position;
                if p.x<screen_width()*0.42 {
                    let v=(p-vec2(62.,screen_height()-104.))/35.;
                    g.move_vec=vec2(v.x.clamp(-1.,1.),-v.y.clamp(-1.,1.));
                } else if p.x>screen_width()-91. && p.y>screen_height()-126. {
                    if t.phase==TouchPhase::Started {g.shoot();}
                } else if p.x>screen_width()-135. && p.x<screen_width()-86. && p.y>screen_height()-79. {
                    if t.phase==TouchPhase::Started && g.reload<=0. && g.reserve>0 {g.reload=1.5;}
                } else if p.x>screen_width()*0.42 {
                    if t.phase==TouchPhase::Started {g.look_finger=Some(t.id);g.last_touch=p;}
                    if g.look_finger==Some(t.id) && t.phase==TouchPhase::Moved {
                        let d=p-g.last_touch;g.yaw+=d.x*0.006;g.pitch=(g.pitch-d.y*0.005).clamp(-1.1,1.1);g.last_touch=p;
                    }
                    if t.phase==TouchPhase::Ended {g.look_finger=None;}
                }
            }
            if is_key_pressed(KeyCode::Escape) {g.paused=true;}
            if is_key_pressed(KeyCode::R) && g.reload<=0. && g.reserve>0 {g.reload=1.5;}
            if is_mouse_button_pressed(MouseButton::Left) {g.shoot();}
            g.update(dt);g.world();
            let w=screen_width();let h=screen_height();
            if panel_button("Ⅱ",w-54.,12.,40.,34.,false){g.paused=true;}
            if g.hp<=0. {g.paused=true;}
            // quick reload touch button
            if is_mouse_button_pressed(MouseButton::Right) && g.reload<=0. {g.reload=1.5;}
            let _=h;
        }
        next_frame().await;
    }
}
