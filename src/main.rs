use macroquad::prelude::*;

#[cfg(feature = "roblox-session")]
mod roblox_session;

const BG: Color = Color::new(0.075, 0.083, 0.102, 1.0);
const BAR: Color = Color::new(0.105, 0.117, 0.141, 1.0);
const PANEL: Color = Color::new(0.125, 0.139, 0.165, 1.0);
const PANEL_DARK: Color = Color::new(0.090, 0.101, 0.122, 1.0);
const PANEL_HI: Color = Color::new(0.17, 0.19, 0.225, 1.0);
const LINE: Color = Color::new(0.23, 0.25, 0.29, 1.0);
const TEXT: Color = Color::new(0.88, 0.90, 0.94, 1.0);
const MUTED: Color = Color::new(0.59, 0.63, 0.69, 1.0);
const BLUE: Color = Color::new(0.20, 0.48, 0.83, 1.0);
const GREEN: Color = Color::new(0.22, 0.62, 0.42, 1.0);
const VIEW: Color = Color::new(0.16, 0.20, 0.25, 1.0);

#[derive(Clone)]
struct Part {
    name: String,
    kind: usize,
    color: Color,
}

fn inside(x: f32, y: f32, w: f32, h: f32, p: Vec2) -> bool {
    p.x >= x && p.x <= x + w && p.y >= y && p.y <= y + h
}

fn button(label: &str, x: f32, y: f32, w: f32, h: f32, active: bool, accent: bool) -> bool {
    let color = if accent { BLUE } else if active { PANEL_HI } else { PANEL_DARK };
    draw_rectangle(x, y, w, h, color);
    draw_rectangle_lines(x, y, w, h, 1.0, if active || accent { BLUE } else { LINE });
    let fs = if h < 29.0 { 12.0 } else { 14.0 };
    let tw = measure_text(label, None, fs as u16, 1.0).width;
    draw_text(label, x + (w - tw) * 0.5, y + h * 0.66, fs, TEXT);
    is_mouse_button_pressed(MouseButton::Left) && inside(x, y, w, h, mouse_position().into())
}

fn section_title(label: &str, x: f32, y: f32, w: f32) {
    draw_rectangle(x, y, w, 27.0, BAR);
    draw_text(label, x + 10.0, y + 18.0, 13.0, TEXT);
    draw_line(x, y + 27.0, x + w, y + 27.0, 1.0, LINE);
}

