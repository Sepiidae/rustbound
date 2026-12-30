//! World state and gameplay rules.

use std::collections::HashSet;

use crate::entities::*;
use crate::guardians::{self, Rig};
use crate::input::{Button, Input};
use crate::json::{obj, Value};
use crate::map::{self, Map, MapKind, Marker, Ware, WareKind, ROOM_H, ROOM_W};
use crate::math::{r2, tile_center, v2, Aabb, V2};
use crate::physics::{collides, corner_assist, move_entity};
use crate::rng::Rng;
use crate::tiles::Tile;

pub const SLIDE_TIME: f32 = 0.5;
pub const FADE_TIME: f32 = 0.35;
pub const DEATH_TIME: f32 = 1.4;
pub const PLAYER_SPEED: f32 = 5.0;
pub const SWIM_SPEED: f32 = 3.2;
pub const RAFT_SPEED: f32 = 4.5;
/// Frost freezes every foe within this many tiles.
pub const FROST_RANGE: f32 = 4.5;

#[derive(Clone, Debug)]
pub enum Phase {
    Playing,
    Slide { from: (i32, i32), to: (i32, i32), t: f32 },
    WarpOut { target: String, tx: i32, ty: i32, t: f32 },
    WarpIn { t: f32 },
    Dying { t: f32 },
}

