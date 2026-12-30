//! Player, enemies, projectiles and pickups.

use std::collections::{HashSet, VecDeque};
use std::f32::consts::TAU;

use crate::guardians::{Motion, Rig};
use crate::map::Map;
use crate::math::{v2, Aabb, V2};
use crate::physics::{move_entity, Blocks};
use crate::rng::Rng;
use crate::tiles::Tile;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum Dir {
    Up,
    Down,
    Left,
    Right,
}

impl Dir {
    pub const ALL: [Dir; 4] = [Dir::Up, Dir::Down, Dir::Left, Dir::Right];

    pub fn vec(self) -> V2 {
        match self {
            Dir::Up => v2(0.0, -1.0),
            Dir::Down => v2(0.0, 1.0),
            Dir::Left => v2(-1.0, 0.0),
            Dir::Right => v2(1.0, 0.0),
        }
    }
    pub fn name(self) -> &'static str {
        match self {
            Dir::Up => "up",
            Dir::Down => "down",
            Dir::Left => "left",
            Dir::Right => "right",
        }
    }
    pub fn parse(s: &str) -> Option<Dir> {
        match s.to_ascii_lowercase().as_str() {
            "up" | "u" | "north" | "n" => Some(Dir::Up),
            "down" | "d" | "south" | "s" => Some(Dir::Down),
            "left" | "l" | "west" | "w" => Some(Dir::Left),
            "right" | "r" | "east" | "e" => Some(Dir::Right),
            _ => None,
        }
    }
    pub fn opposite(self) -> Dir {
        match self {
            Dir::Up => Dir::Down,
            Dir::Down => Dir::Up,
            Dir::Left => Dir::Right,
            Dir::Right => Dir::Left,
        }
    }
    pub fn from_vec(v: V2) -> Dir {
        if v.x.abs() > v.y.abs() {
            if v.x < 0.0 { Dir::Left } else { Dir::Right }
        } else if v.y < 0.0 {
            Dir::Up
        } else {
            Dir::Down
        }
    }
    pub fn is_horizontal(self) -> bool {
        matches!(self, Dir::Left | Dir::Right)
    }
}

// ---------------------------------------------------------------------------
// Player
// ---------------------------------------------------------------------------

pub const PLAYER_HALF: f32 = 0.36;
pub const ATTACK_TIME: f32 = 0.22;
pub const START_HP: i32 = 6; // in half-hearts
pub const MAX_BOMBS: i32 = 8;
pub const MAX_MP: i32 = 8;
/// Seconds to regain one point of magic.
pub const MP_REGEN: f32 = 2.5;
/// How long Wren holds the item pose after using one (she can't move meanwhile).
pub const ITEM_TIME: f32 = 0.18;

/// Things used with the item button (K / C). Cycle through the ones you own with Q / Tab.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum Gear {
    Bombs,
    Boomerang,
    Bow,
    Ember,
    Frost,
    Mend,
}

impl Gear {
    pub const ALL: [Gear; 6] = [Gear::Bombs, Gear::Boomerang, Gear::Bow, Gear::Ember, Gear::Frost, Gear::Mend];

    /// The treasure that grants this gear.
    pub fn item(self) -> ItemKind {
        match self {
            Gear::Bombs => ItemKind::BombSatchel,
            Gear::Boomerang => ItemKind::Boomerang,
            Gear::Bow => ItemKind::Bow,
            Gear::Ember => ItemKind::EmberWand,
            Gear::Frost => ItemKind::FrostTome,
            Gear::Mend => ItemKind::MendTome,
        }
    }
    pub fn name(self) -> &'static str {
        match self {
            Gear::Bombs => "bombs",
            Gear::Boomerang => "boomerang",
            Gear::Bow => "bow",
            Gear::Ember => "ember",
            Gear::Frost => "frost",
            Gear::Mend => "mend",
        }
    }
    pub fn parse(s: &str) -> Option<Gear> {
        Gear::ALL.into_iter().find(|g| g.name() == s)
    }
    /// HUD label.
    pub fn label(self) -> &'static str {
        match self {
            Gear::Bombs => "Bombs",
            Gear::Boomerang => "Boomerang",
            Gear::Bow => "Bow",
            Gear::Ember => "Ember",
            Gear::Frost => "Frost",
            Gear::Mend => "Mend",
        }
    }
    pub fn sprite(self) -> &'static str {
        match self {
            Gear::Bombs => "bomb",
            Gear::Boomerang => "boomerang",
            Gear::Bow => "bow",
            Gear::Ember => "ember_wand",
            Gear::Frost => "frost_tome",
            Gear::Mend => "mend_tome",
        }
    }
    /// Magic points a spell costs (0 for tools).
    pub fn mp_cost(self) -> i32 {
        match self {
            Gear::Ember => 2,
            Gear::Frost => 4,
            Gear::Mend => 6,
            _ => 0,
        }
    }
}

