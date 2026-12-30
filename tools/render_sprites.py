#!/usr/bin/env python3
"""Preview and export Rustbound's pixel-art sprites (art/*.sprites + art/palette.txt).

    python3 tools/render_sprites.py                 # previews/sprites.png + previews/sprites.gif
    python3 tools/render_sprites.py --export DIR    # one PNG per sprite, for editing in Aseprite etc.

PNGs exported this way can be edited and dropped into a `sprites/` folder next to the
game (or set RUSTBOUND_SPRITES): the game uses them in place of the built-in art.
Needs Pillow (pip install pillow).
"""
import glob
import os
import sys

from PIL import Image, ImageDraw, ImageFont

HERE = os.path.dirname(os.path.abspath(__file__))
ART = os.path.join(HERE, "..", "art")


def load_palette():
    pal = {".": (0, 0, 0, 0)}
    for ln in open(os.path.join(ART, "palette.txt")):
        p = ln.split()
        if len(p) == 4 and not ln.startswith(";"):
            pal[p[0]] = (int(p[1]), int(p[2]), int(p[3]), 255)
    return pal


def load_sprites():
    sprites, order = {}, []
    for path in sorted(glob.glob(os.path.join(ART, "*.sprites"))):
        cur, rows = None, []
        for ln in open(path):
            ln = ln.rstrip("\n")
            if ln.startswith("sprite "):
                cur, rows = ln.split()[1], []
            elif ln == "end" and cur:
                sprites[cur] = rows
                order.append(cur)
                cur = None
            elif cur is not None and ln and not ln.startswith(";"):
                rows.append(ln)
    return sprites, order


PAL = load_palette()
SPR, ORDER = load_sprites()


def image(name, scale=1, flip=False, white=False):
    rows = SPR[name]
    h, w = len(rows), len(rows[0])
    im = Image.new("RGBA", (w, h))
    for y, r in enumerate(rows):
        for x, ch in enumerate(r):
            col = PAL[ch]
            if white and col[3]:
                col = (255, 255, 255, 255)
            im.putpixel((w - 1 - x if flip else x, y), col)
    return im.resize((w * scale, h * scale), Image.NEAREST)


def font(size, bold=False):
    for d in ["/usr/share/fonts/truetype/dejavu", "/Library/Fonts", "C:/Windows/Fonts"]:
        p = os.path.join(d, "DejaVuSans-Bold.ttf" if bold else "DejaVuSans.ttf")
        if os.path.exists(p):
            return ImageFont.truetype(p, size)
    return ImageFont.load_default()


FLOOR = (48, 54, 72, 255)
GRASS = (88, 164, 70, 255)
BG = (14, 14, 22, 255)


