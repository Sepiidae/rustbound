//! Save slots stored as small human-readable text files.
//!
//! Location (override with RUSTBOUND_SAVE_DIR):
//!   Windows: %APPDATA%\Rustbound
//!   macOS:   ~/Library/Application Support/Rustbound
//!   Linux:   $XDG_DATA_HOME/rustbound or ~/.local/share/rustbound

use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::PathBuf;

use crate::entities::{Dir, Gear, ItemKind};
use crate::game::{Phase, Place, World};
use crate::math::v2;

pub const SLOTS: u8 = 3;
const MAGIC: &str = "rustbound-save 4";
/// Version 3 is the same world before items and equipment; it loads as is.
const MAGIC_V3: &str = "rustbound-save 3";
/// Version 1 saves come from the 3x3 overworld, which is now the home block at rooms (6,5)-(8,7).
const MAGIC_V1: &str = "rustbound-save 1";
/// Versions 1 and 2 had the small two-dungeon layouts; their dungeon positions no longer exist.
const MAGIC_V2: &str = "rustbound-save 2";
const V1_OVERWORLD_OFFSET: (i32, i32) = (6 * 16, 5 * 11);

pub fn data_dir() -> PathBuf {
    if let Ok(d) = std::env::var("RUSTBOUND_SAVE_DIR") {
        if !d.is_empty() {
            return PathBuf::from(d);
        }
    }
    #[cfg(target_os = "windows")]
    {
        if let Ok(a) = std::env::var("APPDATA") {
            return PathBuf::from(a).join("Rustbound");
        }
    }
    #[cfg(target_os = "macos")]
    {
        if let Ok(h) = std::env::var("HOME") {
            return PathBuf::from(h).join("Library/Application Support/Rustbound");
        }
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        if let Ok(x) = std::env::var("XDG_DATA_HOME") {
            if !x.is_empty() {
                return PathBuf::from(x).join("rustbound");
            }
        }
        if let Ok(h) = std::env::var("HOME") {
            return PathBuf::from(h).join(".local/share/rustbound");
        }
    }
    PathBuf::from("saves")
}

pub fn slot_path(slot: u8) -> PathBuf {
    data_dir().join(format!("slot{slot}.sav"))
}

fn check_slot(slot: u8) -> Result<(), String> {
    if (1..=SLOTS).contains(&slot) {
        Ok(())
    } else {
        Err(format!("slot must be 1-{SLOTS}"))
    }
}

pub fn save(w: &World, slot: u8) -> Result<PathBuf, String> {
    check_slot(slot)?;
    let dir = data_dir();
    fs::create_dir_all(&dir).map_err(|e| format!("cannot create {}: {e}", dir.display()))?;
    let path = slot_path(slot);
    let tmp = path.with_extension("tmp");
    fs::write(&tmp, to_save_string(w)).map_err(|e| format!("cannot write {}: {e}", tmp.display()))?;
    fs::rename(&tmp, &path).map_err(|e| format!("cannot write {}: {e}", path.display()))?;
    Ok(path)
}

pub fn load(slot: u8) -> Result<World, String> {
    check_slot(slot)?;
    let path = slot_path(slot);
    let text = fs::read_to_string(&path).map_err(|_| format!("Slot {slot} is empty"))?;
    from_save_string(&text)
}

/// One-line description for the slot picker, or None if the slot is empty.
pub fn summary(slot: u8) -> Option<String> {
    let text = fs::read_to_string(slot_path(slot)).ok()?;
    let (_, kv) = parse_kv(&text).ok()?;
    let hp: i32 = kv.get("max_hp")?.parse().ok()?;
    let shards = kv.get("shards").map(|s| s.split(',').filter(|x| !x.is_empty()).count()).unwrap_or(0);
    let secs: f64 = kv.get("playtime").and_then(|s| s.parse().ok()).unwrap_or(0.0);
    let s = secs as u64;
    Some(format!("Hearts {}  Shards {}  {}:{:02}:{:02}", hp / 2, shards, s / 3600, (s / 60) % 60, s % 60))
}

