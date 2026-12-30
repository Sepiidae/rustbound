//! All drawing. Everything is drawn in a 256x224 virtual screen (48px HUD + 16x11 tiles
//! of 16px) and scaled to fit the window with letterboxing, so any window size works.

use macroquad::prelude::*;

use crate::app::{App, MenuMode, Screen};
use crate::entities::{Dir, Enemy, EnemyKind, ItemKind, Pickup, Player, ShotKind, BOMB_FUSE, SPAWN_TIME};
use crate::sprites::Sprites;
use crate::game::{Phase, Tint, World, DEATH_TIME};
use crate::map::{MapKind, WareKind, ROOM_H, ROOM_W};
use crate::math::V2;
use crate::tiles::Tile;

pub const VW: f32 = 256.0;
pub const VH: f32 = 224.0;
pub const HUD_H: f32 = 48.0;
pub const TS: f32 = 16.0;

fn rgb(r: u8, g: u8, b: u8) -> Color {
    Color::from_rgba(r, g, b, 255)
}
fn rgba(r: u8, g: u8, b: u8, a: u8) -> Color {
    Color::from_rgba(r, g, b, a)
}
fn with_alpha(c: Color, a: f32) -> Color {
    Color { a: a.clamp(0.0, 1.0), ..c }
}

pub struct Gfx {
    s: f32,
    ox: f32,
    oy: f32,
}

impl Gfx {
    pub fn new() -> Gfx {
        let (sw, sh) = (screen_width(), screen_height());
        let s = (sw / VW).min(sh / VH).max(0.01);
        Gfx { s, ox: ((sw - VW * s) * 0.5).floor(), oy: ((sh - VH * s) * 0.5).floor() }
    }
    fn rect(&self, x: f32, y: f32, w: f32, h: f32, c: Color) {
        draw_rectangle(self.ox + x * self.s, self.oy + y * self.s, w * self.s, h * self.s, c);
    }
    fn rect_lines(&self, x: f32, y: f32, w: f32, h: f32, t: f32, c: Color) {
        draw_rectangle_lines(self.ox + x * self.s, self.oy + y * self.s, w * self.s, h * self.s, t * self.s, c);
    }
    fn circle(&self, x: f32, y: f32, r: f32, c: Color) {
        draw_circle(self.ox + x * self.s, self.oy + y * self.s, r * self.s, c);
    }
    fn circle_lines(&self, x: f32, y: f32, r: f32, t: f32, c: Color) {
        draw_circle_lines(self.ox + x * self.s, self.oy + y * self.s, r * self.s, t * self.s, c);
    }
    fn line(&self, x1: f32, y1: f32, x2: f32, y2: f32, t: f32, c: Color) {
        draw_line(self.ox + x1 * self.s, self.oy + y1 * self.s, self.ox + x2 * self.s, self.oy + y2 * self.s, t * self.s, c);
    }
    fn tri(&self, a: (f32, f32), b: (f32, f32), c: (f32, f32), col: Color) {
        let p = |q: (f32, f32)| vec2(self.ox + q.0 * self.s, self.oy + q.1 * self.s);
        draw_triangle(p(a), p(b), p(c), col);
    }
    /// Draw a sprite with its top-left at (x, y), snapped to whole game pixels so pixel art stays crisp.
    fn sprite(&self, sp: &Sprites, name: &str, x: f32, y: f32, flip_x: bool, rotation: f32, white: bool) {
        let Some(s) = sp.get(name) else { return };
        let tex = if white { &s.white } else { &s.tex };
        draw_texture_ex(
            tex,
            self.ox + x.round() * self.s,
            self.oy + y.round() * self.s,
            WHITE,
            DrawTextureParams { dest_size: Some(vec2(s.w * self.s, s.h * self.s)), flip_x, rotation, ..Default::default() },
        );
    }
    /// Draw only the top `frac` of a sprite (Wren wading in water).
    fn sprite_top(&self, sp: &Sprites, name: &str, cx: f32, cy: f32, flip_x: bool, frac: f32) {
        let Some(s) = sp.get(name) else { return };
        let (x, y) = ((cx - s.w / 2.0).round(), (cy - s.h / 2.0).round());
        let (tw, th) = (s.tex.width(), s.tex.height());
        draw_texture_ex(
            &s.tex,
            self.ox + x * self.s,
            self.oy + y * self.s,
            WHITE,
            DrawTextureParams {
                dest_size: Some(vec2(s.w * self.s, s.h * frac * self.s)),
                source: Some(Rect::new(0.0, 0.0, tw, th * frac)),
                flip_x,
                ..Default::default()
            },
        );
    }
    /// Draw a sprite centred on (cx, cy).
    fn sprite_c(&self, sp: &Sprites, name: &str, cx: f32, cy: f32, flip_x: bool, rotation: f32, white: bool) {
        if let Some(s) = sp.get(name) {
            let (w, h) = (s.w, s.h);
            self.sprite(sp, name, cx - w / 2.0, cy - h / 2.0, flip_x, rotation, white);
        }
    }
    fn font_px(&self, size: f32) -> u16 {
        ((size * self.s).round() as u16).max(1)
    }
    /// `y` is the text baseline.
    fn text(&self, s: &str, x: f32, y: f32, size: f32, c: Color) {
        draw_text(s, self.ox + x * self.s, self.oy + y * self.s, self.font_px(size) as f32, c);
    }
    fn text_w(&self, s: &str, size: f32) -> f32 {
        measure_text(s, None, self.font_px(size), 1.0).width / self.s
    }
    fn text_center(&self, s: &str, cx: f32, y: f32, size: f32, c: Color) {
        let w = self.text_w(s, size);
        self.text(s, cx - w * 0.5, y, size, c);
    }
    fn text_shadow(&self, s: &str, cx: f32, y: f32, size: f32, c: Color) {
        let w = self.text_w(s, size);
        self.text(s, cx - w * 0.5 + 1.0, y + 1.0, size, rgba(0, 0, 0, 200));
        self.text(s, cx - w * 0.5, y, size, c);
    }
    /// Black bars outside the virtual screen (also hides anything drawn past the edges).
    fn letterbox(&self) {
        let (sw, sh) = (screen_width(), screen_height());
        let (w, h) = (VW * self.s, VH * self.s);
        draw_rectangle(0.0, 0.0, sw, self.oy, BLACK);
        draw_rectangle(0.0, self.oy + h, sw, sh - self.oy - h + 1.0, BLACK);
        draw_rectangle(0.0, 0.0, self.ox, sh, BLACK);
        draw_rectangle(self.ox + w, 0.0, sw - self.ox - w + 1.0, sh, BLACK);
    }
}

