//! Pixel-art sprites, written as text in art/*.sprites with colours from art/palette.txt.
//! This module only parses them into RGBA pixels; render.rs turns them into textures.

use std::collections::HashMap;

pub const PALETTE: &str = include_str!("../art/palette.txt");
pub const SPRITE_FILES: &[(&str, &str)] = &[
    ("characters.sprites", include_str!("../art/characters.sprites")),
    ("guardians.sprites", include_str!("../art/guardians.sprites")),
];

/// Every sprite the game draws by name (checked by `cargo test`).
pub const REQUIRED: &[&str] = &[
    "wren_down_0", "wren_down_1", "wren_up_0", "wren_up_1", "wren_left_0", "wren_left_1", "sword",
    "blob_0", "blob_1", "spitter_down", "spitter_up", "spitter_left", "bat_0", "bat_1",
    "rock", "fireball", "key", "heart", "heart_container", "gem", "shard",
    "boss_dungeon1", "boss_dungeon2", "boss_dungeon3", "boss_dungeon4", "boss_dungeon5",
    "boss_dungeon6", "boss_dungeon7", "boss_dungeon8", "boss_dungeon9",
    "bomb", "boomerang", "bow", "arrow", "ember_wand", "ember", "frost_tome", "mend_tome",
    "strength_ring", "flippers", "raft", "buckler", "tower_shield", "sunsteel_blade",
    "elixir", "bomb_satchel", "magic_jar", "keeper", "seer",
];

#[derive(Clone, Debug)]
pub struct SpriteData {
    pub name: String,
    pub w: u16,
    pub h: u16,
    /// RGBA, row-major.
    pub rgba: Vec<u8>,
}

impl SpriteData {
    /// Same shape, every visible pixel white (used for the hit flash).
    pub fn white(&self) -> SpriteData {
        let mut rgba = self.rgba.clone();
        for px in rgba.chunks_mut(4) {
            if px[3] > 0 {
                px[0] = 255;
                px[1] = 255;
                px[2] = 255;
            }
        }
        SpriteData { name: format!("{}#white", self.name), w: self.w, h: self.h, rgba }
    }
}

pub fn parse_palette(src: &str) -> Result<HashMap<char, [u8; 4]>, String> {
    let mut pal = HashMap::from([('.', [0, 0, 0, 0])]);
    for (i, line) in src.lines().enumerate() {
        let t = line.trim();
        if t.is_empty() || t.starts_with(';') {
            continue;
        }
        let p: Vec<&str> = t.split_whitespace().collect();
        let bad = || format!("palette.txt line {}: expected '<char> <r> <g> <b>'", i + 1);
        if p.len() != 4 || p[0].chars().count() != 1 {
            return Err(bad());
        }
        let n = |s: &str| s.parse::<u8>().map_err(|_| bad());
        let c = p[0].chars().next().unwrap();
        if c == '.' || pal.insert(c, [n(p[1])?, n(p[2])?, n(p[3])?, 255]).is_some() {
            return Err(format!("palette.txt line {}: colour '{c}' defined twice", i + 1));
        }
    }
    Ok(pal)
}

pub fn parse_sprites(file: &str, src: &str, pal: &HashMap<char, [u8; 4]>) -> Result<Vec<SpriteData>, String> {
    let mut out = Vec::new();
    let mut cur: Option<(String, usize, Vec<&str>)> = None;
    for (i, line) in src.lines().enumerate() {
        let line = line.trim_end_matches('\r');
        let lineno = i + 1;
        if let Some(name) = line.strip_prefix("sprite ") {
            if cur.is_some() {
                return Err(format!("{file} line {lineno}: previous sprite has no 'end'"));
            }
            cur = Some((name.trim().to_string(), lineno, Vec::new()));
        } else if line.trim() == "end" {
            let (name, start, rows) = cur.take().ok_or_else(|| format!("{file} line {lineno}: 'end' without 'sprite'"))?;
            let w = rows.first().map(|r| r.chars().count()).unwrap_or(0);
            if w == 0 || w > 256 || rows.len() > 256 {
                return Err(format!("{file} line {start}: sprite '{name}' must be 1-256 pixels each way"));
            }
            let mut rgba = Vec::with_capacity(w * rows.len() * 4);
            for (ry, row) in rows.iter().enumerate() {
                if row.chars().count() != w {
                    return Err(format!("{file} line {}: sprite '{name}' rows must all be {w} wide", start + 1 + ry));
                }
                for ch in row.chars() {
                    let c = pal.get(&ch).ok_or_else(|| format!("{file} line {}: '{ch}' is not in palette.txt", start + 1 + ry))?;
                    rgba.extend_from_slice(c);
                }
            }
            out.push(SpriteData { name, w: w as u16, h: rows.len() as u16, rgba });
        } else if let Some((_, _, rows)) = cur.as_mut() {
            if !line.is_empty() && !line.starts_with(';') {
                rows.push(line);
            }
        }
    }
    if let Some((name, start, _)) = cur {
        return Err(format!("{file} line {start}: sprite '{name}' has no 'end'"));
    }
    Ok(out)
}

/// All built-in sprites, by name.
pub fn load_builtin() -> Result<HashMap<String, SpriteData>, String> {
    let pal = parse_palette(PALETTE)?;
    let mut map = HashMap::new();
    for (file, src) in SPRITE_FILES {
        for s in parse_sprites(file, src, &pal)? {
            if map.contains_key(&s.name) {
                return Err(format!("{file}: sprite '{}' is defined twice", s.name));
            }
            map.insert(s.name.clone(), s);
        }
    }
    Ok(map)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_required_sprite_exists_and_parses() {
        let all = load_builtin().expect("sprites parse");
        for name in REQUIRED {
            let s = all.get(*name).unwrap_or_else(|| panic!("missing sprite {name}"));
            assert_eq!(s.rgba.len(), s.w as usize * s.h as usize * 4);
            assert!(s.rgba.chunks(4).any(|p| p[3] > 0), "{name} is empty");
        }
        for i in 1..=9 {
            let s = &all[&format!("boss_dungeon{i}")];
            assert_eq!((s.w, s.h), (32, 32));
        }
        for k in crate::entities::ItemKind::ALL {
            assert!(REQUIRED.contains(&k.sprite()), "item {} draws sprite {} that is not in REQUIRED", k.name(), k.sprite());
        }
        for g in crate::entities::Gear::ALL {
            assert!(REQUIRED.contains(&g.sprite()), "gear {} has no sprite", g.name());
        }
        let w = all["wren_down_0"].white();
        assert!(w.rgba.chunks(4).all(|p| p[3] == 0 || p[..3] == [255, 255, 255]));
    }

    #[test]
    fn guardians_all_look_different() {
        let all = load_builtin().unwrap();
        let mut seen = std::collections::HashSet::new();
        for i in 1..=9 {
            assert!(seen.insert(all[&format!("boss_dungeon{i}")].rgba.clone()), "guardian {i} repeats another");
        }
    }

    #[test]
    fn bad_sprites_are_reported_clearly() {
        let pal = parse_palette(PALETTE).unwrap();
        let e = parse_sprites("t", "sprite a\nKK\nK\nend\n", &pal).unwrap_err();
        assert!(e.contains("rows must all be 2 wide"), "{e}");
        let e = parse_sprites("t", "sprite a\nK?\nend\n", &pal).unwrap_err();
        assert!(e.contains("'?' is not in palette.txt"), "{e}");
        assert!(parse_sprites("t", "sprite a\nKK\n", &pal).unwrap_err().contains("no 'end'"));
    }
}