pub struct Player {
    pub pos: V2,
    pub facing: Dir,
    pub hp: i32,
    pub max_hp: i32,
    pub keys: i32,
    pub gems: i32,
    pub has_sword: bool,
    /// The forged Sunsteel Blade: the sword hits twice as hard.
    pub sunsteel: bool,
    /// Equipment and treasures owned (gear items, shields, flippers, raft, ring...).
    pub owned: HashSet<ItemKind>,
    pub bombs: i32,
    pub mp: i32,
    pub mp_t: f32,
    pub selected: Option<Gear>,
    pub item_t: f32,
    /// In shallow water with the flippers.
    pub swimming: bool,
    /// Riding the raft in this direction.
    pub rafting: Option<Dir>,
    pub attack_t: f32,
    pub invuln_t: f32,
    pub knock: V2,
    pub knock_t: f32,
    pub walk_t: f32,
}

impl Player {
    pub fn new(pos: V2) -> Player {
        Player {
            pos,
            facing: Dir::Down,
            hp: START_HP,
            max_hp: START_HP,
            keys: 0,
            gems: 0,
            has_sword: false,
            sunsteel: false,
            owned: HashSet::new(),
            bombs: 0,
            mp: 0,
            mp_t: 0.0,
            selected: None,
            item_t: 0.0,
            swimming: false,
            rafting: None,
            attack_t: 0.0,
            invuln_t: 0.0,
            knock: V2::default(),
            knock_t: 0.0,
            walk_t: 0.0,
        }
    }
    pub fn hitbox(&self) -> Aabb {
        Aabb::centered(self.pos, PLAYER_HALF, PLAYER_HALF)
    }
    pub fn has(&self, k: ItemKind) -> bool {
        self.owned.contains(&k)
    }
    pub fn has_gear(&self, g: Gear) -> bool {
        self.has(g.item())
    }
    /// Gear owned, in HUD order.
    pub fn gear(&self) -> Vec<Gear> {
        Gear::ALL.into_iter().filter(|g| self.has_gear(*g)).collect()
    }
    pub fn max_mp(&self) -> i32 {
        if [Gear::Ember, Gear::Frost, Gear::Mend].iter().any(|g| self.has_gear(*g)) { MAX_MP } else { 0 }
    }
    /// Damage of one sword hit.
    pub fn sword_damage(&self) -> i32 {
        (if self.sunsteel { 2 } else { 1 }) + self.has(ItemKind::StrengthRing) as i32
    }
    /// Which shots the shield stops: 0 none, 1 small stones, 2 fireballs as well.
    pub fn shield_level(&self) -> u8 {
        if self.has(ItemKind::TowerShield) {
            2
        } else if self.has(ItemKind::Buckler) {
            1
        } else {
            0
        }
    }
    /// Can the shield stop a shot arriving from `from` moving with `vel` right now?
    pub fn blocks_shot(&self, from: V2, vel: V2, big: bool) -> bool {
        let lvl = self.shield_level();
        if lvl == 0 || (big && lvl < 2) || self.attack_t > 0.0 || self.item_t > 0.0 || self.swimming || self.rafting.is_some() {
            return false;
        }
        let f = self.facing.vec();
        let toward = vel.x * f.x + vel.y * f.y < 0.0; // flying at her face
        let ahead = (from.x - self.pos.x) * f.x + (from.y - self.pos.y) * f.y > -0.1;
        toward && ahead
    }
    pub fn sword_box(&self) -> Option<Aabb> {
        if self.attack_t <= 0.0 || !self.has_sword {
            return None;
        }
        let c = self.pos + self.facing.vec() * 0.8;
        Some(if self.facing.is_horizontal() {
            Aabb::centered(c, 0.5, 0.2)
        } else {
            Aabb::centered(c, 0.2, 0.5)
        })
    }
}

