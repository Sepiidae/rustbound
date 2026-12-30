#!/usr/bin/env python3
"""Render the map files to PNG previews using the game's own tile colours.

    python3 tools/render_maps.py [out_dir]      (needs Pillow: pip install pillow)

Writes overworld.png, home_closeup.png and dungeons.png.
"""
import math
import os
import re
import sys

from PIL import Image, ImageDraw, ImageFont

RW, RH = 16, 11
HERE = os.path.dirname(os.path.abspath(__file__))
MAPS = os.path.join(HERE, "..", "maps")
OUT = sys.argv[1] if len(sys.argv) > 1 else os.path.join(HERE, "..", "previews")


def font(size, bold=False):
    names = ["DejaVuSans-Bold.ttf", "Arial Bold.ttf", "arialbd.ttf"] if bold else ["DejaVuSans.ttf", "Arial.ttf", "arial.ttf"]
    dirs = ["/usr/share/fonts/truetype/dejavu", "/Library/Fonts", "/System/Library/Fonts/Supplemental", "C:/Windows/Fonts"]
    for n in names:
        for d in dirs:
            p = os.path.join(d, n)
            if os.path.exists(p):
                return ImageFont.truetype(p, size)
    try:
        return ImageFont.load_default(size)
    except TypeError:  # Pillow < 10.1
        return ImageFont.load_default()


def load(name):
    text = open(os.path.join(MAPS, name + ".map")).read().splitlines()
    meta, warps, rooms = {}, [], {}
    i = 0
    while i < len(text):
        t = text[i].strip()
        if t.startswith("room "):
            _, x, y = t.split()
            rooms[(int(x), int(y))] = text[i + 1:i + 1 + RH]
            i += RH + 1
            continue
        if t.startswith("warp "):
            p = t.split()
            warps.append((int(p[1]), int(p[2]), p[3], int(p[4]), int(p[5])))
        elif ":" in t and not t.startswith(";"):
            k, v = t.split(":", 1)
            meta[k.strip()] = v.strip()
        i += 1
    rw, rh = [int(v) for v in re.findall(r"\d+", meta["rooms"])]
    grid = [[" "] * (rw * RW) for _ in range(rh * RH)]
    for (cx, cy), rows in rooms.items():
        for y, row in enumerate(rows):
            for x, c in enumerate(row):
                grid[cy * RH + y][cx * RW + x] = c
    return meta, warps, grid, rw, rh, rooms


GRASS, PATH, FLOOR = (88, 164, 70), (212, 186, 124), (48, 54, 72)
MARKERS = set("PwkhgesvX")


def ground_under(grid, x, y, kind):
    for nx, ny in ((x - 1, y), (x + 1, y), (x, y - 1), (x, y + 1)):
        if 0 <= ny < len(grid) and 0 <= nx < len(grid[0]) and grid[ny][nx] in ".,_":
            return grid[ny][nx]
    return "." if kind == "overworld" else "_"