// ---------------------------------------------------------------------------
// Top level
// ---------------------------------------------------------------------------

pub fn draw_app(app: &App) {
    clear_background(BLACK);
    let g = Gfx::new();
    match (&app.world, app.screen) {
        (Some(w), s) if s != Screen::Title => draw_world(&g, w, app.time, &app.sprites),
        _ => draw_title_backdrop(&g, app.time),
    }
    match app.screen {
        Screen::Title => {
            g.text_shadow("RUSTBOUND", VW * 0.5, 64.0, 30.0, rgb(255, 214, 102));
            g.text_shadow("The Sunstone Shards", VW * 0.5, 80.0, 10.0, rgb(240, 240, 240));
            draw_menu(&g, app, None, 104.0);
            g.text_center("Arrows/WASD move   Space/J sword   K/C item   Q/Tab switch", VW * 0.5, 206.0, 7.0, rgb(200, 200, 210));
            g.text_center("P/Esc pause   Enter select   F5 quicksave   F9 quickload", VW * 0.5, 215.0, 7.0, rgb(200, 200, 210));
        }
        Screen::Playing => {}
        Screen::Paused => {
            g.rect(0.0, 0.0, VW, VH, rgba(0, 0, 0, 140));
            draw_menu(&g, app, Some("PAUSED"), 70.0);
        }
        Screen::GameOver => {
            g.rect(0.0, 0.0, VW, VH, rgba(40, 0, 0, 170));
            g.text_shadow("GAME OVER", VW * 0.5, 64.0, 22.0, rgb(255, 90, 90));
            draw_menu(&g, app, None, 88.0);
        }
        Screen::Victory => {
            g.rect(0.0, 0.0, VW, VH, rgba(30, 20, 0, 150));
            g.text_shadow("VICTORY!", VW * 0.5, 60.0, 24.0, rgb(255, 214, 102));
            g.text_shadow("Every Sunstone Shard is recovered.", VW * 0.5, 74.0, 9.0, WHITE);
            draw_menu(&g, app, None, 90.0);
        }
    }
    if let Some((s, _)) = &app.status {
        let w = g.text_w(s, 8.0) + 12.0;
        g.rect(VW * 0.5 - w * 0.5, HUD_H + 4.0, w, 13.0, rgba(0, 0, 0, 200));
        g.text_center(s, VW * 0.5, HUD_H + 13.5, 8.0, rgb(255, 236, 150));
    }
    g.letterbox();
}

fn draw_menu(g: &Gfx, app: &App, title: Option<&str>, top: f32) {
    let items = app.menu_items();
    let slots = app.mode != MenuMode::Main;
    let w = if slots { 214.0 } else { 120.0 };
    let line = 14.0;
    let head = if title.is_some() || slots { 18.0 } else { 0.0 };
    let h = head + items.len() as f32 * line + 10.0;
    let x = VW * 0.5 - w * 0.5;
    g.rect(x, top, w, h, rgba(12, 14, 28, 230));
    g.rect_lines(x, top, w, h, 1.0, rgb(255, 214, 102));
    let heading = match app.mode {
        MenuMode::SaveSlots => Some("SAVE TO SLOT"),
        MenuMode::LoadSlots => Some("LOAD SLOT"),
        MenuMode::Main => title,
    };
    if let Some(t) = heading {
        g.text_center(t, VW * 0.5, top + 14.0, 10.0, rgb(255, 214, 102));
    }
    for (i, it) in items.iter().enumerate() {
        let y = top + head + 14.0 + i as f32 * line;
        let selected = i == app.sel;
        if selected {
            g.rect(x + 4.0, y - 10.0, w - 8.0, 13.0, rgba(255, 214, 102, 40));
            let bob = (app.time * 6.0).sin() * 1.0;
            g.tri((x + 8.0 + bob, y - 8.0), (x + 8.0 + bob, y), (x + 13.0 + bob, y - 4.0), rgb(255, 214, 102));
        }
        let c = if selected { WHITE } else { rgb(170, 170, 190) };
        g.text(it, x + 18.0, y, 9.0, c);
    }
}

fn draw_title_backdrop(g: &Gfx, t: f32) {
    for i in 0..14 {
        let k = i as f32 / 13.0;
        g.rect(0.0, i as f32 * 16.0, VW, 16.0, Color::new(0.06 + 0.25 * k, 0.07 + 0.12 * k, 0.18 + 0.1 * k, 1.0));
    }
    let pulse = 1.0 + (t * 1.5).sin() * 0.05;
    g.circle(VW * 0.5, 150.0, 40.0 * pulse, rgba(255, 190, 80, 60));
    g.circle(VW * 0.5, 150.0, 28.0, rgb(255, 196, 92));
    for (x, h, c) in [(-20.0, 70.0, rgb(40, 52, 74)), (60.0, 90.0, rgb(34, 44, 64)), (150.0, 80.0, rgb(40, 52, 74)), (220.0, 65.0, rgb(34, 44, 64))] {
        g.tri((x, VH), (x + 60.0, VH - h), (x + 120.0, VH), c);
    }
    g.rect(0.0, VH - 22.0, VW, 22.0, rgb(30, 78, 48));
    for i in 0..18 {
        let x = i as f32 * 15.0 + 4.0;
        g.circle(x, VH - 22.0, 7.0, rgb(24, 64, 40));
    }
}

// ---------------------------------------------------------------------------
// World
// ---------------------------------------------------------------------------

