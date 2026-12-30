//! rustbound-mcp: a Model Context Protocol (stdio) server that lets an AI agent play
//! Rustbound. It forwards tool calls to the running game's local control port.
//!
//! Start the game first, then point your MCP client at this binary, e.g.
//!   claude mcp add rustbound -- /path/to/rustbound-mcp
//!
//! Env: RUSTBOUND_PORT (default 47800) must match the game's.

#[path = "../json.rs"]
mod json;

use std::io::{BufRead, BufReader, Write};
use std::net::{SocketAddr, TcpStream};
use std::thread::sleep;
use std::time::Duration;

use json::{obj, Value};

const DEFAULT_PORT: u16 = 47800;

fn port() -> u16 {
    std::env::var("RUSTBOUND_PORT").ok().and_then(|p| p.parse().ok()).unwrap_or(DEFAULT_PORT)
}

/// Send one command line to the game and return its JSON reply.
fn game(cmd: &str) -> Result<Value, String> {
    let addr = SocketAddr::from(([127, 0, 0, 1], port()));
    let not_running = || {
        format!(
            "Could not reach Rustbound on {addr}. Start the game first (cargo run --release, or the rustbound binary), then try again."
        )
    };
    let stream = TcpStream::connect_timeout(&addr, Duration::from_millis(1500)).map_err(|_| not_running())?;
    stream.set_read_timeout(Some(Duration::from_secs(8))).ok();
    let mut w = stream.try_clone().map_err(|e| e.to_string())?;
    w.write_all(format!("{cmd}\n").as_bytes()).map_err(|_| not_running())?;
    let mut line = String::new();
    BufReader::new(stream).read_line(&mut line).map_err(|e| format!("no reply from game: {e}"))?;
    let v = json::parse(line.trim()).map_err(|e| format!("bad reply from game: {e}"))?;
    if v.get("ok").and_then(Value::as_bool) == Some(false) {
        return Err(v.get("error").and_then(Value::as_str).unwrap_or("game reported an error").to_string());
    }
    Ok(v)
}

fn state_text() -> Result<String, String> {
    Ok(game("state")?.to_json())
}

fn num_arg(args: &Value, key: &str, default: f64, min: f64, max: f64) -> f64 {
    args.get(key).and_then(Value::as_f64).unwrap_or(default).clamp(min, max)
}

fn str_arg<'a>(args: &'a Value, key: &str) -> Result<&'a str, String> {
    args.get(key).and_then(Value::as_str).ok_or_else(|| format!("missing required argument '{key}'"))
}

fn slot_arg(args: &Value) -> Result<u8, String> {
    let s = args.get("slot").and_then(Value::as_f64).ok_or("missing required argument 'slot' (1-3)")?;
    if (1.0..=3.0).contains(&s) && s.fract() == 0.0 {
        Ok(s as u8)
    } else {
        Err("slot must be 1, 2 or 3".into())
    }
}

fn call_tool(name: &str, args: &Value) -> Result<String, String> {
    match name {
        "get_state" => state_text(),
        "look_room" => {
            let v = game("look")?;
            Ok(v.get("view").and_then(Value::as_str).unwrap_or("").to_string())
        }
        "move" => {
            let dir = str_arg(args, "direction")?.to_ascii_lowercase();
            if !matches!(dir.as_str(), "up" | "down" | "left" | "right") {
                return Err("direction must be up, down, left or right".into());
            }
            let ms = num_arg(args, "duration_ms", 250.0, 30.0, 5000.0) as u64;
            game(&format!("hold {dir} {ms}"))?;
            sleep(Duration::from_millis(ms + 80));
            state_text()
        }
        "attack" => {
            game("press attack")?;
            sleep(Duration::from_millis(320));
            state_text()
        }
        "use_item" => {
            game("press item")?;
            sleep(Duration::from_millis(320));
            state_text()
        }
        "switch_item" => {
            game("press switch")?;
            sleep(Duration::from_millis(120));
            state_text()
        }
        "press_button" => {
            let b = str_arg(args, "button")?.to_ascii_lowercase();
            game(&format!("press {b}"))?;
            sleep(Duration::from_millis(120));
            state_text()
        }
        "release_all" => {
            game("release")?;
            state_text()
        }
        "pause_game" => {
            game("pause")?;
            sleep(Duration::from_millis(60));
            state_text()
        }
        "resume_game" => {
            game("resume")?;
            sleep(Duration::from_millis(60));
            state_text()
        }
        "save_game" => {
            let s = slot_arg(args)?;
            let v = game(&format!("save {s}"))?;
            Ok(format!("Saved to slot {s} ({}).", v.get("path").and_then(Value::as_str).unwrap_or("?")))
        }
        "load_game" => {
            let s = slot_arg(args)?;
            game(&format!("load {s}"))?;
            sleep(Duration::from_millis(450));
            state_text()
        }
        "new_game" => {
            game("new_game")?;
            sleep(Duration::from_millis(450));
            state_text()
        }
        _ => Err(format!("unknown tool '{name}'")),
    }
}

