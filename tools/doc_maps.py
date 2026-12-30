#!/usr/bin/env python3
"""Draw the annotated maps used by docs/ (needs Pillow: pip install pillow).

    python3 tools/doc_maps.py [out_dir]          default out_dir: docs/images/maps

Writes:
  overworld.png, dungeons.png, home_closeup.png   the plain previews (tools/render_maps.py)
  overworld_tester.png      every cave, hut, gate, heart container and the sword, with tile coordinates
  dungeon1.png .. dungeon9.png   one dungeon each, with the entrance, keys, locked doors,
                            treasure, heart container and boss marked
  hud_labeled.png           the HUD, labelled (needs docs/images/shots/hud_full.png first)
"""
import math
import os
import re
import sys

from PIL import Image, ImageDraw

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.join(HERE, "..")
sys.path.insert(0, HERE)
import render_maps as rm  # noqa: E402

OUT = os.path.abspath(sys.argv[1] if len(sys.argv) > 1 else os.path.join(ROOT, "docs", "images", "maps"))
RW, RH = rm.RW, rm.RH
GOLD, CYAN, RED, PINK, GREEN, WHITE = (255, 214, 102), (120, 220, 255), (255, 80, 80), (255, 140, 170), (110, 240, 150), (255, 255, 255)

TREASURE_NAMES = {
    "bomb_satchel": "Bomb Satchel", "ember_wand": "Ember Wand", "strength_ring": "Ring of Strength",
    "flippers": "Flippers", "bow": "Bow", "raft": "Raft", "boomerang": "Boomerang", "tower_shield": "Tower Shield",
}
GATES = {"%": "cracked rock (bomb)", "Y": "thicket (Ember)", "O": "boulder (Ring)", "!": "eye-stone (arrow)",
         "W": "deep water (raft)", "=": "dock"}


def items_of(name):
    text = open(os.path.join(rm.MAPS, name + ".map")).read()
    return [(int(x), int(y), k) for x, y, k in re.findall(r"^item (\d+) (\d+) (\w+)", text, re.M)]


def find(grid, ch):
    return [(x, y) for y, r in enumerate(grid) for x, c in enumerate(r) if c == ch]


def ring(d, x, y, s, col, r=0.9, w=3):
    cx, cy = x * s + s / 2, y * s + s / 2
    d.ellipse([cx - s * r, cy - s * r, cx + s * r, cy + s * r], outline=col, width=w)


def tag(d, x, y, s, text, col, f, dx=0, dy=-1.4, anchor="mm"):
    rm.label(d, (x * s + s / 2 + dx * s, y * s + s / 2 + dy * s), text, f, col, anchor)


# where to put crowded overworld labels: target -> (dx, dy, anchor), in tiles
PLACE = {
    "dungeon5": (-1.5, 2.6, "rm"), "shrine_peaks": (0, 5.0, "mm"), "dungeon9": (1.5, 2.6, "lm"),
    "dungeon7": (-0.5, 2.6, "lm"), "dungeon6": (-1.5, 2.6, "rm"), "spring_dunes": (1.5, -2.2, "lm"),
    "dungeon8": (0.5, 2.6, "rm"), "dungeon4": (0, 2.6, "rm"),
}