def draw_tile(d, c, x, y, s):
    r = [x, y, x + s - 1, y + s - 1]
    if c in ".f":
        d.rectangle(r, fill=GRASS)
        if c == "f" and s >= 6:
            for i, col in enumerate([(250, 90, 110), (255, 230, 90), (255, 255, 255)]):
                fx, fy = x + s * (0.25 + 0.25 * i), y + s * (0.3 + 0.2 * (i % 2))
                rr = max(1, s // 10)
                d.ellipse([fx - rr, fy - rr, fx + rr, fy + rr], fill=col)
    elif c == ",":
        d.rectangle(r, fill=PATH)
    elif c == "T":
        d.rectangle(r, fill=GRASS)
        d.rectangle([x + s * 0.38, y + s * 0.6, x + s * 0.62, y + s - 1], fill=(110, 70, 40))
        d.ellipse([x + s * 0.03, y, x + s * 0.97, y + s * 0.85], fill=(30, 96, 48))
        d.ellipse([x + s * 0.2, y + s * 0.12, x + s * 0.5, y + s * 0.42], fill=(48, 128, 62))
    elif c in "^D":
        d.rectangle(r, fill=(152, 112, 82))
        d.polygon([(x, y + s), (x + s / 2, y + s * 0.12), (x + s, y + s)], fill=(122, 86, 62))
        if c == "D":
            d.rectangle([x + s * 0.2, y + s * 0.45, x + s * 0.8, y + s - 1], fill=(10, 8, 12))
            d.ellipse([x + s * 0.2, y + s * 0.15, x + s * 0.8, y + s * 0.75], fill=(10, 8, 12))
    elif c == "~":
        d.rectangle(r, fill=(50, 110, 200))
        if s >= 6:
            d.line([x + s * 0.15, y + s * 0.35, x + s * 0.45, y + s * 0.35], fill=(120, 180, 240))
            d.line([x + s * 0.55, y + s * 0.7, x + s * 0.85, y + s * 0.7], fill=(120, 180, 240))
    elif c == "b":
        d.rectangle(r, fill=GRASS)
        d.ellipse([x + s * 0.08, y + s * 0.1, x + s * 0.92, y + s * 0.95], fill=(44, 146, 66), outline=(26, 110, 52))
    elif c == "#":
        d.rectangle(r, fill=(72, 76, 100))
        if s >= 8:
            for fy in (0.34, 0.66):
                d.line([x, y + s * fy, x + s, y + s * fy], fill=(52, 56, 78))
    elif c == "_":
        d.rectangle(r, fill=FLOOR, outline=(58, 64, 86) if s >= 8 else None)
    elif c == "B":
        d.rectangle(r, fill=FLOOR)
        d.rectangle([x + 1, y + 1, x + s - 2, y + s - 2], fill=(84, 90, 116))
        d.rectangle([x + 1, y + 1, x + s - 2, y + max(2, s * 0.15)], fill=(128, 134, 162))
    elif c == "L":
        d.rectangle(r, fill=(132, 86, 40), outline=(84, 52, 24))
        k = s * 0.13
        d.ellipse([x + s / 2 - k, y + s * 0.3, x + s / 2 + k, y + s * 0.3 + 2 * k], fill=(20, 14, 10))
    elif c == "S":
        d.rectangle(r, fill=(24, 26, 36))
        for i in range(4):
            g = 110 - i * 18
            d.rectangle([x + i * s * 0.07, y + s * (0.12 + 0.22 * i), x + s - i * s * 0.07, y + s * (0.12 + 0.22 * i) + s * 0.12],
                        fill=(g, g + 6, g + 30))
    # gates, deep water, docks and huts
    elif c == "%":
        d.rectangle(r, fill=(152, 112, 82))
        d.line([x + s * 0.5, y + s * 0.15, x + s * 0.35, y + s * 0.5, x + s * 0.6, y + s * 0.7, x + s * 0.45, y + s * 0.9],
               fill=(30, 22, 18), width=max(1, s // 12))
    elif c == "Y":
        d.rectangle(r, fill=GRASS)
        d.ellipse([x + s * 0.08, y + s * 0.12, x + s * 0.92, y + s * 0.95], fill=(150, 108, 54), outline=(84, 54, 28))
    elif c == "O":
        d.rectangle(r, fill=GRASS)
        d.ellipse([x + s * 0.05, y + s * 0.08, x + s * 0.95, y + s * 0.98], fill=(126, 122, 134), outline=(70, 66, 74))
    elif c == "!":
        d.rectangle(r, fill=(152, 112, 82))
        d.ellipse([x + s * 0.22, y + s * 0.22, x + s * 0.78, y + s * 0.78], fill=(240, 236, 220))
        d.ellipse([x + s * 0.38, y + s * 0.38, x + s * 0.62, y + s * 0.62], fill=(200, 40, 52))
    elif c == "W":
        d.rectangle(r, fill=(24, 52, 130))
    elif c == "=":
        d.rectangle(r, fill=(50, 110, 200))
        d.rectangle([x + s * 0.06, y, x + s * 0.94, y + s - 1], fill=(150, 100, 56))
    elif c == "+":
        d.rectangle(r, fill=GRASS)
        d.rectangle([x + s * 0.12, y + s * 0.45, x + s * 0.88, y + s - 1], fill=(214, 180, 120))
        d.polygon([(x, y + s * 0.5), (x + s / 2, y), (x + s, y + s * 0.5)], fill=(170, 52, 46))
        d.rectangle([x + s * 0.38, y + s * 0.62, x + s * 0.62, y + s - 1], fill=(52, 30, 20))
    else:
        d.rectangle(r, fill=(0, 0, 0))


def heart(d, cx, cy, s, col):
    r = s * 0.22
    d.ellipse([cx - 2 * r, cy - r * 1.6, cx, cy + r * 0.4], fill=col)
    d.ellipse([cx, cy - r * 1.6, cx + 2 * r, cy + r * 0.4], fill=col)
    d.polygon([(cx - 2 * r, cy - r * 0.3), (cx + 2 * r, cy - r * 0.3), (cx, cy + r * 2)], fill=col)


def draw_marker(d, c, x, y, s):
    cx, cy = x + s / 2, y + s / 2
    if c == "e":
        d.ellipse([cx - s * 0.35, cy - s * 0.25, cx + s * 0.35, cy + s * 0.4], fill=(226, 88, 140), outline=(120, 30, 70))
    elif c == "s":
        d.ellipse([cx - s * 0.38, cy - s * 0.38, cx + s * 0.38, cy + s * 0.38], fill=(232, 120, 48), outline=(120, 50, 10))
    elif c == "v":
        col = (150, 80, 200)
        d.polygon([(cx, cy), (cx - s * 0.5, cy - s * 0.2), (cx - s * 0.25, cy + s * 0.2)], fill=col)
        d.polygon([(cx, cy), (cx + s * 0.5, cy - s * 0.2), (cx + s * 0.25, cy + s * 0.2)], fill=col)
        d.ellipse([cx - s * 0.18, cy - s * 0.18, cx + s * 0.18, cy + s * 0.18], fill=col)
    elif c == "X":
        R = s * 1.3
        d.polygon([(cx - R * 0.7, cy - R * 0.4), (cx - R * 1.1, cy - R * 1.3), (cx - R * 0.3, cy - R * 0.7)], fill=(236, 226, 200))
        d.polygon([(cx + R * 0.7, cy - R * 0.4), (cx + R * 1.1, cy - R * 1.3), (cx + R * 0.3, cy - R * 0.7)], fill=(236, 226, 200))
        d.ellipse([cx - R, cy - R, cx + R, cy + R], fill=(160, 36, 40), outline=(90, 10, 10))
        d.ellipse([cx - R * 0.45, cy - R * 0.35, cx - R * 0.15, cy - R * 0.05], fill=(255, 230, 60))
        d.ellipse([cx + R * 0.15, cy - R * 0.35, cx + R * 0.45, cy - R * 0.05], fill=(255, 230, 60))
    elif c == "k":
        col = (255, 214, 80)
        d.ellipse([cx - s * 0.2, cy - s * 0.42, cx + s * 0.2, cy - s * 0.02], outline=col, width=max(1, int(s * 0.1)))
        d.rectangle([cx - s * 0.06, cy - s * 0.05, cx + s * 0.06, cy + s * 0.42], fill=col)
        d.rectangle([cx, cy + s * 0.2, cx + s * 0.22, cy + s * 0.3], fill=col)
    elif c == "h":
        d.ellipse([cx - s * 0.55, cy - s * 0.55, cx + s * 0.55, cy + s * 0.55], fill=(255, 150, 170))
        heart(d, cx, cy, s * 1.3, (232, 40, 70))
    elif c == "g":
        col = (70, 220, 140)
        d.polygon([(cx, cy - s * 0.45), (cx + s * 0.3, cy), (cx, cy + s * 0.45), (cx - s * 0.3, cy)], fill=col, outline=(20, 110, 60))
    elif c == "w":
        d.ellipse([cx - s * 0.5, cy - s * 0.5, cx + s * 0.5, cy + s * 0.5], fill=(255, 255, 200))
        d.rectangle([cx - s * 0.06, cy - s * 0.45, cx + s * 0.06, cy + s * 0.15], fill=(200, 210, 230))
        d.rectangle([cx - s * 0.2, cy + s * 0.15, cx + s * 0.2, cy + s * 0.25], fill=(214, 170, 60))
    elif c == "P":
        d.ellipse([cx - s * 0.3, cy - s * 0.1, cx + s * 0.3, cy + s * 0.45], fill=(52, 92, 196))
        d.ellipse([cx - s * 0.25, cy - s * 0.5, cx + s * 0.25, cy], fill=(214, 104, 40))
        d.ellipse([cx - s * 0.18, cy - s * 0.38, cx + s * 0.18, cy], fill=(244, 204, 160))


def render(grid, kind, s, skip_room=None):
    h, w = len(grid), len(grid[0])
    img = Image.new("RGB", (w * s, h * s), (0, 0, 0))
    d = ImageDraw.Draw(img)
    marks = []
    for y in range(h):
        for x in range(w):
            if skip_room and skip_room(x // RW, y // RH):
                continue
            c = grid[y][x]
            if c in MARKERS:
                marks.append((c, x, y))
                c = ground_under(grid, x, y, kind)
            draw_tile(d, c, x * s, y * s, s)
    for c, x, y in sorted(marks, key=lambda m: m[0] == "X"):
        draw_marker(d, c, x * s, y * s, s)
    return img, d


def room_lines(d, rw, rh, s, col=(0, 0, 0)):
    for rx in range(1, rw):
        d.line([rx * RW * s, 0, rx * RW * s, rh * RH * s], fill=col, width=1)
    for ry in range(1, rh):
        d.line([0, ry * RH * s, rw * RW * s, ry * RH * s], fill=col, width=1)


def label(d, xy, text, f, fill=(255, 255, 255), anchor="mm"):
    d.text(xy, text, font=f, fill=fill, anchor=anchor, stroke_width=max(2, f.size // 7), stroke_fill=(0, 0, 0))


def main():
    os.makedirs(OUT, exist_ok=True)

    # ---------------- overworld
    meta, warps, grid, rw, rh, _ = load("overworld")
    s = 6
    img, d = render(grid, "overworld", s)
    room_lines(d, rw, rh, s, (20, 40, 20))
    regions = re.findall(r"^region (\d+) (\d+) (\d+) (\d+) (.+)$", open(os.path.join(MAPS, "overworld.map")).read(), re.M)
    fl, fs = font(30, True), font(22, True)
    placed = {
        "Whispering Wood": (2, 1.2), "Ashen Peaks": (8.5, 1.0), "Glasswater Shore": (14.5, 1.2),
        "Sunscar Dunes": (11.5, 7.6), "Greenreach Meadow": (7.5, 4.6), "Greenreach Plains": (5.0, 3.0),
    }
    for (_, _, _, _, nm) in regions:
        if nm in placed:
            px, py = placed[nm]
            label(d, (px * RW * s, py * RH * s), nm, fl, (255, 244, 200))
    for (x, y, target, _, _) in warps:
        cx, cy = x * s + s / 2, y * s + s / 2
        if target.startswith("dungeon"):
            lv, fill = target.replace("dungeon", ""), (255, 214, 102)
        else:
            # huts and secret caves
            tags = {"shop": "$", "seer": "?", "den": "G", "bazaar": "B", "shrine": "H", "smithy": "M", "hermit": "F", "spring": "W"}
            lv, fill = tags.get(target.split("_")[0], "*"), (140, 220, 255)
        d.ellipse([cx - 17, cy - 17, cx + 17, cy + 17], fill=fill, outline=(0, 0, 0), width=3)
        d.text((cx, cy), lv, font=fs, fill=(0, 0, 0), anchor="mm")
    start = [(x, y) for y, r in enumerate(grid) for x, c in enumerate(r) if c == "P"][0]
    label(d, (start[0] * s + s / 2, start[1] * s - 26), "START", fs, (140, 200, 255))
    pad = 70
    canvas = Image.new("RGB", (img.width, img.height + pad), (14, 14, 22))
    canvas.paste(img, (0, pad))
    cd = ImageDraw.Draw(canvas)
    cd.text((16, 18), "Greenreach overworld  -  16 x 8 screens (128), 256 x 88 tiles", font=font(28, True), fill=(255, 214, 102))
    cd.text((img.width - 16, 24), "gold 1-9 = dungeons   blue: $ shop  ? seer  G gambling  B bazaar  H heart shrine  M smithy  F frost hermit  W spring", font=font(20), fill=(200, 200, 210), anchor="ra")
    canvas.save(os.path.join(OUT, "overworld.png"))

    # ---------------- close-up of the home meadow (3x3 screens at game scale)
    s2 = 16
    sub = [row[6 * RW:9 * RW] for row in grid[5 * RH:8 * RH]]
    img2, d2 = render(sub, "overworld", s2)
    room_lines(d2, 3, 3, s2, (0, 0, 0))
    img2.save(os.path.join(OUT, "home_closeup.png"))

    # ---------------- dungeons contact sheet
    tiles = []
    for lv in range(1, 10):
        meta, warps, grid, rw, rh, rooms = load(f"dungeon{lv}")
        used = {k for k, rows in rooms.items() if any(ch != "#" for row in rows for ch in row)}
        s3 = 4
        img3, d3 = render(grid, "dungeon", s3, skip_room=lambda rx, ry: (rx, ry) not in used)
        tiles.append((lv, meta, len(used), rw, rh, img3))
    cell_w, cell_h, head = 8 * RW * 4 + 40, 8 * RH * 4 + 80, 64
    sheet = Image.new("RGB", (3 * cell_w, 3 * cell_h + head), (10, 10, 16))
    sd = ImageDraw.Draw(sheet)
    sd.text((20, 18), "Nine dungeons  -  each fits an 8 x 8 dungeon map", font=font(28, True), fill=(255, 214, 102))
    total16 = sum(t[2] for t in tiles[:6])
    total79 = sum(t[2] for t in tiles[6:])
    sd.text((sheet.width - 20, 24), f"levels 1-6: {total16}/128 rooms   levels 7-9: {total79}/128 rooms",
            font=font(20), fill=(200, 200, 210), anchor="ra")
    ft, fsub = font(22, True), font(17)
    for i, (lv, meta, n, rw, rh, im) in enumerate(tiles):
        ox, oy = (i % 3) * cell_w, (i // 3) * cell_h + head
        sd.rectangle([ox + 8, oy + 8, ox + cell_w - 8, oy + cell_h - 8], outline=(60, 60, 84), width=2)
        sd.text((ox + 20, oy + 18), f"Level {lv}: {meta['name']}", font=ft, fill=(255, 255, 255))
        seal = "  -  sealed" if "seal" in meta else ""
        sd.text((ox + 20, oy + 46), f"{n} rooms  -  boss: {meta['boss']} ({meta['boss_hp']} hits){seal}", font=fsub, fill=(190, 190, 205))
        px = ox + (cell_w - im.width) // 2
        py = oy + 76 + (cell_h - 84 - im.height) // 2
        sheet.paste(im, (px, py))
    sheet.save(os.path.join(OUT, "dungeons.png"))

    # one dungeon at game scale, to show room detail
    meta, warps, grid, rw, rh, rooms = load("dungeon1")
    used = {k for k, rows in rooms.items() if any(ch != "#" for row in rows for ch in row)}
    img4, d4 = render(grid, "dungeon", 10, skip_room=lambda rx, ry: (rx, ry) not in used)
    img4.save(os.path.join(OUT, "dungeon1_closeup.png"))
    print("wrote previews to", os.path.abspath(OUT))


if __name__ == "__main__":
    main()