fn schema(props: Vec<(&str, Value)>, required: &[&str]) -> Value {
    obj(vec![
        ("type", "object".into()),
        ("properties", obj(props)),
        ("required", Value::Arr(required.iter().map(|s| Value::from(*s)).collect())),
    ])
}

fn tool(name: &str, desc: &str, input: Value) -> Value {
    obj(vec![("name", name.into()), ("description", desc.into()), ("inputSchema", input)])
}

fn enum_prop(desc: &str, values: &[&str]) -> Value {
    obj(vec![
        ("type", "string".into()),
        ("description", desc.into()),
        ("enum", Value::Arr(values.iter().map(|s| Value::from(*s)).collect())),
    ])
}

fn tools() -> Value {
    let none = || schema(vec![], &[]);
    let slot = || {
        schema(
            vec![("slot", obj(vec![("type", "integer".into()), ("minimum", 1.into()), ("maximum", 3.into()), ("description", "Save slot 1-3".into())]))],
            &["slot"],
        )
    };
    Value::Arr(vec![
        tool(
            "get_state",
            "Get Rustbound's full state as JSON: current screen (title/playing/paused/game_over/victory) and menu, map and room, \
             player position/tile/facing/hearts (in half-hearts)/keys/gems/sword, enemies, items, and messages. \
             Rooms are 16x11 tiles; 'room_tile' gives positions inside the current room (column 0-15, row 0-10).",
            none(),
        ),
        tool(
            "look_room",
            "Return an ASCII picture of the current room with a legend ('@' is the player). Best way to see walls, doors, enemies and items.",
            none(),
        ),
        tool(
            "move",
            "Hold a direction for a while (the player walks about 5 tiles per second), then return the new state. \
             Walking off the edge of a room slides to the next room. Walk into a locked door (L) while holding a key to open it; \
             step onto a cave (D) or stairs (S) to change maps.",
            schema(
                vec![
                    ("direction", enum_prop("Direction to walk", &["up", "down", "left", "right"])),
                    ("duration_ms", obj(vec![("type", "integer".into()), ("minimum", 30.into()), ("maximum", 5000.into()), ("description", "How long to hold, default 250 (about 1.25 tiles)".into())])),
                ],
                &["direction"],
            ),
        ),
        tool(
            "attack",
            "Swing the sword in the facing direction (requires the sword, found near the start). Cuts bushes, deflects small rocks. Returns the new state.",
            none(),
        ),
        tool(
            "use_item",
            "Use the selected item (player.selected_item in the state) in the facing direction: bombs (blast cracked rock '%'), \
             boomerang (stuns, fetches items), bow (an arrow costs a gem; wakes eye-stones '!'), ember (2 magic; burns thickets 'Y'), \
             frost (4 magic; freezes nearby foes), mend (6 magic; heals 2 hearts). Returns the new state.",
            none(),
        ),
        tool("switch_item", "Select the next item you own (see player.gear). Returns the new state.", none()),
        tool(
            "press_button",
            "Tap a single button once. Use up/down + confirm to navigate menus (title, pause, game over), back to leave a sub-menu, pause to pause/unpause.",
            schema(
                vec![("button", enum_prop("Button to tap", &["attack", "item", "switch", "pause", "confirm", "back", "up", "down", "left", "right"]))],
                &["button"],
            ),
        ),
        tool("release_all", "Stop holding every direction and clear queued button presses.", none()),
        tool("pause_game", "Pause the game (opens the pause menu).", none()),
        tool("resume_game", "Resume from the pause menu.", none()),
        tool("save_game", "Save the current game to slot 1-3.", slot()),
        tool("load_game", "Load slot 1-3 and resume playing.", slot()),
        tool("new_game", "Start a brand-new game (unsaved progress is lost).", none()),
    ])
}