fn main_scene(parts: &[Part], selected: usize, vx: f32, vy: f32, vw: f32, vh: f32, camera_angle: f32) {
    draw_rectangle(vx, vy, vw, vh, VIEW);
    // Soft sky gradient and horizon.
    draw_rectangle(vx, vy, vw, vh * 0.52, Color::new(0.19, 0.25, 0.32, 1.0));
    draw_rectangle(vx, vy + vh * 0.52, vw, vh * 0.48, Color::new(0.13, 0.17, 0.20, 1.0));
    let horizon = vy + vh * 0.54;
    draw_line(vx, horizon, vx + vw, horizon, 1.0, Color::new(0.36, 0.41, 0.46, 1.0));

    let center = vx + vw * 0.52 + camera_angle.sin() * 22.0;
    let base_y = vy + vh * 0.78;
    // Perspective grid.
    for i in -16..=16 {
        let t = i as f32;
        let x = center + t * (13.0 + (t.abs() * 0.55));
        draw_line(center, horizon, x, vy + vh, 1.0, Color::new(0.34, 0.40, 0.45, 0.45));
    }
    for i in 0..13 {
        let t = i as f32 / 12.0;
        let y = horizon + t * t * vh * 0.50;
        draw_line(vx, y, vx + vw, y, 1.0, Color::new(0.34, 0.40, 0.45, 0.38));
    }

    // Baseplate with a simple isometric edge.
    let bw = (vw * 0.50).clamp(220.0, 480.0);
    let bh = (vh * 0.12).clamp(34.0, 74.0);
    let bx = center - bw * 0.5;
    let by = base_y - bh;
    draw_rectangle(bx, by, bw, bh, Color::new(0.27, 0.39, 0.34, 1.0));
    draw_line(bx, by, bx + bw, by, 2.0, Color::new(0.47, 0.58, 0.51, 1.0));
    draw_line(bx, by + bh, bx + bw, by + bh, 2.0, Color::new(0.12, 0.21, 0.18, 1.0));

    // Parts are arranged across the baseplate; this is a lightweight preview.
    for (i, part) in parts.iter().enumerate() {
        let px = center - 60.0 + (i as f32 % 4.0) * 40.0 - (i as f32 / 4.0).floor() * 20.0;
        let py = by - 46.0 - (i as f32 / 4.0).floor() * 26.0;
        let width = if part.kind == 1 { 56.0 } else { 38.0 };
        let height = if part.kind == 2 { 30.0 } else { 42.0 };
        draw_rectangle(px, py, width, height, part.color);
        draw_rectangle(px, py, width, 5.0, Color::new(1.0, 1.0, 1.0, 0.16));
        draw_line(px, py + height, px + width, py + height, 2.0, Color::new(0.05, 0.07, 0.09, 0.8));
        if selected == i + 3 {
            draw_rectangle_lines(px - 4.0, py - 4.0, width + 8.0, height + 8.0, 2.0, Color::new(0.25, 0.72, 1.0, 1.0));
            draw_circle(px + width * 0.5, py - 11.0, 4.0, Color::new(0.25, 0.72, 1.0, 1.0));
            draw_line(px + width * 0.5, py - 7.0, px + width * 0.5, py + 1.0, 2.0, BLUE);
        }
    }

    // Axis gizmo in lower-left corner.
    let gx = vx + 42.0;
    let gy = vy + vh - 52.0;
    draw_line(gx, gy, gx + 29.0, gy, 3.0, Color::new(0.92, 0.31, 0.29, 1.0));
    draw_line(gx, gy, gx, gy - 29.0, 3.0, Color::new(0.34, 0.78, 0.44, 1.0));
    draw_line(gx, gy, gx - 18.0, gy + 14.0, 3.0, Color::new(0.31, 0.55, 0.95, 1.0));
    draw_text("X", gx + 32.0, gy + 4.0, 11.0, TEXT);
    draw_text("Y", gx - 4.0, gy - 34.0, 11.0, TEXT);
    draw_text("Z", gx - 28.0, gy + 25.0, 11.0, TEXT);
}

