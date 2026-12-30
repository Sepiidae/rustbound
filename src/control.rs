//! Local TCP control server so external tools (like the `rustbound-mcp` bridge) can
//! drive the game. One text command per line; one JSON reply per line.
//!
//! Listens on 127.0.0.1 only. Port: RUSTBOUND_PORT (default 47800).
//! Disable with RUSTBOUND_CONTROL=0.

use std::io::{BufRead, BufReader, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread;
use std::time::Duration;

use crate::entities::Dir;
use crate::input::Button;
use crate::json::obj;

pub const DEFAULT_PORT: u16 = 47800;

pub const HELP: &[&str] = &[
    "state                      -> full game state as JSON",
    "look                       -> ASCII view of the current room",
    "hold <dir> [ms]            -> hold up/down/left/right for ms (default 250, max 10000)",
    "press <button>             -> tap attack|item|switch|pause|confirm|back|up|down|left|right once",
    "release                    -> let go of everything",
    "pause | resume",
    "save <1-3> | load <1-3> | new_game",
    "help",
    "-- debug, only with RUSTBOUND_DEBUG=1 --",
    "screenshot <file.png>      -> save the next drawn frame as a PNG",
    "warp <map> <x> <y>         -> jump to a tile of any map (e.g. warp dungeon1 8 60)",
    "give <item>                -> receive an item (sword, key, bomb_satchel, raft, ...)",
    "god on|off                 -> take no damage",
];

#[derive(Clone, Debug, PartialEq)]
pub enum Cmd {
    Help,
    State,
    Look,
    Hold(Dir, u32),
    Press(Button),
    Release,
    Pause,
    Resume,
    Save(u8),
    Load(u8),
    NewGame,
    Screenshot(String),
    Warp(String, i32, i32),
    Give(String),
    God(bool),
}

impl Cmd {
    pub fn is_debug(&self) -> bool {
        matches!(self, Cmd::Screenshot(_) | Cmd::Warp(..) | Cmd::Give(_) | Cmd::God(_))
    }
}

/// Debug commands (screenshot, warp, give, god) answer only when RUSTBOUND_DEBUG=1.
pub fn debug_enabled() -> bool {
    matches!(std::env::var("RUSTBOUND_DEBUG").as_deref(), Ok("1") | Ok("on") | Ok("true"))
}

pub struct Request {
    pub cmd: Cmd,
    pub reply: Sender<String>,
}

pub fn parse(line: &str) -> Result<Cmd, String> {
    let mut it = line.split_whitespace();
    let c = it.next().ok_or("empty command")?.to_ascii_lowercase();
    let a1 = it.next();
    let a2 = it.next();
    let slot = |a: Option<&str>| -> Result<u8, String> {
        a.and_then(|s| s.parse::<u8>().ok()).filter(|n| (1..=3).contains(n)).ok_or_else(|| "slot must be 1, 2 or 3".to_string())
    };
    Ok(match c.as_str() {
        "help" => Cmd::Help,
        "state" => Cmd::State,
        "look" => Cmd::Look,
        "hold" | "move" | "walk" => {
            let d = a1.and_then(Dir::parse).ok_or("usage: hold <up|down|left|right> [ms]")?;
            let ms = match a2 {
                Some(s) => s.parse::<u32>().map_err(|_| "ms must be a whole number")?,
                None => 250,
            };
            Cmd::Hold(d, ms.min(10_000))
        }
        "press" | "tap" => Cmd::Press(
            a1.and_then(Button::parse).ok_or("usage: press <attack|item|switch|pause|confirm|back|up|down|left|right>")?,
        ),
        "attack" => Cmd::Press(Button::Attack),
        "item" | "use_item" => Cmd::Press(Button::Item),
        "switch" | "next_item" => Cmd::Press(Button::NextItem),
        "release" | "stop" => Cmd::Release,
        "pause" => Cmd::Pause,
        "resume" | "unpause" => Cmd::Resume,
        "save" => Cmd::Save(slot(a1)?),
        "load" => Cmd::Load(slot(a1)?),
        "new_game" | "newgame" | "new" => Cmd::NewGame,
        "screenshot" | "shot" => Cmd::Screenshot(a1.ok_or("usage: screenshot <file.png>")?.to_string()),
        "warp" | "goto" => {
            let usage = "usage: warp <map> <x> <y>";
            let m = a1.ok_or(usage)?.to_string();
            let x = a2.and_then(|s| s.parse().ok()).ok_or(usage)?;
            let y = it.next().and_then(|s| s.parse().ok()).ok_or(usage)?;
            Cmd::Warp(m, x, y)
        }
        "give" => Cmd::Give(a1.ok_or("usage: give <item>")?.to_string()),
        "god" => Cmd::God(!matches!(a1, Some("off") | Some("0") | Some("false"))),
        _ => return Err(format!("unknown command '{c}' (try 'help')")),
    })
}

pub fn error_json(msg: &str) -> String {
    obj(vec![("ok", false.into()), ("error", msg.into())]).to_json()
}

pub fn start_from_env() -> Option<Receiver<Request>> {
    if matches!(std::env::var("RUSTBOUND_CONTROL").as_deref(), Ok("0") | Ok("off") | Ok("false")) {
        return None;
    }
    let port = std::env::var("RUSTBOUND_PORT").ok().and_then(|p| p.parse().ok()).unwrap_or(DEFAULT_PORT);
    let listener = match TcpListener::bind(("127.0.0.1", port)) {
        Ok(l) => l,
        Err(e) => {
            eprintln!("rustbound: remote control disabled (cannot listen on 127.0.0.1:{port}: {e})");
            return None;
        }
    };
    eprintln!("rustbound: remote control listening on 127.0.0.1:{port}");
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            let tx = tx.clone();
            thread::spawn(move || handle(stream, tx));
        }
    });
    Some(rx)
}

fn handle(stream: TcpStream, tx: Sender<Request>) {
    let Ok(mut writer) = stream.try_clone() else { return };
    for line in BufReader::new(stream).lines() {
        let Ok(line) = line else { break };
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let resp = match parse(line) {
            Ok(cmd) => {
                let (rtx, rrx) = mpsc::channel();
                if tx.send(Request { cmd, reply: rtx }).is_err() {
                    break;
                }
                rrx.recv_timeout(Duration::from_secs(5)).unwrap_or_else(|_| error_json("the game did not respond (window minimized or busy?)"))
            }
            Err(e) => error_json(&e),
        };
        if writer.write_all(resp.as_bytes()).is_err() || writer.write_all(b"\n").is_err() {
            break;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_commands() {
        assert_eq!(parse("state"), Ok(Cmd::State));
        assert_eq!(parse("hold up 500"), Ok(Cmd::Hold(Dir::Up, 500)));
        assert_eq!(parse("move left"), Ok(Cmd::Hold(Dir::Left, 250)));
        assert_eq!(parse("hold up 999999"), Ok(Cmd::Hold(Dir::Up, 10_000)));
        assert_eq!(parse("press attack"), Ok(Cmd::Press(Button::Attack)));
        assert_eq!(parse("SAVE 2"), Ok(Cmd::Save(2)));
        assert!(parse("save 4").is_err());
        assert!(parse("hold sideways").is_err());
        assert!(parse("dance").is_err());
        assert_eq!(parse("warp dungeon1 8 60"), Ok(Cmd::Warp("dungeon1".into(), 8, 60)));
        assert!(parse("warp dungeon1 8").is_err());
        assert_eq!(parse("god off"), Ok(Cmd::God(false)));
        assert_eq!(parse("give raft"), Ok(Cmd::Give("raft".into())));
    }
}
