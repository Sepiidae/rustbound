//! Top-level screens (title, playing, pause, game over, victory), menus and remote commands.

use crate::control::{self, Cmd};
use crate::entities::ItemKind;
use crate::game::World;
use crate::input::{Button, Input, Remote};
use crate::json::{obj, Value};
use crate::render;
use crate::save;
use crate::sprites::Sprites;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Screen {
    Title,
    Playing,
    Paused,
    GameOver,
    Victory,
}

impl Screen {
    pub fn name(self) -> &'static str {
        match self {
            Screen::Title => "title",
            Screen::Playing => "playing",
            Screen::Paused => "paused",
            Screen::GameOver => "game_over",
            Screen::Victory => "victory",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum MenuMode {
    Main,
    SaveSlots,
    LoadSlots,
}

pub struct App {
    pub screen: Screen,
    pub world: Option<World>,
    pub mode: MenuMode,
    pub sel: usize,
    pub status: Option<(String, f32)>,
    pub remote: Remote,
    pub quit: bool,
    pub time: f32,
    pub slots: [Option<String>; 3],
    pub sprites: Sprites,
}

fn ok_json(extra: Vec<(&str, Value)>) -> String {
    let mut v = vec![("ok", Value::Bool(true))];
    v.extend(extra);
    obj(v).to_json()
}

impl App {
    pub fn new() -> App {
        let mut a = App {
            screen: Screen::Title,
            world: None,
            mode: MenuMode::Main,
            sel: 0,
            status: None,
            remote: Remote::default(),
            quit: false,
            time: 0.0,
            slots: [None, None, None],
            sprites: Sprites::build(),
        };
        a.refresh_slots();
        a
    }

    pub fn refresh_slots(&mut self) {
        for i in 0..3 {
            self.slots[i] = save::summary(i as u8 + 1);
        }
    }

    fn main_items(&self) -> &'static [&'static str] {
        match self.screen {
            Screen::Title => &["New Game", "Load Game", "Quit"],
            Screen::Paused => &["Resume", "Save Game", "Load Game", "Quit to Title", "Quit Game"],
            Screen::GameOver => &["Continue", "Load Game", "Quit to Title"],
            Screen::Victory => &["Keep Exploring", "Save Game", "Quit to Title"],
            Screen::Playing => &[],
        }
    }

    pub fn menu_items(&self) -> Vec<String> {
        match self.mode {
            MenuMode::Main => self.main_items().iter().map(|s| s.to_string()).collect(),
            MenuMode::SaveSlots | MenuMode::LoadSlots => {
                let mut v: Vec<String> = (0..3)
                    .map(|i| format!("Slot {}  {}", i + 1, self.slots[i].as_deref().unwrap_or("- empty -")))
                    .collect();
                v.push("Back".into());
                v
            }
        }
    }

    pub fn set_status(&mut self, s: impl Into<String>) {
        self.status = Some((s.into(), 3.0));
    }

    fn reset_menu(&mut self) {
        self.mode = MenuMode::Main;
        self.sel = 0;
    }

    pub fn open_pause(&mut self) {
        self.screen = Screen::Paused;
        self.reset_menu();
        self.remote.release_holds();
    }

    pub fn update(&mut self, inp: &Input, dt: f32) {
        self.time += dt;
        if let Some((_, t)) = &mut self.status {
            *t -= dt;
            if *t <= 0.0 {
                self.status = None;
            }
        }
        if inp.pressed(Button::QuickSave) && self.world.is_some() && matches!(self.screen, Screen::Playing | Screen::Paused) {
            let _ = self.do_save(1);
        }
        if inp.pressed(Button::QuickLoad) {
            let _ = self.do_load(1);
            return;
        }
        match self.screen {
            Screen::Playing => {
                if inp.pressed(Button::Pause) {
                    self.open_pause();
                    return;
                }
                let Some(w) = self.world.as_mut() else {
                    self.screen = Screen::Title;
                    return;
                };
                w.update(inp, dt);
                if w.game_over {
                    self.screen = Screen::GameOver;
                    self.reset_menu();
                } else if w.won && !w.victory_shown {
                    w.victory_shown = true;
                    self.screen = Screen::Victory;
                    self.reset_menu();
                }
            }
            _ => self.update_menu(inp),
        }
    }

    fn update_menu(&mut self, inp: &Input) {
        let n = self.menu_items().len().max(1);
        if inp.pressed(Button::Up) {
            self.sel = (self.sel + n - 1) % n;
        }
        if inp.pressed(Button::Down) {
            self.sel = (self.sel + 1) % n;
        }
        let back = inp.pressed(Button::Back) || (inp.pressed(Button::Pause) && self.screen == Screen::Paused);
        if back {
            if self.mode != MenuMode::Main {
                self.reset_menu();
            } else if self.screen == Screen::Paused {
                self.screen = Screen::Playing;
            }
            return;
        }
        if inp.pressed(Button::Confirm) {
            self.activate(self.sel);
        }
    }

    fn activate(&mut self, idx: usize) {
        match self.mode {
            MenuMode::Main => {
                let Some(&label) = self.main_items().get(idx) else { return };
                match label {
                    "New Game" => self.new_game(),
                    "Load Game" => {
                        self.refresh_slots();
                        self.mode = MenuMode::LoadSlots;
                        self.sel = 0;
                    }
                    "Save Game" => {
                        self.refresh_slots();
                        self.mode = MenuMode::SaveSlots;
                        self.sel = 0;
                    }
                    "Resume" | "Keep Exploring" => self.screen = Screen::Playing,
                    "Continue" => {
                        if let Some(w) = self.world.as_mut() {
                            w.continue_after_death();
                        }
                        self.screen = Screen::Playing;
                    }
                    "Quit to Title" => {
                        self.world = None;
                        self.screen = Screen::Title;
                        self.reset_menu();
                    }
                    "Quit" | "Quit Game" => self.quit = true,
                    _ => {}
                }
            }
            MenuMode::SaveSlots => {
                if idx < 3 {
                    let _ = self.do_save(idx as u8 + 1);
                } else {
                    self.reset_menu();
                }
            }
            MenuMode::LoadSlots => {
                if idx < 3 {
                    let _ = self.do_load(idx as u8 + 1);
                } else {
                    self.reset_menu();
                }
            }
        }
    }

    pub fn new_game(&mut self) {
        self.world = Some(World::new_game());
        self.screen = Screen::Playing;
        self.reset_menu();
    }

    pub fn do_save(&mut self, slot: u8) -> Result<String, String> {
        let Some(w) = &self.world else { return Err("No game in progress".into()) };
        match save::save(w, slot) {
            Ok(path) => {
                self.refresh_slots();
                self.set_status(format!("Saved to slot {slot}"));
                Ok(path.display().to_string())
            }
            Err(e) => {
                self.set_status(format!("Save failed: {e}"));
                Err(e)
            }
        }
    }

    pub fn do_load(&mut self, slot: u8) -> Result<(), String> {
        match save::load(slot) {
            Ok(w) => {
                self.world = Some(w);
                self.screen = Screen::Playing;
                self.reset_menu();
                self.set_status(format!("Loaded slot {slot}"));
                Ok(())
            }
            Err(e) => {
                self.set_status(e.clone());
                Err(e)
            }
        }
    }

    pub fn draw(&self) {
        render::draw_app(self);
    }

    // -----------------------------------------------------------------------
    // Remote control
    // -----------------------------------------------------------------------

    pub fn state_json(&self) -> String {
        let mut v: Vec<(&str, Value)> = vec![("ok", true.into()), ("screen", self.screen.name().into())];
        if self.screen != Screen::Playing {
            let mode = match self.mode {
                MenuMode::Main => "main",
                MenuMode::SaveSlots => "save_slots",
                MenuMode::LoadSlots => "load_slots",
            };
            let items: Vec<Value> = self.menu_items().into_iter().map(Value::from).collect();
            v.push(("menu", obj(vec![("mode", mode.into()), ("items", items.into()), ("selected", self.sel.into())])));
        }
        if let Some((s, _)) = &self.status {
            v.push(("status", s.as_str().into()));
        }
        if let Some(w) = &self.world {
            if self.screen != Screen::Title {
                v.push(("world", w.state_value()));
            }
        }
        obj(v).to_json()
    }

    pub fn handle_command(&mut self, cmd: Cmd) -> String {
        if cmd.is_debug() && !control::debug_enabled() {
            return control::error_json("debug commands are off: start the game with RUSTBOUND_DEBUG=1");
        }
        match cmd {
            Cmd::Help => ok_json(vec![("commands", control::HELP.iter().map(|s| Value::from(*s)).collect::<Vec<_>>().into())]),
            Cmd::State => self.state_json(),
            Cmd::Look => match &self.world {
                Some(w) if self.screen != Screen::Title => ok_json(vec![("view", w.look().into())]),
                _ => control::error_json("No game in progress - start a new game or load a save."),
            },
            Cmd::Hold(d, ms) => {
                self.remote.hold(d, ms as f32 / 1000.0);
                ok_json(vec![("screen", self.screen.name().into())])
            }
            Cmd::Press(b) => {
                self.remote.press(b);
                ok_json(vec![("screen", self.screen.name().into())])
            }
            Cmd::Release => {
                self.remote.release();
                ok_json(vec![])
            }
            Cmd::Pause => {
                if self.screen == Screen::Playing {
                    self.open_pause();
                }
                ok_json(vec![("screen", self.screen.name().into())])
            }
            Cmd::Resume => {
                if self.screen == Screen::Paused {
                    self.screen = Screen::Playing;
                }
                ok_json(vec![("screen", self.screen.name().into())])
            }
            Cmd::Save(s) => match self.do_save(s) {
                Ok(path) => ok_json(vec![("slot", (s as i32).into()), ("path", path.into())]),
                Err(e) => control::error_json(&e),
            },
            Cmd::Load(s) => match self.do_load(s) {
                Ok(()) => ok_json(vec![("slot", (s as i32).into()), ("screen", self.screen.name().into())]),
                Err(e) => control::error_json(&e),
            },
            Cmd::NewGame => {
                self.new_game();
                ok_json(vec![("screen", self.screen.name().into())])
            }
            // taken after the next frame is drawn: see main.rs
            Cmd::Screenshot(_) => control::error_json("screenshot is handled by the main loop"),
            Cmd::Warp(m, x, y) => {
                let Some(w) = self.world.as_mut() else { return control::error_json("No game in progress") };
                match w.debug_warp(&m, x, y) {
                    Ok(()) => {
                        self.screen = Screen::Playing;
                        ok_json(vec![("map", m.into()), ("x", x.into()), ("y", y.into())])
                    }
                    Err(e) => control::error_json(&e),
                }
            }
            Cmd::Give(name) => {
                let Some(w) = self.world.as_mut() else { return control::error_json("No game in progress") };
                let Some(k) = ItemKind::parse(&name) else { return control::error_json(&format!("unknown item '{name}'")) };
                w.debug_give(k);
                ok_json(vec![("item", k.name().into())])
            }
            Cmd::God(on) => {
                let Some(w) = self.world.as_mut() else { return control::error_json("No game in progress") };
                w.god = on;
                ok_json(vec![("god", on.into())])
            }
        }
    }
}