#[macroquad::main("ListStudio")]
async fn main() {
    let mut parts = vec![Part {
        name: "Part".to_string(),
        kind: 0,
        color: Color::new(0.68, 0.73, 0.80, 1.0),
    }];
    let mut selected: usize = 3;
    let mut active_tool = 0usize;
    let mut active_tab = 0usize;
    let mut bottom_tab = 0usize;
    let mut camera_angle = 0.0f32;
    let mut play_mode = false;
    let mut show_output = true;
    let mut project_name = "Untitled".to_string();

    loop {
        let w = screen_width();
        let h = screen_height();
        let top_h = 40.0;
        let ribbon_h = 76.0;
        let left_w = (w * 0.19).clamp(180.0, 245.0);
        let right_w = (w * 0.22).clamp(215.0, 285.0);
        let bottom_h = if show_output { 112.0 } else { 31.0 };
        let center_x = left_w;
        let center_w = (w - left_w - right_w).max(260.0);
        let content_y = top_h + ribbon_h;
        let content_h = (h - content_y - bottom_h).max(180.0);
        let right_x = w - right_w;
        clear_background(BG);

        // Window title and main menu.
        draw_rectangle(0.0, 0.0, w, top_h, BAR);
        draw_text("LS", 13.0, 27.0, 20.0, Color::new(0.30, 0.66, 1.0, 1.0));
        draw_text("ListStudio", 42.0, 26.0, 17.0, TEXT);
        draw_text("  /  ", 130.0, 26.0, 15.0, MUTED);
        draw_text(&project_name, 158.0, 26.0, 15.0, TEXT);
        let menus = ["File", "Edit", "View", "Model", "Test", "Window", "Help"];
        let mut mx = 285.0;
        for (i, label) in menus.iter().enumerate() {
            if button(label, mx, 5.0, 55.0, 29.0, false, false) {
                active_tab = i.min(5);
            }
            mx += 58.0;
        }
        let play_x = w - 188.0;
        if button(if play_mode { "STOP" } else { "▶  PLAY" }, play_x, 5.0, 82.0, 30.0, play_mode, true) {
            play_mode = !play_mode;
        }
        if button("PUBLISH", w - 98.0, 5.0, 88.0, 30.0, false, false) {
            bottom_tab = 3;
            show_output = true;
        }

        // Ribbon tabs.
        draw_rectangle(0.0, top_h, w, ribbon_h, PANEL);
        let tabs = ["HOME", "MODEL", "TERRAIN", "TEST", "VIEW", "PLUGINS"];
        let mut tx = 12.0;
        for (i, label) in tabs.iter().enumerate() {
            let tw = if i == 2 { 82.0 } else { 72.0 };
            if button(label, tx, top_h + 5.0, tw, 25.0, active_tab == i, false) {
                active_tab = i;
            }
            tx += tw + 5.0;
        }
        draw_line(0.0, top_h + 34.0, w, top_h + 34.0, 1.0, LINE);

        let mut tool_x = 14.0;
        let tool_y = top_h + 42.0;
        let tool_specs = [("Select", 0), ("Move", 1), ("Rotate", 2), ("Scale", 3), ("Terrain", 4)];
        for (label, id) in tool_specs {
            if button(label, tool_x, tool_y, 66.0, 30.0, active_tool == id, false) {
                active_tool = id;
            }
            tool_x += 71.0;
        }
        if button("+ Part", tool_x + 5.0, tool_y, 76.0, 30.0, false, true) {
            let n = parts.len() + 1;
            parts.push(Part {
                name: format!("Part ({n})"),
                kind: 0,
                color: Color::new(0.67, 0.74, 0.84, 1.0),
            });
            selected = parts.len() + 2;
        }
        if button("Folder", tool_x + 88.0, tool_y, 68.0, 30.0, false, false) {
            bottom_tab = 1;
            show_output = true;
        }
        if button("Output", tool_x + 163.0, tool_y, 68.0, 30.0, bottom_tab == 0, false) {
            bottom_tab = 0;
            show_output = true;
        }
        if button("−", w - 44.0, tool_y, 30.0, 30.0, false, false) {
            show_output = !show_output;
        }

        // Explorer panel.
        draw_rectangle(0.0, content_y, left_w, h - content_y, PANEL);
        section_title("EXPLORER", 0.0, content_y, left_w);
        if button("+", left_w - 31.0, content_y + 3.0, 25.0, 21.0, false, false) {
            let n = parts.len() + 1;
            parts.push(Part { name: format!("Part ({n})"), kind: 0, color: Color::new(0.72, 0.76, 0.83, 1.0) });
            selected = parts.len() + 2;
        }
        let tree = [("▾", "Workspace", 0usize), ("  ◇", "Camera", 1usize), ("  ▣", "Baseplate", 2usize)];
        for (i, (ico, name, id)) in tree.iter().enumerate() {
            let y = content_y + 40.0 + i as f32 * 27.0;
            if selected == *id { draw_rectangle(4.0, y - 18.0, left_w - 8.0, 24.0, BLUE); }
            draw_text(ico, 12.0, y, 14.0, MUTED);
            draw_text(name, 39.0, y, 14.0, TEXT);
            if is_mouse_button_pressed(MouseButton::Left) && inside(4.0, y - 18.0, left_w - 8.0, 24.0, mouse_position().into()) {
                selected = *id;
            }
        }
        for (i, part) in parts.iter().enumerate() {
            let y = content_y + 121.0 + i as f32 * 26.0;
            if y > h - bottom_h - 12.0 { break; }
            if selected == i + 3 { draw_rectangle(4.0, y - 18.0, left_w - 8.0, 24.0, BLUE); }
            draw_text("  ▪", 12.0, y, 14.0, Color::new(0.38, 0.72, 0.98, 1.0));
            draw_text(&part.name, 39.0, y, 14.0, TEXT);
            if is_mouse_button_pressed(MouseButton::Left) && inside(4.0, y - 18.0, left_w - 8.0, 24.0, mouse_position().into()) {
                selected = i + 3;
            }
        }

        // Viewport with tabs, viewport controls and scene.
        draw_rectangle(center_x, content_y, center_w, content_h, VIEW);
        draw_rectangle(center_x, content_y, center_w, 31.0, BAR);
        draw_text("▣  Workspace", center_x + 12.0, content_y + 21.0, 13.0, TEXT);
        draw_text("Perspective  ▾", center_x + center_w - 122.0, content_y + 20.0, 12.0, MUTED);
        main_scene(&parts, selected, center_x, content_y + 31.0, center_w, content_h - 31.0, camera_angle);
        if button("⟳", center_x + center_w - 36.0, content_y + 37.0, 28.0, 26.0, false, false) {
            camera_angle += 0.35;
        }
        if button("2D", center_x + center_w - 70.0, content_y + 37.0, 28.0, 26.0, false, false) {
            camera_angle = 0.0;
        }
        if play_mode {
            draw_rectangle(center_x + 12.0, content_y + 42.0, 105.0, 26.0, GREEN);
            draw_text("PLAYING", center_x + 25.0, content_y + 60.0, 12.0, WHITE);
        }

        // Properties panel.
        draw_rectangle(right_x, content_y, right_w, h - content_y, PANEL);
        section_title("PROPERTIES", right_x, content_y, right_w);
        let selected_name = if selected < 3 {
            ["Workspace", "Camera", "Baseplate"][selected]
        } else {
            parts.get(selected - 3).map(|p| p.name.as_str()).unwrap_or("Part")
        };
        draw_text(selected_name, right_x + 12.0, content_y + 51.0, 15.0, Color::new(0.40, 0.72, 1.0, 1.0));
        draw_line(right_x + 8.0, content_y + 62.0, w - 8.0, content_y + 62.0, 1.0, LINE);
        let groups = [("TRANSFORM", "Position", "0, 2, 0", "Rotation", "0, 0, 0", "Size", "4, 1, 4"),
                      ("APPEARANCE", "Color", "Light stone grey", "Material", "Plastic", "Transparency", "0"),
                      ("BEHAVIOR", "Anchored", "true", "CanCollide", "true", "CastShadow", "true")];
        let mut py = content_y + 85.0;
        for (title, a, av, b, bv, c, cv) in groups {
            draw_text(title, right_x + 12.0, py, 12.0, MUTED);
            py += 21.0;
            for (label, value) in [(a, av), (b, bv), (c, cv)] {
                draw_text(label, right_x + 13.0, py, 12.0, TEXT);
                draw_rectangle(right_x + 100.0, py - 15.0, right_w - 111.0, 21.0, PANEL_DARK);
                draw_text(value, right_x + 106.0, py, 11.0, MUTED);
                py += 27.0;
            }
            py += 8.0;
        }

        // Bottom dock: Output / Assets / Toolbox / Publish.
        let dock_y = h - bottom_h;
        draw_rectangle(0.0, dock_y, w, bottom_h, PANEL_DARK);
        draw_line(0.0, dock_y, w, dock_y, 1.0, LINE);
        let dock_tabs = ["OUTPUT", "ASSETS", "TOOLBOX", "PUBLISH"];
        let mut dx = 12.0;
        for (i, label) in dock_tabs.iter().enumerate() {
            if button(label, dx, dock_y + 5.0, 78.0, 24.0, bottom_tab == i, false) {
                bottom_tab = i;
                show_output = true;
            }
            dx += 83.0;
        }
        let message = match bottom_tab {
            0 => "ListStudio ready.  Scene loaded successfully.  No errors.",
            1 => "Assets  |  Models     Images     Audio     Materials",
            2 => "Toolbox  |  Search models, meshes and community assets",
            _ => "Publishing is not connected yet. Save and account integration are still in development.",
        };
        draw_text(message, 15.0, dock_y + 55.0, 13.0, MUTED);
        draw_text(if play_mode { "Play test running" } else { "Ready" }, 14.0, h - 8.0, 10.0, MUTED);

        // Clicking the viewport with the Move tool gives a visible camera nudge.
        if is_mouse_button_pressed(MouseButton::Left) {
            let p = mouse_position();
            if inside(center_x, content_y + 31.0, center_w, content_h - 31.0, p.into()) && active_tool == 1 {
                camera_angle += 0.06;
            }
        }

        next_frame().await;
    }
}