fn camera(w: &World) -> (f32, f32) {
    let (rw, rh) = (ROOM_W as f32, ROOM_H as f32);
    match &w.phase {
        Phase::Slide { from, to, t } => {
            let e = t * t * (3.0 - 2.0 * t);
            let fx = from.0 as f32 + (to.0 - from.0) as f32 * e;
            let fy = from.1 as f32 + (to.1 - from.1) as f32 * e;
            (fx * rw, fy * rh)
        }
        _ => (w.room.0 as f32 * rw, w.room.1 as f32 * rh),
    }
}

fn to_screen(cam: (f32, f32), p: V2) -> (f32, f32) {
    ((p.x - cam.0) * TS, HUD_H + (p.y - cam.1) * TS)
}

fn hash(x: i32, y: i32) -> u32 {
    let mut h = (x as u32).wrapping_mul(73_856_093) ^ (y as u32).wrapping_mul(19_349_663);
    h ^= h >> 13;
    h = h.wrapping_mul(0x5bd1_e995);
    h ^ (h >> 15)
}

pub fn draw_world(g: &Gfx, w: &World, time: f32, sp: &Sprites) {
    let map = w.map();
    let cam = camera(w);
    let x0 = cam.0.floor() as i32;
    let y0 = cam.1.floor() as i32;
    for ty in y0..=y0 + ROOM_H {
        for tx in x0..=x0 + ROOM_W {
            let (sx, sy) = to_screen(cam, V2 { x: tx as f32, y: ty as f32 });
            let mut t = map.tile(tx, ty);
            if t == Tile::Block && map.keeper_at(tx, ty).is_some() {
                t = Tile::Floor; // the keeper is drawn standing here
            }
            draw_tile(g, t, sx, sy, tx, ty, time, map.kind);
        }
    }
    draw_wares(g, sp, w, cam, time);

    let sliding = matches!(w.phase, Phase::Slide { .. });
    if !sliding {
        for pk in &w.pickups {
            draw_pickup(g, sp, cam, pk, time);
        }
        let boss_sprite = format!("boss_{}", w.map().id);
        for e in &w.enemies {
            draw_enemy(g, sp, cam, e, time, &boss_sprite);
        }
        for s in &w.shots {
            let (x, y) = to_screen(cam, s.pos);
            match s.kind {
                ShotKind::Arrow => g.sprite_c(sp, "arrow", x, y, false, dir_rot(s.dir), false),
                ShotKind::Boomerang => g.sprite_c(sp, "boomerang", x, y, false, s.t * 18.0, false),
                ShotKind::Ember => {
                    g.circle(x, y, 6.0, rgba(255, 140, 40, 80));
                    g.sprite_c(sp, "ember", x, y, false, 0.0, false);
                }
                ShotKind::Bomb => {
                    let hot = s.t > BOMB_FUSE * 0.6 && (time * 16.0) as i32 % 2 == 0;
                    g.sprite_c(sp, "bomb", x, y, false, 0.0, hot);
                }
            }
        }
        for p in &w.projectiles {
            let (x, y) = to_screen(cam, p.pos);
            if p.big {
                g.circle(x, y, 6.0, rgba(255, 140, 40, 70));
                g.sprite_c(sp, "fireball", x, y, false, 0.0, false);
            } else {
                g.sprite_c(sp, "rock", x, y, false, 0.0, false);
            }
        }
    }
    draw_player(g, sp, cam, &w.player, time, &w.phase);
    for e in &w.effects {
        let (x, y) = to_screen(cam, e.pos);
        let k = e.t / 0.35;
        let r = if e.big { 6.0 + 30.0 * k } else { 3.0 + 9.0 * k };
        let base = match e.tint {
            Tint::White => WHITE,
            Tint::Fire => rgb(255, 150, 60),
            Tint::Ice => rgb(150, 230, 255),
            Tint::Heal => rgb(120, 255, 140),
        };
        let c = with_alpha(base, 1.0 - k);
        if e.tint == Tint::Fire && e.big {
            g.circle(x, y, r * 0.8, with_alpha(rgb(255, 120, 40), 0.5 * (1.0 - k)));
        }
        g.circle_lines(x, y, r, 1.5, c);
        for i in 0..4 {
            let a = i as f32 * std::f32::consts::FRAC_PI_2 + 0.785;
            g.line(x + a.cos() * r * 0.4, y + a.sin() * r * 0.4, x + a.cos() * r, y + a.sin() * r, 1.0, c);
        }
    }

    // fades
    match &w.phase {
        Phase::WarpOut { t, .. } => g.rect(0.0, HUD_H, VW, VH - HUD_H, with_alpha(BLACK, *t)),
        Phase::WarpIn { t } => g.rect(0.0, HUD_H, VW, VH - HUD_H, with_alpha(BLACK, 1.0 - *t)),
        Phase::Dying { t } => g.rect(0.0, HUD_H, VW, VH - HUD_H, Color::new(0.5, 0.0, 0.0, (t / DEATH_TIME) * 0.7)),
        _ => {}
    }

    if let Some((m, _)) = &w.message {
        let lines = wrap(g, m, 8.0, VW - 22.0);
        let widest = lines.iter().map(|l| g.text_w(l, 8.0)).fold(0.0, f32::max);
        let width = (widest + 14.0).min(VW - 8.0);
        let h = 6.0 + 9.0 * lines.len() as f32;
        let top = VH - 5.0 - h;
        g.rect(VW * 0.5 - width * 0.5, top, width, h, rgba(0, 0, 0, 200));
        g.rect_lines(VW * 0.5 - width * 0.5, top, width, h, 1.0, rgba(255, 255, 255, 90));
        for (i, l) in lines.iter().enumerate() {
            g.text_center(l, VW * 0.5, top + 10.5 + 9.0 * i as f32, 8.0, WHITE);
        }
    }

    draw_hud(g, w, time, sp);
}

/// Break text into lines that fit `max_w` game pixels.
fn wrap(g: &Gfx, s: &str, size: f32, max_w: f32) -> Vec<String> {
    let mut lines = Vec::new();
    let mut cur = String::new();
    for word in s.split_whitespace() {
        let trial = if cur.is_empty() { word.to_string() } else { format!("{cur} {word}") };
        if g.text_w(&trial, size) > max_w && !cur.is_empty() {
            lines.push(std::mem::take(&mut cur));
            cur = word.to_string();
        } else {
            cur = trial;
        }
    }
    if !cur.is_empty() {
        lines.push(cur);
    }
    lines
}

