# Rustbound: Developer and Tester Guide

This is a reference for checking the game: where every item is, what each gate needs, what should happen at each step, and how to beat every guardian. Every picture was taken from the running game (`tools/doc_screenshots.py`) or drawn from the map files (`tools/doc_maps.py`). See [Regenerating these images](#regenerating-these-images).

For the story and a beginner's walk-through, see [PLAYER_GUIDE.md](PLAYER_GUIDE.md).

---

## 1. Build, run and test

```bash
cargo build --release            # target/release/rustbound and rustbound-mcp
cargo run --release              # play
cargo test --release             # 41 game tests + 2 MCP tests (map checks included)
```

### Debug mode

Start the game with `RUSTBOUND_DEBUG=1` to turn on four extra commands on the control port. Use a spare save folder so your own saves are never touched:

```bash
RUSTBOUND_DEBUG=1 RUSTBOUND_SAVE_DIR=/tmp/rb-test cargo run --release
```

Send commands with any line-based TCP client. Each command is one line, and each reply is one line of JSON. The default port is 47800; set `RUSTBOUND_PORT` to change it.

```bash
nc 127.0.0.1 47800
new_game
god on
give bomb_satchel
warp overworld 183 4
item
```

| Command | What it does |
|---|---|
| `warp <map> <x> <y>` | Jump to tile (x, y) of any map. Monsters respawn as on a normal room entry. |
| `give <item>` | Receive an item as if picked up. Names: `sword key heart_container gem heart bombs elixir magic_jar sunstone_shard bomb_satchel boomerang bow ember_wand frost_tome mend_tome buckler tower_shield flippers raft strength_ring sunsteel_blade` |
| `god on` / `god off` | Take no damage. |
| `screenshot <file.png>` | Save the next drawn frame as a PNG. |

Without `RUSTBOUND_DEBUG=1`, those four commands answer `debug commands are off`. The normal commands still work: `state`, `look`, `hold`, `press`, `item`, `switch`, `save`, `load`, `new_game` and `help`.

> **Shards are recorded per map.** `give sunstone_shard` counts for the map you're standing in. To open the Hollow Throne without fighting, warp into each of `dungeon1` … `dungeon8` and give a shard in each one.

> `state` returns JSON with the player's `gear`, `selected_item`, `equipment`, `bombs`, `magic`, `shield`, `swimming`, `rafting`, `sword_damage` and more. Use it to check results instead of reading the screen.

---

## 2. Overworld reference

![Overworld with coordinates](images/maps/overworld_tester.png)

Rooms are 16 × 11 tiles. The overworld is 16 × 8 rooms (256 × 88 tiles). Every cave and hut is entered by walking **up** into it from the tile directly below; you come back out on that same tile.

### Fixed pickups

| What | Tile | Notes |
|---|---|---|
| Start | (120, 82) | |
| Dawnblade | (117, 80) | Message: *"You found the Dawnblade! Press Space or J to swing."* |
| Heart Container | (70, 3) | Inside a ring of bushes. Cut in. |
| Heart Container | (29, 16) | Inside a ring of bushes. |
| Heart Container | (228, 68) | Inside a ring of bushes. |

### Gates: the dungeon order

Each gate tile hides a cave. Clearing it turns it into an open cave; the change is saved and survives save/load.

| Dungeon | Cave tile | Gate | Needs (from) | Stand at, facing up | How to clear | Message when cleared |
|---|---|---|---|---|---|---|
| D1 Mossy Hollow | (99, 57) | none | — | (99, 58) | walk in | — |
| D2 Ember Crag | (183, 2) | cracked rock `%` | Bomb Satchel (D1) | (183, 3) | set a bomb next to it | *"A hidden cave!"* |
| D3 Thornmaze | (25, 35) | withered thicket `Y` | Ember Wand (D2) | (25, 36) | cast Ember at it | *"The thicket burns away!"* then *"A hidden cave!"* |
| D4 Tidewell | (231, 24) | boulder `O` | Ring of Strength (D3) | (231, 25) | walk into it | *"A hidden cave!"* |
| D5 Cinder Spire | (103, 2) | shallow water around the landing (102,3) (104,3) (103,4) | Flippers (D4) | (103, 5) | swim across | — |
| D6 Sandglass Vault | (179, 68) | eye-stone `!` | Bow (D5) + 1 gem | (179, 69) | shoot it | *"The eye-stone blinks shut and sinks away."* |
| D7 Gloomroot | (7, 68) | eye-stone `!` | Bow (D5) + 1 gem | (7, 69) | shoot it | same |
| D8 Saltfang Grotto | (246, 46) | deep water `W` (246,47–49), docks `=` at (246,47) and (246,50) | Raft (D6) | (246, 51) | walk up onto the dock | sails to the far dock |
| D9 Hollow Throne | (135, 2) | seal (8 shards) | 8 shards | (135, 3) | walk in | *"A seal of light bars the way. Bring 8 Sunstone Shards (you have N)."* |

What you should see when you bump a gate without the right item:

| Gate | Hint message |
|---|---|
| Cracked rock | *"This rock is cracked. A blast might break it."* |
| Thicket | *"A withered thicket, dry as tinder. It would burn."* |
| Boulder | *"A huge boulder. It won't budge... yet."* |
| Eye-stone | *"A stone eye stares back. Perhaps an arrow would wake it."* |
| Deep water (with flippers) | *"This water is too deep and rough to swim."* |
| Dock (no raft) | *"A dock. With a raft you could sail from here."* |

#### Gate screenshots

| | Before | During | After |
|---|---|---|---|
| D2 bomb | ![](images/shots/gate2_cracked_rock.png) | ![](images/shots/gate2_bomb_lit.png) | ![](images/shots/gate2_opened.png) |
| D3 ember | ![](images/shots/gate3_thicket.png) | ![](images/shots/gate3_burning.png) | ![](images/shots/gate3_opened.png) |
| D4 ring | ![](images/shots/gate4_boulder.png) | | ![](images/shots/gate4_opened.png) |
| D5 flippers | ![](images/shots/gate5_moat.png) | ![](images/shots/gate5_swimming.png) | |
| D6/D7 bow | ![](images/shots/gate6_eye_stone.png) | ![](images/shots/gate6_arrow.png) | ![](images/shots/gate6_opened.png) |
| D8 raft | ![](images/shots/gate8_dock.png) | ![](images/shots/gate8_sailing.png) | ![](images/shots/gate8_landed.png) |
| D9 seal | ![](images/shots/gate9_entrance.png) | | ![](images/shots/gate9_sealed.png) |

### Huts and secret caves

Every interior is one room. You arrive at (7, 9); the stairs out are at (7, 10) and (8, 10). Wares are bought by **stepping onto** them. A ware won't buy again until you step off and back on, and warping straight onto a ware doesn't buy it.

| Place | Map id | Door tile | Gate | Contents (price in gems) | Screenshot |
|---|---|---|---|---|---|
| Meadow General Store | `shop_meadow` | (107, 56) | — | Oak Buckler 20, Bombs 10, Elixir 15 | ![](images/shots/hut_shop_meadow.png) |
| Old Seer's Hut | `seer_meadow` | (131, 58) | — | Hint on entry (see below) | ![](images/shots/hut_seer_meadow.png) |
| The Lucky Lantern | `den_plains` | (148, 47) | — | Gamble 10 / 25 / 50 | ![](images/shots/hut_den_plains.png) |
| Glasswater Bazaar | `bazaar_shore` | (209, 14) | — | Heart Container 80, Mend Tome 60, Bombs 10, Elixir 15, Magic Jar 8 | ![](images/shots/hut_bazaar_shore.png) |
| Hidden Shrine | `shrine_peaks` | (120, 1) | cracked rock | Heart Container (free) | ![](images/shots/hut_shrine_peaks.png) |
| Mountain Smithy | `smithy_peaks` | (170, 13) | eye-stone | Sunsteel Blade 80, Bombs 10 | ![](images/shots/hut_smithy_peaks.png) |
| Hermit's Grotto | `hermit_wood` | (38, 48) | thicket | Frost Tome (free) | ![](images/shots/hut_hermit_wood.png) |
| Hidden Spring | `spring_dunes` | (190, 67) | boulder | 4 spring tiles: full life and magic | ![](images/shots/hut_spring_dunes.png) |

**Expected shop behaviour.** Equipment and Heart Containers sell once and then disappear. Supplies can be bought again and again.

| Situation | Expected message |
|---|---|
| Not enough gems | *"The Oak Buckler costs 20 gems. You have 5."* |
| Bombs without a satchel | *"You need a Bomb Satchel to carry these."* |
| Bombs with a full satchel (8) | *"Your satchel is already full."* |
| Elixir at full health | *"You are already in full health."* |
| Magic Jar with no spell | *"You know no spells to use it on."* |
| Supply bought | *"Bought: Bombs x4."* |
| Spring | *"The spring's water restores you."* |

**Gambling odds** (per play, stake S): 50% lose S, 25% get S back, 18% win 2S, 7% win 4S. The expected return is 0.25 + 0.36 + 0.28 = 0.89 of the stake, so the den wins in the long run.

**The seer's hint** follows your progress, in this order:

1. No sword → the blade in the meadow
2. D1 not beaten → Mossy Hollow
3. No satchel → go back for it
4. D2 not beaten → blast the cracked rock
5. No wand → Ember Crag still hides it
6. D3 not beaten → burn the thicket
7. No ring → go back for it
8. D4 not beaten → shove the boulder
9. No flippers → go back for them
10. D5 not beaten → swim the water ring
11. No bow → go back for it
12. D6 or D7 not beaten → shoot the eye-stones
13. No raft → go back for it
14. D8 not beaten → sail from the dock
15. Shards missing → return for them
16. Otherwise → the Hollow Throne is open

---

## 3. Items: numbers to check

| Item | Kind | Effect | Cost | Notes |
|---|---|---|---|---|
| Dawnblade | sword | 1 damage | — | Required before you can attack |
| Ring of Strength | gear | +1 sword damage, shoves boulders | — | |
| Sunsteel Blade | gear | sword base damage 2 | 80 gems | With the ring: 3 (`state` → `sword_damage`) |
| Bomb Satchel | tool | bomb: 3 damage, fuse 1.1 s, radius 1.6 tiles; opens cracked rock | 1 bomb | Picking it up gives at least 4 bombs; max 8 |
| Ember Wand | tool | fireball: 2 damage, speed 8; burns thickets | 2 magic | |
| Hunter's Bow | tool | arrow: 2 damage, speed 12; wakes eye-stones | 1 gem | *"Each arrow costs a gem, and you have none."* |
| Boomerang | tool | 0 damage; stuns normal foes 2.5 s (guardians 0.4 s); carries pickups back | free | Flies out 0.45 s, then returns |
| Frost Tome | tool | freezes foes within 4.5 tiles for 4 s (guardians 1.5 s) and clears projectiles in that range | 4 magic | |
| Mend Tome | tool | +2 hearts | 6 magic | Refused at full health |
| Oak Buckler | gear | blocks small shots from the front | 20 gems | `shield` = 1 |
| Tower Shield | gear | also blocks fireballs | — | `shield` = 2 |
| Flippers | gear | swim in shallow water, overworld only, speed 3.2 | — | |
| Raft | gear | sail from a dock across any water, speed 4.5, stops at dry land | — | |

**Magic.** The maximum is 8 once you own any spell (0 before that). Your first spell fills the bar. It regains 1 point every 2.5 s, and a Magic Jar gives +4.

**Shield rule.** A shot is blocked only if it comes toward the direction Wren faces, from in front of her, and she is **not** swinging, using an item, swimming or rafting. A blocked shot shows a blue flash:

![A blocked fireball](images/shots/shield_block.png)

**Drops.** Bombs and magic jars drop from enemies and bushes **only once you own something that uses them** (a satchel, or any spell).

**Damage taken.** Small stones do ½ heart. Fireballs and guardian contact do 1 heart. You start with 3 hearts (6 half-hearts).

---

## 4. Dungeon by dungeon

All nine at a glance:

![All dungeons](images/maps/dungeons.png)

How to read each map:

- **star:** the treasure
- **K1, K2…:** small keys
- **red box L1, L2…:** locked doors
- **Heart:** the Heart Container
- **ENTRANCE:** the stairs
- **BOSS:** the guardian

The two warp commands for each dungeon jump straight to the treasure room and the boss room. Each treasure lies in a far room, away from the entrance, but not in the guardian's room.

> **Guardian basics.** Hits = the guardian's HP. Each hit takes your current damage (sword 1–3, bomb 3, arrow 2, ember 2). After each hit the guardian can't be hurt for 0.5 s. **Shield** parts make the core *clang* until every shield part is broken (*"Clang! Break its guarding parts first (N left)."*). **Armour** parts can never break (*"Clang! That armour can't be broken. Strike the head."*). Broken parts sometimes drop a heart. Guardians that **charge** dash in a straight line. Guardians that **fan** fire 5 fireballs in a spread. Both happen more often as the guardian loses health.

### Level 1: Mossy Hollow, Gorehorn (8 hits)

![Dungeon 1](images/maps/dungeon1.png)

| Thing | Tile |
|---|---|
| Entrance | (23, 65) — arrive at (23, 64) |
| Keys | K1 (30, 49) |
| Locked doors | L1 (23–24, 32–33) |
| Heart Container | (55, 60) |
| **Treasure: Bomb Satchel** | (55, 16) — `warp dungeon1 55 19` |
| Guardian room | `warp dungeon1 55 8` |

![Gorehorn](images/shots/boss1.png)

**The secret:** two **antlers** (2 hits each) are shields. Swing at the antlers from below and to the side until both break, then strike the head. Gorehorn charges and fires fans, so keep moving left and right between swings. A bomb (3 damage) breaks an antler in one blast. A blast that hits a part doesn't also hurt the core, so the head still needs the sword.

### Level 2: Ember Crag, Cinderhorn (10 hits)

![Dungeon 2](images/maps/dungeon2.png)

| Thing | Tile |
|---|---|
| Entrance | (39, 32) |
| Keys | K1 (26, 4), K2 (58, 13) |
| Locked doors | L1 (47–48, 4–6), L2 (63–64, 4–6) |
| Heart Container | (8, 18) |
| **Treasure: Ember Wand** | (87, 5) — `warp dungeon2 87 8` |
| Guardian room | `warp dungeon2 87 19` |

![Cinderhorn](images/shots/boss2.png)

**The secret:** the body is **never shielded**, so you can hit it at any time. The two horns (3 hits each) shoot a fireball every ~2.8 s whatever you do. Either break them to stop the fire, or ignore them and race the body down. At this point you can't block fire yet (the Buckler stops stones only), so sidestep the fireballs.

### Level 3: Thornmaze, Bramblejaw (12 hits)

![Dungeon 3](images/maps/dungeon3.png)

| Thing | Tile |
|---|---|
| Entrance | (55, 43) |
| Keys | K1 (66, 25), K2 (91, 30) |
| Locked doors | L1 (63–64, 15–17), L2 (71–72, 32–33) |
| Heart Container | (45, 13) |
| **Treasure: Ring of Strength** | (119, 27) — `warp dungeon3 119 30` |
| Guardian room | `warp dungeon3 55 8` |

![Bramblejaw](images/shots/boss3.png)

**The secret:** Bramblejaw **never charges**. Four **thorn pods** (2 hits each) circle it as shields and spit small thorns. Stand still and swing as a pod comes past; they come to you. The Oak Buckler (meadow store) blocks the thorns. The Ember Wand hits the pods from a safe distance. It still fires fans, so don't stand directly below it.

### Level 4: Tidewell, Mirefang (14 hits)

![Dungeon 4](images/maps/dungeon4.png)

| Thing | Tile |
|---|---|
| Entrance | (23, 65) |
| Keys | K1 (61, 16), K2 (24, 25), K3 (38, 40) |
| Locked doors | L1 (31–32, 15–17), L2 (39–40, 21–22), L3 (39–40, 43–44) |
| Heart Container | (55, 29) |
| **Treasure: Flippers** | (8, 16) — `warp dungeon4 8 19` |
| Guardian room | `warp dungeon4 7 8` |

![Mirefang](images/shots/boss4.png)

**The secret:** the **head is always open**. The two fins (2 hits each) aren't shields; they just spray water (small shots, which the Buckler blocks). With the Ring of Strength each swing does 2, so the fight is a straight 7-swing race. Dodge the charges.

### Level 5: Cinder Spire, Ashwing (16 hits)

![Dungeon 5](images/maps/dungeon5.png)

| Thing | Tile |
|---|---|
| Entrance | (39, 87) |
| Keys | K1 (36, 38), K2 (57, 52), K3 (44, 74) |
| Locked doors | L1 (47–48, 15–17), L2 (39–40, 43–44), L3 (55–56, 65–66) |
| Heart Container | (7, 61) |
| **Treasure: Bow** | (24, 5) — `warp dungeon5 24 8` |
| Guardian room | `warp dungeon5 71 8` |

![Ashwing](images/shots/boss5.png)

**The secret:** Ashwing **never fires fans**. Its two **wings** (3 hits each, large hitboxes) are shields and shed burning feathers (fireballs). The wings flap up and down, so swing when one dips toward you. Once both wings are gone it can only charge.

### Level 6: Sandglass Vault, Dunewyrm (18 hits)

![Dungeon 6](images/maps/dungeon6.png)

| Thing | Tile |
|---|---|
| Entrance | (39, 87) |
| Keys | K1 (59, 41), K2 (54, 50), K3 (59, 74) |
| Locked doors | L1 (47–48, 15–17), L2 (39–40, 43–44), L3 (55–56, 65–66) |
| Heart Container | (23, 57) |
| **Treasure: Raft** | (55, 5) — `warp dungeon6 55 8` |
| Guardian room | `warp dungeon6 39 8` |

![Dunewyrm](images/shots/boss6.png)

**The secret:** six body segments trail behind the head. They are **armour**: hitting them only clangs, and they can't be broken. **Only the head can be hurt.** Meet it head-on, then step aside as it charges so the body doesn't trap you. The Bow (2 damage, long range) lets you hit the head as it turns toward you.

### Level 7: Gloomroot, Rotheart (20 hits)

![Dungeon 7](images/maps/dungeon7.png)

| Thing | Tile |
|---|---|
| Entrance | (39, 87) |
| Keys | K1 (9, 37), K2 (61, 50), K3 (50, 59), K4 (20, 73) |
| Locked doors | L1 (47–48, 26–28), L2 (55–56, 54–55), L3 (31–32, 59–61), L4 (7–8, 76–77) |
| Heart Container | (58, 70) |
| **Treasure: Boomerang** | (41, 16) — `warp dungeon7 41 19` |
| Guardian room | `warp dungeon7 39 8` |

![Rotheart](images/shots/boss7.png)

**The secret:** Rotheart **never charges**. Its two **branch arms** (3 hits each) are shields and throw seeds (small shots; the Buckler blocks them). The arms sway slowly, so it's easiest to break them from the side. After that, the heart only fires fans; stand at a diagonal to slip between the fireballs.

### Level 8: Saltfang Grotto, Brineclaw (22 hits)

![Dungeon 8](images/maps/dungeon8.png)

| Thing | Tile |
|---|---|
| Entrance | (55, 54) |
| Keys | K1 (22, 13), K2 (75, 17), K3 (46, 39), K4 (26, 49) |
| Locked doors | L1 (79–80, 15–17), L2 (63–64, 26–28), L3 (55–56, 32–33), L4 (39–40, 43–44) |
| Heart Container | (91, 26) |
| **Treasure: Tower Shield** | (24, 5) — `warp dungeon8 24 8` |
| Guardian room | `warp dungeon8 87 8` |

![Brineclaw](images/shots/boss8.png)

**The secret:** two **claws** (3 hits each) are shields, but they **don't shoot**. The danger is the charge and the fans. Break the claws from the side, where the shell can't reach you. Frost freezes Brineclaw for 1.5 s, which is enough for a couple of free swings.

### Level 9: Hollow Throne, the Hollow King (24 hits). Sealed: 8 shards.

![Dungeon 9](images/maps/dungeon9.png)

| Thing | Tile |
|---|---|
| Entrance | (55, 87) |
| Keys | K1 (91, 25), K2 (71, 41), K3 (89, 61), K4 (4, 71), K5 (85, 79) |
| Locked doors | L1 (95–96, 15–17), L2 (87–88, 32–33), L3 (87–88, 54–55), L4 (87–88, 65–66), L5 (79–80, 70–72) |
| Treasure / Heart | none |
| Guardian room | `warp dungeon9 103 8` |

![The Hollow King](images/shots/boss9.png)

**The secret:** two **gauntlets** (4 hits each) orbit him as shields and **throw fireballs** every ~2.6 s, on top of his own charges and fans. Face the fire with the **Tower Shield** (from D8) and it stops it all; just don't swing while a fireball is about to hit. Break the gauntlets as they swing past, then use **Frost** to freeze him for 1.5 s and land hits. With the Sunsteel Blade and the Ring (3 damage per swing) he takes 8 swings instead of 24. Taking his shard wins the game: *"All 9 Sunstone Shards are yours! Light returns to Greenreach."*

### Guardian summary

| # | Guardian | HP | Shield parts (hits each) | Shooting parts | Charges | Fans | Best tools |
|---|---|---|---|---|---|---|---|
| 1 | Gorehorn | 8 | 2 antlers (2) | — | yes | yes | sword, bombs |
| 2 | Cinderhorn | 10 | none | 2 horns (3), fire | yes | yes | sword on body |
| 3 | Bramblejaw | 12 | 4 pods (2) | the pods, stones | no | yes | buckler, ember |
| 4 | Mirefang | 14 | none | 2 fins (2), water | yes | yes | ring |
| 5 | Ashwing | 16 | 2 wings (3) | the wings, fire | yes | no | ember, bombs |
| 6 | Dunewyrm | 18 | none (6 armour segments) | — | yes | yes | bow at the head |
| 7 | Rotheart | 20 | 2 arms (3) | the arms, seeds | no | yes | buckler, boomerang |
| 8 | Brineclaw | 22 | 2 claws (3) | — | yes | yes | frost |
| 9 | Hollow King | 24 | 2 gauntlets (4) | the gauntlets, fire | yes | yes | tower shield, frost, sunsteel |

The parts are defined in `art/guardians.rig`. The HP comes from each map's `boss_hp:` line.

---

## 5. Test checklist

Each check below has a **Setup** (debug commands) and the **Expected** result. Start each one from `new_game` and `god on` unless it says otherwise.

### Core

| # | Setup | Expected |
|---|---|---|
| C1 | New game, press J | *"You have nothing to swing. Find a blade!"* |
| C2 | Walk to (117, 80) | Dawnblade message; J now swings; `state` → `has_sword: true` |
| C3 | Item key with no items | *"You have no items yet. Treasures hide in the dungeons."* |
| C4 | `give key`, walk into a locked door | *"The door unlocks."*; key count −1; stays open after save + load |
| C5 | Walk into a locked door with 0 keys | *"Locked. You need a small key."* |
| C6 | Pick up each treasure from section 4 | The item's message (for example *"Bomb Satchel! Q/Tab picks it, K/C sets a bomb. Blast cracked rock."*); the item is selected automatically |

### Items and gates

| # | Setup | Expected |
|---|---|---|
| I1 | `give bomb_satchel`, `warp overworld 183 4`, face up, `item` | A bomb appears; after ~1 s a blast; the rock becomes a cave; *"A hidden cave!"*; bombs −1 |
| I2 | Bombs at 0, `item` | *"Out of bombs."* |
| I3 | `give ember_wand`, `warp overworld 25 37`, face up, `item` | The thicket burns; magic −2 |
| I4 | `give strength_ring`, `warp overworld 231 26`, walk up | The boulder disappears; *"A hidden cave!"* |
| I5 | Walk up at I4 without the ring | *"A huge boulder. It won't budge... yet."* |
| I6 | `give flippers`, `warp overworld 103 6`, walk up | She swims (only her top half shows) and reaches the cave; `state` → `swimming: true` while in water |
| I7 | `give flippers`, walk into dungeon water | Blocked: no swimming in dungeons |
| I8 | `give bow`, 0 gems, `item` | *"Each arrow costs a gem, and you have none."* |
| I9 | `give bow`, `give gem`, `warp overworld 179 70`, face up, `item` | Gems −1; *"The eye-stone blinks shut and sinks away."*; the cave opens |
| I10 | `give raft`, `warp overworld 246 52`, walk up | She launches from the dock, sails to the dock at (246, 47) and stops at dry land; `state` → `rafting` ends |
| I11 | `give boomerang`, throw it at an enemy | The enemy freezes ~2.5 s; the boomerang comes back; pickups it touches come with it |
| I12 | `give frost_tome`, cast near enemies | Enemies within 4.5 tiles freeze; projectiles nearby vanish; magic −4 |
| I13 | `give mend_tome`, at full health, cast | *"You are already in full health."*, no magic spent |
| I14 | Spell with too little magic | No cast; the item box is dimmed |
| I15 | `give buckler`, face a spitter's stone | The stone is blocked (blue flash); a guardian fireball is **not** blocked |
| I16 | `give tower_shield`, face a fireball | Blocked. Not blocked while swinging |
| I17 | `give sunsteel_blade`, `give strength_ring` | `state` → `sword_damage: 3` |

### Shops

| # | Setup | Expected |
|---|---|---|
| S1 | `warp shop_meadow 7 9`, 0 gems, step on the buckler at (4, 5) | Price message; nothing bought |
| S2 | 20+ gems (`give gem` ×20), step on the buckler | Gems −20; the buckler is worn (HUD mark); its rug is gone from now on |
| S3 | Step on bombs without the satchel | *"You need a Bomb Satchel to carry these."* |
| S4 | `warp den_plains 7 9`, play the 10-gem lantern many times | Results match the odds table above |
| S5 | `warp spring_dunes 7 9`, hurt, then step on the water | Full life and magic |
| S6 | Enter the seer at different points in the progression | The hint follows the ordered list above |

### Save, death and victory

| # | Setup | Expected |
|---|---|---|
| V1 | Get items, open gates, `save 1`, `new_game`, `load 1` | Items, bombs, magic, selected item and open gates all restored |
| V2 | A version 3 save file (from before these items) | Loads; the new fields start empty |
| V3 | `god off`, die | Game Over; **Continue** puts her at the last entrance with 3 hearts |
| V4 | Give a shard in each of dungeon1–8, then walk into (135, 2) | The seal opens |
| V5 | Defeat the Hollow King, take the shard | Victory screen; **Keep Exploring** works |

---

## 6. Automated tests

`cargo test --release` covers most of the checklist on its own:

| Area | Tests |
|---|---|
| Maps | `all_maps_parse_and_have_expected_shape`, `room_edges_line_up`, `warps_land_on_open_ground`, `interiors_have_a_way_out_and_valid_wares`, `dungeons_match_the_original_footprint` |
| Progression | `every_dungeon_is_solvable_with_its_keys`, `everything_is_reachable_and_keys_suffice`, `dungeons_open_in_order_with_their_treasures`. These walk the whole world on paper: each dungeon opens only with the earlier treasures. |
| Gates | `a_bomb_blasts_open_the_cracked_rock_over_ember_crag`, `ember_burns_the_thicket_over_thornmaze`, `the_ring_of_strength_shoves_the_boulder_off_tidewell`, `flippers_let_you_swim_to_cinder_spire`, `an_arrow_wakes_the_eye_stone_and_costs_a_gem`, `the_raft_sails_from_the_dock_to_saltfang_grotto_and_back` |
| Combat | `guardian_parts_shield_the_core_until_broken`, `guardian_shooter_parts_fire_and_trailing_segments_follow`, `the_shield_blocks_stones_and_the_tower_shield_blocks_fireballs`, `the_boomerang_stuns_and_frost_freezes`, `spells_need_magic_and_mend_heals`, `all_nine_bosses_drop_shards_and_win` |
| Shops | `shopping_gambling_the_spring_and_the_seer` |
| Save | `save_roundtrip`, `migrates_version_1_saves_from_the_small_overworld`, `version_2_save_inside_an_old_dungeon_resumes_outside_its_cave`, `rejects_bad_files` |
| Art | `every_required_sprite_exists_and_parses`, `guardians_all_look_different`, `every_boss_map_has_a_rig_with_real_sprites` |
| Control | `parses_commands` (including the debug commands), `look_and_state_are_well_formed` |

### Known issues

- **`guardian_shooter_parts_fire_and_trailing_segments_follow` fails about one run in three** (it fails at the "segments trail behind the head" check). The world's random seed comes from the clock, so the guardian sometimes moves in a way the test doesn't expect. This was already happening before the item update. Rerun to confirm, and fix it by seeding the RNG in that test.
- Dungeons have no shops or secret rooms of their own yet; all huts and secret caves are on the overworld.
- Treasures sit openly in their rooms rather than being hidden.

---

## 7. Regenerating these images

```bash
python3 -m pip install pillow
cargo build --release
python3 tools/doc_screenshots.py      # opens a game window for ~2 min; writes docs/images/shots/
python3 tools/doc_maps.py             # writes docs/images/maps/
```

`doc_screenshots.py` starts its own copy of the game with `RUSTBOUND_DEBUG=1`, on port 47813, with a temporary save folder. It drives the game with `warp`, `give` and `hold`, and captures frames with `screenshot`. Monsters move randomly, so a few frames can differ between runs. The shield-block frame in particular is luck: the script saves 14 tries as `shield_tryNN.png`; copy a good one to `shield_block.png` and delete the rest.