impl Phase {
    pub fn name(&self) -> &'static str {
        match self {
            Phase::Playing => "playing",
            Phase::Slide { .. } => "room_transition",
            Phase::WarpOut { .. } | Phase::WarpIn { .. } => "warping",
            Phase::Dying { .. } => "dying",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tint {
    White,
    Fire,
    Ice,
    Heal,
}

pub struct Effect {
    pub pos: V2,
    pub t: f32,
    pub big: bool,
    pub tint: Tint,
}

impl Effect {
    pub fn new(pos: V2, big: bool) -> Effect {
        Effect { pos, t: 0.0, big, tint: Tint::White }
    }
    pub fn tinted(pos: V2, big: bool, tint: Tint) -> Effect {
        Effect { pos, t: 0.0, big, tint }
    }
}

pub type Place = (String, i32, i32);

pub struct World {
    pub maps: Vec<Map>,
    /// How each guardian is assembled from parts (art/guardians.rig).
    pub rigs: Vec<Rig>,
    pub cur: usize,
    pub player: Player,
    pub room: (i32, i32),
    pub enemies: Vec<Enemy>,
    pub projectiles: Vec<Projectile>,
    /// Wren's arrows, boomerang, Ember bolts and bombs.
    pub shots: Vec<Shot>,
    pub pickups: Vec<Pickup>,
    pub effects: Vec<Effect>,
    pub phase: Phase,
    pub rng: Rng,
    /// Unlocked door tiles (map, x, y).
    pub opened: HashSet<Place>,
    /// Placed items already taken (map, x, y).
    pub collected: HashSet<Place>,
    /// Maps whose boss is defeated.
    pub bosses: HashSet<String>,
    /// Maps whose Sunstone Shard was claimed.
    pub shards: HashSet<String>,
    pub total_shards: usize,
    pub respawn: Place,
    pub warp_armed: bool,
    /// Set once she steps off a ware, so standing on one buys it only once.
    pub ware_armed: bool,
    /// The raft has left the dock (it stops at the next dry land).
    pub raft_afloat: bool,
    pub message: Option<(String, f32)>,
    pub playtime: f64,
    pub anim: f32,
    pub game_over: bool,
    pub won: bool,
    pub victory_shown: bool,
    /// Debug: she takes no damage (set by the `god` control command).
    pub god: bool,
}

fn pick_facing(cur: Dir, mv: V2) -> Dir {
    let h = if mv.x < 0.0 { Some(Dir::Left) } else if mv.x > 0.0 { Some(Dir::Right) } else { None };
    let v = if mv.y < 0.0 { Some(Dir::Up) } else if mv.y > 0.0 { Some(Dir::Down) } else { None };
    match (h, v) {
        (Some(h), Some(v)) => {
            if cur == h || cur == v {
                cur
            } else {
                h
            }
        }
        (Some(h), None) => h,
        (None, Some(v)) => v,
        (None, None) => cur,
    }
}

impl World {
    pub fn new_game() -> World {
        let maps = map::load_all();
        let total_shards = maps.iter().filter(|m| m.has_boss()).count();
        let cur = maps.iter().position(|m| m.id == "overworld").expect("overworld map");
        let (sx, sy) = maps[cur].player_start().unwrap_or((1, 1));
        let seed = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos() as u64)
            .unwrap_or(12345);
        let mut w = World {
            room: maps[cur].room_of(tile_center(sx, sy)),
            maps,
            rigs: guardians::load(),
            cur,
            player: Player::new(tile_center(sx, sy)),
            enemies: Vec::new(),
            projectiles: Vec::new(),
            shots: Vec::new(),
            pickups: Vec::new(),
            effects: Vec::new(),
            phase: Phase::WarpIn { t: 0.0 },
            rng: Rng::new(seed),
            opened: HashSet::new(),
            collected: HashSet::new(),
            bosses: HashSet::new(),
            shards: HashSet::new(),
            total_shards,
            respawn: ("overworld".to_string(), sx, sy),
            warp_armed: false,
            ware_armed: false,
            raft_afloat: false,
            message: None,
            playtime: 0.0,
            anim: 0.0,
            game_over: false,
            won: false,
            victory_shown: false,
            god: false,
        };
        w.spawn_room();
        w.show_message("Greenreach Meadow. A blade glints in the grass nearby...", 3.5);
        w
    }

    pub fn map(&self) -> &Map {
        &self.maps[self.cur]
    }

    pub fn map_index(&self, id: &str) -> Option<usize> {
        self.maps.iter().position(|m| m.id == id)
    }

    pub fn show_message(&mut self, s: impl Into<String>, secs: f32) {
        self.message = Some((s.into(), secs));
    }

    /// Place the player on a map (used by warps, respawns and loading).
    pub fn enter_map(&mut self, id: &str, pos: V2) {
        let Some(i) = self.map_index(id) else { return };
        self.cur = i;
        self.player.pos = pos;
        self.player.knock_t = 0.0;
        self.player.attack_t = 0.0;
        self.player.rafting = None;
        self.player.swimming = false;
        self.room = self.maps[i].room_of(pos);
        self.warp_armed = false;
        self.ware_armed = false;
        self.spawn_room();
        match self.maps[i].greeting.clone() {
            Some(g) => {
                let g = g.replace("{hint}", &self.hint());
                self.show_message(g, 4.5);
            }
            None => {
                let name = self.maps[i].place_name(self.room).to_string();
                self.show_message(name, 2.0);
            }
        }
    }

    /// Debug: jump straight to a tile of any map, ready to play.
    pub fn debug_warp(&mut self, id: &str, x: i32, y: i32) -> Result<(), String> {
        let i = self.map_index(id).ok_or_else(|| format!("no map '{id}'"))?;
        let m = &self.maps[i];
        if x < 0 || y < 0 || x >= m.width || y >= m.height {
            return Err(format!("{x},{y} is outside {id} ({}x{})", m.width, m.height));
        }
        self.enter_map(id, tile_center(x, y));
        self.phase = Phase::Playing;
        self.player.facing = self.arrival_facing();
        Ok(())
    }

    /// Debug: hand her an item as if she had picked it up.
    pub fn debug_give(&mut self, kind: ItemKind) {
        self.collect(Pickup { kind, pos: self.player.pos, origin: None, life: None });
    }

    /// Facing on arrival: into the room for dungeons and interiors, down outdoors.
    pub fn arrival_facing(&self) -> Dir {
        if self.map().kind == MapKind::Overworld { Dir::Down } else { Dir::Up }
    }

    /// Re-apply persistent world changes (opened doors) to freshly loaded maps.
    pub fn apply_persistent(&mut self) {
        for (m, x, y) in self.opened.clone() {
            if let Some(i) = self.map_index(&m) {
                let t = self.maps[i].tile(x, y);
                if t == Tile::Locked || t.is_gate() {
                    let open = self.maps[i].cleared_tile(x, y);
                    self.maps[i].set_tile(x, y, open);
                }
            }
        }
        self.won = self.shards.len() >= self.total_shards;
        self.victory_shown = self.won;
    }

    pub fn spawn_room(&mut self) {
        self.enemies.clear();
        self.projectiles.clear();
        self.shots.clear();
        self.pickups.clear();
        self.effects.clear();
        let map = &self.maps[self.cur];
        let id = map.id.clone();
        let (rx, ry) = self.room;
        let boss_done = self.bosses.contains(&id);
        for &(x, y, marker) in &map.spawns {
            if x / ROOM_W != rx || y / ROOM_H != ry {
                continue;
            }
            let pos = tile_center(x, y);
            match marker {
                Marker::Enemy(EnemyKind::Boss) if boss_done => {
                    if !self.shards.contains(&id) {
                        self.pickups.push(Pickup { kind: ItemKind::Shard, pos, origin: None, life: None });
                    }
                }
                Marker::Enemy(k) => {
                    let mut e = Enemy::new(k, pos, &mut self.rng);
                    if k == EnemyKind::Boss {
                        if let Some(hp) = map.boss_hp {
                            e.hp = hp;
                            e.max_hp = hp;
                        }
                        if let Some(rig) = self.rigs.iter().find(|r| r.map == id) {
                            e = e.with_rig(rig.clone(), &mut self.rng);
                        }
                    }
                    self.enemies.push(e);
                }
                Marker::Item(k) => {
                    if !self.collected.contains(&(id.clone(), x, y)) {
                        self.pickups.push(Pickup { kind: k, pos, origin: Some((x, y)), life: None });
                    }
                }
                Marker::PlayerStart => {}
            }
        }
    }

    pub fn continue_after_death(&mut self) {
        self.player.hp = START_HP.min(self.player.max_hp);
        self.player.invuln_t = 1.5;
        self.game_over = false;
        let (id, x, y) = self.respawn.clone();
        self.enter_map(&id, tile_center(x, y));
        self.player.facing = self.arrival_facing();
        self.phase = Phase::WarpIn { t: 0.0 };
    }

    pub fn update(&mut self, input: &Input, dt: f32) {
        self.anim += dt;
        if let Some((_, t)) = &mut self.message {
            *t -= dt;
            if *t <= 0.0 {
                self.message = None;
            }
        }
        for e in &mut self.effects {
            e.t += dt;
        }
        self.effects.retain(|e| e.t < 0.35);

        match self.phase.clone() {
            Phase::Playing => {
                self.playtime += dt as f64;
                self.update_playing(input, dt);
            }
            Phase::Slide { from, to, t } => {
                let t = t + dt / SLIDE_TIME;
                if t >= 1.0 {
                    let before = self.map().region_name(from).map(str::to_string);
                    self.room = to;
                    self.spawn_room();
                    self.phase = Phase::Playing;
                    if let Some(r) = self.map().region_name(to) {
                        if before.as_deref() != Some(r) {
                            let r = r.to_string();
                            self.show_message(r, 2.0);
                        }
                    }
                } else {
                    self.phase = Phase::Slide { from, to, t };
                }
            }
            Phase::WarpOut { target, tx, ty, t } => {
                let t = t + dt / FADE_TIME;
                if t >= 1.0 {
                    self.enter_map(&target, tile_center(tx, ty));
                    self.player.facing = self.arrival_facing();
                    // dying in a shop or den sends you back outside, not into it
                    if self.map().kind != MapKind::Interior {
                        self.respawn = (target, tx, ty);
                    }
                    self.phase = Phase::WarpIn { t: 0.0 };
                } else {
                    self.phase = Phase::WarpOut { target, tx, ty, t };
                }
            }
            Phase::WarpIn { t } => {
                let t = t + dt / FADE_TIME;
                self.phase = if t >= 1.0 { Phase::Playing } else { Phase::WarpIn { t } };
            }
            Phase::Dying { t } => {
                let t = t + dt;
                if t >= DEATH_TIME {
                    self.game_over = true;
                }
                self.phase = Phase::Dying { t };
            }
        }
    }

    fn update_playing(&mut self, input: &Input, dt: f32) {
        self.player.attack_t = (self.player.attack_t - dt).max(0.0);
        self.player.invuln_t = (self.player.invuln_t - dt).max(0.0);
        self.player.item_t = (self.player.item_t - dt).max(0.0);
        let max_mp = self.player.max_mp();
        if self.player.mp < max_mp {
            self.player.mp_t += dt;
            if self.player.mp_t >= MP_REGEN {
                self.player.mp_t = 0.0;
                self.player.mp += 1;
            }
        }
        self.player.mp = self.player.mp.min(max_mp);

        if input.pressed(Button::NextItem) {
            self.cycle_gear();
        }
        let busy = self.player.rafting.is_some() || self.player.swimming;
        if input.pressed(Button::Attack) {
            if busy {
                // can't swing while swimming or sailing
            } else if self.player.has_sword {
                if self.player.attack_t <= 0.0 && self.player.knock_t <= 0.0 && self.player.item_t <= 0.0 {
                    self.player.attack_t = ATTACK_TIME;
                }
            } else if self.message.is_none() {
                self.show_message("You have nothing to swing. Find a blade!", 2.0);
            }
        }
        if input.pressed(Button::Item) && !busy && self.player.attack_t <= 0.0 && self.player.knock_t <= 0.0 {
            self.use_item();
        }

        // ---- movement
        let mv = input.move_vec();
        let moving = mv.x != 0.0 || mv.y != 0.0;
        let blocks = self.player_blocks();
        if let Some(d) = self.player.rafting {
            self.sail(d, dt);
        } else if self.player.knock_t > 0.0 {
            self.player.knock_t -= dt;
            let d = self.player.knock * dt;
            move_entity(&self.maps[self.cur], &mut self.player.pos, PLAYER_HALF, d, blocks, None);
        } else if moving && self.player.attack_t <= 0.0 && self.player.item_t <= 0.0 {
            self.player.facing = pick_facing(self.player.facing, mv);
            self.player.walk_t += dt;
            let step = if self.player.swimming { SWIM_SPEED } else { PLAYER_SPEED } * dt;
            let d = mv.norm() * step;
            let map = &self.maps[self.cur];
            let (bx, by) = move_entity(map, &mut self.player.pos, PLAYER_HALF, d, blocks, None);
            if bx && mv.y == 0.0 {
                corner_assist(map, &mut self.player.pos, PLAYER_HALF, true, d.x, step);
            }
            if by && mv.x == 0.0 {
                corner_assist(map, &mut self.player.pos, PLAYER_HALF, false, d.y, step);
            }
            if bx || by {
                self.on_bump();
            }
        }
        let (cx, cy) = (self.player.pos.x.floor() as i32, self.player.pos.y.floor() as i32);
        self.player.swimming = self.player.rafting.is_none() && self.map().tile(cx, cy) == Tile::Water;

        // ---- sword
        if let Some(sb) = self.player.sword_box() {
            self.sword_strike(sb);
        }

        // ---- Wren's shots
        self.update_shots(dt);

        // ---- enemies & projectiles
        let target = self.player.pos;
        {
            let map = &self.maps[self.cur];
            let bounds = map.room_rect(self.room);
            let mut spawned = Vec::new();
            for e in self.enemies.iter_mut() {
                e.update(dt, map, bounds, target, &mut self.rng, &mut spawned);
            }
            self.projectiles.extend(spawned);
            for p in self.projectiles.iter_mut() {
                p.update(dt, map, bounds);
            }
        }
        self.projectiles.retain(|p| p.life > 0.0);
        let mut killed = Vec::new();
        self.enemies.retain(|e| {
            if e.hp <= 0 {
                killed.push((e.kind, e.pos));
                false
            } else {
                true
            }
        });
        for (k, pos) in killed {
            self.on_enemy_killed(k, pos);
        }

        // ---- damage to the player
        if self.player.invuln_t <= 0.0 {
            let hb = self.player.hitbox();
            let mut hit: Option<(i32, V2)> = None;
            'touch: for e in &self.enemies {
                if !e.active() {
                    continue;
                }
                if hb.hits(&e.hitbox()) {
                    hit = Some((e.kind.damage(), e.pos));
                    break;
                }
                for i in 0..e.parts.len() {
                    if e.part_alive(i) && hb.hits(&e.part_hitbox(i)) {
                        hit = Some((e.kind.damage(), e.part_pos(i)));
                        break 'touch;
                    }
                }
            }
            if hit.is_none() {
                let mut blocked = Vec::new();
                for p in self.projectiles.iter_mut() {
                    if !hb.hits(&p.hitbox()) {
                        continue;
                    }
                    if self.player.blocks_shot(p.pos, p.vel, p.big) {
                        p.life = 0.0;
                        blocked.push(p.pos);
                        continue;
                    }
                    hit = Some((p.damage, p.pos - p.vel * 0.1));
                    p.life = 0.0;
                    break;
                }
                for at in blocked {
                    self.effects.push(Effect::tinted(at, false, Tint::Ice));
                }
            }
            if let Some((dmg, src)) = hit {
                self.hurt_player(dmg, src);
            }
        }
        if matches!(self.phase, Phase::Dying { .. }) {
            return;
        }

        // ---- pickups
        let hb = self.player.hitbox();
        let mut got = Vec::new();
        self.pickups.retain_mut(|pk| {
            if let Some(l) = &mut pk.life {
                *l -= dt;
                if *l <= 0.0 {
                    return false;
                }
            }
            if hb.hits(&Aabb::centered(pk.pos, 0.3, 0.3)) {
                got.push(pk.clone());
                false
            } else {
                true
            }
        });
        for pk in got {
            self.collect(pk);
        }

        // ---- shops, dens and springs
        let (tx, ty) = (self.player.pos.x.floor() as i32, self.player.pos.y.floor() as i32);
        match self.map().ware_at(tx, ty).cloned() {
            Some(w) => {
                if self.ware_armed {
                    self.ware_armed = false;
                    self.buy(w);
                }
            }
            None => self.ware_armed = true,
        }

        // ---- leaving the room
        let r = self.map().room_of(self.player.pos);
        if r != self.room {
            let push = v2((r.0 - self.room.0) as f32, (r.1 - self.room.1) as f32) * 0.55;
            let np = self.player.pos + push;
            if !collides(self.map(), np, PLAYER_HALF, Tile::solid) {
                self.player.pos = np;
            }
            self.player.knock_t = 0.0;
            self.player.attack_t = 0.0;
            self.enemies.clear();
            self.projectiles.clear();
            self.shots.clear();
            self.pickups.clear();
            self.phase = Phase::Slide { from: self.room, to: r, t: 0.0 };
            return;
        }

        // ---- caves & stairs
        let (tx, ty) = (self.player.pos.x.floor() as i32, self.player.pos.y.floor() as i32);
        if self.map().tile(tx, ty).is_warp() {
            if self.warp_armed {
                if let Some(w) = self.map().warp_at(tx, ty).cloned() {
                    self.warp_armed = false;
                    let seal = self.map_index(&w.target).and_then(|i| self.maps[i].seal);
                    match seal {
                        Some(need) if self.shards.len() < need => {
                            let msg = format!("A seal of light bars the way. Bring {need} Sunstone Shards (you have {}).", self.shards.len());
                            self.show_message(msg, 3.0);
                        }
                        _ => self.phase = Phase::WarpOut { target: w.target, tx: w.tx, ty: w.ty, t: 0.0 },
                    }
                }
            }
        } else {
            self.warp_armed = true;
        }
    }

