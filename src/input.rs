//! Unified input: the keyboard and the remote (MCP / TCP) controller feed the same struct.

use std::collections::VecDeque;

use macroquad::prelude::*;

use crate::entities::Dir;
use crate::math::{v2, V2};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Button {
    Up,
    Down,
    Left,
    Right,
    Attack,
    /// Use the chosen item (bombs, boomerang, bow, spells).
    Item,
    /// Choose the next item you own.
    NextItem,
    Pause,
    Confirm,
    Back,
    QuickSave,
    QuickLoad,
}

impl Button {
    pub fn parse(s: &str) -> Option<Button> {
        Some(match s.to_ascii_lowercase().as_str() {
            "up" => Button::Up,
            "down" => Button::Down,
            "left" => Button::Left,
            "right" => Button::Right,
            "attack" | "sword" | "a" => Button::Attack,
            "item" | "use" | "use_item" => Button::Item,
            "switch" | "next_item" | "cycle" => Button::NextItem,
            "pause" | "start" => Button::Pause,
            "confirm" | "enter" | "select" | "ok" => Button::Confirm,
            "back" | "cancel" | "b" => Button::Back,
            _ => return None,
        })
    }
}

#[derive(Default, Clone, Debug)]
pub struct Input {
    pub up: bool,
    pub down: bool,
    pub left: bool,
    pub right: bool,
    pub pressed: Vec<Button>,
}

impl Input {
    pub fn pressed(&self, b: Button) -> bool {
        self.pressed.contains(&b)
    }
    pub fn move_vec(&self) -> V2 {
        let mut x = 0.0;
        let mut y = 0.0;
        if self.left {
            x -= 1.0;
        }
        if self.right {
            x += 1.0;
        }
        if self.up {
            y -= 1.0;
        }
        if self.down {
            y += 1.0;
        }
        v2(x, y)
    }
}

pub fn read_keyboard() -> Input {
    let held = |ks: &[KeyCode]| ks.iter().any(|k| is_key_down(*k));
    let hit = |ks: &[KeyCode]| ks.iter().any(|k| is_key_pressed(*k));
    let mut i = Input {
        up: held(&[KeyCode::Up, KeyCode::W]),
        down: held(&[KeyCode::Down, KeyCode::S]),
        left: held(&[KeyCode::Left, KeyCode::A]),
        right: held(&[KeyCode::Right, KeyCode::D]),
        pressed: Vec::new(),
    };
    let map: [(&[KeyCode], Button); 12] = [
        (&[KeyCode::Up, KeyCode::W], Button::Up),
        (&[KeyCode::Down, KeyCode::S], Button::Down),
        (&[KeyCode::Left, KeyCode::A], Button::Left),
        (&[KeyCode::Right, KeyCode::D], Button::Right),
        (&[KeyCode::Space, KeyCode::J, KeyCode::Z], Button::Attack),
        (&[KeyCode::K, KeyCode::C], Button::Item),
        (&[KeyCode::Q, KeyCode::Tab], Button::NextItem),
        (&[KeyCode::Enter, KeyCode::KpEnter, KeyCode::Space, KeyCode::J], Button::Confirm),
        (&[KeyCode::P, KeyCode::Escape], Button::Pause),
        (&[KeyCode::Escape, KeyCode::Backspace, KeyCode::X], Button::Back),
        (&[KeyCode::F5], Button::QuickSave),
        (&[KeyCode::F9], Button::QuickLoad),
    ];
    for (keys, b) in map {
        if hit(keys) {
            i.pressed.push(b);
        }
    }
    i
}

/// Virtual controller driven by the remote control server.
#[derive(Default)]
pub struct Remote {
    hold: [f32; 4],
    queue: VecDeque<Button>,
}

fn dir_index(d: Dir) -> usize {
    match d {
        Dir::Up => 0,
        Dir::Down => 1,
        Dir::Left => 2,
        Dir::Right => 3,
    }
}

impl Remote {
    pub fn hold(&mut self, d: Dir, secs: f32) {
        self.hold[dir_index(d)] = secs.max(0.0);
        self.hold[dir_index(d.opposite())] = 0.0;
    }
    pub fn press(&mut self, b: Button) {
        if self.queue.len() < 32 {
            self.queue.push_back(b);
        }
    }
    pub fn release_holds(&mut self) {
        self.hold = [0.0; 4];
    }
    pub fn release(&mut self) {
        self.release_holds();
        self.queue.clear();
    }
    /// Merge remote state into this frame's input. One queued press per frame.
    pub fn apply(&mut self, inp: &mut Input, dt: f32) {
        for d in Dir::ALL {
            let t = &mut self.hold[dir_index(d)];
            if *t > 0.0 {
                match d {
                    Dir::Up => inp.up = true,
                    Dir::Down => inp.down = true,
                    Dir::Left => inp.left = true,
                    Dir::Right => inp.right = true,
                }
                *t -= dt;
            }
        }
        if let Some(b) = self.queue.pop_front() {
            inp.pressed.push(b);
        }
    }
}
