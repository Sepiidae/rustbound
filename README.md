# Rustbound — The Sunstone Shards

A top-down, 8-bit-style action-adventure written in Rust, in the spirit of the classic
NES adventure games: explore an overworld screen by screen, find a sword, dive into
dungeons, collect keys, open locked doors, beat the bosses, and recover both
Sunstone Shards. All characters, names and graphics are original. The pixel art is
stored as text inside the code, so the game ships no asset files.

Runs on **Windows, macOS and Linux** ([macroquad](https://github.com/not-fl3/macroquad), pure Rust).
You can play it with the **keyboard**, or an AI agent can play it over **MCP**.

## Guides

- [Player's Guide](docs/PLAYER_GUIDE.md): the story, a step-by-step start with screenshots, every dungeon's treasure and what it opens, huts and secret caves.
- [Developer & Tester Guide](docs/TESTER_GUIDE.md): annotated maps with every key, door, treasure and coordinate, how to beat each guardian, debug commands (`RUSTBOUND_DEBUG=1`: `warp`, `give`, `god`, `screenshot`) and a test checklist.

## Build & run

1. Install Rust: <https://rustup.rs>
2. Platform prerequisites
   - **macOS:** Xcode command-line tools (`xcode-select --install`)
   - **Windows:** Visual Studio Build Tools with the "Desktop development with C++" workload
   - **Linux (Debian/Ubuntu):** `sudo apt install pkg-config libx11-dev libxi-dev libgl1-mesa-dev`
     (Fedora: `sudo dnf install libX11-devel libXi-devel mesa-libGL-devel`)
3. Run:

```bash
cargo run --release            # the game
cargo test                     # unit + gameplay tests, including map validation
cargo build --release          # binaries in target/release/: rustbound, rustbound-mcp
```

## Controls

| Action | Keys |
|---|---|
| Move | Arrow keys / WASD |
| Sword | Space / J / Z |
| Use item (bombs, boomerang, bow, spells) | K / C |
| Switch item | Q / Tab |
| Pause menu | P / Esc |
| Menu select / back | Enter (or Space/J) / Esc, Backspace, X |
| Quick save / quick load (slot 1) | F5 / F9 |

The window resizes freely. The picture scales and keeps its aspect ratio.

## Gameplay

- **Greenreach** is 16×8 = **128 screens**, the same size as the 1986 original's overworld.
  It is split into regions, and each one is announced as you enter:
  - **Greenreach Meadow**, the home area at bottom-centre, where you start
  - **Whispering Wood**, the dense forest to the west
  - **Ashen Peaks**, the mountains along the north
  - **Glasswater Shore**, lakes and ponds to the east
  - **Sunscar Dunes**, rocky sand to the south-east
  - **Greenreach Plains**, everything in between
- You start with no weapon. The **Dawnblade** lies in the grass nearby.
- There are **nine dungeons**, built to the original game's footprint. Each one fits on
  an 8×8 dungeon map. Levels 1–6 together fill at most one 16×8 grid of 128 rooms, and
  levels 7–9 fill a second grid, which is how the 1986 game packed its dungeons.

| Level | Dungeon | Rooms | Locked doors | Cave entrance | Boss (hits) |
|---|---|---|---|---|---|
| 1 | Mossy Hollow | 18 | 1 | Greenreach Meadow | Gorehorn (8) |
| 2 | Ember Crag | 18 | 2 | Ashen Peaks | Cinderhorn (10) |
| 3 | Thornmaze | 18 | 2 | Whispering Wood | Bramblejaw (12) |
| 4 | Tidewell | 22 | 3 | Glasswater Shore | Mirefang (14) |
| 5 | Cinder Spire | 24 | 3 | Ashen Peaks | Ashwing (16) |
| 6 | Sandglass Vault | 24 | 3 | Sunscar Dunes | Dunewyrm (18) |
| 7 | Gloomroot | 34 | 4 | Whispering Wood | Rotheart (20) |
| 8 | Saltfang Grotto | 30 | 4 | Glasswater Shore | Brineclaw (22) |
| 9 | Hollow Throne | 52 | 5 | Ashen Peaks (sealed) | the Hollow King (24) |

- Every guardian is a core body plus parts that move with it: antlers, orbiting pods,
  flapping wings, claws, gauntlets, or a worm's trailing body. **Shield** parts must be
  broken before the core can be hurt, **shooter** parts fire on their own, and **armour**
  parts can't be broken. `art/guardians.rig` describes each guardian's parts and how
  they move.
- Every dungeon has small keys for its locked doors. Each key is always reachable
  before the door it opens. Levels 1–8 also each hold a heart container.
- Each boss drops a **Sunstone Shard**. The **Hollow Throne** stays sealed until you
  carry 8 shards. Its master holds the ninth and final shard, and taking it wins the game.
- Three more heart containers are hidden in the overworld, each inside a ring of bushes.
  Enemies get more numerous the farther you go from home.
- After winning you can keep exploring.

### Items and the order of the dungeons

Each dungeon (1–8) hides a treasure, and each treasure clears the gate in front of the next
dungeon's cave. That fixes the order you play them in:

| Found in | Treasure | What it does | Opens |
|---|---|---|---|
| 1 Mossy Hollow | **Bomb Satchel** | Item: set a bomb (holds 8). Blasts `%` cracked rock | 2 Ember Crag |
| 2 Ember Crag | **Ember Wand** | Spell, 2 magic: a fire bolt that burns `Y` withered thickets | 3 Thornmaze |
| 3 Thornmaze | **Ring of Strength** | Sword +1 damage; walk into an `O` boulder to shove it aside | 4 Tidewell |
| 4 Tidewell | **Flippers** | Swim in shallow `~` water outdoors (slower; no sword or items) | 5 Cinder Spire |
| 5 Cinder Spire | **Hunter's Bow** | Item: an arrow (2 damage) costs one gem. Wakes `!` eye-stones | 6 Sandglass Vault, 7 Gloomroot |
| 6 Sandglass Vault | **Raft** | Walk off a `=` dock onto the water to sail across `W` deep water | 8 Saltfang Grotto |
| 7 Gloomroot | **Boomerang** | Item: stuns foes, kills frail ones, fetches pickups | — |
| 8 Saltfang Grotto | **Tower Shield** | Blocks guardians' fireballs as well as stones | (you'll want it in 9) |

The Hollow Throne (9) still opens with 8 Sunstone Shards. `cargo test` plays the whole chain
on paper and fails if the order breaks.

- **Shields.** The **Oak Buckler** (meadow shop) stops small stones and the **Tower Shield** also stops
  fireballs. A shield works only when the shot is coming at your front and you aren't swinging,
  using an item, swimming or sailing.
- **Magic.** Your first spell gives you a magic meter of 8 (the blue bar under your hearts). It refills
  one point every 2.5 seconds, and faster with **magic jars**.
- **Spells.** **Ember** (fire bolt, 2 magic), **Frost** (freezes every foe within 4 tiles and stops their
  shots, 4 magic) and **Mend** (heals 2 hearts, 6 magic).
- **Sword upgrade.** The **Sunsteel Blade** does 2 damage, or 3 with the ring.
- **Drops.** Bombs and magic jars start dropping from foes and bushes once you own something that uses them.
- Inside dungeons the pools are too deep to swim, so the flippers can't take you around locked doors.

### Huts, shops and secret caves

`+` huts and hidden caves on the overworld lead into small rooms. To buy something, walk onto it
(you pay once, then step off before buying again).

| Where | Place | Inside |
|---|---|---|
| Meadow (hut) | **Meadow General Store** | Oak Buckler 20, Bombs ×4 10, Elixir 15 |
| Meadow (hut) | **Old Seer's Hut** | Tells you where to go next, based on your progress |
| Plains (hut) | **The Lucky Lantern** | Gambling: stakes of 10, 25 or 50; win 0, 1×, 2× or 4× back |
| Glasswater Shore (hut) | **Glasswater Bazaar** | Heart Container 80, Mend Tome 60, Bombs 10, Elixir 15, Magic Jar 8 |
| Ashen Peaks (cracked rock) | **Hidden Shrine** | A free Heart Container |
| Ashen Peaks (eye-stone) | **Mountain Smithy** | Sunsteel Blade 80, Bombs 10 |
| Whispering Wood (thicket) | **Hermit's Grotto** | The Frost Tome |
| Sunscar Dunes (boulder) | **Hidden Spring** | Step in to refill life and magic |

If you die inside one of these rooms, you come back at the last cave or stairs you used outside.

## Art

All characters are pixel art in the style of the NES original. Wren and the creatures
are 16×16 with walking frames; each of the nine guardians has its own 32×32 design.
The sprites are stored as text in `art/*.sprites`, using the colours in
`art/palette.txt`, and are built into the game, so it needs no art files.

- **Edit a sprite:** change its rows in `art/characters.sprites` or `art/guardians.sprites`,
  then rebuild. `cargo test` checks the format.
- **Preview:** `python3 tools/render_sprites.py` writes `previews/sprites.png`, an
  animated `previews/sprites.gif`, and `previews/guardians.gif` with every guardian
  assembled from its parts (needs Pillow).
- **Replace with PNG art:** `python3 tools/render_sprites.py --export sprites` writes every
  sprite as a PNG into a `sprites/` folder. Edit or replace them in any image editor (for
  example Aseprite), keeping the file names, and the game uses them the next time it starts.
  The folder can sit next to the game or in the current folder, or you can point
  `RUSTBOUND_SPRITES` at it. PNGs larger than the original are drawn at the same size on
  screen, with more detail.
- **Concept art:** `art/prompts.md` has an image-generator prompt for each character,
  matching their histories in the instruction manual.
- **Guardian rigs:** `art/guardians.rig` says which sprites make up each guardian, how
  each part moves (fixed, orbiting, swaying, or trailing along the body's path), how many
  hits it takes, and whether it shields the core or shoots. `cargo test` checks that every
  guardian's rig and sprites exist.
- `tools/gen_guardian_sprites.py` regenerates the guardian art (cores and parts) from shapes. Running it
  overwrites hand edits to `art/guardians.sprites`.

## Saving & pausing

Pause with **P/Esc**: Resume, Save (3 slots), Load, Quit to Title, Quit Game.
The title screen and the game-over screen can also load saves.

Save files are plain text, stored here:

| OS | Location |
|---|---|
| Windows | `%APPDATA%\Rustbound\slotN.sav` |
| macOS | `~/Library/Application Support/Rustbound/slotN.sav` |
| Linux | `$XDG_DATA_HOME/rustbound` or `~/.local/share/rustbound` |

Set `RUSTBOUND_SAVE_DIR` to use a different folder. Saves from earlier versions still
load. Positions in the old 3×3 overworld move into the home meadow. A save made inside
one of the old two dungeons resumes just outside that dungeon's cave, with its doors
locked again. Shards, hearts, keys and gems carry over.

## Playing through MCP (AI agents)

While the game runs, it listens on **127.0.0.1:47800** (local machine only). The
`rustbound-mcp` binary is a stdio MCP server that turns tool calls into control
commands for that port.

1. `cargo build --release`
2. Start the game: `./target/release/rustbound`
3. Register the MCP server:

**Claude Code**
```bash
claude mcp add rustbound -- /absolute/path/to/rustbound/target/release/rustbound-mcp
```

**Claude Desktop** (`claude_desktop_config.json`)
```json
{
  "mcpServers": {
    "rustbound": { "command": "/absolute/path/to/rustbound/target/release/rustbound-mcp" }
  }
}
```
(On Windows the command is `...\\target\\release\\rustbound-mcp.exe`.)

### MCP tools

| Tool | What it does |
|---|---|
| `get_state` | Full JSON state: screen and menu, map, room, player stats, enemies, items, message |
| `look_room` | ASCII map of the current room with a legend (`@` = player) |
| `move` | `direction` (up/down/left/right) and `duration_ms`; returns the new state |
| `attack` | Swing the sword |
| `use_item` | Use the selected item |
| `switch_item` | Select the next item you own |
| `press_button` | Tap attack/pause/confirm/back/up/down/left/right (for menus) |
| `release_all` | Let go of all inputs |
| `pause_game` / `resume_game` | Pause control |
| `save_game` / `load_game` | `slot` 1–3 |
| `new_game` | Start over |

Keyboard and MCP input work at the same time, so you can play alongside the agent.

### Raw control protocol

You can also drive the game from a script with one text command per line and one JSON
reply per line:

```bash
nc 127.0.0.1 47800
look
hold up 500
press attack
state
save 1
```

Buttons for `press`: `attack`, `item`, `switch`, `pause`, `confirm`, `back`, and the four directions.
`state` also reports the player's `gear`, `selected_item`, `equipment`, `bombs`, `magic`, `shield`, `swimming`,
`rafting`, and the room's `wares` with their prices.

Commands: `state`, `look`, `hold <dir> [ms]`, `press <button>`, `release`, `pause`,
`resume`, `save <1-3>`, `load <1-3>`, `new_game`, `help`.

| Env var | Default | Meaning |
|---|---|---|
| `RUSTBOUND_PORT` | `47800` | Control port (set the same value for the game and for `rustbound-mcp`) |
| `RUSTBOUND_CONTROL` | on | Set to `0` to turn the control server off |
| `RUSTBOUND_SAVE_DIR` | per-OS | Save folder |

## Maps

The world is split by area, **one file per map** in `maps/`:

- `maps/overworld.map`: Greenreach, 16×8 screens, with named `region`s
- `maps/dungeon1.map` … `maps/dungeon9.map`: one file per dungeon (see the table above)
- `maps/shop_meadow.map`, `maps/den_plains.map`, …: one 1×1-room `kind: interior` file per hut, shop, den
  or secret cave (see the table above)

Each file is a grid of 16×11-tile rooms written as ASCII, with `warp` lines that link
caves and stairs between maps. `region <x0> <y0> <x1> <y1> <name>` lines name groups of
rooms; the first match wins.

Dungeon files can also set `boss: <name>`, `boss_hp: <hits>` and `seal: <shards>`
(the number of shards needed to enter).

Any map can place a treasure with `item <x> <y> <kind>`. The kinds are `bomb_satchel`, `ember_wand`,
`strength_ring`, `flippers`, `bow`, `raft`, `boomerang`, `tower_shield`, `buckler`, `sunsteel_blade`,
`frost_tome`, `mend_tome`, `heart_container`, `key`, `bombs`, `elixir` and `magic_jar`.

Interior files can also use:
- `greeting: <text>`: shown when you walk in. `{hint}` is replaced with the seer's advice.
- `keeper <x> <y> <keeper|seer>`: someone standing behind the counter, who blocks the way.
- `ware <x> <y> <item|gamble|spring> <price>`: something to step on and pay for.

New tiles: `%` cracked rock, `Y` thicket, `O` boulder and `!` eye-stone are gates. A gate sitting on a
`warp` tile hides a cave and turns into one when cleared. The others are `W` deep water, `=` dock and
`+` hut door (needs a warp). Cleared gates are kept in the save file. In a dungeon, rooms that are solid wall are
treated as empty space and don't appear on the minimap.

All ten maps were first produced by `tools/gen_world.py`. It is deterministic, and the
home meadow is drawn by hand. From now on, edit the map files directly; running the
script again overwrites all of them.

To see the maps without running the game, use `python3 tools/render_maps.py`
(`pip install pillow`). It writes PNG previews to `previews/`.

`cargo test` also plays each dungeon on paper: it explores, picks up keys, opens doors
only with a key in hand, and fails if the boss can't be reached. The tile legend is in the header of
`maps/overworld.map`. Maps are compiled into the binary, so rebuild after editing them.
`cargo test` checks every map: row widths, matching room seams, working warps,
reachability of every item and boss, and enough keys for the locked doors.

**To add a hut or secret cave:** write `maps/<name>.map` (copy `maps/shop_meadow.map`), add it to
`MAP_SOURCES`, put a `+` (or a gate on a rock face) on the overworld, then add a `warp` line each way.

**To add a dungeon** (a tenth, say):
1. Create `maps/dungeon10.map`.
2. Add it to `MAP_SOURCES` in `src/map.rs`.
3. Put a `D` cave on the overworld with a `warp` line pointing into the new map.
4. Add `S` stairs in the dungeon with `warp` lines pointing back out.

Each map that contains an `X` boss adds one shard to the total needed to win.

## Project layout

```
src/main.rs        window + main loop
src/app.rs         screens, menus (title/pause/game over/victory), remote commands
src/game.rs        world rules: movement, combat, rooms, warps, doors, pickups
src/entities.rs    player, enemies & AI, projectiles, items
src/map.rs         map-file parser + map validation tests
src/physics.rs     tile collision + corner assist
src/render.rs      all drawing (virtual 256x224 screen, letterboxed)
src/input.rs       keyboard + remote virtual controller
src/control.rs     localhost TCP control server
src/save.rs        save slots
src/json.rs        tiny JSON library (shared with the MCP bridge)
src/bin/rustbound-mcp.rs   stdio MCP server
maps/*.map         overworld and dungeon maps
tools/gen_world.py         one-time generator for the overworld and the nine dungeons
tools/render_maps.py       draws the map files to PNG previews (needs Pillow)
tools/render_sprites.py    sprite sheet + animated preview; --export writes PNGs to edit
tools/gen_guardian_sprites.py  builds the nine 32x32 guardian sprites
art/                       palette, sprites (text) and character art prompts
src/art.rs, src/sprites.rs sprite parsing, textures and PNG overrides
src/guardians.rs           multi-part guardian rigs (art/guardians.rig)
```