// ---------------------------------------------------------------------------
// Enemies
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum EnemyKind {
    Blob,
    Spitter,
    Bat,
    Boss,
}

impl EnemyKind {
    pub fn max_hp(self) -> i32 {
        match self {
            EnemyKind::Blob => 1,
            EnemyKind::Spitter => 2,
            EnemyKind::Bat => 1,
            EnemyKind::Boss => 10,
        }
    }
    pub fn half_size(self) -> f32 {
        match self {
            EnemyKind::Blob => 0.34,
            EnemyKind::Spitter => 0.38,
            EnemyKind::Bat => 0.3,
            EnemyKind::Boss => 0.8,
        }
    }
    pub fn speed(self) -> f32 {
        match self {
            EnemyKind::Blob => 1.6,
            EnemyKind::Spitter => 2.0,
            EnemyKind::Bat => 3.4,
            EnemyKind::Boss => 2.2,
        }
    }
    /// Contact damage in half-hearts.
    pub fn damage(self) -> i32 {
        match self {
            EnemyKind::Boss => 2,
            _ => 1,
        }
    }
    pub fn name(self) -> &'static str {
        match self {
            EnemyKind::Blob => "blob",
            EnemyKind::Spitter => "spitter",
            EnemyKind::Bat => "bat",
            EnemyKind::Boss => "gorehorn",
        }
    }
    pub fn glyph(self) -> char {
        match self {
            EnemyKind::Blob => 'e',
            EnemyKind::Spitter => 's',
            EnemyKind::Bat => 'v',
            EnemyKind::Boss => 'X',
        }
    }
    fn blocks(self) -> Blocks {
        match self {
            EnemyKind::Bat => Tile::solid_for_flyer,
            _ => Tile::solid,
        }
    }
}

/// Live state of one piece of a multi-part guardian.
#[derive(Clone, Debug)]
pub struct PartState {
    pub hp: i32,
    pub hurt_t: f32,
    pub shoot_t: f32,
}

pub struct Enemy {
    /// Multi-part guardians: how the parts are arranged (None for ordinary enemies).
    pub rig: Option<Rig>,
    pub parts: Vec<PartState>,
    /// The core's recent positions, newest first, for trailing parts.
    pub trail: VecDeque<V2>,
    pub kind: EnemyKind,
    pub pos: V2,
    pub hp: i32,
    pub max_hp: i32,
    pub dir: Dir,
    pub vel: V2,
    pub moving: bool,
    pub think_t: f32,
    pub shoot_t: f32,
    pub charge_t: f32,
    pub hurt_t: f32,
    /// Stunned by the boomerang or frozen by Frost: it can't move or act.
    pub stun_t: f32,
    pub knock: V2,
    pub knock_t: f32,
    pub spawn_t: f32,
    pub anim: f32,
}

pub const SPAWN_TIME: f32 = 0.4;

impl Enemy {
    pub fn new(kind: EnemyKind, pos: V2, rng: &mut Rng) -> Enemy {
        Enemy {
            rig: None,
            parts: Vec::new(),
            trail: VecDeque::new(),
            kind,
            pos,
            hp: kind.max_hp(),
            max_hp: kind.max_hp(),
            dir: rng.dir(),
            vel: V2::default(),
            moving: false,
            think_t: rng.range(0.2, 1.0),
            shoot_t: rng.range(1.2, 2.6),
            charge_t: 0.0,
            hurt_t: 0.0,
            stun_t: 0.0,
            knock: V2::default(),
            knock_t: 0.0,
            spawn_t: if kind == EnemyKind::Boss { 0.8 } else { SPAWN_TIME },
            anim: rng.range(0.0, 10.0),
        }
    }

    pub fn hitbox(&self) -> Aabb {
        let h = self.kind.half_size();
        Aabb::centered(self.pos, h, h)
    }