def sheet(path):
    S = 6
    sections = [
        ("Wren, the hero", [("wren_down_0", "down"), ("wren_down_1", "down, step"), ("wren_up_0", "up"),
                            ("wren_up_1", "up, step"), ("wren_left_0", "left"), ("wren_left_1", "left, step"),
                            ("wren_left_0:flip", "right"), ("sword", "Dawnblade")], FLOOR),
        ("Creatures", [("blob_0", "blob"), ("blob_1", "blob, squish"), ("blob_0:white", "blob, hit"),
                       ("spitter_down", "spitter down"), ("spitter_up", "spitter up"),
                       ("spitter_left", "spitter left"), ("bat_0", "bat, wings up"), ("bat_1", "bat, wings down")], FLOOR),
        ("Projectiles and items", [("rock", "rock"), ("fireball", "fireball"), ("key", "small key"), ("heart", "heart"),
                                   ("heart_container", "heart container"), ("gem", "gem"), ("shard", "Sunstone Shard")], GRASS),
    ]
    guardians = [n for n in ORDER if n.startswith("boss_")]
    parts_of = {r["core"]: sorted({p["sprite"] for p in r["parts"]}) for r in load_rigs()}
    names = ["Gorehorn", "Cinderhorn", "Bramblejaw", "Mirefang", "Ashwing", "Dunewyrm", "Rotheart", "Brineclaw", "the Hollow King"]
    cell, gcell, pad, lab, head = 16 * S, 32 * S, 24, 34, 50
    cols = 8
    width = pad + cols * (cell + pad)
    gcols = 3
    height = 80 + len(sections) * (head + cell + lab + 20) + head + 3 * (gcell + lab + 20) + pad
    im = Image.new("RGBA", (width, height), BG)
    d = ImageDraw.Draw(im)
    d.text((pad, 20), "Rustbound - pixel-art sprites", font=font(34, True), fill=(255, 214, 102))
    d.text((width - pad, 30), f"shown at {S}x; one game pixel = {S} image pixels", font=font(16), fill=(190, 190, 205), anchor="ra")
    y = 80
    fl, ft = font(15), font(22, True)
    for title, items, bg in sections:
        d.text((pad, y + 10), title, font=ft, fill=(255, 255, 255))
        y += head
        for i, (spec, label) in enumerate(items):
            name, _, mod = spec.partition(":")
            x = pad + i * (cell + pad)
            d.rectangle([x, y, x + cell - 1, y + cell - 1], fill=bg)
            sp = image(name, S, flip=mod == "flip", white=mod == "white")
            im.alpha_composite(sp, (x + (cell - sp.width) // 2, y + (cell - sp.height) // 2))
            d.text((x + cell / 2, y + cell + 8), label, font=fl, fill=(200, 200, 215), anchor="ma")
        y += cell + lab + 20
    d.text((pad, y + 10), "The nine guardians (32 x 32)", font=ft, fill=(255, 255, 255))
    y += head
    gw = (width - pad) // gcols - pad
    for i, name in enumerate(guardians):
        x = pad + (i % gcols) * (gw + pad)
        yy = y + (i // gcols) * (gcell + lab + 20)
        d.rectangle([x, yy, x + gw - 1, yy + gcell - 1], fill=FLOOR)
        sp = image(name, S)
        extra = [image(pn, S) for pn in parts_of.get(name, [])]
        total = sp.width + sum(e.width + 12 for e in extra)
        px = x + (gw - total) // 2
        im.alpha_composite(sp, (px, yy))
        px += sp.width + 12
        for e in extra:
            im.alpha_composite(e, (px, yy + (gcell - e.height) // 2))
            px += e.width + 12
        d.text((x + gw / 2, yy + gcell + 8), f"Level {i + 1}: {names[i]} (core + parts)", font=fl, fill=(200, 200, 215), anchor="ma")
    im.convert("RGB").save(path)


def animation(path):
    """Animated GIF: Wren walking each way and swinging, the creatures moving, the guardians bobbing."""
    S = 4
    W = 16 * S * 10
    row1, row2, row3 = 8, 16 * S + 24, 16 * S + 24 + 40 * S + 16
    H = row3 + 32 * 2 + 24
    guardians = [n for n in ORDER if n.startswith("boss_")]
    frames = []
    for f in range(8):
        im = Image.new("RGBA", (W, H), FLOOR)
        step = f % 2
        row = [f"wren_down_{step}", f"wren_up_{step}", f"wren_left_{step}", f"wren_left_{step}:flip",
               f"blob_{step}", "spitter_down" if f < 4 else "spitter_left", f"bat_{step}", "rock", "fireball", "shard"]
        for i, spec in enumerate(row):
            name, _, mod = spec.partition(":")
            sp = image(name, S, flip=mod == "flip")
            bob = -S if (name == "shard" and step) else 0
            im.alpha_composite(sp, (i * 16 * S + (16 * S - sp.width) // 2, row1 + (16 * S - sp.height) // 2 + bob))
        # Wren swinging the Dawnblade in each direction
        for k, swing in enumerate(["down", "left", "up", "right"]):
            base = image({"down": "wren_down_0", "up": "wren_up_0"}.get(swing, "wren_left_0"), S, flip=swing == "right")
            cx, cy = 16 * S + k * 40 * S, row2 + 20 * S
            if (f // 2) % 2 == 0:
                sword = image("sword", S).rotate({"up": 0, "down": 180, "left": 90, "right": -90}[swing], expand=True)
                ox, oy = {"up": (0, -12), "down": (0, 12), "left": (-12, 0), "right": (12, 0)}[swing]
                pos = (cx - sword.width // 2 + ox * S, cy - sword.height // 2 + oy * S)
                if swing == "up":
                    im.alpha_composite(sword, pos)
                im.alpha_composite(base, (cx - base.width // 2, cy - base.height // 2))
                if swing != "up":
                    im.alpha_composite(sword, pos)
            else:
                im.alpha_composite(base, (cx - base.width // 2, cy - base.height // 2))
        for i, name in enumerate(guardians):
            sp = image(name, 2, white=(f == 5 and i % 3 == 0))
            bob = 2 if (f + i) % 4 < 2 else 0
            im.alpha_composite(sp, (8 + i * (64 + 6), row3 + bob))
        frames.append(im.convert("RGB"))
    frames[0].save(path, save_all=True, append_images=frames[1:], duration=180, loop=0)


def load_rigs():
    """Parse art/guardians.rig (same format the game reads)."""
    rigs, cur = [], None
    for ln in open(os.path.join(ART, "guardians.rig")):
        w = ln.split()
        if not w or w[0].startswith(";"):
            continue
        if w[0] == "guardian":
            cur = {"map": w[1], "core": None, "parts": []}
        elif w[0] == "core":
            cur["core"] = w[1]
        elif w[0] == "part":
            m = w[2]
            n = {"fixed": 2, "orbit": 3, "sway": 6, "trail": 2}[m]
            args = [float(v) for v in w[3:3 + n]]
            opts = w[3 + n:]
            cur["parts"].append({"sprite": w[1], "motion": m, "args": args, "behind": "behind" in opts,
                                 "flip": "flip" in opts, "shield": "shield" in opts, "shoots": "shoots" in opts})
        elif w[0] == "end":
            rigs.append(cur)
    return rigs


def guardians_gif(path):
    """Animated GIF of all nine guardians assembled from their parts, moving as in the game."""
    import math
    S, cell = 3, 7 * 16          # 7 tiles per cell, drawn at 3x
    rigs = load_rigs()
    names = ["Gorehorn", "Cinderhorn", "Bramblejaw", "Mirefang", "Ashwing", "Dunewyrm", "Rotheart", "Brineclaw", "the Hollow King"]
    frames = []
    W, H = 3 * cell * S, 3 * (cell * S + 28)
    for f in range(30):
        t = f / 15.0 * math.pi  # two seconds of game time, looping
        im = Image.new("RGBA", (W, H), BG)
        d = ImageDraw.Draw(im)
        for k, rig in enumerate(rigs):
            ox, oy = (k % 3) * cell * S, (k // 3) * (cell * S + 28)
            d.rectangle([ox + 2, oy + 2, ox + cell * S - 3, oy + cell * S - 3], fill=FLOOR)
            d.text((ox + cell * S / 2, oy + cell * S + 4), f"Level {k + 1}: {names[k]}", font=font(16), fill=(220, 220, 230), anchor="ma")
            trail_rig = any(p["motion"] == "trail" for p in rig["parts"])
            # the core wanders; the worm swims a loop so its body can follow
            R = 1.1 if trail_rig else 0.15
            core_at = lambda tt: (3.5 + math.cos(tt) * R, 3.4 + math.sin(tt) * R * 0.8)
            cx, cy = core_at(t)
            def place(p):
                a = p["args"]
                if p["motion"] == "fixed":
                    return cx + a[0], cy + a[1]
                if p["motion"] == "orbit":
                    ang = t * a[1] / math.pi * 1.0 + a[2] * math.tau
                    return cx + math.cos(ang) * a[0], cy + math.sin(ang) * a[0]
                if p["motion"] == "sway":
                    s_ = math.sin(t * a[4] / math.pi + a[5] * math.tau)
                    return cx + a[0] + a[2] * s_, cy + a[1] + a[3] * s_
                back = a[0] * a[1] * 0.05 / R if R else 0  # distance back along the loop, as an angle
                return core_at(t - back)
            def draw(spr, x, y, flip=False):
                sp = image(spr, S, flip=flip)
                im.alpha_composite(sp, (int(ox + x * 16 * S - sp.width / 2), int(oy + y * 16 * S - sp.height / 2)))
            parts = rig["parts"]
            for p in reversed([p for p in parts if p["behind"]]):
                draw(p["sprite"], *place(p), flip=p["flip"])
            draw(rig["core"], cx, cy - 2 / 16)
            for p in [p for p in parts if not p["behind"]]:
                draw(p["sprite"], *place(p), flip=p["flip"])
        frames.append(im.convert("RGB"))
    frames[0].save(path, save_all=True, append_images=frames[1:], duration=66, loop=0)


def export(out_dir):
    os.makedirs(out_dir, exist_ok=True)
    for name in ORDER:
        image(name).save(os.path.join(out_dir, f"{name}.png"))
    print(f"exported {len(ORDER)} sprites to {os.path.abspath(out_dir)}")


if __name__ == "__main__":
    if len(sys.argv) > 2 and sys.argv[1] == "--export":
        export(sys.argv[2])
    else:
        out = sys.argv[1] if len(sys.argv) > 1 else os.path.join(HERE, "..", "previews")
        os.makedirs(out, exist_ok=True)
        sheet(os.path.join(out, "sprites.png"))
        animation(os.path.join(out, "sprites.gif"))
        guardians_gif(os.path.join(out, "guardians.gif"))
        print("wrote sprites.png, sprites.gif and guardians.gif to", os.path.abspath(out))
