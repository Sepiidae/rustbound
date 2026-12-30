//! Map files: one file per area (overworld, each dungeon), split into 16x11 rooms.

use crate::entities::{EnemyKind, ItemKind};
use crate::math::{Aabb, V2};
use crate::tiles::Tile;

pub const ROOM_W: i32 = 16;
pub const ROOM_H: i32 = 11;

/// All maps are embedded in the binary so the game runs from anywhere.
/// Edit the files in `maps/` and rebuild to change the world.
pub const MAP_SOURCES: &[(&str, &str)] = &[
    ("overworld", include_str!("../maps/overworld.map")),
    ("dungeon1", include_str!("../maps/dungeon1.map")),
    ("dungeon2", include_str!("../maps/dungeon2.map")),
    ("dungeon3", include_str!("../maps/dungeon3.map")),
    ("dungeon4", include_str!("../maps/dungeon4.map")),
    ("dungeon5", include_str!("../maps/dungeon5.map")),
    ("dungeon6", include_str!("../maps/dungeon6.map")),
    ("dungeon7", include_str!("../maps/dungeon7.map")),
    ("dungeon8", include_str!("../maps/dungeon8.map")),
    ("dungeon9", include_str!("../maps/dungeon9.map")),
    // huts, shops, dens and secret caves on the overworld
    ("shop_meadow", include_str!("../maps/shop_meadow.map")),
    ("seer_meadow", include_str!("../maps/seer_meadow.map")),
    ("den_plains", include_str!("../maps/den_plains.map")),
    ("shrine_peaks", include_str!("../maps/shrine_peaks.map")),
    ("hermit_wood", include_str!("../maps/hermit_wood.map")),
    ("bazaar_shore", include_str!("../maps/bazaar_shore.map")),
    ("spring_dunes", include_str!("../maps/spring_dunes.map")),
    ("smithy_peaks", include_str!("../maps/smithy_peaks.map")),
];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum MapKind {
    Overworld,
    Dungeon,
    /// A single room inside a hut, shop, den or secret cave.
    Interior,
}