fn dir_rot(d: Dir) -> f32 {
    match d {
        Dir::Up => 0.0,
        Dir::Right => std::f32::consts::FRAC_PI_2,
        Dir::Down => std::f32::consts::PI,
        Dir::Left => -std::f32::consts::FRAC_PI_2,
    }
}

/// Things for sale (with their price), games of chance and springs; then the people.
fn draw_wares(g: &Gfx, sp: &Sprites, w: &World, cam: (f32, f32), time: f32) {
    let map = w.map();
    for ware in map.wares.iter().filter(|x| !w.ware_sold(x)) {
        let (x, y) = to_screen(cam, V2 { x: ware.x as f32 + 0.5, y: ware.y as f32 + 0.5 });
        match ware.kind {
            WareKind::Spring => {
                g.rect(x - 8.0, y - 8.0, 16.0, 16.0, rgb(60, 140, 220));
                let wv = (time * 2.0 + ware.x as f32).sin();
                g.line(x - 5.0, y - 2.0 + wv, x + 1.0, y - 2.0 + wv, 1.0, rgb(170, 220, 255));
                if (time * 3.0 + ware.y as f32) as i32 % 3 == 0 {
                    g.circle(x + 3.0, y + 3.0, 1.0, WHITE);
                }
            }
            WareKind::Gamble => {
                g.rect(x - 7.0, y + 4.0, 14.0, 3.0, rgb(90, 60, 30));
                let glow = 5.0 + (time * 5.0 + ware.x as f32).sin() * 1.5;
                g.circle(x, y - 1.0, glow + 2.0, rgba(255, 200, 80, 60));
                g.rect(x - 3.0, y - 5.0, 6.0, 8.0, rgb(255, 206, 90));
                g.rect_lines(x - 3.0, y - 5.0, 6.0, 8.0, 1.0, rgb(120, 70, 20));
                g.rect(x - 1.0, y - 7.0, 2.0, 2.0, rgb(120, 70, 20));
            }
            WareKind::Item(k) => {
                g.rect(x - 7.0, y + 4.0, 14.0, 3.0, rgb(150, 40, 50));
                g.sprite_c(sp, k.sprite(), x, y - 1.0, false, 0.0, false);
            }
        }
        if ware.price > 0 {
            g.text_center(&ware.price.to_string(), x, y + 15.0, 7.0, rgb(255, 236, 150));
        }
    }
    for k in &map.keepers {
        let (x, y) = to_screen(cam, V2 { x: k.x as f32 + 0.5, y: k.y as f32 + 0.5 });
        g.sprite_c(sp, &k.sprite, x, y - 1.0, false, 0.0, false);
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_tile(g: &Gfx, t: Tile, x: f32, y: f32, tx: i32, ty: i32, time: f32, kind: MapKind) {
    let h = hash(tx, ty);
    let grass = rgb(88, 164, 70);
    let indoors = kind == MapKind::Interior;
    let floor = if indoors { rgb(120, 82, 50) } else { rgb(48, 54, 72) };
    // gates sit on whatever the ground is here
    let ground = |g: &Gfx| {
        if kind == MapKind::Overworld {
            g.rect(x, y, TS, TS, grass);
        } else {
            g.rect(x, y, TS, TS, floor);
        }
    };
    match t {
        Tile::Grass | Tile::Flower => {
            g.rect(x, y, TS, TS, grass);
            if h % 3 == 0 {
                let dx = ((h >> 4) % 11) as f32 + 2.0;
                let dy = ((h >> 8) % 9) as f32 + 2.0;
                g.line(x + dx, y + dy + 3.0, x + dx + 1.0, y + dy, 1.0, rgb(64, 132, 54));
                g.line(x + dx + 2.0, y + dy + 3.0, x + dx + 2.5, y + dy + 0.5, 1.0, rgb(64, 132, 54));
            }
            if t == Tile::Flower {
                for (i, c) in [rgb(250, 90, 110), rgb(255, 230, 90), rgb(255, 255, 255)].into_iter().enumerate() {
                    let fx = x + 3.0 + ((h >> (i * 5)) % 10) as f32;
                    let fy = y + 3.0 + ((h >> (i * 5 + 3)) % 10) as f32;
                    g.circle(fx, fy, 1.4, c);
                }
            }
        }
        Tile::Path => {
            g.rect(x, y, TS, TS, rgb(212, 186, 124));
            for i in 0..3 {
                let px = x + ((h >> (i * 6)) % 14) as f32 + 1.0;
                let py = y + ((h >> (i * 6 + 3)) % 14) as f32 + 1.0;
                g.rect(px, py, 1.0, 1.0, rgb(184, 156, 100));
            }
        }
        Tile::Tree => {
            g.rect(x, y, TS, TS, grass);
            g.rect(x + 6.0, y + 10.0, 4.0, 6.0, rgb(110, 70, 40));
            g.circle(x + 8.0, y + 7.0, 7.5, rgb(30, 96, 48));
            g.circle(x + 6.0, y + 5.0, 3.5, rgb(48, 128, 62));
        }
        Tile::Rock => {
            g.rect(x, y, TS, TS, rgb(152, 112, 82));
            g.tri((x, y + TS), (x + 8.0, y + 2.0), (x + TS, y + TS), rgb(122, 86, 62));
            g.line(x + 8.0, y + 2.0, x + 5.0, y + 9.0, 1.0, rgb(190, 150, 116));
        }
        Tile::Water => {
            g.rect(x, y, TS, TS, rgb(50, 110, 200));
            let wv = (time * 2.0 + tx as f32 * 0.7 + ty as f32 * 1.3).sin() * 1.5;
            g.line(x + 2.0, y + 5.0 + wv, x + 7.0, y + 5.0 + wv, 1.0, rgb(120, 180, 240));
            g.line(x + 9.0, y + 11.0 - wv, x + 14.0, y + 11.0 - wv, 1.0, rgb(120, 180, 240));
        }
        Tile::Bush => {
            g.rect(x, y, TS, TS, grass);
            g.circle(x + 8.0, y + 8.5, 6.8, rgb(26, 110, 52));
            g.circle(x + 8.0, y + 8.0, 6.0, rgb(44, 146, 66));
            g.circle(x + 6.0, y + 6.0, 2.0, rgb(90, 190, 100));
        }
        Tile::Cave => {
            g.rect(x, y, TS, TS, rgb(152, 112, 82));
            g.rect(x + 3.0, y + 7.0, 10.0, 9.0, rgb(10, 8, 12));
            g.circle(x + 8.0, y + 7.0, 5.0, rgb(10, 8, 12));
        }
        Tile::Wall if indoors => {
            g.rect(x, y, TS, TS, rgb(86, 58, 36));
            g.line(x, y + 7.5, x + TS, y + 7.5, 1.0, rgb(64, 42, 26));
            g.line(x + 7.5, y, x + 7.5, y + 7.5, 1.0, rgb(64, 42, 26));
            g.line(x + 3.5, y + 7.5, x + 3.5, y + TS, 1.0, rgb(64, 42, 26));
        }
        Tile::Floor if indoors => {
            g.rect(x, y, TS, TS, floor);
            g.line(x, y + 3.5, x + TS, y + 3.5, 1.0, rgb(100, 66, 40));
            g.line(x, y + 11.5, x + TS, y + 11.5, 1.0, rgb(100, 66, 40));
            g.line(x + ((h % 12) as f32 + 2.0), y + 3.5, x + ((h % 12) as f32 + 2.0), y + 11.5, 1.0, rgb(100, 66, 40));
        }
        Tile::Wall => {
            g.rect(x, y, TS, TS, rgb(72, 76, 100));
            let c = rgb(52, 56, 78);
            g.line(x, y + 5.5, x + TS, y + 5.5, 1.0, c);
            g.line(x, y + 10.5, x + TS, y + 10.5, 1.0, c);
            g.line(x + 5.5, y, x + 5.5, y + 5.5, 1.0, c);
            g.line(x + 11.5, y + 5.5, x + 11.5, y + 10.5, 1.0, c);
            g.line(x + 3.5, y + 10.5, x + 3.5, y + TS, 1.0, c);
        }
        Tile::Floor => {
            g.rect(x, y, TS, TS, floor);
            g.rect_lines(x, y, TS, TS, 0.5, rgb(58, 64, 86));
            if h % 7 == 0 {
                g.rect(x + 4.0, y + 9.0, 2.0, 1.0, rgb(62, 68, 90));
            }
        }
        Tile::Block => {
            g.rect(x, y, TS, TS, floor);
            g.rect(x + 1.0, y + 1.0, 14.0, 14.0, rgb(84, 90, 116));
            g.rect(x + 1.0, y + 1.0, 14.0, 2.0, rgb(128, 134, 162));
            g.rect(x + 1.0, y + 13.0, 14.0, 2.0, rgb(56, 60, 80));
        }
        Tile::Locked => {
            g.rect(x, y, TS, TS, rgb(72, 76, 100));
            g.rect(x + 1.0, y + 1.0, 14.0, 14.0, rgb(132, 86, 40));
            g.rect_lines(x + 1.0, y + 1.0, 14.0, 14.0, 1.0, rgb(84, 52, 24));
            g.circle(x + 8.0, y + 7.0, 2.0, rgb(20, 14, 10));
            g.rect(x + 7.2, y + 7.0, 1.6, 4.0, rgb(20, 14, 10));
        }
        Tile::Cracked => {
            if kind == MapKind::Overworld {
                g.rect(x, y, TS, TS, rgb(152, 112, 82));
                g.tri((x, y + TS), (x + 8.0, y + 2.0), (x + TS, y + TS), rgb(122, 86, 62));
            } else {
                g.rect(x, y, TS, TS, rgb(72, 76, 100));
            }
            let c = rgb(30, 22, 18);
            g.line(x + 8.0, y + 3.0, x + 6.0, y + 7.0, 1.0, c);
            g.line(x + 6.0, y + 7.0, x + 9.0, y + 10.0, 1.0, c);
            g.line(x + 9.0, y + 10.0, x + 7.0, y + 14.0, 1.0, c);
            g.line(x + 6.0, y + 7.0, x + 3.0, y + 8.0, 1.0, c);
            g.line(x + 9.0, y + 10.0, x + 12.0, y + 9.0, 1.0, c);
        }
        Tile::Thicket => {
            ground(g);
            g.circle(x + 8.0, y + 9.0, 7.0, rgb(110, 76, 40));
            g.circle(x + 8.0, y + 8.5, 6.0, rgb(150, 108, 54));
            let c = rgb(84, 54, 28);
            for i in 0..4 {
                let a = i as f32 * 0.8 + (h % 5) as f32 * 0.3;
                g.line(x + 8.0, y + 9.0, x + 8.0 + a.cos() * 7.0, y + 9.0 + a.sin() * 6.5, 1.0, c);
            }
            g.circle(x + 5.0, y + 5.0, 1.0, rgb(196, 150, 80));
        }
        Tile::Boulder => {
            ground(g);
            g.circle(x + 8.0, y + 9.0, 7.5, rgb(70, 66, 74));
            g.circle(x + 8.0, y + 8.0, 7.0, rgb(126, 122, 134));
            g.circle(x + 5.5, y + 5.5, 2.5, rgb(170, 166, 178));
            g.line(x + 9.0, y + 9.0, x + 12.0, y + 12.0, 1.0, rgb(84, 80, 90));
        }
        Tile::EyeStone => {
            if kind == MapKind::Overworld {
                g.rect(x, y, TS, TS, rgb(152, 112, 82));
            } else {
                g.rect(x, y, TS, TS, rgb(72, 76, 100));
            }
            g.rect(x + 2.0, y + 2.0, 12.0, 12.0, rgb(108, 100, 96));
            g.rect_lines(x + 2.0, y + 2.0, 12.0, 12.0, 1.0, rgb(60, 54, 52));
            let blink = (time * 0.7 + (h % 7) as f32) % 4.0 < 0.15;
            if blink {
                g.line(x + 4.0, y + 8.0, x + 12.0, y + 8.0, 1.0, rgb(40, 30, 30));
            } else {
                g.circle(x + 8.0, y + 8.0, 4.0, rgb(240, 236, 220));
                g.circle(x + 8.0, y + 8.0, 2.0, rgb(200, 40, 52));
                g.circle(x + 8.0, y + 8.0, 1.0, rgb(20, 10, 10));
            }
        }
        Tile::DeepWater => {
            g.rect(x, y, TS, TS, rgb(24, 52, 130));
            let wv = (time * 3.0 + tx as f32 * 0.9 + ty as f32 * 1.7).sin() * 2.0;
            g.line(x + 1.0, y + 4.0 + wv, x + 6.0, y + 4.0 + wv, 1.0, rgb(200, 220, 255));
            g.line(x + 8.0, y + 10.0 - wv, x + 14.0, y + 10.0 - wv, 1.0, rgb(90, 130, 210));
        }
        Tile::Dock => {
            g.rect(x, y, TS, TS, rgb(50, 110, 200));
            g.rect(x + 1.0, y, 14.0, TS, rgb(150, 100, 56));
            for i in 0..4 {
                let py = y + i as f32 * 4.0 + 3.5;
                g.line(x + 1.0, py, x + 15.0, py, 1.0, rgb(104, 66, 34));
            }
            g.rect(x, y, 2.0, TS, rgb(90, 56, 30));
            g.rect(x + 14.0, y, 2.0, TS, rgb(90, 56, 30));
        }
        Tile::Hut => {
            g.rect(x, y, TS, TS, grass);
            g.rect(x + 2.0, y + 7.0, 12.0, 9.0, rgb(214, 180, 120));
            g.tri((x - 1.0, y + 8.0), (x + 8.0, y), (x + 17.0, y + 8.0), rgb(170, 52, 46));
            g.line(x - 1.0, y + 8.0, x + 17.0, y + 8.0, 1.0, rgb(110, 30, 26));
            g.rect(x + 6.0, y + 10.0, 4.0, 6.0, rgb(52, 30, 20));
            g.rect(x + 3.0, y + 10.0, 2.0, 2.0, rgb(255, 230, 140));
        }
        Tile::Stairs => {
            g.rect(x, y, TS, TS, rgb(24, 26, 36));
            for i in 0..4 {
                let k = i as f32;
                g.rect(x + 1.0 + k, y + 2.0 + k * 3.5, 14.0 - k * 2.0, 2.0, rgb(110 - i * 18, 116 - i * 18, 140 - i * 18));
            }
        }
    }
}

fn draw_heart(g: &Gfx, x: f32, y: f32, c: Color) {
    g.circle(x + 2.0, y + 2.0, 2.1, c);
    g.circle(x + 5.0, y + 2.0, 2.1, c);
    g.tri((x - 0.1, y + 2.6), (x + 7.1, y + 2.6), (x + 3.5, y + 6.8), c);
}

fn draw_half_heart(g: &Gfx, x: f32, y: f32, c: Color) {
    g.circle(x + 2.0, y + 2.0, 2.1, c);
    g.rect(x + 2.0, y - 0.1, 1.5, 3.0, c);
    g.tri((x - 0.1, y + 2.6), (x + 3.5, y + 2.6), (x + 3.5, y + 6.8), c);
}

fn draw_gem(g: &Gfx, x: f32, y: f32, s: f32, c: Color) {
    g.tri((x - s * 0.6, y), (x + s * 0.6, y), (x, y - s), c);
    g.tri((x - s * 0.6, y), (x + s * 0.6, y), (x, y + s), with_alpha(Color::new(c.r * 0.7, c.g * 0.7, c.b * 0.7, 1.0), 1.0));
}

fn draw_pickup(g: &Gfx, sp: &Sprites, cam: (f32, f32), pk: &Pickup, time: f32) {
    if let Some(l) = pk.life {
        if l < 3.0 && (time * 12.0) as i32 % 2 == 0 {
            return;
        }
    }
    let (x, y) = to_screen(cam, pk.pos);
    let bob = ((time * 3.0).sin() * 1.0).round();
    match pk.kind {
        ItemKind::Key => g.sprite_c(sp, "key", x, y + bob, false, 0.0, false),
        ItemKind::HeartContainer => {
            g.circle(x, y, 7.5, rgba(255, 120, 140, 50));
            g.sprite_c(sp, "heart_container", x, y + bob, false, 0.0, false);
        }
        ItemKind::Gem => g.sprite_c(sp, "gem", x, y + bob, false, 0.0, false),
        ItemKind::Sword => {
            g.circle(x, y, 7.5, rgba(255, 255, 200, (60.0 + 40.0 * (time * 4.0).sin()) as u8));
            g.sprite_c(sp, "sword", x, y + bob, false, 0.0, false);
        }
        ItemKind::Heart => g.sprite_c(sp, "heart", x, y + bob, false, 0.0, false),
        ItemKind::Shard => {
            let glow = 8.0 + (time * 4.0).sin() * 2.0;
            g.circle(x, y, glow, rgba(255, 210, 90, 70));
            g.sprite_c(sp, "shard", x, y + bob, false, 0.0, false);
        }
        ItemKind::Bombs | ItemKind::MagicJar | ItemKind::Elixir => g.sprite_c(sp, pk.kind.sprite(), x, y + bob, false, 0.0, false),
        k => {
            // a treasure: it shines
            g.circle(x, y, 8.0, rgba(255, 255, 200, (50.0 + 40.0 * (time * 4.0).sin()) as u8));
            g.sprite_c(sp, k.sprite(), x, y + bob, false, 0.0, false);
        }
    }
}

fn draw_enemy(g: &Gfx, sp: &Sprites, cam: (f32, f32), e: &Enemy, time: f32, boss_sprite: &str) {
    let (x, y) = to_screen(cam, e.pos);
    if e.spawn_t > 0.0 {
        let k = 1.0 - e.spawn_t / SPAWN_TIME.max(e.spawn_t);
        g.circle(x, y, 2.0 + 6.0 * k, rgba(220, 220, 230, (200.0 * (1.0 - k * 0.6)) as u8));
        return;
    }
    let flash = e.hurt_t > 0.0 && (time * 30.0) as i32 % 2 == 0;
    let frame = |speed: f32| if (e.anim * speed) as i32 % 2 == 0 { 0 } else { 1 };
    match e.kind {
        EnemyKind::Blob => g.sprite_c(sp, &format!("blob_{}", frame(4.0)), x, y - 1.0, false, 0.0, flash),
        EnemyKind::Spitter => {
            let (name, flip) = match e.dir {
                Dir::Down => ("spitter_down", false),
                Dir::Up => ("spitter_up", false),
                Dir::Left => ("spitter_left", false),
                Dir::Right => ("spitter_left", true),
            };
            g.sprite_c(sp, name, x, y - 1.0, flip, 0.0, flash);
        }
        EnemyKind::Bat => g.sprite_c(sp, &format!("bat_{}", frame(10.0)), x, y - 2.0, false, 0.0, flash),
        EnemyKind::Boss => {
            let bob = if (e.anim * 3.0) as i32 % 2 == 0 { 0.0 } else { 1.0 };
            if e.charge_t > 0.0 {
                g.circle_lines(x, y, 17.0, 1.0, rgba(255, 120, 60, 160));
            }
            // a guardian is a core plus parts: draw the ones behind it (farthest first), then it, then the rest
            let core = e.rig.as_ref().map(|r| r.core.as_str()).unwrap_or(boss_sprite);
            let part = |i: usize| {
                let Some(d) = e.rig.as_ref().map(|r| &r.parts[i]) else { return };
                if !e.part_alive(i) {
                    return;
                }
                let (px, py) = to_screen(cam, e.part_pos(i));
                let hurt = e.parts[i].hurt_t > 0.0 && (time * 30.0) as i32 % 2 == 0;
                g.sprite_c(sp, &d.sprite, px, py, d.flip, 0.0, hurt || flash);
            };
            let n = e.parts.len();
            let behind = |i: &usize| e.rig.as_ref().map(|r| r.parts[*i].behind).unwrap_or(false);
            for i in (0..n).rev().filter(behind) {
                part(i);
            }
            g.sprite_c(sp, core, x, y - 2.0 + bob, false, 0.0, flash);
            for i in (0..n).filter(|i| !behind(i)) {
                part(i);
            }
            if e.shields_left() > 0 && (time * 4.0) as i32 % 2 == 0 {
                g.circle_lines(x, y - 2.0, 13.0, 0.75, rgba(200, 220, 255, 90)); // shielded shimmer
            }
            // health bar
            let frac = e.hp.max(0) as f32 / e.max_hp.max(1) as f32;
            g.rect(x - 14.0, y - 22.0, 28.0, 3.0, rgba(0, 0, 0, 180));
            g.rect(x - 14.0, y - 22.0, 28.0 * frac, 3.0, rgb(240, 60, 60));
        }
    }
}

fn draw_player(g: &Gfx, sp: &Sprites, cam: (f32, f32), p: &Player, time: f32, phase: &Phase) {
    let (x, y) = to_screen(cam, p.pos);
    if let Phase::Dying { t } = phase {
        // spin while falling
        let order = ["wren_down_0", "wren_left_0", "wren_up_0", "wren_left_0"];
        let i = (t * 10.0) as usize % 4;
        g.sprite_c(sp, order[i], x, y - 1.0, i == 3, 0.0, false);
        return;
    }
    if p.rafting.is_some() {
        g.sprite_c(sp, "raft", x, y + 3.0, false, 0.0, false);
    }
    if p.invuln_t > 0.0 && (time * 20.0) as i32 % 2 == 0 {
        return;
    }
    let step = if (p.walk_t * 8.0) as i32 % 2 == 0 { 0 } else { 1 };
    let (body, flip) = match p.facing {
        Dir::Down => (format!("wren_down_{step}"), false),
        Dir::Up => (format!("wren_up_{step}"), false),
        Dir::Left => (format!("wren_left_{step}"), false),
        Dir::Right => (format!("wren_left_{step}"), true),
    };
    let attacking = p.attack_t > 0.0 && p.has_sword;
    let d = p.facing.vec();
    let rot = match p.facing {
        Dir::Up => 0.0,
        Dir::Right => std::f32::consts::FRAC_PI_2,
        Dir::Down => std::f32::consts::PI,
        Dir::Left => -std::f32::consts::FRAC_PI_2,
    };
    let sword = if p.sunsteel { "sunsteel_blade" } else { "sword" };
    let blade = |g: &Gfx| g.sprite_c(sp, sword, x + d.x * 12.0, y + d.y * 12.0, false, rot, false);
    if p.swimming {
        g.sprite_top(sp, &body, x, y - 1.0, flip, 0.62);
        let ripple = (time * 6.0).sin() * 1.0;
        g.line(x - 7.0 - ripple, y + 3.5, x + 7.0 + ripple, y + 3.5, 1.0, rgb(170, 220, 255));
        return;
    }
    if attacking && p.facing == Dir::Up {
        blade(g); // behind her when swinging away from the viewer
    }
    g.sprite_c(sp, &body, x, y - 1.0, flip, 0.0, false);
    if attacking && p.facing != Dir::Up {
        blade(g);
    }
    // the shield rides on her arm, facing the way she looks
    let lvl = p.shield_level();
    if lvl > 0 && !attacking && p.facing != Dir::Up {
        let (face, rim) = if lvl == 2 { (rgb(200, 210, 226), rgb(236, 192, 64)) } else { (rgb(150, 100, 56), rgb(84, 52, 24)) };
        let (sx, sy, sw, sh) = match p.facing {
            Dir::Down => (x - 8.0, y - 1.0, 5.0, 8.0),
            Dir::Left => (x - 8.0, y - 2.0, 4.0, 8.0),
            _ => (x + 4.0, y - 2.0, 4.0, 8.0),
        };
        g.rect(sx, sy, sw, sh, face);
        g.rect_lines(sx, sy, sw, sh, 1.0, rim);
    }
    // holding up the item she just used
    if p.item_t > 0.0 {
        if let Some(gr) = p.selected {
            g.sprite_c(sp, gr.sprite(), x + d.x * 9.0, y + d.y * 9.0 - 2.0, false, 0.0, false);
        }
    }
}

fn draw_hud(g: &Gfx, w: &World, time: f32, sp: &Sprites) {
    let p = &w.player;
    g.rect(0.0, 0.0, VW, HUD_H, rgb(14, 14, 22));
    g.line(0.0, HUD_H - 0.5, VW, HUD_H - 0.5, 1.0, rgb(60, 60, 80));

    // life
    g.text("-LIFE-", 10.0, 11.0, 8.0, rgb(232, 60, 80));
    let hearts = (p.max_hp + 1) / 2;
    for i in 0..hearts {
        let (col, row) = (i % 8, i / 8);
        let (hx, hy) = (10.0 + col as f32 * 9.0, 16.0 + row as f32 * 9.0);
        draw_heart(g, hx, hy, rgb(70, 30, 40));
        let left = p.hp - i * 2;
        if left >= 2 {
            draw_heart(g, hx, hy, rgb(232, 40, 70));
        } else if left == 1 {
            draw_half_heart(g, hx, hy, rgb(232, 40, 70));
        }
    }
    g.text(w.map().place_name(w.room), 10.0, 43.0, 7.0, rgb(150, 150, 170));

    // magic
    let max_mp = p.max_mp();
    if max_mp > 0 {
        g.rect(10.0, 34.0, max_mp as f32 * 5.0 + 1.0, 4.0, rgb(30, 34, 70));
        g.rect(10.5, 34.5, p.mp as f32 * 5.0, 3.0, rgb(90, 160, 255));
        g.rect_lines(10.0, 34.0, max_mp as f32 * 5.0 + 1.0, 4.0, 0.5, rgb(120, 120, 150));
    }

    // supplies
    g.sprite_c(sp, "gem", 92.0, 10.0, false, 0.0, false);
    g.text(&format!("x{}", p.gems), 98.0, 14.0, 8.0, WHITE);
    g.sprite_c(sp, "key", 92.0, 23.0, false, 0.0, false);
    g.text(&format!("x{}", p.keys), 98.0, 27.0, 8.0, WHITE);
    if p.has(ItemKind::BombSatchel) {
        g.sprite_c(sp, "bomb", 92.0, 36.0, false, 0.0, false);
        g.text(&format!("x{}", p.bombs), 98.0, 40.0, 8.0, WHITE);
    }

    // sword (J) and item (K) boxes
    g.rect_lines(120.0, 6.0, 17.0, 24.0, 1.0, rgb(120, 120, 150));
    if p.has_sword {
        let sword = if p.sunsteel { "sunsteel_blade" } else { "sword" };
        g.sprite_c(sp, sword, 128.5, 18.0, false, 0.0, false);
    }
    g.text_center("J", 128.5, 38.0, 7.0, rgb(150, 150, 170));
    g.rect_lines(140.0, 6.0, 17.0, 24.0, 1.0, rgb(120, 120, 150));
    if let Some(gr) = p.selected {
        g.sprite_c(sp, gr.sprite(), 148.5, 18.0, false, 0.0, false);
        let cost = gr.mp_cost();
        let dim = cost > p.mp || (gr == crate::entities::Gear::Bombs && p.bombs == 0);
        if dim {
            g.rect(141.0, 7.0, 15.0, 22.0, rgba(14, 14, 22, 150));
        }
    }
    g.text_center("K", 148.5, 38.0, 7.0, rgb(150, 150, 170));
    // little marks for the shield and other gear worn
    let worn: Vec<(ItemKind, Color)> = [
        (ItemKind::TowerShield, rgb(200, 210, 226)),
        (ItemKind::Buckler, rgb(150, 100, 56)),
        (ItemKind::Flippers, rgb(40, 160, 190)),
        (ItemKind::Raft, rgb(120, 76, 42)),
        (ItemKind::StrengthRing, rgb(236, 192, 64)),
    ]
    .into_iter()
    .filter(|(k, _)| p.has(*k) && !(*k == ItemKind::Buckler && p.has(ItemKind::TowerShield)))
    .collect();
    for (i, (_, c)) in worn.iter().enumerate() {
        g.rect(121.0 + i as f32 * 7.0, 42.0, 5.0, 4.0, *c);
    }

    // shards
    g.text("SHARDS", 162.0, 11.0, 7.0, rgb(255, 214, 102));
    for i in 0..w.total_shards {
        let c = if i < w.shards.len() { rgb(255, 206, 64) } else { rgb(60, 56, 40) };
        let (col, row) = (i % 5, i / 5);
        if i < w.shards.len() {
            g.sprite_c(sp, "shard", 165.0 + col as f32 * 7.0, 21.0 + row as f32 * 11.0, false, 0.0, false);
        } else {
            draw_gem(g, 165.0 + col as f32 * 7.0, 21.0 + row as f32 * 11.0, 3.4, c);
        }
    }

    // minimap
    let map = w.map();
    let (mx, my, mw, mh) = (200.0, 7.0, 48.0, 32.0);
    g.rect(mx, my, mw, mh, rgb(36, 40, 56));
    let cw = mw / map.rooms_w as f32;
    let ch = mh / map.rooms_h as f32;
    // small grids get separated cells; the 16x8 overworld is drawn edge to edge
    let gap = if cw >= 6.0 { 1.0 } else { 0.0 };
    for ry in 0..map.rooms_h {
        for rx in 0..map.rooms_w {
            if !map.room_used((rx, ry)) {
                continue;
            }
            let here = (rx, ry) == w.room;
            let c = if here {
                if (time * 3.0) as i32 % 2 == 0 { rgb(120, 220, 120) } else { rgb(80, 180, 90) }
            } else if map.kind != MapKind::Overworld {
                rgb(70, 76, 110)
            } else {
                rgb(56, 100, 64)
            };
            g.rect(mx + rx as f32 * cw + gap, my + ry as f32 * ch + gap, cw - 2.0 * gap, ch - 2.0 * gap, c);
        }
    }
    g.rect_lines(mx, my, mw, mh, 1.0, rgb(120, 120, 150));
}