    /// Hit whatever is inside `hb` for `dmg`. A guardian's parts take the blow first, and its
    /// core can't be hurt while shield parts stand. Returns true if anything was struck.
    fn strike(&mut self, hb: Aabb, dmg: i32, from: V2) -> bool {
        let mut broken = Vec::new();
        let mut clang = false;
        let mut any = false;
        for e in self.enemies.iter_mut() {
            if !e.active() {
                continue;
            }
            let mut struck_part = false;
            for i in 0..e.parts.len() {
                if !e.part_alive(i) || e.parts[i].hurt_t > 0.0 || !hb.hits(&e.part_hitbox(i)) {
                    continue;
                }
                struck_part = true;
                let at = e.part_pos(i);
                let breakable = e.rig.as_ref().map(|r| r.parts[i].breakable()).unwrap_or(false);
                e.parts[i].hurt_t = 0.35;
                self.effects.push(Effect::new(at, false));
                if breakable {
                    e.parts[i].hp -= dmg;
                    if e.parts[i].hp <= 0 {
                        broken.push(at);
                    }
                } else {
                    clang = true;
                }
            }
            any |= struck_part;
            if struck_part || e.hurt_t > 0.0 || !hb.hits(&e.hitbox()) {
                continue;
            }
            any = true;
            if e.shields_left() > 0 {
                e.hurt_t = 0.3;
                clang = true;
                self.effects.push(Effect::new(e.pos, false));
                continue;
            }
            e.hp -= dmg;
            if e.kind == EnemyKind::Boss {
                e.hurt_t = 0.5;
            } else {
                e.hurt_t = 0.35;
                e.stun_t = 0.0;
                e.knock = (e.pos - from).norm() * 10.0;
                e.knock_t = 0.14;
            }
            self.effects.push(Effect::new(e.pos, false));
        }
        for at in broken {
            self.effects.push(Effect::new(at, true));
            if self.rng.chance(0.35) {
                self.pickups.push(Pickup::drop(ItemKind::Heart, at));
            }
        }
        if clang {
            let left = self.enemies.iter().map(|e| e.shields_left()).max().unwrap_or(0);
            let msg = if left > 0 {
                format!("Clang! Break its guarding parts first ({left} left).")
            } else {
                "Clang! That armour can't be broken. Strike the head.".to_string()
            };
            self.show_message(msg, 1.6);
        }
        any
    }

    fn sword_strike(&mut self, sb: Aabb) {
        let dmg = self.player.sword_damage();
        self.strike(sb, dmg, self.player.pos);
        for p in self.projectiles.iter_mut() {
            if !p.big && sb.hits(&p.hitbox()) {
                p.life = 0.0;
                self.effects.push(Effect::new(p.pos, false));
            }
        }
        let (x0, x1) = (sb.x.floor() as i32, (sb.x + sb.w).floor() as i32);
        let (y0, y1) = (sb.y.floor() as i32, (sb.y + sb.h).floor() as i32);
        for ty in y0..=y1 {
            for tx in x0..=x1 {
                if self.maps[self.cur].tile(tx, ty) == Tile::Bush {
                    self.cut_bush(tx, ty);
                }
            }
        }
    }

    fn cut_bush(&mut self, tx: i32, ty: i32) {
        self.maps[self.cur].set_tile(tx, ty, Tile::Grass);
        let pos = tile_center(tx, ty);
        self.effects.push(Effect::new(pos, false));
        let r = self.rng.f();
        if r < 0.15 {
            self.pickups.push(Pickup::drop(ItemKind::Heart, pos));
        } else if r < 0.3 {
            self.pickups.push(Pickup::drop(ItemKind::Gem, pos));
        } else {
            self.maybe_supply_drop(pos, r - 0.3);
        }
    }

    /// Bombs and magic jars drop only once you own something that uses them.
    fn maybe_supply_drop(&mut self, pos: V2, r: f32) {
        if r < 0.08 && self.player.has_gear(Gear::Bombs) {
            self.pickups.push(Pickup::drop(ItemKind::Bombs, pos));
        } else if (0.08..0.16).contains(&r) && self.player.max_mp() > 0 {
            self.pickups.push(Pickup::drop(ItemKind::MagicJar, pos));
        }
    }

    /// Tiles that stop Wren right now (shallow water is open with the flippers).
    fn player_blocks(&self) -> fn(Tile) -> bool {
        if self.player.rafting.is_some() {
            Tile::solid_for_raft
        } else if self.player.has(ItemKind::Flippers) && self.map().kind == MapKind::Overworld {
            // dungeon pools are too cold and deep: no swimming past locked doors
            Tile::solid_for_swimmer
        } else {
            Tile::solid
        }
    }

    /// Clear a gate for good: it becomes the cave it was hiding, or open ground.
    fn clear_gate(&mut self, x: i32, y: i32, tint: Tint) {
        let open = self.maps[self.cur].cleared_tile(x, y);
        self.maps[self.cur].set_tile(x, y, open);
        let id = self.map().id.clone();
        self.opened.insert((id, x, y));
        self.effects.push(Effect::tinted(tile_center(x, y), true, tint));
        if open == Tile::Cave {
            self.show_message("A hidden cave!", 2.0);
        }
    }

    /// Walking into something: locked doors, boulders, docks, and hints for the other gates.
    fn on_bump(&mut self) {
        let probe = self.player.pos + self.player.facing.vec() * (PLAYER_HALF + 0.25);
        let (tx, ty) = (probe.x.floor() as i32, probe.y.floor() as i32);
        let t = self.map().tile(tx, ty);
        let (cx, cy) = (self.player.pos.x.floor() as i32, self.player.pos.y.floor() as i32);
        if self.map().tile(cx, cy) == Tile::Dock && t.is_water() {
            if self.player.has(ItemKind::Raft) {
                self.launch_raft();
            } else if self.message.is_none() {
                self.show_message("A dock. With a raft you could sail from here.", 2.0);
            }
            return;
        }
        let hint = match t {
            Tile::Locked => {
                self.try_unlock(tx, ty);
                return;
            }
            Tile::Boulder if self.player.has(ItemKind::StrengthRing) => {
                self.clear_gate(tx, ty, Tint::White);
                if self.map().tile(tx, ty) != Tile::Cave {
                    self.show_message("You heave the boulder aside!", 1.8);
                }
                return;
            }
            Tile::Boulder => "A huge boulder. It won't budge... yet.",
            Tile::Cracked => "This rock is cracked. A blast might break it.",
            Tile::Thicket => "A withered thicket, dry as tinder. It would burn.",
            Tile::EyeStone => "A stone eye stares back. Perhaps an arrow would wake it.",
            Tile::DeepWater if self.player.has(ItemKind::Flippers) => "This water is too deep and rough to swim.",
            _ => return,
        };
        if self.message.is_none() {
            self.show_message(hint, 2.2);
        }
    }

    fn launch_raft(&mut self) {
        let d = self.player.facing;
        let (cx, cy) = (self.player.pos.x.floor() as i32, self.player.pos.y.floor() as i32);
        // line up with the dock so the raft sails straight
        let c = tile_center(cx, cy);
        if d.is_horizontal() {
            self.player.pos.y = c.y;
        } else {
            self.player.pos.x = c.x;
        }
        self.player.rafting = Some(d);
        self.raft_afloat = false;
        self.player.swimming = false;
    }

    /// Sail straight on until the raft runs aground on dry land.
    fn sail(&mut self, d: Dir, dt: f32) {
        let map = &self.maps[self.cur];
        let (bx, by) = move_entity(map, &mut self.player.pos, PLAYER_HALF, d.vec() * (RAFT_SPEED * dt), Tile::solid_for_raft, None);
        let on_water = collides(map, self.player.pos, PLAYER_HALF, Tile::is_water);
        if on_water {
            self.raft_afloat = true;
        }
        if (self.raft_afloat && !on_water) || bx || by {
            self.player.rafting = None;
            self.raft_afloat = false;
        }
    }

    fn cycle_gear(&mut self) {
        let gear = self.player.gear();
        if gear.is_empty() {
            if self.message.is_none() {
                self.show_message("You have no items yet. Treasures hide in the dungeons.", 2.0);
            }
            return;
        }
        let next = match self.player.selected.and_then(|g| gear.iter().position(|x| *x == g)) {
            Some(i) => gear[(i + 1) % gear.len()],
            None => gear[0],
        };
        self.player.selected = Some(next);
        self.show_message(format!("Item: {}", next.label()), 1.0);
    }

    fn use_item(&mut self) {
        if self.player.item_t > 0.0 {
            return;
        }
        let Some(g) = self.player.selected.filter(|g| self.player.has_gear(*g)) else {
            if self.message.is_none() {
                self.show_message("No item ready. Find one, then press Q/Tab to choose it.", 2.0);
            }
            return;
        };
        let p = &self.player;
        let (pos, facing) = (p.pos, p.facing);
        let in_flight = |k: ShotKind| self.shots.iter().filter(|s| s.kind == k).count();
        let cost = g.mp_cost();
        if cost > self.player.mp {
            self.show_message(format!("Not enough magic ({} needed).", cost), 1.5);
            return;
        }
        match g {
            Gear::Bombs => {
                if self.player.bombs <= 0 {
                    self.show_message("Out of bombs.", 1.4);
                    return;
                }
                if in_flight(ShotKind::Bomb) >= 2 {
                    return;
                }
                self.player.bombs -= 1;
                self.shots.push(Shot::new(ShotKind::Bomb, pos + facing.vec() * 0.9, facing));
            }
            Gear::Boomerang => {
                if in_flight(ShotKind::Boomerang) > 0 {
                    return;
                }
                self.shots.push(Shot::new(ShotKind::Boomerang, pos + facing.vec() * 0.5, facing));
            }
            Gear::Bow => {
                if self.player.gems <= 0 {
                    self.show_message("Each arrow costs a gem, and you have none.", 1.8);
                    return;
                }
                if in_flight(ShotKind::Arrow) >= 2 {
                    return;
                }
                self.player.gems -= 1;
                self.shots.push(Shot::new(ShotKind::Arrow, pos + facing.vec() * 0.6, facing));
            }
            Gear::Ember => {
                if in_flight(ShotKind::Ember) >= 2 {
                    return;
                }
                self.shots.push(Shot::new(ShotKind::Ember, pos + facing.vec() * 0.6, facing));
            }
            Gear::Frost => {
                for e in self.enemies.iter_mut() {
                    if e.active() && (e.pos - pos).len() < FROST_RANGE {
                        e.stun_t = if e.kind == EnemyKind::Boss { 1.5 } else { 4.0 };
                    }
                }
                for pr in self.projectiles.iter_mut() {
                    if (pr.pos - pos).len() < FROST_RANGE {
                        pr.life = 0.0;
                    }
                }
                self.effects.push(Effect::tinted(pos, true, Tint::Ice));
            }
            Gear::Mend => {
                if self.player.hp >= self.player.max_hp {
                    self.show_message("You are already in full health.", 1.4);
                    return;
                }
                self.player.hp = (self.player.hp + 4).min(self.player.max_hp);
                self.effects.push(Effect::tinted(pos, true, Tint::Heal));
            }
        }
        self.player.mp -= cost;
        self.player.item_t = ITEM_TIME;
    }

