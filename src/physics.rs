//! Tile collision for box-shaped creatures.

use crate::map::Map;
use crate::math::{v2, Aabb, V2};
use crate::tiles::Tile;

pub type Blocks = fn(Tile) -> bool;

/// Does a square box (center `c`, half-size `half`) overlap any blocking tile?
pub fn collides(map: &Map, c: V2, half: f32, blocks: Blocks) -> bool {
    let x0 = (c.x - half).floor() as i32;
    let x1 = (c.x + half - 1e-4).floor() as i32;
    let y0 = (c.y - half).floor() as i32;
    let y1 = (c.y + half - 1e-4).floor() as i32;
    for ty in y0..=y1 {
        for tx in x0..=x1 {
            if blocks(map.tile(tx, ty)) {
                return true;
            }
        }
    }
    false
}

fn outside(bounds: Option<Aabb>, c: V2, half: f32) -> bool {
    match bounds {
        Some(b) => c.x - half < b.x || c.x + half > b.x + b.w || c.y - half < b.y || c.y + half > b.y + b.h,
        None => false,
    }
}

fn blocked(map: &Map, c: V2, half: f32, blocks: Blocks, bounds: Option<Aabb>) -> bool {
    collides(map, c, half, blocks) || outside(bounds, c, half)
}

/// Move along one axis; on contact, slide right up to the obstacle.
fn move_axis(map: &Map, pos: &mut V2, half: f32, d: f32, horizontal: bool, blocks: Blocks, bounds: Option<Aabb>) -> bool {
    let start = *pos;
    let at = |f: f32| if horizontal { v2(start.x + d * f, start.y) } else { v2(start.x, start.y + d * f) };
    if !blocked(map, at(1.0), half, blocks, bounds) {
        *pos = at(1.0);
        return false;
    }
    let (mut lo, mut hi) = (0.0f32, 1.0f32);
    for _ in 0..7 {
        let mid = (lo + hi) * 0.5;
        if blocked(map, at(mid), half, blocks, bounds) {
            hi = mid;
        } else {
            lo = mid;
        }
    }
    *pos = at(lo);
    true
}

/// Move a box by `delta`, axis by axis, in small steps so nothing tunnels through walls.
/// Returns (blocked_horizontally, blocked_vertically).
pub fn move_entity(map: &Map, pos: &mut V2, half: f32, delta: V2, blocks: Blocks, bounds: Option<Aabb>) -> (bool, bool) {
    let biggest = delta.x.abs().max(delta.y.abs());
    let steps = ((biggest / 0.25).ceil() as i32).max(1);
    let sd = delta * (1.0 / steps as f32);
    let (mut bx, mut by) = (false, false);
    for _ in 0..steps {
        if !bx && sd.x != 0.0 {
            bx = move_axis(map, pos, half, sd.x, true, blocks, bounds);
        }
        if !by && sd.y != 0.0 {
            by = move_axis(map, pos, half, sd.y, false, blocks, bounds);
        }
    }
    (bx, by)
}

/// Classic "corner forgiveness": if the player pushes into a wall but is close to
/// lining up with a 1-tile gap, nudge them sideways so they slip through.
pub fn corner_assist(map: &Map, pos: &mut V2, half: f32, horizontal: bool, d: f32, step: f32) {
    let sign = if d >= 0.0 { 1.0 } else { -1.0 };
    let cross = if horizontal { pos.y } else { pos.x };
    let center = cross.floor() + 0.5;
    let mut candidates = [center, center - 1.0, center + 1.0];
    candidates.sort_by(|a, b| (a - cross).abs().total_cmp(&(b - cross).abs()));
    for c in candidates {
        let off = c - cross;
        if off.abs() < 0.001 || off.abs() > 0.75 {
            continue;
        }
        let probe = if horizontal { v2(pos.x + sign * 0.3, c) } else { v2(c, pos.y + sign * 0.3) };
        if collides(map, probe, half, Tile::solid) {
            continue;
        }
        let mv = off.signum() * step.min(off.abs());
        let np = if horizontal { v2(pos.x, pos.y + mv) } else { v2(pos.x + mv, pos.y) };
        if !collides(map, np, half, Tile::solid) {
            *pos = np;
        }
        return;
    }
}