impl MapKind {
    pub fn name(self) -> &'static str {
        match self {
            MapKind::Overworld => "overworld",
            MapKind::Dungeon => "dungeon",
            MapKind::Interior => "interior",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Marker {
    PlayerStart,
    Enemy(EnemyKind),
    Item(ItemKind),
}

pub fn marker_from_char(c: char) -> Option<Marker> {
    Some(match c {
        'P' => Marker::PlayerStart,
        'e' => Marker::Enemy(EnemyKind::Blob),
        's' => Marker::Enemy(EnemyKind::Spitter),
        'v' => Marker::Enemy(EnemyKind::Bat),
        'X' => Marker::Enemy(EnemyKind::Boss),
        'k' => Marker::Item(ItemKind::Key),
        'h' => Marker::Item(ItemKind::HeartContainer),
        'g' => Marker::Item(ItemKind::Gem),
        'w' => Marker::Item(ItemKind::Sword),
        _ => return None,
    })
}

#[derive(Clone, Debug)]
pub struct Warp {
    pub x: i32,
    pub y: i32,
    pub target: String,
    pub tx: i32,
    pub ty: i32,
}

/// Something on offer in an interior: step onto it to pay and take it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum WareKind {
    Item(ItemKind),
    /// A game of chance: pay the price, win back 0 to 4 times as much.
    Gamble,
    /// A healing spring: refills life and magic.
    Spring,
}

#[derive(Clone, Debug)]
pub struct Ware {
    pub x: i32,
    pub y: i32,
    pub kind: WareKind,
    pub price: i32,
}

/// Someone standing in an interior (drawn with the named sprite; blocks the way).
#[derive(Clone, Debug)]
pub struct Keeper {
    pub x: i32,
    pub y: i32,
    pub sprite: String,
}

#[derive(Clone, Debug)]
pub struct Map {
    pub id: String,
    pub name: String,
    pub kind: MapKind,
    pub rooms_w: i32,
    pub rooms_h: i32,
    pub width: i32,
    pub height: i32,
    tiles: Vec<Tile>,
    pub spawns: Vec<(i32, i32, Marker)>,
    pub warps: Vec<Warp>,
    /// Named areas in room coordinates (x0, y0, x1, y1, name); first match wins.
    pub regions: Vec<(i32, i32, i32, i32, String)>,
    /// Boss name for messages (dungeons).
    pub boss_name: Option<String>,
    /// Hits the boss takes to defeat.
    pub boss_hp: Option<i32>,
    /// Sunstone Shards needed before the entrance opens.
    pub seal: Option<usize>,
    /// Interiors: things for sale, people, and what is said on entering.
    pub wares: Vec<Ware>,
    pub keepers: Vec<Keeper>,
    pub greeting: Option<String>,
    /// Rooms that are part of the map (all-wall rooms are filler).
    room_used: Vec<bool>,
}

fn ints<const N: usize>(s: &str) -> Option<[i32; N]> {
    let mut out = [0; N];
    let mut it = s.split_whitespace();
    for slot in out.iter_mut() {
        *slot = it.next()?.parse().ok()?;
    }
    if it.next().is_some() {
        return None;
    }
    Some(out)
}

impl Map {
    pub fn parse(id: &str, src: &str) -> Result<Map, String> {
        let lines: Vec<&str> = src.lines().map(|l| l.trim_end_matches('\r')).collect();
        let mut name = id.to_string();
        let mut kind = None;
        let mut rooms = None;
        let mut warps = Vec::new();
        let mut regions = Vec::new();
        let mut boss_name = None;
        let mut boss_hp = None;
        let mut seal = None;
        let mut wares = Vec::new();
        let mut keepers = Vec::new();
        let mut greeting = None;
        let mut items: Vec<(i32, i32, ItemKind)> = Vec::new();
        let mut blocks: Vec<(i32, i32, usize)> = Vec::new(); // (cx, cy, first line index)
        let mut i = 0;
        while i < lines.len() {
            let lineno = i + 1;
            let t = lines[i].trim();
            i += 1;
            if t.is_empty() || t.starts_with(';') {
                continue;
            }
            let err = |what: &str| format!("{id}.map line {lineno}: {what}: '{t}'");
            if let Some(v) = t.strip_prefix("name:") {
                name = v.trim().to_string();
            } else if let Some(v) = t.strip_prefix("kind:") {
                kind = Some(match v.trim() {
                    "overworld" => MapKind::Overworld,
                    "dungeon" => MapKind::Dungeon,
                    "interior" => MapKind::Interior,
                    _ => return Err(err("kind must be 'overworld', 'dungeon' or 'interior'")),
                });
            } else if let Some(v) = t.strip_prefix("rooms:") {
                let [w, h] = ints::<2>(&v.replace(['x', 'X'], " ")).ok_or_else(|| err("expected 'rooms: <w> x <h>'"))?;
                if w < 1 || h < 1 || w > 16 || h > 16 {
                    return Err(err("room grid must be between 1x1 and 16x16"));
                }
                rooms = Some((w, h));
            } else if let Some(v) = t.strip_prefix("warp ") {
                let parts: Vec<&str> = v.split_whitespace().collect();
                if parts.len() != 5 {
                    return Err(err("expected 'warp <x> <y> <map> <tx> <ty>'"));
                }
                let n = |s: &str| s.parse::<i32>().map_err(|_| err("bad number"));
                warps.push(Warp { x: n(parts[0])?, y: n(parts[1])?, target: parts[2].to_string(), tx: n(parts[3])?, ty: n(parts[4])? });
            } else if let Some(v) = t.strip_prefix("boss:") {
                boss_name = Some(v.trim().to_string());
            } else if let Some(v) = t.strip_prefix("boss_hp:") {
                boss_hp = Some(v.trim().parse::<i32>().ok().filter(|n| (1..=200).contains(n)).ok_or_else(|| err("boss_hp must be 1-200"))?);
            } else if let Some(v) = t.strip_prefix("seal:") {
                seal = Some(v.trim().parse::<usize>().map_err(|_| err("seal must be a number of shards"))?);
            } else if let Some(v) = t.strip_prefix("greeting:") {
                greeting = Some(v.trim().to_string());
            } else if let Some(v) = t.strip_prefix("item ") {
                let parts: Vec<&str> = v.split_whitespace().collect();
                if parts.len() != 3 {
                    return Err(err("expected 'item <x> <y> <kind>'"));
                }
                let n = |s: &str| s.parse::<i32>().map_err(|_| err("bad number"));
                let k = ItemKind::parse(parts[2]).ok_or_else(|| err("unknown item"))?;
                items.push((n(parts[0])?, n(parts[1])?, k));
            } else if let Some(v) = t.strip_prefix("ware ") {
                let parts: Vec<&str> = v.split_whitespace().collect();
                if parts.len() != 4 {
                    return Err(err("expected 'ware <x> <y> <item|gamble|spring> <price>'"));
                }
                let n = |s: &str| s.parse::<i32>().map_err(|_| err("bad number"));
                let kind = match parts[2] {
                    "gamble" => WareKind::Gamble,
                    "spring" => WareKind::Spring,
                    k => WareKind::Item(ItemKind::parse(k).ok_or_else(|| err("unknown item"))?),
                };
                let price = n(parts[3])?;
                if !(0..=999).contains(&price) {
                    return Err(err("price must be 0-999"));
                }
                wares.push(Ware { x: n(parts[0])?, y: n(parts[1])?, kind, price });
            } else if let Some(v) = t.strip_prefix("keeper ") {
                let parts: Vec<&str> = v.split_whitespace().collect();
                if parts.len() != 3 {
                    return Err(err("expected 'keeper <x> <y> <sprite>'"));
                }
                let n = |s: &str| s.parse::<i32>().map_err(|_| err("bad number"));
                keepers.push(Keeper { x: n(parts[0])?, y: n(parts[1])?, sprite: parts[2].to_string() });
            } else if let Some(v) = t.strip_prefix("region ") {
                let parts: Vec<&str> = v.splitn(5, char::is_whitespace).collect();
                if parts.len() != 5 {
                    return Err(err("expected 'region <x0> <y0> <x1> <y1> <name>'"));
                }
                let n = |s: &str| s.parse::<i32>().map_err(|_| err("bad number"));
                regions.push((n(parts[0])?, n(parts[1])?, n(parts[2])?, n(parts[3])?, parts[4].trim().to_string()));
            } else if let Some(v) = t.strip_prefix("room ") {
                let [cx, cy] = ints::<2>(v).ok_or_else(|| err("expected 'room <col> <row>'"))?;
                if i + ROOM_H as usize > lines.len() {
                    return Err(err("room block is cut short"));
                }
                blocks.push((cx, cy, i));
                i += ROOM_H as usize;
            } else {
                return Err(err("unrecognised line"));
            }
        }

        let kind = kind.ok_or_else(|| format!("{id}.map: missing 'kind:'"))?;
        let (rooms_w, rooms_h) = rooms.ok_or_else(|| format!("{id}.map: missing 'rooms:'"))?;
        let (width, height) = (rooms_w * ROOM_W, rooms_h * ROOM_H);
        let floor = match kind {
            MapKind::Overworld => Tile::Grass,
            MapKind::Dungeon | MapKind::Interior => Tile::Floor,
        };
        let mut tiles: Vec<Option<Tile>> = vec![None; (width * height) as usize];
        let mut spawns = Vec::new();
        for (cx, cy, start) in blocks {
            if cx < 0 || cy < 0 || cx >= rooms_w || cy >= rooms_h {
                return Err(format!("{id}.map line {}: room {cx} {cy} is outside the {rooms_w}x{rooms_h} grid", start));
            }
            for ry in 0..ROOM_H {
                let li = start + ry as usize;
                let row: Vec<char> = lines[li].chars().collect();
                if row.len() != ROOM_W as usize {
                    return Err(format!("{id}.map line {}: room rows must be exactly {ROOM_W} characters (got {})", li + 1, row.len()));
                }
                for (rx, ch) in row.into_iter().enumerate() {
                    let x = cx * ROOM_W + rx as i32;
                    let y = cy * ROOM_H + ry;
                    let idx = (y * width + x) as usize;
                    if tiles[idx].is_some() {
                        return Err(format!("{id}.map: room {cx} {cy} is defined twice"));
                    }
                    if let Some(t) = Tile::from_char(ch) {
                        tiles[idx] = Some(t);
                    } else if let Some(m) = marker_from_char(ch) {
                        tiles[idx] = Some(floor);
                        spawns.push((x, y, m));
                    } else {
                        return Err(format!("{id}.map line {}: unknown character '{ch}'", li + 1));
                    }
                }
            }
        }
        let tiles = tiles
            .into_iter()
            .enumerate()
            .map(|(i, t)| {
                t.ok_or_else(|| {
                    let (x, y) = (i as i32 % width, i as i32 / width);
                    format!("{id}.map: room {} {} is missing", x / ROOM_W, y / ROOM_H)
                })
            })
            .collect::<Result<Vec<_>, _>>()?;

        let room_used = (0..rooms_w * rooms_h)
            .map(|i| {
                let (rx, ry) = (i % rooms_w, i / rooms_w);
                (0..ROOM_H).any(|y| (0..ROOM_W).any(|x| !tiles[((ry * ROOM_H + y) * width + rx * ROOM_W + x) as usize].solid()))
            })
            .collect();
        let mut map = Map {
            id: id.to_string(),
            name,
            kind,
            rooms_w,
            rooms_h,
            width,
            height,
            tiles,
            spawns,
            warps,
            regions,
            boss_name,
            boss_hp,
            seal,
            wares,
            keepers,
            greeting,
            room_used,
        };
        // Draw each marker on the same ground as its neighbours (sand in the dunes, etc.).
        let marked: std::collections::HashSet<(i32, i32)> = map.spawns.iter().map(|s| (s.0, s.1)).collect();
        for (x, y, _) in map.spawns.clone() {
            let ground = [(x - 1, y), (x + 1, y), (x, y - 1), (x, y + 1)]
                .into_iter()
                .filter(|p| !marked.contains(p))
                .map(|(a, b)| map.tile(a, b))
                .find(|t| matches!(t, Tile::Grass | Tile::Path | Tile::Floor));
            if let Some(t) = ground {
                map.set_tile(x, y, t);
            }
        }
        for w in &map.warps {
            let t = map.tile(w.x, w.y);
            if !t.is_warp() && !t.is_gate() {
                return Err(format!("{id}.map: warp at {} {} is not on a cave/stairs/hut tile (or a gate hiding one)", w.x, w.y));
            }
        }
        for (x, y, k) in items {
            if map.tile(x, y).solid() || !map.in_bounds(x, y) {
                return Err(format!("{id}.map: item {} at {x} {y} is not on open ground", k.name()));
            }
            map.spawns.push((x, y, Marker::Item(k)));
        }
        // people stand behind their counters: you can't walk through them
        for k in map.keepers.clone() {
            if !map.in_bounds(k.x, k.y) {
                return Err(format!("{id}.map: keeper at {} {} is off the map", k.x, k.y));
            }
            map.set_tile(k.x, k.y, Tile::Block);
        }
        for w in &map.wares {
            if map.tile(w.x, w.y).solid() || !map.in_bounds(w.x, w.y) {
                return Err(format!("{id}.map: ware at {} {} is not on open ground", w.x, w.y));
            }
        }
        Ok(map)
    }