    fn update_shots(&mut self, dt: f32) {
        let mut shots = std::mem::take(&mut self.shots);
        let bounds = self.map().room_rect(self.room);
        for s in shots.iter_mut() {
            s.t += dt;
            match s.kind {
                ShotKind::Arrow | ShotKind::Ember => {
                    s.pos += s.vel * dt;
                    let (tx, ty) = (s.pos.x.floor() as i32, s.pos.y.floor() as i32);
                    let t = self.map().tile(tx, ty);
                    if t.solid_for_flyer() || !bounds.contains_point(s.pos) {
                        s.done = true;
                        match (s.kind, t) {
                            (ShotKind::Arrow, Tile::EyeStone) => {
                                self.clear_gate(tx, ty, Tint::White);
                                if self.map().tile(tx, ty) != Tile::Cave {
                                    self.show_message("The eye-stone blinks shut and sinks away.", 2.0);
                                }
                            }
                            (ShotKind::Ember, Tile::Thicket) => {
                                self.clear_gate(tx, ty, Tint::Fire);
                                if self.map().tile(tx, ty) != Tile::Cave {
                                    self.show_message("The thicket burns away!", 1.6);
                                }
                            }
                            (ShotKind::Ember, Tile::Bush) => self.cut_bush(tx, ty),
                            _ => self.effects.push(Effect::new(s.pos, false)),
                        }
                        continue;
                    }
                    let hb = s.hitbox();
                    if self.strike(hb, s.damage(), s.pos - s.vel) {
                        s.done = true;
                    }
                }
                ShotKind::Boomerang => {
                    let player = self.player.pos;
                    if !s.returning {
                        s.pos += s.vel * dt;
                        let t = self.map().tile(s.pos.x.floor() as i32, s.pos.y.floor() as i32);
                        if s.t >= BOOMERANG_OUT || t.solid_for_flyer() || !bounds.contains_point(s.pos) {
                            s.returning = true;
                        }
                    } else {
                        let to = player - s.pos;
                        if to.len() < 0.45 {
                            s.done = true;
                            continue;
                        }
                        s.pos += to.norm() * (11.0 * dt);
                    }
                    let hb = s.hitbox();
                    for e in self.enemies.iter_mut() {
                        if !e.active() || e.hurt_t > 0.0 || !hb.hits(&e.hitbox()) {
                            continue;
                        }
                        s.returning = true;
                        if e.kind == EnemyKind::Boss {
                            e.stun_t = e.stun_t.max(0.4);
                        } else if e.max_hp <= 1 {
                            e.hp -= 1; // too frail to survive the blow
                            e.hurt_t = 0.35;
                        } else {
                            e.stun_t = 2.5;
                        }
                        self.effects.push(Effect::new(e.pos, false));
                    }
                    // the boomerang fetches whatever it touches
                    let mut got = Vec::new();
                    self.pickups.retain(|pk| {
                        if hb.hits(&Aabb::centered(pk.pos, 0.3, 0.3)) {
                            got.push(pk.clone());
                            false
                        } else {
                            true
                        }
                    });
                    for pk in got {
                        self.collect(pk);
                    }
                }
                ShotKind::Bomb => {
                    if s.t < BOMB_FUSE {
                        continue;
                    }
                    s.done = true;
                    self.effects.push(Effect::tinted(s.pos, true, Tint::Fire));
                    let hb = s.hitbox();
                    self.strike(hb, s.damage(), s.pos);
                    let r = BLAST_RADIUS.ceil() as i32;
                    let (bx, by) = (s.pos.x.floor() as i32, s.pos.y.floor() as i32);
                    for ty in by - r..=by + r {
                        for tx in bx - r..=bx + r {
                            if (tile_center(tx, ty) - s.pos).len() > BLAST_RADIUS + 0.3 {
                                continue;
                            }
                            match self.map().tile(tx, ty) {
                                Tile::Cracked => self.clear_gate(tx, ty, Tint::Fire),
                                Tile::Bush => self.cut_bush(tx, ty),
                                _ => {}
                            }
                        }
                    }
                }
            }
        }
        shots.retain(|s| !s.done);
        self.shots = shots;
    }

    fn try_unlock(&mut self, tx: i32, ty: i32) {
        if self.player.keys <= 0 {
            if self.message.is_none() {
                self.show_message("Locked. You need a small key.", 2.0);
            }
            return;
        }
        self.player.keys -= 1;
        let id = self.map().id.clone();
        let floor = self.map().floor_tile();
        let mut stack = vec![(tx, ty)];
        while let Some((x, y)) = stack.pop() {
            if self.maps[self.cur].tile(x, y) != Tile::Locked {
                continue;
            }
            self.maps[self.cur].set_tile(x, y, floor);
            self.opened.insert((id.clone(), x, y));
            stack.extend([(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)]);
        }
        self.show_message("The door unlocks.", 1.5);
    }

    /// Has this one-of-a-kind ware already been bought?
    pub fn ware_sold(&self, w: &Ware) -> bool {
        matches!(w.kind, WareKind::Item(k) if k.is_equipment() || k == ItemKind::HeartContainer)
            && self.collected.contains(&(self.map().id.clone(), w.x, w.y))
    }

    fn buy(&mut self, w: Ware) {
        if self.ware_sold(&w) {
            return;
        }
        let p = &self.player;
        let price = w.price;
        match w.kind {
            WareKind::Spring => {
                self.player.hp = self.player.max_hp;
                self.player.mp = self.player.max_mp();
                self.effects.push(Effect::tinted(self.player.pos, true, Tint::Heal));
                self.show_message("The spring's water restores you.", 2.0);
                return;
            }
            WareKind::Gamble => {
                if p.gems < price {
                    self.show_message(format!("It costs {price} gems to play."), 1.8);
                    return;
                }
                self.player.gems -= price;
                let roll = self.rng.f();
                // half the time you lose: the den keeps its lights on
                let mult = if roll < 0.50 {
                    0
                } else if roll < 0.75 {
                    1
                } else if roll < 0.93 {
                    2
                } else {
                    4
                };
                let win = price * mult;
                self.player.gems += win;
                let msg = match mult {
                    0 => format!("The lantern gutters. You lose {price} gems."),
                    1 => "The lantern flickers. You get your gems back.".to_string(),
                    _ => format!("The lantern blazes! You win {win} gems!"),
                };
                self.show_message(msg, 2.2);
                return;
            }
            WareKind::Item(k) => {
                let refusal = match k {
                    ItemKind::Bombs if !p.has_gear(Gear::Bombs) => Some("You need a Bomb Satchel to carry these."),
                    ItemKind::Bombs if p.bombs >= MAX_BOMBS => Some("Your satchel is already full."),
                    ItemKind::Elixir if p.hp >= p.max_hp => Some("You are already in full health."),
                    ItemKind::MagicJar if p.max_mp() == 0 => Some("You know no spells to use it on."),
                    _ => None,
                };
                if let Some(r) = refusal {
                    self.show_message(r, 1.8);
                    return;
                }
                if p.gems < price {
                    let msg = format!("The {} costs {price} gems. You have {}.", k.title(), p.gems);
                    self.show_message(msg, 2.0);
                    return;
                }
                self.player.gems -= price;
                let pos = tile_center(w.x, w.y);
                let origin = if k.is_equipment() || k == ItemKind::HeartContainer { Some((w.x, w.y)) } else { None };
                self.collect(Pickup { kind: k, pos, origin, life: None });
                if !k.is_equipment() && !matches!(k, ItemKind::HeartContainer | ItemKind::Elixir) && price > 0 {
                    self.show_message(format!("Bought: {}.", k.title()), 1.5);
                }
            }
        }
    }

    /// The seer's advice: where to go next.
    pub fn hint(&self) -> String {
        let p = &self.player;
        let beat = |n: u32| self.bosses.contains(&format!("dungeon{n}"));
        let s = if !p.has_sword {
            "A blade lies in the grass of the meadow. Take it."
        } else if !beat(1) {
            "Mossy Hollow's cave opens north of the meadow. Begin there."
        } else if !p.has(ItemKind::BombSatchel) {
            "Mossy Hollow still hides a satchel of bombs. Go back for it."
        } else if !beat(2) {
            "In the Ashen Peaks, cracked rock hides Ember Crag. Blast it open."
        } else if !p.has(ItemKind::EmberWand) {
            "Ember Crag still hides a wand of fire."
        } else if !beat(3) {
            "Thornmaze hides behind a withered thicket in Whispering Wood. Burn it."
        } else if !p.has(ItemKind::StrengthRing) {
            "Thornmaze still hides a ring of strength."
        } else if !beat(4) {
            "A boulder blocks Tidewell on Glasswater Shore. Shove it aside."
        } else if !p.has(ItemKind::Flippers) {
            "Tidewell still hides a pair of flippers."
        } else if !beat(5) {
            "Water rings Cinder Spire's mouth in the Ashen Peaks. Swim to it."
        } else if !p.has(ItemKind::Bow) {
            "Cinder Spire still hides a hunter's bow."
        } else if !beat(6) || !beat(7) {
            "Eye-stones seal Sandglass Vault in the dunes and Gloomroot in the far wood. Shoot them."
        } else if !p.has(ItemKind::Raft) {
            "Sandglass Vault still hides a raft."
        } else if !beat(8) {
            "Saltfang Grotto lies past deep water on the shore. Sail there from the dock."
        } else if self.shards.len() + 1 < self.total_shards {
            "Some Sunstone Shards are still unclaimed. Return for them."
        } else {
            "The seal on the Hollow Throne will open for you now. Go, and end this."
        };
        s.to_string()
    }

