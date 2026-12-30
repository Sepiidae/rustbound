# Rustbound character art prompts

Use these prompts in an image generator (Midjourney, DALL·E, Firefly, Stable Diffusion and similar) to make concept art for each character. Every character has two prompts:

- **Concept**: a detailed painted or photoreal reference that pins down the design.
- **Sprite reference**: the same character as a clean NES-style sprite, to guide the pixel art.

Each design follows the character's history in the *Rustbound instruction manual*. The colours match `art/palette.txt` so the sprites keep the same look.

## Turning the art into game sprites

1. Generate the concept image, then the sprite reference.
2. Redraw it as pixel art in a sprite editor such as Aseprite, Pixelorama or LibreSprite. Start from the built-in sprite: `python3 tools/render_sprites.py --export sprites` writes every current sprite as a PNG into a `sprites/` folder.
3. Keep the file names (for example `wren_down_0.png`, `boss_dungeon4.png`) and save the PNGs in `sprites/` next to the game. The game uses them in place of the built-in art the next time it starts. You can also attach them in a chat and ask Claude to convert them into `art/*.sprites` text.
4. Sizes: Wren and the creatures are 16×16, the guardians 32×32. Larger images also work (for example 64×64 for a 16×16 sprite): they are drawn at the same size on screen, with more detail.

**Style anchors (add to every prompt):** Original character design for an indie game. No resemblance to any existing franchise character. Consistent warm fantasy lighting.

**Sprite-reference suffix (add to every sprite prompt):** NES-era 8-bit pixel art sprite, 16x16 (or 32x32 for bosses), 3 colours plus a dark outline, front-facing top-down RPG view, flat transparent background, crisp pixels, no anti-aliasing.

---

## Wren, the hero

**Concept:** Full-body character portrait of Wren, a 17-year-old ferry-keeper's daughter from a pastoral fantasy valley. Bright copper-orange hair cut short and windswept, freckled warm skin, determined grey-green eyes. She wears her late father's too-big royal-blue travelling cloak with a hood thrown back, a gold-buckled leather belt, a simple tunic and worn brown boots. Her hands are rope-calloused. She holds the Dawnblade, a slim silver longsword with a plain gold crossguard, a little awkwardly, as someone untrained. Behind her are a meadow at dusk, a rope ferry on a lake, and the dark silhouette of mountains. Painterly realism, soft rim light.

**Sprite reference:** Wren as a 16x16 top-down sprite, facing down: orange hair, blue cloak, gold belt, brown boots, small sword.

## Blob

**Concept:** A small gelatinous creature formed when light soaks into still lake water and fades. Translucent bubble-gum pink jelly with a paler pink highlight on top. Two tiny black dot eyes, no mouth. It slumps like a drop of syrup on wet meadow grass, with faint glints of trapped light inside it. Macro nature photography style, shallow depth of field, slightly cute and slightly unsettling.

**Sprite reference:** 16x16 pink slime blob with two black dot eyes and a lighter top-left highlight, plus a second squashed frame.

## Spitter

**Concept:** A burrowing hill creature the size of a badger. Round body of orange, gravel-textured hide, a short tube-like snout with a dark throat opening, and small wide-open white eyes, looking sleep-deprived and irritated. A throat pouch bulges with stones. It crouches at the mouth of a burrow in a rocky hillside under harsh midday light. Natural-history illustration crossed with photoreal fantasy.

**Sprite reference:** 16x16 round orange creature with a dark snout tube; separate front, back and side views.

## Bat

**Concept:** A cave bat confused by perpetual darkness. Violet fur and membranous wings with lighter lilac edges, glowing pale yellow eyes, small fangs, mid-swoop in an erratic zigzag over dark water. Motion blur on the wing tips, moody cavern lighting. Wildlife photography style.

**Sprite reference:** 16x16 purple bat with yellow eyes, wings-up and wings-down frames.

---

## The nine guardians

### Level 1: Gorehorn, Mossy Hollow

**Concept:** An ancient stag from the old meadow herds, the largest ever seen, half turned to stone. Its body is shaggy chestnut-brown fur over cracking granite, with a pale tan muzzle. Two enormous ivory antlers have fused into great branching horns. Its eyes glow amber, and its heart is a dull stone visible through a crack in its chest. It paces a mossy cave chamber lit by shafts of gold light. Dark fantasy creature concept, photoreal.

**Sprite reference:** 32x32 front-facing stag head and shoulders, brown fur, tan muzzle, huge ivory antlers, glowing yellow eyes.