fn join_places(set: &HashSet<Place>) -> String {
    let mut v: Vec<String> = set.iter().map(|(m, x, y)| format!("{m}:{x}:{y}")).collect();
    v.sort();
    v.join(";")
}

fn join_names(set: &HashSet<String>) -> String {
    let mut v: Vec<&str> = set.iter().map(String::as_str).collect();
    v.sort();
    v.join(",")
}

pub fn to_save_string(w: &World) -> String {
    let p = &w.player;
    let mut owned: Vec<&str> = p.owned.iter().map(|k| k.name()).collect();
    owned.sort();
    format!(
        "{MAGIC}\nmap={}\nx={:.3}\ny={:.3}\nfacing={}\nhp={}\nmax_hp={}\nkeys={}\ngems={}\nsword={}\nshards={}\nbosses={}\nopened={}\ncollected={}\nrespawn={}:{}:{}\nplaytime={:.1}\nequipment={}\nbombs={}\nmagic={}\nselected={}\n",
        w.map().id,
        p.pos.x,
        p.pos.y,
        p.facing.name(),
        p.hp,
        p.max_hp,
        p.keys,
        p.gems,
        p.has_sword as i32,
        join_names(&w.shards),
        join_names(&w.bosses),
        join_places(&w.opened),
        join_places(&w.collected),
        w.respawn.0,
        w.respawn.1,
        w.respawn.2,
        w.playtime,
        owned.join(","),
        p.bombs,
        p.mp,
        p.selected.map(|g| g.name()).unwrap_or(""),
    )
}

/// Returns (format version, key/value pairs).
fn parse_kv(text: &str) -> Result<(u8, HashMap<&str, &str>), String> {
    let mut lines = text.lines();
    let version = match lines.next().map(str::trim) {
        Some(MAGIC) => 4,
        Some(MAGIC_V3) => 3,
        Some(MAGIC_V2) => 2,
        Some(MAGIC_V1) => 1,
        _ => return Err("not a Rustbound save file".into()),
    };
    Ok((version, lines.filter_map(|l| l.split_once('=')).map(|(k, v)| (k.trim(), v.trim())).collect()))
}

fn migrate_place(p: Place, legacy: bool) -> Place {
    if legacy && p.0 == "overworld" {
        (p.0, p.1 + V1_OVERWORLD_OFFSET.0, p.2 + V1_OVERWORLD_OFFSET.1)
    } else {
        p
    }
}

fn field<'a>(kv: &HashMap<&str, &'a str>, k: &str) -> Result<&'a str, String> {
    kv.get(k).copied().ok_or_else(|| format!("save file is missing '{k}'"))
}

fn num<T: std::str::FromStr>(kv: &HashMap<&str, &str>, k: &str) -> Result<T, String> {
    field(kv, k)?.parse().map_err(|_| format!("save file has a bad '{k}'"))
}

fn place(s: &str) -> Option<Place> {
    let mut it = s.rsplitn(3, ':');
    let y = it.next()?.parse().ok()?;
    let x = it.next()?.parse().ok()?;
    let m = it.next()?.to_string();
    Some((m, x, y))
}

fn places(s: &str) -> HashSet<Place> {
    s.split(';').filter(|x| !x.is_empty()).filter_map(place).collect()
}

fn names(s: &str) -> HashSet<String> {
    s.split(',').filter(|x| !x.is_empty()).map(str::to_string).collect()
}