    fn hurt_player(&mut self, dmg: i32, src: V2) {
        if self.god {
            return;
        }
        let p = &mut self.player;
        p.hp -= dmg;
        p.invuln_t = 1.0;
        p.attack_t = 0.0;
        let away = (p.pos - src).norm();
        p.knock = if away.len() > 0.0 { away * 10.0 } else { p.facing.opposite().vec() * 10.0 };
        p.knock_t = 0.16;
        let pos = p.pos;
        self.effects.push(Effect::new(pos, false));
        if self.player.hp <= 0 {
            self.player.hp = 0;
            self.phase = Phase::Dying { t: 0.0 };
        }
    }

    fn on_enemy_killed(&mut self, kind: EnemyKind, pos: V2) {
        self.effects.push(Effect::new(pos, kind == EnemyKind::Boss));
        if kind == EnemyKind::Boss {
            let id = self.map().id.clone();
            self.bosses.insert(id);
            self.projectiles.clear();
            self.pickups.push(Pickup { kind: ItemKind::Shard, pos, origin: None, life: None });
            let boss = self.map().boss_name.clone().unwrap_or_else(|| "The guardian".to_string());
            let mut boss = boss;
            if let Some(c) = boss.get(0..1) {
                let upper = c.to_uppercase();
                boss.replace_range(0..1, &upper);
            }
            self.show_message(format!("{boss} falls! Claim the Sunstone Shard."), 3.0);
            return;
        }
        let r = self.rng.f();
        if r < 0.25 {
            self.pickups.push(Pickup::drop(ItemKind::Heart, pos));
        } else if r < 0.5 {
            self.pickups.push(Pickup::drop(ItemKind::Gem, pos));
        } else {
            self.maybe_supply_drop(pos, (r - 0.5) * 0.8);
        }
    }

    fn collect(&mut self, pk: Pickup) {
        let id = self.map().id.clone();
        if let Some((x, y)) = pk.origin {
            self.collected.insert((id.clone(), x, y));
        }
        let p = &mut self.player;
        match pk.kind {
            ItemKind::Key => {
                p.keys += 1;
                self.show_message("You got a small key.", 1.8);
            }
            ItemKind::HeartContainer => {
                p.max_hp += 2;
                p.hp = p.max_hp;
                self.show_message("Heart Container! Your life grows.", 2.5);
            }
            ItemKind::Gem => p.gems += if pk.origin.is_some() { 5 } else { 1 },
            ItemKind::Sword => {
                p.has_sword = true;
                self.show_message("You found the Dawnblade! Press Space or J to swing.", 3.5);
            }
            ItemKind::Heart => p.hp = (p.hp + 2).min(p.max_hp),
            ItemKind::Bombs => {
                p.bombs = (p.bombs + if pk.life.is_some() { 1 } else { 4 }).min(MAX_BOMBS);
            }
            ItemKind::Elixir => {
                p.hp = p.max_hp;
                self.show_message("You drink the Elixir. Life restored!", 1.8);
            }
            ItemKind::MagicJar => p.mp = (p.mp + 4).min(p.max_mp()),
            k if k.is_equipment() => {
                p.owned.insert(k);
                match k {
                    ItemKind::SunsteelBlade => {
                        p.sunsteel = true;
                        p.has_sword = true;
                    }
                    ItemKind::BombSatchel => p.bombs = p.bombs.max(4),
                    _ => {}
                }
                let first_spell = matches!(k, ItemKind::EmberWand | ItemKind::FrostTome | ItemKind::MendTome);
                if first_spell {
                    p.mp = p.max_mp();
                }
                if let Some(g) = Gear::ALL.into_iter().find(|g| g.item() == k) {
                    p.selected = Some(g);
                }
                self.show_message(k.found_text(), 4.0);
            }
            ItemKind::BombSatchel
            | ItemKind::Boomerang
            | ItemKind::Bow
            | ItemKind::EmberWand
            | ItemKind::FrostTome
            | ItemKind::MendTome
            | ItemKind::Buckler
            | ItemKind::TowerShield
            | ItemKind::Flippers
            | ItemKind::Raft
            | ItemKind::StrengthRing
            | ItemKind::SunsteelBlade => unreachable!("equipment is handled above"),
            ItemKind::Shard => {
                p.hp = p.max_hp;
                self.shards.insert(id);
                let n = self.shards.len();
                if n >= self.total_shards {
                    self.won = true;
                    let msg = format!("All {} Sunstone Shards are yours! Light returns to Greenreach.", self.total_shards);
                    self.show_message(msg, 4.0);
                } else {
                    let msg = if n + 1 == self.total_shards {
                        format!("Sunstone Shard {n}/{}! The seal on the Hollow Throne weakens...", self.total_shards)
                    } else {
                        format!("Sunstone Shard {n}/{}! Seek the next dungeon.", self.total_shards)
                    };
                    self.show_message(msg, 3.0);
                }
            }
        }
    }

    // -----------------------------------------------------------------------
    // Remote-control views
    // -----------------------------------------------------------------------

    pub fn state_value(&self) -> Value {
        let map = self.map();
        let p = &self.player;
        let (tx, ty) = (p.pos.x.floor() as i32, p.pos.y.floor() as i32);
        let (rx, ry) = self.room;
        let enemies = self
            .enemies
            .iter()
            .map(|e| {
                obj(vec![
                    ("kind", e.kind.name().into()),
                    ("x", r2(e.pos.x).into()),
                    ("y", r2(e.pos.y).into()),
                    ("room_tile", vec![Value::from(e.pos.x.floor() as i32 - rx * ROOM_W), Value::from(e.pos.y.floor() as i32 - ry * ROOM_H)].into()),
                    ("hp", e.hp.into()),
                    ("shielded", (e.shields_left() > 0).into()),
                    (
                        "parts",
                        (0..e.parts.len())
                            .filter(|&i| e.part_alive(i))
                            .map(|i| {
                                let d = &e.rig.as_ref().unwrap().parts[i];
                                let p = e.part_pos(i);
                                obj(vec![
                                    ("name", d.sprite.as_str().into()),
                                    ("x", r2(p.x).into()),
                                    ("y", r2(p.y).into()),
                                    ("hp", if d.breakable() { Value::from(e.parts[i].hp) } else { Value::Null }),
                                    ("shield", d.shield.into()),
                                    ("shoots", d.shoots.is_some().into()),
                                ])
                            })
                            .collect::<Vec<_>>()
                            .into(),
                    ),
                ])
            })
            .collect::<Vec<_>>();
        let items = self
            .pickups
            .iter()
            .map(|pk| {
                obj(vec![
                    ("kind", pk.kind.name().into()),
                    ("x", r2(pk.pos.x).into()),
                    ("y", r2(pk.pos.y).into()),
                    ("room_tile", vec![Value::from(pk.pos.x.floor() as i32 - rx * ROOM_W), Value::from(pk.pos.y.floor() as i32 - ry * ROOM_H)].into()),
                ])
            })
            .collect::<Vec<_>>();
        obj(vec![
            ("map", map.id.as_str().into()),
            ("map_name", map.name.as_str().into()),
            ("map_kind", map.kind.name().into()),
            ("region", map.place_name(self.room).into()),
            ("room", vec![Value::from(rx), Value::from(ry)].into()),
            ("room_grid", vec![Value::from(map.rooms_w), Value::from(map.rooms_h)].into()),
            ("phase", self.phase.name().into()),
            (
                "player",
                obj(vec![
                    ("x", r2(p.pos.x).into()),
                    ("y", r2(p.pos.y).into()),
                    ("tile", vec![Value::from(tx), Value::from(ty)].into()),
                    ("room_tile", vec![Value::from(tx - rx * ROOM_W), Value::from(ty - ry * ROOM_H)].into()),
                    ("facing", p.facing.name().into()),
                    ("hp_half_hearts", p.hp.into()),
                    ("max_hp_half_hearts", p.max_hp.into()),
                    ("keys", p.keys.into()),
                    ("gems", p.gems.into()),
                    ("has_sword", p.has_sword.into()),
                    ("sword_damage", p.sword_damage().into()),
                    ("gear", p.gear().iter().map(|g| Value::from(g.name())).collect::<Vec<_>>().into()),
                    ("selected_item", p.selected.map(|g| g.name().to_string()).into()),
                    (
                        "equipment",
                        {
                            let mut v: Vec<&str> = p.owned.iter().map(|k| k.name()).collect();
                            v.sort();
                            v.into_iter().map(Value::from).collect::<Vec<_>>().into()
                        },
                    ),
                    ("bombs", p.bombs.into()),
                    ("magic", p.mp.into()),
                    ("max_magic", p.max_mp().into()),
                    ("shield", (p.shield_level() as i32).into()),
                    ("swimming", p.swimming.into()),
                    ("rafting", p.rafting.map(|d| d.name().to_string()).into()),
                    ("attacking", (p.attack_t > 0.0).into()),
                    ("invulnerable", (p.invuln_t > 0.0).into()),
                ]),
            ),
            ("shards", self.shards.len().into()),
            ("shards_needed", self.total_shards.into()),
            ("enemies", enemies.into()),
            ("projectiles", self.projectiles.len().into()),
            ("shots", self.shots.len().into()),
            ("items", items.into()),
            (
                "wares",
                map.wares
                    .iter()
                    .filter(|w| !self.ware_sold(w))
                    .map(|w| {
                        let what = match w.kind {
                            WareKind::Item(k) => k.name().to_string(),
                            WareKind::Gamble => "gamble".to_string(),
                            WareKind::Spring => "spring".to_string(),
                        };
                        obj(vec![
                            ("ware", what.into()),
                            ("price", w.price.into()),
                            ("room_tile", vec![Value::from(w.x - rx * ROOM_W), Value::from(w.y - ry * ROOM_H)].into()),
                        ])
                    })
                    .collect::<Vec<_>>()
                    .into(),
            ),
            ("message", self.message.as_ref().map(|m| m.0.clone()).into()),
            ("won", self.won.into()),
            ("playtime_seconds", (self.playtime.round()).into()),
        ])
    }