### Level 2: Cinderhorn, Ember Crag

**Concept:** A beast of cooled basalt lava woken inside a dead volcano. A charcoal-grey stone body crisscrossed with glowing orange magma cracks, two backswept obsidian horns with ember-lit tips, and eyes like burning coals. Its jaw glows from inside. It stands in a cavern of black rock and drifting sparks. Volcanic fantasy, photoreal.

**Sprite reference:** 32x32 dark grey rock creature with glowing orange cracks, ember eyes and two dark horns.

### Level 3: Bramblejaw, Thornmaze

**Concept:** The oldest root of an overgrown royal hedge maze, grown into a spherical maw of living green hedge. It is ringed with long dark thorns, and opens into a huge mouth of pale wooden fangs. Two small red berry-like eyes glow above the jaw, and sunlight filters through hedge walls behind it. Botanical horror fantasy, photoreal.

**Sprite reference:** 32x32 round green thorny plant monster with a big toothed mouth and small red eyes.

### Level 4: Mirefang, Tidewell

**Concept:** A teal deep-sea creature that crawled up a seaside well shaft with the tide. Smooth wet teal skin with a pale aqua belly, a tall dorsal fin, side fins, enormous round white eyes with black pupils, and a wide grin full of ivory fangs. Water drips from it in a stone well chamber at low tide. Deep-sea creature photography style.

**Sprite reference:** 32x32 front-facing teal fish monster with big white eyes, fins and fangs.

### Level 5: Ashwing, Cinder Spire

**Concept:** A beacon fire that took the shape of a bird of prey. Crimson body with a glowing peach breast, wide orange wings whose feather tips turn into flame, a golden beak, white-hot eyes and a flickering crest. It circles a ruined stone watchtower at night, trailing embers. Mythic creature art, photoreal fire.

**Sprite reference:** 32x32 red firebird with wings spread wide, orange wings with flame tips and a gold beak.

### Level 6: Dunewyrm, Sandglass Vault

**Concept:** A giant segmented sand worm, the colour of desert sand with darker ridges between segments, rising out of a sea of pouring sand in a buried treasury. Its head is one round lamprey-like maw ringed with ivory teeth, glowing ember-orange deep inside. A shattered giant hourglass lies in the background. Epic desert fantasy, photoreal.

**Sprite reference:** 32x32 sandy segmented worm curling up into a round toothed mouth with an orange glow inside.

### Level 7: Rotheart, Gloomroot

**Concept:** The first tree of the forest, rotted from within and given a body. A massive brown trunk with gnarled roots and bare twisted branches, two hollow eye sockets glowing faint lilac, and patches of moss. In the hollow of its chest pulses a sickly violet heart-crystal. It stands in a dim, misty old-growth forest. Dark fairytale, photoreal.

**Sprite reference:** 32x32 haunted tree stump with bare branches, hollow eyes and a glowing purple heart.

### Level 8: Brineclaw, Saltfang Grotto

**Concept:** A huge red sea crab once kept chained by smugglers. Barnacled crimson shell with a lighter orange underplate, two massive pincers, black eyes on stalks, and a snapped iron chain still hanging from one claw. It rears up in a sea cave full of wrecked smuggler crates and lantern light. Marine fantasy, photoreal.

**Sprite reference:** 32x32 front-facing red crab with big claws, stalk eyes and a broken chain.

### Level 9: the Hollow King, Hollow Throne

**Concept:** Corvan Vey, the last Warden, hollowed out by the light of the Sunstone. A tall figure in a royal purple hooded cloak over dark steel shoulder plates and gauntlets. Under the hood there is no face, only darkness with two small white points of light for eyes. He wears a tarnished gold crown set with a single red stone. The ninth Sunstone Shard glows gold on his chest. He sits on a ruined throne under a cracked dome. Grim regal dark fantasy, photoreal.

**Sprite reference:** 32x32 hooded purple-cloaked king with a gold crown, a dark faceless hood with two white eyes, and a glowing gold shard on his chest.

---

## Items

- **Dawnblade:** a slim silver longsword with a plain gold crossguard and leather grip, standing upright in meadow grass at dawn, faintly glowing. Sprite: 16x16 upright sword.
- **Sunstone Shard:** a faceted golden crystal fragment glowing from within, warm light spilling across a stone floor. Sprite: 9x12 gold diamond.
- **Small key:** an old brass key stamped with a sun emblem. Sprite: 8x14 gold key.