const INSTRUCTIONS: &str = "Rustbound is a top-down action-adventure. Goal: get the sword near the start, explore the 16x8-screen \
Greenreach overworld and find the nine dungeon caves (Mossy Hollow is just north-west of the start). In each dungeon, find small keys \
to open locked doors, defeat the boss and take its Sunstone Shard. The ninth dungeon, the Hollow Throne in the northern peaks, \
opens only with 8 shards; its shard wins the game. Guardians have parts (shown as 'o' in look_room and under 'parts' in get_state): \
break the parts marked shield before striking the core. Each dungeon holds a treasure that opens the way to the next: \
Mossy Hollow's bombs blast the cracked rock over Ember Crag, its Ember spell burns the thicket over Thornmaze, Thornmaze's Ring of \
Strength shoves the boulder off Tidewell, Tidewell's flippers swim to Cinder Spire, its bow wakes the eye-stones over Sandglass Vault \
and Gloomroot, and Sandglass Vault's raft sails from a dock over deep water to Saltfang Grotto. Huts ('+') hold a shop, a seer who \
gives hints, a gambling den and a bazaar; step on a ware to buy it. Gates elsewhere hide secret caves. A shield blocks shots that \
hit you from the front while you are not swinging. Use look_room often; move in short bursts; attack facing enemies.";

fn handle(msg: &Value) -> Option<Value> {
    let method = msg.get("method").and_then(Value::as_str).unwrap_or("");
    let id = match msg.get("id") {
        Some(v) if !v.is_null() => v.clone(),
        _ => return None, // notification: no reply
    };
    let params = msg.get("params").cloned().unwrap_or(Value::Obj(vec![]));
    let result: Result<Value, (i32, String)> = match method {
        "initialize" => {
            let version = params.get("protocolVersion").and_then(Value::as_str).unwrap_or("2025-06-18").to_string();
            Ok(obj(vec![
                ("protocolVersion", version.into()),
                ("capabilities", obj(vec![("tools", obj(vec![]))])),
                ("serverInfo", obj(vec![("name", "rustbound".into()), ("version", env!("CARGO_PKG_VERSION").into())])),
                ("instructions", INSTRUCTIONS.into()),
            ]))
        }
        "ping" => Ok(obj(vec![])),
        "tools/list" => Ok(obj(vec![("tools", tools())])),
        "resources/list" => Ok(obj(vec![("resources", Value::Arr(vec![]))])),
        "prompts/list" => Ok(obj(vec![("prompts", Value::Arr(vec![]))])),
        "tools/call" => {
            let name = params.get("name").and_then(Value::as_str).unwrap_or("");
            let args = params.get("arguments").cloned().unwrap_or(Value::Obj(vec![]));
            let (text, is_error) = match call_tool(name, &args) {
                Ok(t) => (t, false),
                Err(e) => (e, true),
            };
            Ok(obj(vec![
                ("content", Value::Arr(vec![obj(vec![("type", "text".into()), ("text", text.into())])])),
                ("isError", is_error.into()),
            ]))
        }
        _ => Err((-32601, format!("Method not found: {method}"))),
    };
    Some(match result {
        Ok(r) => obj(vec![("jsonrpc", "2.0".into()), ("id", id), ("result", r)]),
        Err((code, message)) => obj(vec![
            ("jsonrpc", "2.0".into()),
            ("id", id),
            ("error", obj(vec![("code", code.into()), ("message", message.into())])),
        ]),
    })
}

fn main() {
    eprintln!("rustbound-mcp: ready (game control port {})", port());
    let stdin = std::io::stdin();
    let mut out = std::io::stdout();
    for line in stdin.lock().lines() {
        let Ok(line) = line else { break };
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let replies: Vec<Value> = match json::parse(line) {
            Ok(Value::Arr(batch)) => batch.iter().filter_map(handle).collect(),
            Ok(msg) => handle(&msg).into_iter().collect(),
            Err(e) => vec![obj(vec![
                ("jsonrpc", "2.0".into()),
                ("id", Value::Null),
                ("error", obj(vec![("code", (-32700).into()), ("message", format!("Parse error: {e}").into())])),
            ])],
        };
        for r in replies {
            if writeln!(out, "{}", r.to_json()).is_err() {
                return;
            }
        }
        let _ = out.flush();
    }
}