    pub fn in_bounds(&self, x: i32, y: i32) -> bool {
        x >= 0 && y >= 0 && x < self.width && y < self.height
    }

    pub fn tile(&self, x: i32, y: i32) -> Tile {
        if !self.in_bounds(x, y) {
            return match self.kind {
                MapKind::Overworld => Tile::Tree,
                MapKind::Dungeon | MapKind::Interior => Tile::Wall,
            };
        }
        self.tiles[(y * self.width + x) as usize]
    }

    pub fn set_tile(&mut self, x: i32, y: i32, t: Tile) {
        if self.in_bounds(x, y) {
            let w = self.width;
            self.tiles[(y * w + x) as usize] = t;
        }
    }

    pub fn floor_tile(&self) -> Tile {
        match self.kind {
            MapKind::Overworld => Tile::Grass,
            MapKind::Dungeon | MapKind::Interior => Tile::Floor,
        }
    }

    /// What a cleared gate (or opened door) turns into: the cave it hid, or plain ground.
    pub fn cleared_tile(&self, x: i32, y: i32) -> Tile {
        if self.warp_at(x, y).is_some() {
            Tile::Cave
        } else {
            self.floor_tile()
        }
    }

    pub fn ware_at(&self, x: i32, y: i32) -> Option<&Ware> {
        self.wares.iter().find(|w| w.x == x && w.y == y)
    }