    /// Give a guardian its parts.
    pub fn with_rig(mut self, rig: Rig, rng: &mut Rng) -> Enemy {
        self.parts = rig
            .parts
            .iter()
            .map(|p| PartState { hp: p.hp, hurt_t: 0.0, shoot_t: p.shoots.map(|s| s.0 * rng.range(0.6, 1.2)).unwrap_or(0.0) })
            .collect();
        self.rig = Some(rig);
        self
    }

    pub fn part_pos(&self, i: usize) -> V2 {
        let Some(rig) = &self.rig else { return self.pos };
        let d = &rig.parts[i];
        match d.motion {
            Motion::Trail { index, spacing } => {
                // path samples are 0.05 tiles apart; before there is enough path, trail straight down
                let gap = 0.05 * spacing as f32;
                self.trail.get(index * spacing).copied().unwrap_or(self.pos + v2(0.0, gap * index as f32))
            }
            _ => self.pos + d.offset(self.anim),
        }
    }

    /// Armour parts (no hp) never break; others break at 0 hp.
    pub fn part_alive(&self, i: usize) -> bool {
        match &self.rig {
            Some(r) => !r.parts[i].breakable() || self.parts[i].hp > 0,
            None => false,
        }
    }

    pub fn part_hitbox(&self, i: usize) -> Aabb {
        let h = self.rig.as_ref().map(|r| r.parts[i].half).unwrap_or(0.4);
        Aabb::centered(self.part_pos(i), h, h)
    }

    /// Shield parts still standing; the core can't be hurt until this is 0.
    pub fn shields_left(&self) -> usize {
        match &self.rig {
            Some(r) => (0..r.parts.len()).filter(|&i| r.parts[i].shield && self.parts[i].hp > 0).count(),
            None => 0,
        }
    }

    pub fn active(&self) -> bool {
        self.spawn_t <= 0.0
    }

    fn wander(&mut self, dt: f32, map: &Map, bounds: Aabb, rng: &mut Rng) {
        self.think_t -= dt;
        if self.think_t <= 0.0 {
            self.think_t = rng.range(0.5, 1.5);
            self.moving = rng.chance(0.75);
            self.dir = rng.dir();
        }
        if self.moving {
            let half = self.kind.half_size();
            let d = self.dir.vec() * (self.kind.speed() * dt);
            let (bx, by) = move_entity(map, &mut self.pos, half, d, self.kind.blocks(), Some(bounds));
            if bx || by {
                self.think_t = 0.0;
            }
        }
    }