pub fn from_save_string(text: &str) -> Result<World, String> {
    let (version, kv) = parse_kv(text)?;
    let legacy = version == 1;
    let old_dungeons = version < 3;
    let mut w = World::new_game();
    let map_id = field(&kv, "map")?;
    if w.map_index(map_id).is_none() {
        return Err(format!("save refers to unknown map '{map_id}'"));
    }
    let mut x: f32 = num(&kv, "x")?;
    let mut y: f32 = num(&kv, "y")?;
    if legacy && map_id == "overworld" {
        x += V1_OVERWORLD_OFFSET.0 as f32;
        y += V1_OVERWORLD_OFFSET.1 as f32;
    }
    let max_hp: i32 = num(&kv, "max_hp")?;
    w.player.max_hp = max_hp.clamp(2, 40);
    w.player.hp = num::<i32>(&kv, "hp")?.clamp(1, w.player.max_hp);
    w.player.keys = num::<i32>(&kv, "keys")?.max(0);
    w.player.gems = num::<i32>(&kv, "gems")?.max(0);
    w.player.has_sword = field(&kv, "sword")? == "1";
    w.player.facing = Dir::parse(field(&kv, "facing").unwrap_or("down")).unwrap_or(Dir::Down);
    w.player.owned = kv.get("equipment").copied().unwrap_or("").split(',').filter_map(ItemKind::parse).filter(|k| k.is_equipment()).collect();
    w.player.sunsteel = w.player.has(ItemKind::SunsteelBlade);
    w.player.has_sword |= w.player.sunsteel;
    w.player.bombs = kv.get("bombs").and_then(|s| s.parse::<i32>().ok()).unwrap_or(0).clamp(0, crate::entities::MAX_BOMBS);
    w.player.mp = kv.get("magic").and_then(|s| s.parse::<i32>().ok()).unwrap_or(0).clamp(0, w.player.max_mp());
    w.player.selected = kv.get("selected").and_then(|s| Gear::parse(s)).filter(|g| w.player.has_gear(*g));
    w.shards = names(kv.get("shards").copied().unwrap_or(""));
    w.bosses = names(kv.get("bosses").copied().unwrap_or(""));
    w.opened = places(kv.get("opened").copied().unwrap_or(""));
    w.collected = places(kv.get("collected").copied().unwrap_or("")).into_iter().map(|p| migrate_place(p, legacy)).collect();
    if old_dungeons {
        // dungeon layouts were rebuilt: forget door/item progress inside them
        w.opened.clear();
        w.collected.retain(|p| p.0 == "overworld");
    }
    w.playtime = kv.get("playtime").and_then(|s| s.parse().ok()).unwrap_or(0.0);
    if let Some(r) = kv.get("respawn").and_then(|s| place(s)).map(|p| migrate_place(p, legacy)) {
        if w.map_index(&r.0).is_some() {
            w.respawn = r;
        }
    }
    // an old save inside a dungeon resumes just outside that dungeon's cave
    let outside = |w: &World, dungeon: &str| -> Option<(i32, i32)> {
        let ow = &w.maps[w.map_index("overworld")?];
        ow.warps.iter().find(|wp| wp.target == dungeon).map(|wp| (wp.x, wp.y + 1))
    };
    let mut map_id = map_id;
    if old_dungeons && map_id != "overworld" {
        if let Some((ox, oy)) = outside(&w, map_id) {
            x = ox as f32 + 0.5;
            y = oy as f32 + 0.5;
            map_id = "overworld";
        }
    }
    if old_dungeons && w.respawn.0 != "overworld" {
        if let Some((ox, oy)) = outside(&w, &w.respawn.0) {
            w.respawn = ("overworld".to_string(), ox, oy);
        }
    }
    w.apply_persistent();
    let facing = w.player.facing;
    w.enter_map(map_id, v2(x, y));
    w.player.facing = facing;
    w.phase = Phase::WarpIn { t: 0.0 };
    Ok(w)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::math::tile_center;

    #[test]
    fn save_roundtrip() {
        let mut w = World::new_game();
        w.player.has_sword = true;
        w.player.keys = 2;
        w.player.gems = 17;
        w.player.max_hp = 10;
        w.player.hp = 7;
        w.player.owned.extend([ItemKind::BombSatchel, ItemKind::Flippers, ItemKind::EmberWand]);
        w.player.bombs = 5;
        w.player.mp = 6;
        w.player.selected = Some(Gear::Ember);
        w.shards.insert("dungeon1".into());
        w.bosses.insert("dungeon1".into());
        let d1 = w.map_index("dungeon1").unwrap();
        let lock = (0..w.maps[d1].height)
            .flat_map(|y| (0..w.maps[d1].width).map(move |x| (x, y)))
            .find(|&(x, y)| w.maps[d1].tile(x, y) == crate::tiles::Tile::Locked)
            .unwrap();
        w.opened.insert(("dungeon1".into(), lock.0, lock.1));
        w.opened.insert(("dungeon1".into(), lock.0 + 1, lock.1));
        w.collected.insert(("overworld".into(), 21, 25));
        let spawn = w.maps[0].warps.iter().find(|wp| wp.target == "dungeon1").map(|wp| (wp.tx, wp.ty)).unwrap();
        w.enter_map("dungeon1", tile_center(spawn.0, spawn.1));
        w.playtime = 321.0;

        let text = to_save_string(&w);
        let l = from_save_string(&text).expect("load");
        assert_eq!(l.map().id, "dungeon1");
        assert!(l.player.has_sword);
        assert_eq!((l.player.keys, l.player.gems, l.player.hp, l.player.max_hp), (2, 17, 7, 10));
        assert!(l.shards.contains("dungeon1"));
        assert!(l.player.has(ItemKind::Flippers) && l.player.has_gear(Gear::Bombs) && l.player.has_gear(Gear::Ember));
        assert_eq!((l.player.bombs, l.player.mp, l.player.selected), (5, 6, Some(Gear::Ember)));
        assert_eq!(l.opened.len(), 2);
        assert_eq!(l.map().tile(lock.0, lock.1), crate::tiles::Tile::Floor, "opened door stays open");
        assert!(l.collected.contains(&("overworld".to_string(), 21, 25)));
        assert_eq!(to_save_string(&l).lines().filter(|s| !s.starts_with("playtime")).count(), text.lines().count() - 1);
    }

    #[test]
    fn migrates_version_1_saves_from_the_small_overworld() {
        // the old start screen: player stood near the sword at (21,25) in the 3x3 world
        let v1 = "rustbound-save 1\nmap=overworld\nx=24.500\ny=27.500\nfacing=down\nhp=6\nmax_hp=6\nkeys=0\ngems=3\nsword=1\n\
                  shards=\nbosses=\nopened=\ncollected=overworld:21:25\nrespawn=overworld:24:27\nplaytime=10.0\n";
        let w = from_save_string(v1).expect("v1 loads");
        assert_eq!((w.player.pos.x, w.player.pos.y), (120.5, 82.5));
        assert!(w.collected.contains(&("overworld".to_string(), 117, 80)));
        assert_eq!(w.respawn, ("overworld".to_string(), 120, 82));
        let sword = w.maps[w.map_index("overworld").unwrap()]
            .spawns
            .iter()
            .find(|s| s.2 == crate::map::Marker::Item(crate::entities::ItemKind::Sword))
            .map(|s| (s.0, s.1));
        assert_eq!(sword, Some((117, 80)), "home block kept its layout");
        assert!(to_save_string(&w).starts_with(MAGIC));
    }

    #[test]
    fn version_2_save_inside_an_old_dungeon_resumes_outside_its_cave() {
        let v2 = "rustbound-save 2\nmap=dungeon2\nx=24.000\ny=13.500\nfacing=up\nhp=8\nmax_hp=8\nkeys=1\ngems=9\nsword=1\n\
                  shards=dungeon1\nbosses=dungeon1\nopened=dungeon2:23:11;dungeon2:24:11\ncollected=overworld:117:80;dungeon2:20:16\n\
                  respawn=dungeon2:23:20\nplaytime=600.0\n";
        let w = from_save_string(v2).expect("v2 loads");
        assert_eq!(w.map().id, "overworld");
        let cave = w.maps[0].warps.iter().find(|wp| wp.target == "dungeon2").unwrap();
        assert_eq!(w.player.pos, tile_center(cave.x, cave.y + 1));
        assert_eq!(w.respawn, ("overworld".to_string(), cave.x, cave.y + 1));
        assert!(w.opened.is_empty());
        assert_eq!(w.collected.len(), 1);
        assert!(w.shards.contains("dungeon1") && w.player.keys == 1 && w.player.max_hp == 8);
    }

    #[test]
    fn rejects_bad_files() {
        assert!(from_save_string("hello").is_err());
        assert!(from_save_string("rustbound-save 1\nmap=nowhere\n").is_err());
    }
}