    /// ASCII picture of the current room for text-based players.
    pub fn look(&self) -> String {
        let map = self.map();
        let (rx, ry) = self.room;
        let mut grid: Vec<Vec<char>> = (0..ROOM_H)
            .map(|y| (0..ROOM_W).map(|x| map.tile(rx * ROOM_W + x, ry * ROOM_H + y).to_char()).collect())
            .collect();
        let mut put = |p: V2, c: char| {
            let x = p.x.floor() as i32 - rx * ROOM_W;
            let y = p.y.floor() as i32 - ry * ROOM_H;
            if (0..ROOM_W).contains(&x) && (0..ROOM_H).contains(&y) {
                grid[y as usize][x as usize] = c;
            }
        };
        for pk in &self.pickups {
            put(pk.pos, pk.kind.glyph());
        }
        for e in &self.enemies {
            for i in (0..e.parts.len()).filter(|&i| e.part_alive(i)) {
                put(e.part_pos(i), 'o');
            }
            put(e.pos, e.kind.glyph());
        }
        for w in map.wares.iter().filter(|w| !self.ware_sold(w)) {
            put(tile_center(w.x, w.y), 'c');
        }
        for k in &map.keepers {
            put(tile_center(k.x, k.y), '@');
        }
        for pr in &self.projectiles {
            put(pr.pos, '*');
        }
        for sh in &self.shots {
            put(sh.pos, '\'');
        }
        put(self.player.pos, 'P');

        let open = |x: i32, y: i32| {
            let t = map.tile(rx * ROOM_W + x, ry * ROOM_H + y);
            !t.solid() || t == Tile::Locked
        };
        let mut exits = Vec::new();
        if ry > 0 && (0..ROOM_W).any(|x| open(x, 0)) {
            exits.push("north");
        }
        if ry < map.rooms_h - 1 && (0..ROOM_W).any(|x| open(x, ROOM_H - 1)) {
            exits.push("south");
        }
        if rx > 0 && (0..ROOM_H).any(|y| open(0, y)) {
            exits.push("west");
        }
        if rx < map.rooms_w - 1 && (0..ROOM_H).any(|y| open(ROOM_W - 1, y)) {
            exits.push("east");
        }

        let mut s = format!(
            "{} - room ({},{}) of {}x{}. You are 'P' facing {}. Exits: {}.\n",
            map.place_name(self.room),
            rx,
            ry,
            map.rooms_w,
            map.rooms_h,
            self.player.facing.name(),
            if exits.is_empty() { "none".to_string() } else { exits.join(", ") }
        );
        s.push_str("   0123456789ABCDEF\n");
        for (i, row) in grid.iter().enumerate() {
            s.push_str(&format!("{:>2} ", i));
            s.extend(row.iter());
            s.push('\n');
        }
        s.push_str(
            "Legend: P you | . grass , path f flowers T tree ^ rock ~ water (swim with flippers) W deep water (raft only) b bush (cut with sword) D cave entrance + hut door | \
             % cracked rock (bomb it) Y withered thicket (burn it with Ember) O boulder (shove with the Ring of Strength) ! eye-stone (shoot with an arrow) = dock (sail with the raft) | \
             # wall _ floor B block L locked door (walk into it with a key) S stairs out | \
             e blob s spitter v bat X boss o boss part (break shield parts first) * enemy shot ' your shot | @ shopkeeper c ware for sale (step on it to buy; see 'wares' in state) | \
             k key h heart container g gems w sword H heart & treasure 0 bombs m magic jar p elixir $ sunstone shard",
        );
        s
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DT: f32 = 1.0 / 60.0;

    fn run(w: &mut World, inp: &Input, secs: f32) {
        let frames = (secs / DT) as i32;
        for _ in 0..frames {
            w.update(inp, DT);
        }
    }
    fn hold(d: Dir) -> Input {
        let mut i = Input::default();
        match d {
            Dir::Up => i.up = true,
            Dir::Down => i.down = true,
            Dir::Left => i.left = true,
            Dir::Right => i.right = true,
        }
        i
    }
    fn press(b: Button) -> Input {
        Input { pressed: vec![b], ..Default::default() }
    }
    fn calm(w: &mut World) {
        w.enemies.clear();
        w.projectiles.clear();
    }
    fn settle(w: &mut World) {
        run(w, &Input::default(), 0.6);
        calm(w);
    }

    #[test]
    fn pick_up_sword_and_swing() {
        let mut w = World::new_game();
        settle(&mut w);
        assert!(matches!(w.phase, Phase::Playing));
        let ow = &w.maps[w.map_index("overworld").unwrap()];
        let &(sx, sy, _) = ow.spawns.iter().find(|s| s.2 == Marker::Item(ItemKind::Sword)).unwrap();
        w.player.pos = tile_center(sx + 3, sy);
        calm(&mut w);
        run(&mut w, &hold(Dir::Left), 0.8);
        assert!(w.player.has_sword, "sword collected, player at {:?}", w.player.pos);
        assert!(w.collected.contains(&("overworld".to_string(), sx, sy)));
        w.update(&press(Button::Attack), DT);
        assert!(w.player.attack_t > 0.0 && w.player.sword_box().is_some());
    }

    #[test]
    fn corner_assist_and_cave_warp_into_dungeon() {
        let mut w = World::new_game();
        settle(&mut w);
        let ow = &w.maps[w.map_index("overworld").unwrap()];
        let cave = ow.warps.iter().find(|wp| wp.target == "dungeon1").unwrap().clone();
        let (cx, cy) = (cave.x as f32, cave.y as f32);
        w.enter_map("overworld", v2(cx + 0.2, cy + 2.5)); // slightly off the 1-tile path below the cave
        w.phase = Phase::Playing;
        calm(&mut w);
        for _ in 0..120 {
            w.update(&hold(Dir::Up), DT);
            calm(&mut w);
        }
        run(&mut w, &Input::default(), 1.0);
        assert_eq!(w.map().id, "dungeon1", "player ended at {:?} on {}", w.player.pos, w.map().id);
        assert_eq!(w.respawn, ("dungeon1".to_string(), cave.tx, cave.ty));
        // standing still on arrival must not bounce us back out
        run(&mut w, &Input::default(), 1.0);
        assert_eq!(w.map().id, "dungeon1");
        // walk down onto the stairs -> back outside
        calm(&mut w);
        for _ in 0..90 {
            w.update(&hold(Dir::Down), DT);
            calm(&mut w);
        }
        run(&mut w, &Input::default(), 1.0);
        assert_eq!(w.map().id, "overworld");
    }

    /// Find a locked door with open floor two tiles in front of it: (door tile, stand pos, push dir).
    pub(crate) fn door_approach(m: &Map) -> ((i32, i32), V2, Dir) {
        for y in 0..m.height {
            for x in 0..m.width {
                if m.tile(x, y) != Tile::Locked {
                    continue;
                }
                for d in Dir::ALL {
                    let v = d.vec();
                    let (ax, ay) = (x - v.x as i32, y - v.y as i32);
                    let (bx, by) = (x - 2 * v.x as i32, y - 2 * v.y as i32);
                    if m.tile(ax, ay) == Tile::Floor && m.tile(bx, by) == Tile::Floor {
                        return ((x, y), tile_center(bx, by), d);
                    }
                }
            }
        }
        panic!("{} has no approachable locked door", m.id);
    }

    #[test]
    fn key_opens_locked_door_and_room_slides() {
        let mut w = World::new_game();
        settle(&mut w);
        let i = w.map_index("dungeon1").unwrap();
        let ((dx, dy), stand, push) = door_approach(&w.maps[i]);
        w.enter_map("dungeon1", stand);
        w.phase = Phase::Playing;
        calm(&mut w);
        let before = w.room;
        run(&mut w, &hold(push), 0.6);
        assert_eq!(w.map().tile(dx, dy), Tile::Locked, "no key: door stays shut");
        w.player.keys = 1;
        for _ in 0..120 {
            w.update(&hold(push), DT);
            calm(&mut w);
        }
        assert_eq!(w.player.keys, 0);
        assert_eq!(w.map().tile(dx, dy), Tile::Floor);
        assert!(w.opened.len() >= 4, "both halves of the door open");
        run(&mut w, &Input::default(), 0.7);
        assert_ne!(w.room, before, "walked through into the next room");
    }

    #[test]
    fn all_nine_bosses_drop_shards_and_win() {
        let mut w = World::new_game();
        settle(&mut w);
        w.player.has_sword = true;
        let ids: Vec<String> = w.maps.iter().filter(|m| m.has_boss()).map(|m| m.id.clone()).collect();
        assert_eq!(ids.len(), 9);
        for (i, id) in ids.iter().map(String::as_str).enumerate() {
            let boss = w.maps[w.map_index(id).unwrap()].spawns.iter().find(|s| s.2 == Marker::Enemy(EnemyKind::Boss)).unwrap();
            let (bx, by) = (boss.0, boss.1);
            w.enter_map(id, tile_center(bx - 3, by));
            w.phase = Phase::Playing;
            w.projectiles.clear();
            assert_eq!(w.enemies.len(), 1);
            w.enemies[0].spawn_t = 0.0;
            w.enemies[0].hp = 1;
            // as if its parts were already broken
            w.enemies[0].rig = None;
            w.enemies[0].parts.clear();
            w.enemies[0].pos = tile_center(bx - 2, by) + v2(0.2, 0.0);
            w.player.facing = Dir::Right;
            w.player.invuln_t = 10.0;
            w.update(&press(Button::Attack), DT);
            assert!(w.enemies.is_empty(), "boss killed");
            assert!(w.bosses.contains(id));
            let msg = w.message.as_ref().unwrap().0.clone();
            assert!(msg.contains("falls!"), "{msg}");
            let shard = w.pickups.iter().find(|p| p.kind == ItemKind::Shard).unwrap().pos;
            w.player.pos = shard;
            w.update(&Input::default(), DT);
            assert_eq!(w.shards.len(), i + 1);
            // re-entering the room does not respawn the boss
            w.spawn_room();
            assert!(w.enemies.is_empty());
        }
        assert!(w.won);
    }

    #[test]
    fn dying_leads_to_game_over_and_continue_restores() {
        let mut w = World::new_game();
        settle(&mut w);
        w.player.hp = 1;
        let pos = w.player.pos;
        w.enemies.push(Enemy::new(EnemyKind::Blob, pos, &mut w.rng));
        w.enemies[0].spawn_t = 0.0;
        run(&mut w, &Input::default(), 0.1);
        assert!(matches!(w.phase, Phase::Dying { .. }));
        run(&mut w, &Input::default(), DEATH_TIME + 0.1);
        assert!(w.game_over);
        w.continue_after_death();
        assert!(!w.game_over);
        assert_eq!(w.player.hp, START_HP);
    }

    #[test]
    fn walking_off_screen_slides_rooms_in_overworld() {
        let mut w = World::new_game();
        settle(&mut w);
        let start_room = w.room;
        assert_eq!(w.map().region_name(start_room), Some("Greenreach Meadow"));
        // path at the top of the start room
        w.player.pos = v2((start_room.0 * ROOM_W) as f32 + 8.0, (start_room.1 * ROOM_H) as f32 + 1.0);
        for _ in 0..60 {
            w.update(&hold(Dir::Up), DT);
            calm(&mut w);
        }
        run(&mut w, &Input::default(), 0.7);
        assert_eq!(w.room, (start_room.0, start_room.1 - 1));
    }

    #[test]
    fn crossing_into_a_new_region_announces_it() {
        let mut w = World::new_game();
        settle(&mut w);
        // Meadow (6,6) has a west exit into Greenreach Plains (5,6)
        w.room = (6, 6);
        w.player.pos = v2((6 * ROOM_W) as f32 + 1.0, (6 * ROOM_H) as f32 + 5.5);
        w.message = None;
        for _ in 0..40 {
            w.update(&hold(Dir::Left), DT);
            calm(&mut w);
        }
        run(&mut w, &Input::default(), 0.7);
        assert_eq!(w.room, (5, 6));
        assert_eq!(w.message.as_ref().map(|m| m.0.as_str()), Some("Greenreach Plains"));
    }

    #[test]
    fn bosses_get_tougher_and_the_last_dungeon_is_sealed() {
        let mut w = World::new_game();
        settle(&mut w);
        let mut last = 0;
        for lv in 1..=9 {
            let id = format!("dungeon{lv}");
            let m = &w.maps[w.map_index(&id).unwrap()];
            let boss = m.spawns.iter().find(|s| s.2 == Marker::Enemy(EnemyKind::Boss)).unwrap();
            let (bx, by) = (boss.0, boss.1);
            w.enter_map(&id, tile_center(bx, by + 2));
            let hp = w.enemies.iter().find(|e| e.kind == EnemyKind::Boss).unwrap().max_hp;
            assert!(hp > last, "level {lv} boss hp {hp} <= {last}");
            last = hp;
        }
        // walking into the sealed cave without 8 shards does nothing but explain
        let ow = &w.maps[w.map_index("overworld").unwrap()];
        let cave = ow.warps.iter().find(|wp| wp.target == "dungeon9").unwrap().clone();
        w.enter_map("overworld", tile_center(cave.x, cave.y + 1));
        w.phase = Phase::Playing;
        for _ in 0..60 {
            w.update(&hold(Dir::Up), DT);
            calm(&mut w);
        }
        run(&mut w, &Input::default(), 0.6);
        assert_eq!(w.map().id, "overworld");
        assert!(w.message.as_ref().unwrap().0.contains("seal"));
        for i in 1..=8 {
            w.shards.insert(format!("dungeon{i}"));
        }
        for _ in 0..30 {
            w.update(&hold(Dir::Down), DT);
            calm(&mut w);
        }
        for _ in 0..60 {
            w.update(&hold(Dir::Up), DT);
            calm(&mut w);
        }
        run(&mut w, &Input::default(), 1.0);
        assert_eq!(w.map().id, "dungeon9", "eight shards open the seal");
    }

    #[test]
    fn guardian_parts_shield_the_core_until_broken() {
        let mut w = World::new_game();
        settle(&mut w);
        w.player.has_sword = true;
        let m = &w.maps[w.map_index("dungeon1").unwrap()];
        let boss = m.spawns.iter().find(|s| s.2 == Marker::Enemy(EnemyKind::Boss)).unwrap();
        let (bx, by) = (boss.0, boss.1);
        w.enter_map("dungeon1", tile_center(bx, by + 3));
        w.phase = Phase::Playing;
        w.projectiles.clear();
        let e = &mut w.enemies[0];
        e.spawn_t = 0.0;
        assert_eq!(e.parts.len(), 2, "Gorehorn has two antlers");
        assert_eq!(e.shields_left(), 2);
        let full = e.hp;
        // swing at the core (from below): the antlers above the head are out of reach, so it clangs
        let core = e.pos;
        w.player.pos = core + v2(0.0, 1.5);
        w.player.facing = Dir::Up;
        w.player.invuln_t = 100.0;
        w.update(&press(Button::Attack), DT);
        assert_eq!(w.enemies[0].hp, full, "the core can't be hurt while antlers stand");
        assert!(w.message.as_ref().unwrap().0.contains("Clang"));
        // break both antlers
        for i in 0..2 {
            for _ in 0..2 {
                let at = w.enemies[0].part_pos(i);
                w.enemies[0].parts[i].hurt_t = 0.0;
                w.player.attack_t = 0.0;
                w.player.pos = at + v2(0.0, 0.8);
                w.update(&press(Button::Attack), DT);
                for _ in 0..25 {
                    w.update(&Input::default(), DT);
                }
                w.enemies[0].pos = core;
            }
        }
        assert_eq!(w.enemies[0].shields_left(), 0, "both antlers broken");
        for _ in 0..60 {
            w.update(&Input::default(), DT);
        }
        let full = w.enemies[0].hp;
        w.enemies[0].pos = core;
        w.enemies[0].hurt_t = 0.0;
        w.player.attack_t = 0.0;
        w.player.pos = core + v2(0.0, 1.5);
        w.player.facing = Dir::Up;
        w.update(&press(Button::Attack), DT);
        assert_eq!(w.enemies[0].hp, full - 1, "now the head takes damage");
    }

    #[test]
    fn guardian_shooter_parts_fire_and_trailing_segments_follow() {
        let mut w = World::new_game();
        settle(&mut w);
        for (id, check) in [("dungeon3", "shoot"), ("dungeon6", "trail")] {
            let m = &w.maps[w.map_index(id).unwrap()];
            let boss = m.spawns.iter().find(|s| s.2 == Marker::Enemy(EnemyKind::Boss)).unwrap();
            let (bx, by) = (boss.0, boss.1);
            w.enter_map(id, tile_center(bx, by + 3));
            w.phase = Phase::Playing;
            w.player.invuln_t = 100.0;
            w.enemies[0].spawn_t = 0.0;
            let mut shots = 0;
            for _ in 0..(6.0 / DT) as i32 {
                w.player.invuln_t = 100.0;
                w.update(&Input::default(), DT);
                shots = shots.max(w.projectiles.len());
            }
            let e = &w.enemies[0];
            match check {
                "shoot" => assert!(shots >= 2, "thorn pods should fire on their own ({shots})"),
                _ => {
                    let first = e.part_pos(0);
                    let last = e.part_pos(e.parts.len() - 1);
                    assert!((first - e.pos).len() > 0.1 && (last - e.pos).len() > (first - e.pos).len() * 0.9,
                        "segments trail behind the head");
                }
            }
        }
    }

    /// Stand on a tile of a map, ready to play, with nothing around.
    fn stand(w: &mut World, id: &str, x: i32, y: i32, facing: Dir) {
        w.message = None;
        w.enter_map(id, tile_center(x, y));
        w.phase = Phase::Playing;
        w.player.facing = facing;
        w.player.invuln_t = 100.0;
        calm(w);
        // one quiet frame where you arrive (this is also what arms the shop counters)
        let greeting = w.message.clone();
        w.update(&Input::default(), DT);
        w.message = greeting;
    }
    fn give(w: &mut World, k: ItemKind) {
        w.collect(Pickup { kind: k, pos: w.player.pos, origin: None, life: None });
    }
    fn cave_of(w: &World, dungeon: &str) -> (i32, i32) {
        let ow = &w.maps[w.map_index("overworld").unwrap()];
        let c = ow.warps.iter().find(|wp| wp.target == dungeon).unwrap();
        (c.x, c.y)
    }

    #[test]
    fn a_bomb_blasts_open_the_cracked_rock_over_ember_crag() {
        let mut w = World::new_game();
        settle(&mut w);
        let (cx, cy) = cave_of(&w, "dungeon2");
        assert_eq!(w.maps[0].tile(cx, cy), Tile::Cracked);
        stand(&mut w, "overworld", cx, cy + 1, Dir::Up);
        w.message = None;
        w.update(&press(Button::Item), DT);
        assert!(w.message.as_ref().unwrap().0.contains("No item"), "nothing to use yet");
        give(&mut w, ItemKind::BombSatchel);
        assert_eq!((w.player.selected, w.player.bombs), (Some(Gear::Bombs), 4));
        w.update(&press(Button::Item), DT);
        assert_eq!(w.player.bombs, 3);
        run(&mut w, &Input::default(), BOMB_FUSE + 0.2);
        assert_eq!(w.map().tile(cx, cy), Tile::Cave, "the blast revealed the cave");
        assert!(w.opened.contains(&("overworld".to_string(), cx, cy)));
        // and it stays open after a save and reload
        let l = crate::save::from_save_string(&crate::save::to_save_string(&w)).unwrap();
        assert_eq!(l.maps[0].tile(cx, cy), Tile::Cave);
    }

    #[test]
    fn ember_burns_the_thicket_over_thornmaze() {
        let mut w = World::new_game();
        settle(&mut w);
        let (cx, cy) = cave_of(&w, "dungeon3");
        stand(&mut w, "overworld", cx, cy + 1, Dir::Up);
        give(&mut w, ItemKind::EmberWand);
        assert_eq!(w.player.mp, MAX_MP, "a first spell comes with full magic");
        w.update(&press(Button::Item), DT);
        assert_eq!(w.player.mp, MAX_MP - 2);
        run(&mut w, &Input::default(), 0.5);
        assert_eq!(w.map().tile(cx, cy), Tile::Cave);
    }

    #[test]
    fn an_arrow_wakes_the_eye_stone_and_costs_a_gem() {
        let mut w = World::new_game();
        settle(&mut w);
        let (cx, cy) = cave_of(&w, "dungeon6");
        assert_eq!(w.maps[0].tile(cx, cy), Tile::EyeStone);
        stand(&mut w, "overworld", cx, cy + 1, Dir::Up);
        give(&mut w, ItemKind::Bow);
        w.player.gems = 0;
        w.update(&press(Button::Item), DT);
        assert!(w.shots.is_empty(), "no gems, no arrow");
        w.player.gems = 3;
        w.update(&press(Button::Item), DT);
        assert_eq!(w.player.gems, 2);
        run(&mut w, &Input::default(), 0.4);
        assert_eq!(w.map().tile(cx, cy), Tile::Cave);
    }

    #[test]
    fn the_ring_of_strength_shoves_the_boulder_off_tidewell() {
        let mut w = World::new_game();
        settle(&mut w);
        let (cx, cy) = cave_of(&w, "dungeon4");
        stand(&mut w, "overworld", cx, cy + 2, Dir::Up);
        for _ in 0..40 {
            w.update(&hold(Dir::Up), DT);
            calm(&mut w);
        }
        assert_eq!(w.map().tile(cx, cy), Tile::Boulder, "too heavy without the ring");
        give(&mut w, ItemKind::StrengthRing);
        assert_eq!(w.player.sword_damage(), 2, "the ring also strengthens the sword");
        for _ in 0..40 {
            w.update(&hold(Dir::Up), DT);
            calm(&mut w);
        }
        run(&mut w, &Input::default(), 1.0);
        assert_eq!(w.map().id, "dungeon4", "walked in once the boulder moved");
    }

    #[test]
    fn flippers_let_you_swim_to_cinder_spire() {
        let mut w = World::new_game();
        settle(&mut w);
        let (cx, cy) = cave_of(&w, "dungeon5");
        stand(&mut w, "overworld", cx, cy + 3, Dir::Up);
        for _ in 0..60 {
            w.update(&hold(Dir::Up), DT);
            calm(&mut w);
        }
        assert!(w.player.pos.y > (cy + 2) as f32, "water stops you without flippers");
        give(&mut w, ItemKind::Flippers);
        let mut swam = false;
        for _ in 0..120 {
            w.update(&hold(Dir::Up), DT);
            swam |= w.player.swimming;
            calm(&mut w);
        }
        run(&mut w, &Input::default(), 1.0);
        assert!(swam, "swam across");
        assert_eq!(w.map().id, "dungeon5");
    }

    #[test]
    fn the_raft_sails_from_the_dock_to_saltfang_grotto_and_back() {
        let mut w = World::new_game();
        settle(&mut w);
        let (cx, cy) = cave_of(&w, "dungeon8");
        let ow = &w.maps[0];
        let dock = (cy + 1..cy + 8).find(|&y| y > cy + 1 && ow.tile(cx, y) == Tile::Dock).expect("a dock south of the grotto");
        stand(&mut w, "overworld", cx, dock, Dir::Up);
        give(&mut w, ItemKind::Flippers);
        for _ in 0..30 {
            w.update(&hold(Dir::Up), DT);
            calm(&mut w);
        }
        assert!(w.player.pos.y > dock as f32, "deep water: flippers are not enough");
        give(&mut w, ItemKind::Raft);
        w.update(&hold(Dir::Up), DT);
        assert_eq!(w.player.rafting, Some(Dir::Up));
        run(&mut w, &Input::default(), 2.0);
        assert_eq!(w.player.rafting, None, "ran aground");
        assert_eq!(w.player.pos.y.floor() as i32, cy + 1, "landed on the far dock");
        w.update(&hold(Dir::Down), DT);
        assert_eq!(w.player.rafting, Some(Dir::Down), "and can sail back");
    }

    #[test]
    fn the_shield_blocks_stones_and_the_tower_shield_blocks_fireballs() {
        let mut w = World::new_game();
        settle(&mut w);
        let pos = w.player.pos;
        let shoot = |w: &mut World, big: bool| {
            w.player.invuln_t = 0.0;
            w.player.facing = Dir::Right;
            w.player.hp = w.player.max_hp;
            w.projectiles.clear();
            w.enemies.clear();
            w.projectiles.push(Projectile::new(pos + v2(1.2, 0.0), v2(-6.0, 0.0), 1, big));
            for _ in 0..30 {
                w.update(&Input::default(), DT);
                w.player.pos = pos;
            }
            w.player.hp < w.player.max_hp
        };
        assert!(shoot(&mut w, false), "no shield: a stone hurts");
        give(&mut w, ItemKind::Buckler);
        assert!(!shoot(&mut w, false), "the buckler blocks a stone");
        assert!(shoot(&mut w, true), "but not a fireball");
        give(&mut w, ItemKind::TowerShield);
        assert!(!shoot(&mut w, true), "the tower shield blocks a fireball");
        w.player.facing = Dir::Left;
        w.player.invuln_t = 0.0;
        w.projectiles.push(Projectile::new(pos + v2(1.2, 0.0), v2(-6.0, 0.0), 1, false));
        for _ in 0..30 {
            w.update(&Input::default(), DT);
            w.player.pos = pos;
            w.player.facing = Dir::Left;
        }
        assert!(w.player.hp < w.player.max_hp, "a shot from behind still hurts");
    }

    #[test]
    fn the_boomerang_stuns_and_frost_freezes() {
        let mut w = World::new_game();
        settle(&mut w);
        let pos = w.player.pos;
        w.player.facing = Dir::Right;
        w.player.invuln_t = 100.0;
        let mut e = Enemy::new(EnemyKind::Spitter, pos + v2(2.5, 0.0), &mut w.rng);
        e.spawn_t = 0.0;
        w.enemies.push(e);
        give(&mut w, ItemKind::Boomerang);
        w.update(&press(Button::Item), DT);
        let mut stunned = false;
        for _ in 0..40 {
            w.update(&Input::default(), DT);
            w.player.pos = pos;
            stunned |= w.enemies.first().map_or(false, |e| e.stun_t > 0.0);
        }
        assert!(stunned, "the boomerang stuns a spitter");
        run(&mut w, &Input::default(), 1.0);
        assert!(w.shots.is_empty(), "the boomerang came back");
        w.enemies[0].stun_t = 0.0;
        give(&mut w, ItemKind::FrostTome);
        assert_eq!(w.player.selected, Some(Gear::Frost));
        w.player.mp = MAX_MP;
        w.update(&press(Button::Item), DT);
        assert!(w.enemies[0].stun_t > 3.0, "frozen");
        assert_eq!(w.player.mp, MAX_MP - 4);
        // Q/Tab cycles through what you own
        w.update(&press(Button::NextItem), DT);
        assert_eq!(w.player.selected, Some(Gear::Boomerang));
        w.update(&press(Button::NextItem), DT);
        assert_eq!(w.player.selected, Some(Gear::Frost));
    }

    #[test]
    fn shopping_gambling_the_spring_and_the_seer() {
        let mut w = World::new_game();
        settle(&mut w);
        // the general store
        stand(&mut w, "shop_meadow", 7, 9, Dir::Up);
        assert!(w.message.as_ref().unwrap().0.contains("Welcome"));
        w.player.gems = 30;
        let buckler = w.map().wares.iter().find(|x| x.kind == WareKind::Item(ItemKind::Buckler)).unwrap().clone();
        w.player.pos = tile_center(buckler.x, buckler.y);
        run(&mut w, &Input::default(), 0.3);
        assert!(w.player.has(ItemKind::Buckler));
        assert_eq!(w.player.gems, 30 - buckler.price, "paid once, though still standing on it");
        assert!(w.ware_sold(&buckler));
        // bombs need a satchel
        let bombs = w.map().wares.iter().find(|x| x.kind == WareKind::Item(ItemKind::Bombs)).unwrap().clone();
        w.player.pos = tile_center(7, 8); // step off the counter first
        run(&mut w, &Input::default(), 0.1);
        w.player.pos = tile_center(bombs.x, bombs.y);
        run(&mut w, &Input::default(), 0.1);
        assert!(w.message.as_ref().unwrap().0.contains("Satchel"));
        // the den
        stand(&mut w, "den_plains", 7, 9, Dir::Up);
        w.player.gems = 100;
        let g = w.map().wares[0].clone();
        assert_eq!(g.kind, WareKind::Gamble);
        w.player.pos = tile_center(g.x, g.y);
        run(&mut w, &Input::default(), 0.1);
        let after = w.player.gems;
        assert!([90, 100, 110, 130].contains(&after), "staked 10: {after}");
        // dying in an interior sends you back outside
        assert_eq!(w.respawn.0, "overworld");
        // the spring
        stand(&mut w, "spring_dunes", 7, 9, Dir::Up);
        w.player.hp = 1;
        let sp = w.map().wares[0].clone();
        w.player.pos = tile_center(sp.x, sp.y);
        run(&mut w, &Input::default(), 0.1);
        assert_eq!(w.player.hp, w.player.max_hp);
        // the seer knows what to do next
        w.player.has_sword = false;
        stand(&mut w, "seer_meadow", 7, 9, Dir::Up);
        assert!(w.message.as_ref().unwrap().0.contains("blade"), "{:?}", w.message);
        w.player.has_sword = true;
        stand(&mut w, "seer_meadow", 7, 9, Dir::Up);
        assert!(w.message.as_ref().unwrap().0.contains("Mossy Hollow"));
    }

    #[test]
    fn spells_need_magic_and_mend_heals() {
        let mut w = World::new_game();
        settle(&mut w);
        give(&mut w, ItemKind::MendTome);
        w.player.max_hp = 10;
        w.player.hp = 2;
        w.update(&press(Button::Item), DT);
        assert_eq!(w.player.hp, 6);
        assert_eq!(w.player.mp, MAX_MP - 6);
        w.player.item_t = 0.0;
        w.update(&press(Button::Item), DT);
        assert_eq!(w.player.hp, 6, "not enough magic left");
        run(&mut w, &Input::default(), MP_REGEN * 4.0 + 0.1);
        assert_eq!(w.player.mp, MAX_MP - 2, "magic comes back slowly");
    }

    #[test]
    fn look_and_state_are_well_formed() {
        let w = World::new_game();
        let s = w.state_value().to_json();
        assert!(crate::json::parse(&s).is_ok());
        let view = w.look();
        assert!(view.contains('@') && view.contains("Exits:"));
    }
}