    pub fn update(&mut self, dt: f32, map: &Map, bounds: Aabb, target: V2, rng: &mut Rng, out: &mut Vec<Projectile>) {
        self.anim += dt;
        self.hurt_t = (self.hurt_t - dt).max(0.0);
        if self.spawn_t > 0.0 {
            self.spawn_t -= dt;
            return;
        }
        if self.stun_t > 0.0 {
            self.stun_t -= dt;
            self.anim -= dt; // frozen in place
            return;
        }
        let half = self.kind.half_size();
        let blocks = self.kind.blocks();
        if self.knock_t > 0.0 {
            self.knock_t -= dt;
            move_entity(map, &mut self.pos, half, self.knock * dt, blocks, Some(bounds));
            return;
        }
        match self.kind {
            EnemyKind::Blob => self.wander(dt, map, bounds, rng),
            EnemyKind::Spitter => {
                self.shoot_t -= dt;
                if self.shoot_t <= 0.0 {
                    if rng.chance(0.65) {
                        self.dir = Dir::from_vec(target - self.pos);
                    }
                    out.push(Projectile::new(self.pos + self.dir.vec() * 0.45, self.dir.vec() * 6.0, 1, false));
                    self.shoot_t = rng.range(1.6, 3.2);
                    self.think_t = 0.5;
                    self.moving = false;
                } else {
                    self.wander(dt, map, bounds, rng);
                }
            }
            EnemyKind::Bat => {
                self.think_t -= dt;
                if self.think_t <= 0.0 {
                    self.think_t = rng.range(0.3, 0.9);
                    let a = rng.range(0.0, TAU);
                    self.vel = if rng.chance(0.2) {
                        V2::default()
                    } else {
                        v2(a.cos(), a.sin()) * (self.kind.speed() * rng.range(0.5, 1.0))
                    };
                }
                let (bx, by) = move_entity(map, &mut self.pos, half, self.vel * dt, blocks, Some(bounds));
                if bx {
                    self.vel.x = -self.vel.x;
                }
                if by {
                    self.vel.y = -self.vel.y;
                }
            }
            EnemyKind::Boss => {
                // parts: remember the path for trailing segments, run part timers, let shooters fire
                let need = self.rig.as_ref().map(|r| r.trail_len()).unwrap_or(0);
                // record the path by distance moved, so segments keep their spacing when it stops
                if need > 0 && self.trail.front().map_or(true, |p| (*p - self.pos).len() >= 0.05) {
                    self.trail.push_front(self.pos);
                    self.trail.truncate(need + 1);
                }
                let (charges, fans) = self.rig.as_ref().map(|r| (r.charges, r.fans)).unwrap_or((true, true));
                for i in 0..self.parts.len() {
                    self.parts[i].hurt_t = (self.parts[i].hurt_t - dt).max(0.0);
                    let shoots = self.rig.as_ref().and_then(|r| r.parts[i].shoots);
                    if let (Some((every, speed, fire)), true) = (shoots, self.part_alive(i)) {
                        self.parts[i].shoot_t -= dt;
                        if self.parts[i].shoot_t <= 0.0 {
                            self.parts[i].shoot_t = every * rng.range(0.8, 1.2);
                            let from = self.part_pos(i);
                            let aim = (target - from).norm();
                            out.push(Projectile::new(from, aim * speed, if fire { 2 } else { 1 }, fire));
                        }
                    }
                }
                let to = (target - self.pos).norm();
                self.dir = Dir::from_vec(target - self.pos);
                self.think_t -= dt;
                if self.charge_t > 0.0 {
                    self.charge_t -= dt;
                    let (bx, by) = move_entity(map, &mut self.pos, half, self.vel * dt, blocks, Some(bounds));
                    if bx || by {
                        self.charge_t = 0.0;
                    }
                } else {
                    move_entity(map, &mut self.pos, half, to * (self.kind.speed() * 0.5 * dt), blocks, Some(bounds));
                    if self.think_t <= 0.0 && (charges || fans) {
                        if charges && (!fans || rng.chance(0.5)) {
                            self.vel = to * 8.0;
                            self.charge_t = 0.7;
                        } else {
                            let base = to.y.atan2(to.x);
                            for i in -2..=2 {
                                let a = base + i as f32 * 0.3;
                                out.push(Projectile::new(self.pos, v2(a.cos(), a.sin()) * 5.0, 2, true));
                            }
                        }
                        // the angrier it gets, the faster it acts
                        let rage = 1.0 - (self.hp as f32 / self.max_hp as f32) * 0.4;
                        self.think_t = rng.range(1.6, 2.6) / (0.6 + rage);
                    }
                }
            }
        }
    }
}

// ---------------------------------------------------------------------------
// Projectiles
// ---------------------------------------------------------------------------

pub struct Projectile {
    pub pos: V2,
    pub vel: V2,
    pub damage: i32,
    pub life: f32,
    pub big: bool,
}

impl Projectile {
    pub fn new(pos: V2, vel: V2, damage: i32, big: bool) -> Projectile {
        Projectile { pos, vel, damage, life: 4.0, big }
    }
    pub fn hitbox(&self) -> Aabb {
        let h = if self.big { 0.28 } else { 0.15 };
        Aabb::centered(self.pos, h, h)
    }
    pub fn update(&mut self, dt: f32, map: &Map, bounds: Aabb) {
        self.pos += self.vel * dt;
        self.life -= dt;
        let t = map.tile(self.pos.x.floor() as i32, self.pos.y.floor() as i32);
        if t.solid_for_flyer() || !bounds.contains_point(self.pos) {
            self.life = 0.0;
        }
    }
}

// ---------------------------------------------------------------------------
// Wren's own shots: arrows, the boomerang, Ember bolts and bombs
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ShotKind {
    Arrow,
    Boomerang,
    Ember,
    Bomb,
}