def overworld_tester():
    meta, warps, grid, rw, rh, _ = rm.load("overworld")
    s = 8
    img, d = rm.render(grid, "overworld", s)
    rm.room_lines(d, rw, rh, s, (20, 40, 20))
    f, fb = rm.font(15, True), rm.font(17, True)
    # room coordinates along the edges
    for rx in range(rw):
        rm.label(d, (rx * RW * s + 10, 10), str(rx), rm.font(13, True), (200, 200, 200), "lt")
    for ry in range(1, rh):
        rm.label(d, (6, ry * RH * s + 6), str(ry), rm.font(13, True), (200, 200, 200), "lt")
    gate_at = {(x, y): c for c in "%YO!" for (x, y) in find(grid, c)}
    names = {"shop": "Store", "seer": "Seer", "den": "Gamble den", "bazaar": "Bazaar", "shrine": "Heart shrine",
             "smithy": "Smithy", "hermit": "Frost hermit", "spring": "Spring"}
    for (x, y, target, _, _) in warps:
        if target.startswith("dungeon"):
            col, text = GOLD, f"D{target[7:]}"
        else:
            col, text = CYAN, names.get(target.split("_")[0], target)
        g = gate_at.get((x, y))
        sub = f"  [{GATES[g]}]" if g else {"dungeon5": "  [moat (flippers)]", "dungeon8": "  [deep water (raft)]"}.get(target, "")
        ring(d, x, y, s, col, 1.3)
        dx, dy, anchor = PLACE.get(target, (0, 2.4, "mm"))
        tag(d, x, y, s, f"{text} ({x},{y}){sub}", col, f, dx, dy, anchor)
    for x, y in find(grid, "h"):
        ring(d, x, y, s, PINK, 1.2)
        tag(d, x, y, s, f"Heart ({x},{y})", PINK, f, dy=-2.0)
    for x, y in find(grid, "w"):
        ring(d, x, y, s, WHITE, 1.2)
        tag(d, x, y, s, f"Dawnblade ({x},{y})", WHITE, fb, dy=-2.0)
    for x, y in find(grid, "P"):
        tag(d, x, y, s, f"START ({x},{y})", WHITE, fb, dy=2.2)
    pad = 56
    canvas = Image.new("RGB", (img.width, img.height + pad), (14, 14, 22))
    canvas.paste(img, (0, pad))
    cd = ImageDraw.Draw(canvas)
    cd.text((16, 14), "Overworld for testers  -  tile coordinates (x,y); screen numbers along the edges (16 x 11 tiles each)",
            font=rm.font(24, True), fill=GOLD)
    canvas.save(os.path.join(OUT, "overworld_tester.png"))


def dungeon(level):
    name = f"dungeon{level}"
    meta, warps, grid, rw, rh, rooms = rm.load(name)
    used = {k for k, rows in rooms.items() if any(ch != "#" for row in rows for ch in row)}
    s = 12
    img, d = rm.render(grid, "dungeon", s, skip_room=lambda rx, ry: (rx, ry) not in used)
    for (rx, ry) in used:
        d.rectangle([rx * RW * s, ry * RH * s, (rx + 1) * RW * s - 1, (ry + 1) * RH * s - 1], outline=(10, 10, 16), width=2)
    f, fb = rm.font(16, True), rm.font(18, True)
    entr = find(grid, "S")
    if entr:
        x, y = entr[0]
        ring(d, x + 0.5, y, s, WHITE, 1.4)
        tag(d, x + 0.5, y, s, "ENTRANCE", WHITE, fb, dy=-1.8)
    for i, (x, y) in enumerate(find(grid, "k"), 1):
        ring(d, x, y, s, GOLD, 1.0)
        tag(d, x, y, s, f"K{i}", GOLD, fb)
    # locked doors: one label per door (doors are 2x2 or 2x3 blocks of L)
    seen = set()
    n = 0
    for (x, y) in find(grid, "L"):
        if (x, y) in seen:
            continue
        block = {(x + dx, y + dy) for dx in range(3) for dy in range(3) if (x + dx, y + dy) in set(find(grid, "L"))}
        seen |= block
        n += 1
        xs, ys = [b[0] for b in block], [b[1] for b in block]
        d.rectangle([min(xs) * s - 3, min(ys) * s - 3, (max(xs) + 1) * s + 2, (max(ys) + 1) * s + 2], outline=RED, width=3)
        rm.label(d, ((max(xs) + 1) * s + 18, min(ys) * s + 4), f"L{n}", f, RED)
    for x, y in find(grid, "h"):
        ring(d, x, y, s, PINK, 1.1)
        tag(d, x, y, s, "Heart", PINK, f)
    for x, y in find(grid, "g"):
        tag(d, x, y, s, "gems", GREEN, rm.font(13, True), dy=-1.2)
    for x, y, k in items_of(name):
        cx, cy = x * s + s / 2, y * s + s / 2
        pts = []
        for i in range(10):
            r = s * (1.3 if i % 2 == 0 else 0.55)
            a = -math.pi / 2 + i * math.pi / 5
            pts.append((cx + r * math.cos(a), cy + r * math.sin(a)))
        d.polygon(pts, fill=GOLD, outline=(0, 0, 0))
        tag(d, x, y, s, TREASURE_NAMES.get(k, k), GOLD, fb, dy=-2.0)
    for x, y in find(grid, "X"):
        tag(d, x, y, s, f"BOSS: {meta['boss']}", RED, fb, dy=2.6)
    pad = 74
    canvas = Image.new("RGB", (max(img.width, 640), img.height + pad), (14, 14, 22))
    canvas.paste(img, (0, pad))
    cd = ImageDraw.Draw(canvas)
    seal = f"  -  sealed until you hold {meta['seal']} shards" if "seal" in meta else ""
    cd.text((12, 10), f"Level {level}: {meta['name']}  -  boss {meta['boss']} ({meta['boss_hp']} hits){seal}",
            font=rm.font(22, True), fill=GOLD)
    cd.text((12, 42), "star = treasure   K = small key   L = locked door (red box)   Heart = heart container",
            font=rm.font(15), fill=(200, 200, 210))
    canvas.save(os.path.join(OUT, f"{name}.png"))


