//! Multi-part guardians: art/guardians.rig describes how each dungeon's guardian is
//! assembled from a core sprite and parts that move with it (see the file's header).

use std::f32::consts::TAU;

use crate::math::{v2, V2};

pub const RIG_SOURCE: &str = include_str!("../art/guardians.rig");

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Motion {
    Fixed { dx: f32, dy: f32 },
    Orbit { radius: f32, speed: f32, phase: f32 },
    Sway { dx: f32, dy: f32, ax: f32, ay: f32, speed: f32, phase: f32 },
    Trail { index: usize, spacing: usize },
}

#[derive(Clone, Debug, PartialEq)]
pub struct PartDef {
    pub sprite: String,
    pub motion: Motion,
    /// 0 = armour: can't be broken.
    pub hp: i32,
    pub shield: bool,
    /// (seconds between shots, projectile speed in tiles/s, heavy fireball?)
    pub shoots: Option<(f32, f32, bool)>,
    pub behind: bool,
    pub flip: bool,
    pub half: f32,
}

impl PartDef {
    /// Offset from the core at animation time `t` (Trail parts are placed by the caller).
    pub fn offset(&self, t: f32) -> V2 {
        match self.motion {
            Motion::Fixed { dx, dy } => v2(dx, dy),
            Motion::Orbit { radius, speed, phase } => {
                let a = t * speed + phase * TAU;
                v2(a.cos() * radius, a.sin() * radius)
            }
            Motion::Sway { dx, dy, ax, ay, speed, phase } => {
                let s = (t * speed + phase * TAU).sin();
                v2(dx + ax * s, dy + ay * s)
            }
            Motion::Trail { .. } => V2::default(),
        }
    }
    pub fn breakable(&self) -> bool {
        self.hp > 0
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Rig {
    pub map: String,
    pub core: String,
    pub charges: bool,
    pub fans: bool,
    pub parts: Vec<PartDef>,
}

impl Rig {
    /// Frames of path history the trailing parts need.
    pub fn trail_len(&self) -> usize {
        self.parts
            .iter()
            .filter_map(|p| match p.motion {
                Motion::Trail { index, spacing } => Some(index * spacing + 1),
                _ => None,
            })
            .max()
            .unwrap_or(0)
    }
}

pub fn parse(src: &str) -> Result<Vec<Rig>, String> {
    let mut rigs = Vec::new();
    let mut cur: Option<Rig> = None;
    for (i, line) in src.lines().enumerate() {
        let t = line.trim();
        if t.is_empty() || t.starts_with(';') {
            continue;
        }
        let err = |m: &str| format!("guardians.rig line {}: {m}: '{t}'", i + 1);
        let w: Vec<&str> = t.split_whitespace().collect();
        match w[0] {
            "guardian" => {
                if cur.is_some() {
                    return Err(err("previous guardian has no 'end'"));
                }
                let map = w.get(1).ok_or_else(|| err("expected 'guardian <map id>'"))?;
                cur = Some(Rig { map: map.to_string(), core: String::new(), charges: true, fans: true, parts: Vec::new() });
            }
            "core" => {
                let r = cur.as_mut().ok_or_else(|| err("'core' outside a guardian"))?;
                r.core = w.get(1).ok_or_else(|| err("expected 'core <sprite>'"))?.to_string();
                for flag in &w[2..] {
                    match *flag {
                        "nocharge" => r.charges = false,
                        "nofan" => r.fans = false,
                        _ => return Err(err("unknown core option")),
                    }
                }
            }
            "part" => {
                let r = cur.as_mut().ok_or_else(|| err("'part' outside a guardian"))?;
                let sprite = w.get(1).ok_or_else(|| err("expected 'part <sprite> <motion>'"))?.to_string();
                let mut k = 3;
                let f = |k: usize| -> Result<f32, String> { w.get(k).and_then(|s| s.parse::<f32>().ok()).ok_or_else(|| err("expected a number")) };
                let motion = match w.get(2).copied() {
                    Some("fixed") => {
                        k += 2;
                        Motion::Fixed { dx: f(3)?, dy: f(4)? }
                    }
                    Some("orbit") => {
                        k += 3;
                        Motion::Orbit { radius: f(3)?, speed: f(4)?, phase: f(5)? }
                    }
                    Some("sway") => {
                        k += 6;
                        Motion::Sway { dx: f(3)?, dy: f(4)?, ax: f(5)?, ay: f(6)?, speed: f(7)?, phase: f(8)? }
                    }
                    Some("trail") => {
                        k += 2;
                        let (a, b) = (f(3)?, f(4)?);
                        if a < 1.0 || b < 1.0 {
                            return Err(err("trail index and spacing must be at least 1"));
                        }
                        Motion::Trail { index: a as usize, spacing: b as usize }
                    }
                    _ => return Err(err("motion must be fixed, orbit, sway or trail")),
                };
                let mut p = PartDef { sprite, motion, hp: 0, shield: false, shoots: None, behind: false, flip: false, half: 0.4 };
                while k < w.len() {
                    match w[k] {
                        "hp" => {
                            p.hp = f(k + 1)? as i32;
                            k += 2;
                        }
                        "shield" => {
                            p.shield = true;
                            k += 1;
                        }
                        "shoots" => {
                            let fire = w.get(k + 3) == Some(&"fire");
                            p.shoots = Some((f(k + 1)?.max(0.3), f(k + 2)?, fire));
                            k += if fire { 4 } else { 3 };
                        }
                        "behind" => {
                            p.behind = true;
                            k += 1;
                        }
                        "flip" => {
                            p.flip = true;
                            k += 1;
                        }
                        "size" => {
                            p.half = f(k + 1)?.clamp(0.1, 2.0);
                            k += 2;
                        }
                        _ => return Err(err("unknown part option")),
                    }
                }
                if p.shield && !p.breakable() {
                    return Err(err("a shield part needs hp, or the core could never be hurt"));
                }
                r.parts.push(p);
            }
            "end" => {
                let r = cur.take().ok_or_else(|| err("'end' without 'guardian'"))?;
                if r.core.is_empty() {
                    return Err(err("guardian has no 'core'"));
                }
                rigs.push(r);
            }
            _ => return Err(err("unrecognised line")),
        }
    }
    if cur.is_some() {
        return Err("guardians.rig: last guardian has no 'end'".into());
    }
    Ok(rigs)
}

pub fn load() -> Vec<Rig> {
    parse(RIG_SOURCE).unwrap_or_else(|e| panic!("{e}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_boss_map_has_a_rig_with_real_sprites() {
        let rigs = load();
        let sprites = crate::art::load_builtin().unwrap();
        for m in crate::map::load_all().iter().filter(|m| m.has_boss()) {
            let r = rigs.iter().find(|r| r.map == m.id).unwrap_or_else(|| panic!("{} has no guardian rig", m.id));
            assert!(sprites.contains_key(&r.core), "{}: no sprite {}", m.id, r.core);
            assert!(!r.parts.is_empty(), "{}: a guardian should have parts", m.id);
            for p in &r.parts {
                assert!(sprites.contains_key(&p.sprite), "{}: no sprite {}", m.id, p.sprite);
            }
        }
        let cores: std::collections::HashSet<_> = rigs.iter().map(|r| r.core.clone()).collect();
        assert_eq!(cores.len(), 9, "every guardian has its own core");
    }

    #[test]
    fn rig_format_errors_are_clear() {
        assert!(parse("guardian x\ncore a\npart b wiggle\nend").unwrap_err().contains("motion must be"));
        assert!(parse("guardian x\ncore a\npart b fixed 0 0 shield\nend").unwrap_err().contains("needs hp"));
        assert!(parse("guardian x\npart b fixed 0 0\n").unwrap_err().contains("no 'end'"));
        let r = parse("guardian x\ncore a nofan\npart b orbit 1 2 0.5 hp 3 shield shoots 2 5 fire flip size 0.6\nend").unwrap();
        let p = &r[0].parts[0];
        assert_eq!((p.hp, p.shield, p.shoots, p.flip, p.half, r[0].fans), (3, true, Some((2.0, 5.0, true)), true, 0.6, false));
    }
}