pub const BOMB_FUSE: f32 = 1.1;
pub const BLAST_RADIUS: f32 = 1.6;
pub const BOOMERANG_OUT: f32 = 0.45;

pub struct Shot {
    pub kind: ShotKind,
    pub pos: V2,
    pub vel: V2,
    pub dir: Dir,
    pub t: f32,
    pub returning: bool,
    pub done: bool,
}

impl Shot {
    pub fn new(kind: ShotKind, pos: V2, dir: Dir) -> Shot {
        let speed = match kind {
            ShotKind::Arrow => 12.0,
            ShotKind::Boomerang => 9.0,
            ShotKind::Ember => 8.0,
            ShotKind::Bomb => 0.0,
        };
        Shot { kind, pos, vel: dir.vec() * speed, dir, t: 0.0, returning: false, done: false }
    }
    pub fn hitbox(&self) -> Aabb {
        match self.kind {
            ShotKind::Arrow if self.dir.is_horizontal() => Aabb::centered(self.pos, 0.4, 0.12),
            ShotKind::Arrow => Aabb::centered(self.pos, 0.12, 0.4),
            ShotKind::Boomerang => Aabb::centered(self.pos, 0.3, 0.3),
            ShotKind::Ember => Aabb::centered(self.pos, 0.25, 0.25),
            ShotKind::Bomb => Aabb::centered(self.pos, BLAST_RADIUS, BLAST_RADIUS),
        }
    }
    pub fn damage(&self) -> i32 {
        match self.kind {
            ShotKind::Arrow => 2,
            ShotKind::Boomerang => 0,
            ShotKind::Ember => 2,
            ShotKind::Bomb => 3,
        }
    }
}

// ---------------------------------------------------------------------------
// Pickups
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum ItemKind {
    Key,
    HeartContainer,
    Gem,
    Sword,
    Heart,
    Shard,
    // equipment and treasures
    BombSatchel,
    Boomerang,
    Bow,
    EmberWand,
    FrostTome,
    MendTome,
    Buckler,
    TowerShield,
    Flippers,
    Raft,
    StrengthRing,
    SunsteelBlade,
    // supplies
    Bombs,
    Elixir,
    MagicJar,
}