    pub fn keeper_at(&self, x: i32, y: i32) -> Option<&Keeper> {
        self.keepers.iter().find(|k| k.x == x && k.y == y)
    }

    pub fn warp_at(&self, x: i32, y: i32) -> Option<&Warp> {
        self.warps.iter().find(|w| w.x == x && w.y == y)
    }

    pub fn player_start(&self) -> Option<(i32, i32)> {
        self.spawns.iter().find(|s| s.2 == Marker::PlayerStart).map(|s| (s.0, s.1))
    }

    pub fn has_boss(&self) -> bool {
        self.spawns.iter().any(|s| s.2 == Marker::Enemy(EnemyKind::Boss))
    }

    pub fn room_used(&self, room: (i32, i32)) -> bool {
        room.0 >= 0 && room.1 >= 0 && room.0 < self.rooms_w && room.1 < self.rooms_h && self.room_used[(room.1 * self.rooms_w + room.0) as usize]
    }

    pub fn region_name(&self, room: (i32, i32)) -> Option<&str> {
        self.regions
            .iter()
            .find(|r| room.0 >= r.0 && room.0 <= r.2 && room.1 >= r.1 && room.1 <= r.3)
            .map(|r| r.4.as_str())
    }

    /// Region name if the map has regions, otherwise the map's name.
    pub fn place_name(&self, room: (i32, i32)) -> &str {
        self.region_name(room).unwrap_or(&self.name)
    }