def hud():
    src = os.path.join(ROOT, "docs", "images", "shots", "hud_full.png")
    if not os.path.exists(src):
        print("skipping hud_labeled.png (run tools/doc_screenshots.py first)")
        return
    im = Image.open(src).convert("RGB").crop((0, 0, 768, 150)).resize((1152, 225), Image.NEAREST)
    canvas = Image.new("RGB", (1152, 225 + 150), (14, 14, 22))
    canvas.paste(im, (0, 0))
    d = ImageDraw.Draw(canvas)
    f = rm.font(17, True)
    k = 1.5  # shot pixels -> canvas pixels
    notes = [
        (20, 45, "Life: each heart is two hits"), (20, 105, "Magic: spent by spells, refills slowly"),
        (20, 124, "Place name"), (262, 30, "Gems (money; arrows cost one)"), (262, 75, "Small keys"),
        (262, 112, "Bombs"), (352, 20, "Sword: J / Space"), (412, 20, "Selected item: K / C"),
        (352, 132, "Gear worn: shield, flippers, raft, ring"), (480, 28, "Sunstone Shards"), (594, 22, "Map: you are the bright square"),
    ]
    for i, (x, y, text) in enumerate(notes, 1):
        px, py = x * k, y * k
        d.ellipse([px - 13, py - 13, px + 13, py + 13], fill=GOLD, outline=(0, 0, 0), width=2)
        d.text((px, py), str(i), font=rm.font(16, True), fill=(0, 0, 0), anchor="mm")
        lx = 20 + ((i - 1) % 3) * 380
        ly = 238 + ((i - 1) // 3) * 34
        d.ellipse([lx, ly, lx + 22, ly + 22], fill=GOLD)
        d.text((lx + 11, ly + 11), str(i), font=rm.font(14, True), fill=(0, 0, 0), anchor="mm")
        d.text((lx + 30, ly + 2), text, font=f, fill=WHITE)
    canvas.save(os.path.join(OUT, "hud_labeled.png"))


def main():
    os.makedirs(OUT, exist_ok=True)
    rm.OUT = OUT
    rm.main()
    os.remove(os.path.join(OUT, "dungeon1_closeup.png"))
    overworld_tester()
    for lv in range(1, 10):
        dungeon(lv)
    hud()
    print("wrote", OUT)


if __name__ == "__main__":
    main()
