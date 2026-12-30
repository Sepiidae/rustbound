//! Turns the built-in pixel art into GPU textures, and lets PNG files override it.
//!
//! Drop `<sprite name>.png` files into a `sprites/` folder (next to the game, in the
//! current folder, or wherever RUSTBOUND_SPRITES points) to replace built-in sprites.
//! A replacement may be larger than the original (e.g. 64x64 for a 16x16 sprite): it is
//! drawn at the original's size on screen, so higher-detail art just looks sharper.
//! `python3 tools/render_sprites.py --export sprites` writes the built-in art as PNGs to
//! start from.

use std::collections::HashMap;
use std::path::PathBuf;

use macroquad::prelude::*;

use crate::art::{self, SpriteData};

pub struct Sprite {
    pub tex: Texture2D,
    pub white: Texture2D,
    /// Size on screen in game pixels (the built-in sprite's size).
    pub w: f32,
    pub h: f32,
}

pub struct Sprites {
    map: HashMap<String, Sprite>,
}

fn texture(d: &SpriteData) -> Texture2D {
    let t = Texture2D::from_rgba8(d.w, d.h, &d.rgba);
    t.set_filter(FilterMode::Nearest);
    t
}

fn override_dirs() -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    if let Ok(d) = std::env::var("RUSTBOUND_SPRITES") {
        if !d.is_empty() {
            dirs.push(PathBuf::from(d));
        }
    }
    dirs.push(PathBuf::from("sprites"));
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            dirs.push(dir.join("sprites"));
        }
    }
    dirs
}

impl Sprites {
    pub fn build() -> Sprites {
        let data = art::load_builtin().unwrap_or_else(|e| panic!("sprite error: {e}"));
        if let Some(missing) = art::REQUIRED.iter().find(|n| !data.contains_key(**n)) {
            panic!("sprite error: art/*.sprites has no sprite named '{missing}'");
        }
        let map = data
            .into_values()
            .map(|d| {
                let s = Sprite { tex: texture(&d), white: texture(&d.white()), w: d.w as f32, h: d.h as f32 };
                (d.name, s)
            })
            .collect();
        Sprites { map }
    }

    /// Replace built-in sprites with PNGs found in a `sprites/` folder. Returns the names replaced.
    pub async fn load_overrides(&mut self) -> Vec<String> {
        let mut replaced = Vec::new();
        for dir in override_dirs() {
            let Ok(entries) = std::fs::read_dir(&dir) else { continue };
            let mut files: Vec<PathBuf> = entries.flatten().map(|e| e.path()).collect();
            files.sort();
            for path in files {
                let is_png = path.extension().map(|e| e.eq_ignore_ascii_case("png")).unwrap_or(false);
                let Some(name) = path.file_stem().and_then(|s| s.to_str()).map(str::to_string) else { continue };
                if !is_png || replaced.contains(&name) {
                    continue;
                }
                let Some(old) = self.map.get(&name) else {
                    eprintln!("rustbound: {} does not match any sprite name, skipped", path.display());
                    continue;
                };
                let (w, h) = (old.w, old.h);
                match load_image(&path.to_string_lossy()).await {
                    Ok(img) => {
                        let tex = Texture2D::from_image(&img);
                        let mut bytes = img.bytes.clone();
                        for px in bytes.chunks_mut(4) {
                            if px[3] > 0 {
                                px[0] = 255;
                                px[1] = 255;
                                px[2] = 255;
                            }
                        }
                        let white = Texture2D::from_rgba8(img.width, img.height, &bytes);
                        // pixel art stays crisp; larger, more detailed art is smoothed
                        let filter = if img.width as f32 > w || img.height as f32 > h { FilterMode::Linear } else { FilterMode::Nearest };
                        tex.set_filter(filter);
                        white.set_filter(filter);
                        self.map.insert(name.clone(), Sprite { tex, white, w, h });
                        replaced.push(name);
                    }
                    Err(e) => eprintln!("rustbound: could not load {}: {e:?}", path.display()),
                }
            }
        }
        if !replaced.is_empty() {
            eprintln!("rustbound: using {} replacement sprite(s): {}", replaced.len(), replaced.join(", "));
        }
        replaced
    }

    pub fn get(&self, name: &str) -> Option<&Sprite> {
        self.map.get(name)
    }
}
