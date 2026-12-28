use macroquad::prelude::*;

# [cfg(feature = "roblox-session")]
mod roblox_session;

const BG: Color = Color::new(0.075, 0.085, 0.105, 1.0);
const PANEL: Color = Color::new(0.115, 0.13, 0.16, 1.0);
const PANEL2: Color = Color::new(0.15, 0.17, 0.21, 1.0);
const ACCENT: Color = Color::new(0.20, 0.55, 0.95, 1.0);

#[macroquad::main("ListStudio")]
async fn main() {
    let mut selected = 3usize;
    let mut active_tool = 0usize;
    let mut parts = 1usize;
    loop {
        let w = screen_width();
        let h = screen_height();
        clear_background(BG);

        draw_rectangle(0.0, 0.0, w, 48.0, PANEL);
        draw_text("ListStudio", 16.0, 31.0, 25.0, WHITE);
        draw_text("FILE   EDIT   VIEW   MODEL   TEST", 175.0, 29.0, 16.0, LIGHTGRAY);
        draw_rectangle(w-170.0, 8.0, 72.0, 32.0, ACCENT);
        draw_text("PLAY", w-151.0, 30.0, 16.0, WHITE);
        draw_rectangle(w-88.0, 8.0, 76.0, 32.0, PANEL2);
        draw_text("PUBLISH", w-82.0, 30.0, 13.0, WHITE);

        // Explorer
        draw_rectangle(0.0, 48.0, 190.0, h-48.0, PANEL);
        draw_text("EXPLORER", 14.0, 76.0, 17.0, WHITE);
        let names = ["Workspace", "Camera", "Baseplate"];
        for (i, name) in names.iter().enumerate() {
            let y = 110.0 + i as f32 * 34.0;
            draw_text(name, 20.0, y, 16.0, WHITE);
            if is_mouse_button_pressed(MouseButton::Left) {
                let (mx,my)=mouse_position();
                if mx < 190.0 && my > y-23.0 && my < y+7.0 { selected=i; }
            }
        }
        for i in 0..parts {
            let y = 212.0 + i as f32 * 32.0;
            if selected == i+3 { draw_rectangle(6.0,y-21.0,178.0,28.0,ACCENT); }
            draw_text("Part",20.0,y,16.0,WHITE);
            if is_mouse_button_pressed(MouseButton::Left) {
                let (mx,my)=mouse_position();
                if mx < 190.0 && my > y-23.0 && my < y+7.0 { selected=i+3; }
            }
        }

        // Properties
        draw_rectangle(w-220.0,48.0,220.0,h-48.0,PANEL);
        draw_text("PROPERTIES",w-204.0,76.0,17.0,WHITE);
        draw_text(if selected<3 { names[selected] } else { "Part" },w-204.0,111.0,17.0,ACCENT);
        draw_text("Transform",w-204.0,151.0,16.0,WHITE);
        draw_text("Position",w-194.0,181.0,14.0,LIGHTGRAY);
        draw_text("X  0      Y  2      Z  0",w-194.0,204.0,13.0,WHITE);
        draw_text("Size",w-194.0,242.0,14.0,LIGHTGRAY);
        draw_text("X  4      Y  1      Z  4",w-194.0,265.0,13.0,WHITE);
        draw_text("Appearance",w-204.0,312.0,16.0,WHITE);
        draw_text("Color     Material",w-194.0,342.0,13.0,LIGHTGRAY);

        // Viewport preview
        let vx=190.0; let vw=w-410.0; let vh=h-48.0;
        draw_rectangle(vx,48.0,vw,vh,Color::new(0.12,0.16,0.21,1.0));
        let cx=vx+vw*0.5; let cy=48.0+vh*0.57;
        for i in -12..=12 {
            let off=i as f32*27.0;
            draw_line(cx+off,cy-150.0,cx+off,cy+150.0,1.0,Color::new(0.25,0.31,0.38,0.45));
            draw_line(cx-330.0,cy+off*0.45,cx+330.0,cy+off*0.45,1.0,Color::new(0.25,0.31,0.38,0.45));
        }
        draw_rectangle(cx-180.0,cy+35.0,360.0,12.0,Color::new(0.25,0.38,0.31,1.0));
        draw_rectangle(cx-42.0,cy-52.0,84.0,84.0,Color::new(0.72,0.76,0.82,1.0));
        draw_rectangle_lines(cx-46.0,cy-56.0,92.0,92.0,2.0,ACCENT);
        draw_text("3D VIEWPORT  /  SCENE PREVIEW",vx+14.0,74.0,13.0,LIGHTGRAY);

        // Tool strip
        draw_rectangle(vx,h-52.0,vw,52.0,PANEL);
        let labels=["SELECT","MOVE","ROTATE","SCALE","TERRAIN","+ PART"];
        for (i,label) in labels.iter().enumerate() {
            let x=vx+12.0+i as f32*90.0;
            draw_rectangle(x,h-43.0,80.0,34.0,if active_tool==i {ACCENT} else {PANEL2});
            draw_text(label,x+7.0,h-21.0,12.0,WHITE);
            if is_mouse_button_pressed(MouseButton::Left) {
                let (mx,my)=mouse_position();
                if mx>=x && mx<=x+80.0 && my>=h-43.0 && my<=h-9.0 {
                    active_tool=i;
                    if i==5 { parts+=1; selected=parts+2; }
                }
            }
        }
        draw_text("Ready  |  Local project",12.0,h-18.0,12.0,GRAY);
        next_frame().await;
    }
}