    pub fn room_of(&self, p: V2) -> (i32, i32) {
        (
            ((p.x / ROOM_W as f32).floor() as i32).clamp(0, self.rooms_w - 1),
            ((p.y / ROOM_H as f32).floor() as i32).clamp(0, self.rooms_h - 1),
        )
    }

    pub fn room_rect(&self, r: (i32, i32)) -> Aabb {
        Aabb { x: (r.0 * ROOM_W) as f32, y: (r.1 * ROOM_H) as f32, w: ROOM_W as f32, h: ROOM_H as f32 }
    }
}

pub fn load_all() -> Vec<Map> {
    MAP_SOURCES
        .iter()
        .map(|(id, src)| Map::parse(id, src).unwrap_or_else(|e| panic!("map error: {e}")))
        .collect()
}

#[cfg(test)]
pub fn total_shards() -> usize {
    load_all().iter().filter(|m| m.has_boss()).count()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::{HashSet, VecDeque};

    #[test]
    fn interiors_have_a_way_out_and_valid_wares() {
        for m in maps().into_iter().filter(|m| m.kind == MapKind::Interior) {
            assert_eq!((m.rooms_w, m.rooms_h), (1, 1), "{} should be one room", m.id);
            assert!(m.warps.iter().any(|w| w.target == "overworld"), "{} has no way out", m.id);
            for w in &m.wares {
                assert!(!m.tile(w.x, w.y).solid(), "{}: ware on a solid tile", m.id);
            }
            for k in &m.keepers {
                assert!(["keeper", "seer"].contains(&k.sprite.as_str()), "{}: unknown keeper sprite {}", m.id, k.sprite);
            }
        }
    }

    fn maps() -> Vec<Map> {
        load_all()
    }

    fn passable(t: Tile) -> bool {
        // locked doors open with keys, bushes are cut with the sword
        !t.solid() || matches!(t, Tile::Locked | Tile::Bush)
    }

    #[test]
    fn all_maps_parse_and_have_expected_shape() {
        let ms = maps();
        assert!(ms.iter().any(|m| m.id == "overworld" && m.player_start().is_some()));
        assert_eq!(ms.iter().filter(|m| m.kind == MapKind::Dungeon).count(), 9);
        assert_eq!(total_shards(), 9);
        let ow = ms.iter().find(|m| m.id == "overworld").unwrap();
        assert_eq!((ow.rooms_w, ow.rooms_h), (16, 8), "same screen count as the 1986 original");
        assert_eq!(ow.region_name((7, 7)), Some("Greenreach Meadow"));
        assert_eq!(ow.region_name((0, 0)), Some("Whispering Wood"));
    }

    /// Same footprint rules as the 1986 original: every dungeon fits the 8x8 dungeon map,
    /// levels 1-6 share one 16x8 grid (128 rooms) and levels 7-9 share another.
    #[test]
    fn dungeons_match_the_original_footprint() {
        let ms = maps();
        let rooms = |id: &str| {
            let m = ms.iter().find(|m| m.id == id).unwrap();
            assert!(m.rooms_w <= 8 && m.rooms_h <= 8, "{id} is larger than 8x8");
            (0..m.rooms_h).flat_map(|y| (0..m.rooms_w).map(move |x| (x, y))).filter(|r| m.room_used(*r)).count()
        };
        let counts: Vec<usize> = (1..=9).map(|i| rooms(&format!("dungeon{i}"))).collect();
        assert!(counts[..6].iter().sum::<usize>() <= 128, "{counts:?}");
        assert!(counts[6..].iter().sum::<usize>() <= 128, "{counts:?}");
        assert!(counts.windows(2).take(8).all(|w| w[1] + 8 >= w[0]), "sizes should broadly grow: {counts:?}");
        assert_eq!(*counts.iter().max().unwrap(), counts[8], "the last dungeon is the biggest");
        let last = ms.iter().find(|m| m.id == "dungeon9").unwrap();
        assert_eq!(last.seal, Some(8));
    }

    /// Play each dungeon with keys: explore, pick up every reachable key, open a locked
    /// door only when holding a key, and make sure the boss is always reachable.
    #[test]
    fn every_dungeon_is_solvable_with_its_keys() {
        for m in maps().into_iter().filter(|m| m.kind == MapKind::Dungeon) {
            let mut m = m;
            let w = m.warps.iter().find(|w| m.tile(w.x, w.y) == Tile::Stairs).unwrap().clone();
            let start = (w.x, w.y - 1);
            let keys_at: HashSet<(i32, i32)> = m.spawns.iter().filter(|s| s.2 == Marker::Item(ItemKind::Key)).map(|s| (s.0, s.1)).collect();
            let boss = m.spawns.iter().find(|s| s.2 == Marker::Enemy(EnemyKind::Boss)).map(|s| (s.0, s.1)).unwrap();
            let mut held = 0;
            let mut taken: HashSet<(i32, i32)> = HashSet::new();
            loop {
                let mut seen = HashSet::from([start]);
                let mut q = VecDeque::from([start]);
                let mut doors = Vec::new();
                while let Some((x, y)) = q.pop_front() {
                    for n in [(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)] {
                        let t = m.tile(n.0, n.1);
                        if t == Tile::Locked {
                            doors.push(n);
                        } else if !t.solid() && seen.insert(n) {
                            q.push_back(n);
                        }
                    }
                }
                if seen.contains(&boss) {
                    break;
                }
                for k in keys_at.iter().filter(|k| seen.contains(k) && !taken.contains(k)).copied().collect::<Vec<_>>() {
                    taken.insert(k);
                    held += 1;
                }
                assert!(held > 0 && !doors.is_empty(), "{}: stuck before the boss with {held} keys", m.id);
                held -= 1;
                let mut st = vec![doors[0]];
                while let Some((x, y)) = st.pop() {
                    if m.tile(x, y) == Tile::Locked {
                        m.set_tile(x, y, Tile::Floor);
                        st.extend([(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)]);
                    }
                }
            }
        }
    }

    #[test]
    fn room_edges_line_up() {
        for m in maps() {
            for y in 0..m.height {
                for cx in 1..m.rooms_w {
                    let x = cx * ROOM_W;
                    assert_eq!(passable(m.tile(x - 1, y)), passable(m.tile(x, y)), "{}: horizontal seam mismatch at x={x} y={y}", m.id);
                }
            }
            for x in 0..m.width {
                for cy in 1..m.rooms_h {
                    let y = cy * ROOM_H;
                    assert_eq!(passable(m.tile(x, y - 1)), passable(m.tile(x, y)), "{}: vertical seam mismatch at x={x} y={y}", m.id);
                }
            }
        }
    }

    #[test]
    fn warps_land_on_open_ground() {
        let ms = maps();
        for m in &ms {
            for y in 0..m.height {
                for x in 0..m.width {
                    if m.tile(x, y).is_warp() {
                        assert!(m.warp_at(x, y).is_some(), "{}: warp tile at {x},{y} has no 'warp' line", m.id);
                    }
                }
            }
            for w in &m.warps {
                let t = ms.iter().find(|o| o.id == w.target).unwrap_or_else(|| panic!("{}: unknown warp target {}", m.id, w.target));
                let tile = t.tile(w.tx, w.ty);
                assert!(!tile.solid() && !tile.is_warp(), "{}: warp lands on {:?} in {}", m.id, tile, t.id);
            }
        }
    }

    /// Can you get onto this tile with this equipment? (Doors open with keys, bushes are cut.)
    fn passable_with(t: Tile, have: &HashSet<ItemKind>) -> bool {
        match t {
            Tile::Cracked => have.contains(&ItemKind::BombSatchel),
            Tile::Thicket => have.contains(&ItemKind::EmberWand),
            Tile::Boulder => have.contains(&ItemKind::StrengthRing),
            Tile::EyeStone => have.contains(&ItemKind::Bow),
            Tile::Water => false, // handled by the caller: swimming is for outdoors only
            Tile::DeepWater => have.contains(&ItemKind::Raft),
            t => passable(t),
        }
    }

    /// Every tile (map, x, y) you can reach from the start with this equipment.
    fn explore(ms: &[Map], have: &HashSet<ItemKind>) -> HashSet<(usize, i32, i32)> {
        let idx = |id: &str| ms.iter().position(|m| m.id == id).unwrap();
        let start_map = idx("overworld");
        let (sx, sy) = ms[start_map].player_start().unwrap();
        let mut seen = HashSet::from([(start_map, sx, sy)]);
        let mut q = VecDeque::from([(start_map, sx, sy)]);
        while let Some((mi, x, y)) = q.pop_front() {
            let m = &ms[mi];
            let mut next = vec![(mi, x + 1, y), (mi, x - 1, y), (mi, x, y + 1), (mi, x, y - 1)];
            if let Some(w) = m.warp_at(x, y) {
                next.push((idx(&w.target), w.tx, w.ty));
            }
            for (ni, nx, ny) in next {
                let nm = &ms[ni];
                let t = nm.tile(nx, ny);
                let swim = t == Tile::Water && nm.kind == MapKind::Overworld && (have.contains(&ItemKind::Flippers) || have.contains(&ItemKind::Raft));
                if nm.in_bounds(nx, ny) && (swim || passable_with(t, have)) && seen.insert((ni, nx, ny)) {
                    q.push_back((ni, nx, ny));
                }
            }
        }
        seen
    }

    /// Equipment lying (or for sale) on the reachable tiles.
    fn equipment_in(ms: &[Map], seen: &HashSet<(usize, i32, i32)>) -> HashSet<ItemKind> {
        let mut found = HashSet::new();
        for (mi, m) in ms.iter().enumerate() {
            for &(x, y, mk) in &m.spawns {
                if let Marker::Item(k) = mk {
                    if k.is_equipment() && seen.contains(&(mi, x, y)) {
                        found.insert(k);
                    }
                }
            }
            for w in &m.wares {
                if let WareKind::Item(k) = w.kind {
                    if k.is_equipment() && seen.contains(&(mi, w.x, w.y)) {
                        found.insert(k);
                    }
                }
            }
        }
        found
    }

    /// Play the whole game on paper: explore, take every treasure you can reach, repeat.
    /// Returns the dungeons in the order they open up, one group per round.
    fn progression(ms: &[Map]) -> (Vec<Vec<String>>, HashSet<(usize, i32, i32)>) {
        let mut have = HashSet::new();
        let mut opened: Vec<Vec<String>> = Vec::new();
        let mut known: HashSet<String> = HashSet::new();
        loop {
            let seen = explore(ms, &have);
            let mut new: Vec<String> = ms
                .iter()
                .enumerate()
                .filter(|(_, m)| m.kind == MapKind::Dungeon)
                .filter(|(mi, m)| m.player_start().is_none() && seen.iter().any(|s| s.0 == *mi) && !known.contains(&m.id))
                .map(|(_, m)| m.id.clone())
                .collect();
            new.sort();
            if !new.is_empty() {
                known.extend(new.iter().cloned());
                opened.push(new);
            }
            let more = equipment_in(ms, &seen);
            if more.is_subset(&have) {
                return (opened, seen);
            }
            have.extend(more);
        }
    }

    /// Each dungeon's treasure opens the way to the next, in a set order.
    #[test]
    fn dungeons_open_in_order_with_their_treasures() {
        let ms = maps();
        let (order, _) = progression(&ms);
        let want: Vec<Vec<&str>> = vec![
            vec!["dungeon1"],
            vec!["dungeon2"],
            vec!["dungeon3"],
            vec!["dungeon4"],
            vec!["dungeon5"],
            vec!["dungeon6", "dungeon7"],
            vec!["dungeon8"],
        ];
        // the Hollow Throne is sealed by shards, not by an item; it opens with the first group
        let order: Vec<Vec<String>> = order.into_iter().map(|g| g.into_iter().filter(|d| d != "dungeon9").collect()).collect();
        assert_eq!(order, want, "dungeons open in the wrong order");
        let treasure = |id: &str| {
            let m = ms.iter().find(|m| m.id == id).unwrap();
            m.spawns.iter().filter_map(|s| if let Marker::Item(k) = s.2 { Some(k) } else { None }).find(|k| k.is_equipment())
        };
        let chain = [
            ("dungeon1", ItemKind::BombSatchel),
            ("dungeon2", ItemKind::EmberWand),
            ("dungeon3", ItemKind::StrengthRing),
            ("dungeon4", ItemKind::Flippers),
            ("dungeon5", ItemKind::Bow),
            ("dungeon6", ItemKind::Raft),
            ("dungeon7", ItemKind::Boomerang),
            ("dungeon8", ItemKind::TowerShield),
        ];
        for (id, k) in chain {
            assert_eq!(treasure(id), Some(k), "{id} should hold the {}", k.name());
        }
    }

    #[test]
    fn everything_is_reachable_and_keys_suffice() {
        let ms = maps();
        let (_, seen) = progression(&ms);
        for (mi, m) in ms.iter().enumerate() {
            for &(x, y, mk) in &m.spawns {
                if matches!(mk, Marker::Item(_) | Marker::Enemy(EnemyKind::Boss)) {
                    assert!(seen.contains(&(mi, x, y)), "{}: {:?} at {x},{y} is unreachable", m.id, mk);
                }
            }
            // each group of adjacent locked tiles is one door and needs one key
            let mut doors = 0;
            let mut done = HashSet::new();
            for y in 0..m.height {
                for x in 0..m.width {
                    if m.tile(x, y) == Tile::Locked && done.insert((x, y)) {
                        doors += 1;
                        let mut st = vec![(x, y)];
                        while let Some((a, b)) = st.pop() {
                            for (c, d) in [(a + 1, b), (a - 1, b), (a, b + 1), (a, b - 1)] {
                                if m.tile(c, d) == Tile::Locked && done.insert((c, d)) {
                                    st.push((c, d));
                                }
                            }
                        }
                    }
                }
            }
            let keys = m.spawns.iter().filter(|s| s.2 == Marker::Item(ItemKind::Key)).count();
            assert!(keys >= doors, "{}: {doors} locked doors but only {keys} keys", m.id);
        }
    }
}