impl ItemKind {
    pub fn name(self) -> &'static str {
        match self {
            ItemKind::Key => "key",
            ItemKind::HeartContainer => "heart_container",
            ItemKind::Gem => "gem",
            ItemKind::Sword => "sword",
            ItemKind::Heart => "heart",
            ItemKind::Shard => "sunstone_shard",
            ItemKind::BombSatchel => "bomb_satchel",
            ItemKind::Boomerang => "boomerang",
            ItemKind::Bow => "bow",
            ItemKind::EmberWand => "ember_wand",
            ItemKind::FrostTome => "frost_tome",
            ItemKind::MendTome => "mend_tome",
            ItemKind::Buckler => "buckler",
            ItemKind::TowerShield => "tower_shield",
            ItemKind::Flippers => "flippers",
            ItemKind::Raft => "raft",
            ItemKind::StrengthRing => "strength_ring",
            ItemKind::SunsteelBlade => "sunsteel_blade",
            ItemKind::Bombs => "bombs",
            ItemKind::Elixir => "elixir",
            ItemKind::MagicJar => "magic_jar",
        }
    }
    /// Sprite drawn for it (art/characters.sprites).
    pub fn sprite(self) -> &'static str {
        match self {
            ItemKind::Shard => "shard",
            ItemKind::Bombs => "bomb",
            k => k.name(),
        }
    }
    pub const ALL: [ItemKind; 21] = [
        ItemKind::Key,
        ItemKind::HeartContainer,
        ItemKind::Gem,
        ItemKind::Sword,
        ItemKind::Heart,
        ItemKind::Shard,
        ItemKind::BombSatchel,
        ItemKind::Boomerang,
        ItemKind::Bow,
        ItemKind::EmberWand,
        ItemKind::FrostTome,
        ItemKind::MendTome,
        ItemKind::Buckler,
        ItemKind::TowerShield,
        ItemKind::Flippers,
        ItemKind::Raft,
        ItemKind::StrengthRing,
        ItemKind::SunsteelBlade,
        ItemKind::Bombs,
        ItemKind::Elixir,
        ItemKind::MagicJar,
    ];
    pub fn parse(s: &str) -> Option<ItemKind> {
        ItemKind::ALL.into_iter().find(|k| k.name() == s)
    }
    /// Kept for good once taken (equipment and treasures), as opposed to supplies.
    pub fn is_equipment(self) -> bool {
        matches!(
            self,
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
                | ItemKind::SunsteelBlade
        )
    }
    /// Name shown in messages and shops.
    pub fn title(self) -> &'static str {
        match self {
            ItemKind::Key => "Small Key",
            ItemKind::HeartContainer => "Heart Container",
            ItemKind::Gem => "Gems",
            ItemKind::Sword => "Dawnblade",
            ItemKind::Heart => "Heart",
            ItemKind::Shard => "Sunstone Shard",
            ItemKind::BombSatchel => "Bomb Satchel",
            ItemKind::Boomerang => "Boomerang",
            ItemKind::Bow => "Hunter's Bow",
            ItemKind::EmberWand => "Ember Wand",
            ItemKind::FrostTome => "Frost Tome",
            ItemKind::MendTome => "Mend Tome",
            ItemKind::Buckler => "Oak Buckler",
            ItemKind::TowerShield => "Tower Shield",
            ItemKind::Flippers => "Flippers",
            ItemKind::Raft => "Raft",
            ItemKind::StrengthRing => "Ring of Strength",
            ItemKind::SunsteelBlade => "Sunsteel Blade",
            ItemKind::Bombs => "Bombs x4",
            ItemKind::Elixir => "Elixir",
            ItemKind::MagicJar => "Magic Jar",
        }
    }
    /// What finding it tells you.
    pub fn found_text(self) -> &'static str {
        match self {
            ItemKind::BombSatchel => "Bomb Satchel! Q/Tab picks it, K/C sets a bomb. Blast cracked rock.",
            ItemKind::Boomerang => "Boomerang! It stuns foes and fetches items. Q/Tab to pick, K/C to throw.",
            ItemKind::Bow => "Hunter's Bow! Each arrow costs a gem. Shoot the eye-stones.",
            ItemKind::EmberWand => "Ember Wand! Cast fire (2 magic) to burn withered thickets.",
            ItemKind::FrostTome => "Frost Tome! Cast it (4 magic) to freeze every foe nearby.",
            ItemKind::MendTome => "Mend Tome! Cast it (6 magic) to heal two hearts.",
            ItemKind::Buckler => "Oak Buckler! Face a stone to block it. You can't block while you swing.",
            ItemKind::TowerShield => "Tower Shield! It blocks even a guardian's fireballs.",
            ItemKind::Flippers => "Flippers! Now you can swim in shallow water (but not deep water).",
            ItemKind::Raft => "Raft! Walk off a dock onto the water to sail across.",
            ItemKind::StrengthRing => "Ring of Strength! Your sword hits harder, and you can shove boulders.",
            ItemKind::SunsteelBlade => "The Sunsteel Blade! Your sword strikes twice as hard.",
            _ => "",
        }
    }
    pub fn glyph(self) -> char {
        match self {
            ItemKind::Key => 'k',
            ItemKind::HeartContainer => 'h',
            ItemKind::Gem => 'g',
            ItemKind::Sword => 'w',
            ItemKind::Heart => 'H',
            ItemKind::Shard => '$',
            ItemKind::Bombs => '0',
            ItemKind::MagicJar => 'm',
            ItemKind::Elixir => 'p',
            _ => '&',
        }
    }
}

#[derive(Clone, Debug)]
pub struct Pickup {
    pub kind: ItemKind,
    pub pos: V2,
    /// Map tile this item was placed on (persistent items are remembered once taken).
    pub origin: Option<(i32, i32)>,
    /// Remaining seconds for enemy drops; None = stays forever.
    pub life: Option<f32>,
}

impl Pickup {
    pub fn drop(kind: ItemKind, pos: V2) -> Pickup {
        Pickup { kind, pos, origin: None, life: Some(10.0) }
    }
}
