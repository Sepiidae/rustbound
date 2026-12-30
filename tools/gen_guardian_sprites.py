#!/usr/bin/env python3
"""Builds art/guardians.sprites: for each of the nine dungeon guardians, a 32x32 core
sprite plus the separate part sprites (antlers, pods, wings, claws, segments...) that
art/guardians.rig assembles around it, following their descriptions in the manual.

Each sprite is layered from simple shapes, then given NES-style finishing: a lit edge
on the top-left, a shaded edge on the bottom-right, checkerboard dithering low on the
body, and a dark outline. Hand-edit art/guardians.sprites afterwards if you like;
running this again overwrites it.

    python3 tools/gen_guardian_sprites.py
"""
import math
import os

N = 32
HERE = os.path.dirname(os.path.abspath(__file__))
OUT = os.path.join(HERE, "..", "art", "guardians.sprites")

# base colour -> (lit, shaded), using art/palette.txt letters
FAMILY = {
    "r": ("t", "R"), "o": ("a", "O"), "p": ("q", "P"), "v": ("u", "V"), "b": ("c", "B"),
    "g": ("l", "G"), "w": ("e", "T"), "d": ("i", "D"), "y": ("f", "Y"), "i": ("W", "I"),
    "x": ("z", "X"), "n": ("h", "N"), "X": ("x", "k"), "V": ("v", "k"), "G": ("g", "k"),
    "R": ("r", "k"), "T": ("w", "k"), "N": ("n", "k"), "D": ("d", "N"),
}


class Canvas:
    def __init__(self, w=N, h=N):
        self.w, self.h = w, h
        self.g = [["." for _ in range(w)] for _ in range(h)]
        self.flat = set()  # pixels that keep their exact colour (eyes, teeth, cracks)

    def px(self, x, y, c, flat=False):
        x, y = int(x), int(y)
        if 0 <= x < self.w and 0 <= y < self.h:
            self.g[y][x] = c
            if flat:
                self.flat.add((x, y))
            else:
                self.flat.discard((x, y))

    def ellipse(self, cx, cy, rx, ry, c, flat=False):
        for y in range(self.h):
            for x in range(self.w):
                if ((x + 0.5 - cx) / rx) ** 2 + ((y + 0.5 - cy) / ry) ** 2 <= 1.0:
                    self.px(x, y, c, flat)

    def rect(self, x0, y0, x1, y1, c, flat=False):
        for y in range(int(y0), int(y1)):
            for x in range(int(x0), int(x1)):
                self.px(x, y, c, flat)

    def poly(self, pts, c, flat=False):
        for y in range(self.h):
            for x in range(self.w):
                px, py = x + 0.5, y + 0.5
                inside = False
                j = len(pts) - 1
                for i in range(len(pts)):
                    (xi, yi), (xj, yj) = pts[i], pts[j]
                    if (yi > py) != (yj > py) and px < (xj - xi) * (py - yi) / (yj - yi) + xi:
                        inside = not inside
                    j = i
                if inside:
                    self.px(x, y, c, flat)

    def line(self, x0, y0, x1, y1, c, w=1, flat=False):
        steps = int(max(abs(x1 - x0), abs(y1 - y0)) * 2) + 1
        for i in range(steps + 1):
            t = i / steps
            x, y = x0 + (x1 - x0) * t, y0 + (y1 - y0) * t
            for dx in range(w):
                for dy in range(w):
                    self.px(x + dx - (w - 1) / 2, y + dy - (w - 1) / 2, c, flat)

    def mirror(self):
        """Copy the left half onto the right (most guardians face the player)."""
        for y in range(self.h):
            for x in range(self.w // 2):
                self.g[y][self.w - 1 - x] = self.g[y][x]
                if (x, y) in self.flat:
                    self.flat.add((self.w - 1 - x, y))

    def finish(self, dither_from=0.62):
        g, W, H = self.g, self.w, self.h
        solid = lambda x, y: 0 <= x < W and 0 <= y < H and g[y][x] != "."
        out = [row[:] for row in g]
        ys = [y for y in range(H) for x in range(W) if g[y][x] != "."]
        top, bottom = min(ys), max(ys)
        cut = top + (bottom - top) * dither_from
        for y in range(H):
            for x in range(W):
                c = g[y][x]
                if c == "." or (x, y) in self.flat or c not in FAMILY:
                    continue
                lit, dark = FAMILY[c]
                if not solid(x, y - 1) or not solid(x - 1, y):
                    out[y][x] = lit
                elif not solid(x, y + 1) or not solid(x + 1, y):
                    out[y][x] = dark
                elif y > cut and (x + y) % 2 == 0:
                    out[y][x] = dark
        for y in range(H):
            for x in range(W):
                if out[y][x] == "." and any(solid(x + dx, y + dy) for dx, dy in ((1, 0), (-1, 0), (0, 1), (0, -1))):
                    out[y][x] = "K"
        return ["".join(r) for r in out]


def eye(c, x, y, iris="f", pupil="k", size=2):
    c.rect(x, y, x + size, y + size, iris, flat=True)
    c.px(x + size - 1, y + size - 1, pupil, flat=True)


# Each guardian function returns {sprite name: rows}: its core and its part sprites.
# Part sprites are drawn as the LEFT-hand piece; the rig mirrors them for the right side.

def gorehorn():
    """Level 1: an ancient stag turned to stone at heart; its two fused antlers shield it."""
    c = Canvas()
    c.ellipse(16, 21, 10.5, 9, "n")                 # body
    c.ellipse(16, 15, 7, 6.5, "n")                  # head
    c.ellipse(16, 21, 4.5, 3.6, "d")                # pale muzzle
    c.poly([(9, 12), (4, 9), (8, 15)], "n")         # ear
    c.ellipse(12, 9, 2, 1.6, "I")                   # antler stump
    c.mirror()
    eye(c, 11, 14, "f")
    eye(c, 19, 14, "f")
    c.rect(14, 21, 18, 22, "k", flat=True)
    c.rect(15, 24, 17, 25, "N", flat=True)
    a = Canvas(16, 16)                              # left antler, base at bottom right
    for (x0, y0, x1, y1) in [(13, 15, 5, 4), (9, 10, 2, 9), (7, 6, 9, 1), (5, 4, 1, 2), (11, 13, 14, 8)]:
        a.line(x0, y0, x1, y1, "i", 2)
    return {"boss_dungeon1": c.finish(), "gorehorn_antler": a.finish()}


def cinderhorn():
    """Level 2: cooled lava with ember eyes; its horns spit fire."""
    c = Canvas()
    c.ellipse(16, 19, 12, 10.5, "X")
    c.mirror()
    for (a, b, cc, d) in [(6, 16, 10, 20), (10, 20, 9, 25), (22, 14, 26, 19), (26, 19, 24, 24), (14, 25, 18, 27), (13, 10, 16, 13)]:
        c.line(a, b, cc, d, "E", flat=True)
    c.rect(10, 15, 13, 17, "E", flat=True); c.px(11, 15, "f", flat=True)
    c.rect(19, 15, 22, 17, "E", flat=True); c.px(20, 15, "f", flat=True)
    c.rect(12, 21, 20, 22, "k", flat=True)
    c.rect(13, 21, 19, 22, "E", flat=True)
    h = Canvas(12, 16)                               # left horn
    h.poly([(11, 15), (2, 3), (4, 0), (6, 2), (11, 10)], "X")
    h.rect(3, 1, 5, 3, "E", flat=True); h.px(4, 1, "f", flat=True)
    h.line(9, 12, 6, 8, "E", 1, flat=True)
    return {"boss_dungeon2": c.finish(), "cinder_horn": h.finish()}


def bramblejaw():
    """Level 3: the oldest hedge root, a jaw of thorns guarded by circling thorn pods."""
    c = Canvas()
    for k in range(12):
        a = k * math.tau / 12 - math.pi / 2
        tip = (16 + math.cos(a) * 14, 17 + math.sin(a) * 13.5)
        l = (16 + math.cos(a - 0.22) * 10, 17 + math.sin(a - 0.22) * 10)
        r = (16 + math.cos(a + 0.22) * 10, 17 + math.sin(a + 0.22) * 10)
        c.poly([tip, l, r], "G")
    c.ellipse(16, 17, 11, 11, "g")
    c.ellipse(16, 21, 8, 5.5, "k", flat=True)
    for x in (10, 13, 16, 19, 22):
        c.poly([(x - 1, 16), (x + 1.5, 16), (x + 0.3, 19.5)], "i", flat=True)
        c.poly([(x - 1, 26), (x + 1.5, 26), (x + 0.3, 22.5)], "i", flat=True)
    eye(c, 10, 10, "r", "f")
    eye(c, 20, 10, "r", "f")
    p = Canvas(12, 12)                               # thorn pod
    for k in range(6):
        a = k * math.tau / 6
        p.poly([(6 + math.cos(a) * 6, 6 + math.sin(a) * 6), (6 + math.cos(a + 0.5) * 3, 6 + math.sin(a + 0.5) * 3),
                (6 + math.cos(a - 0.5) * 3, 6 + math.sin(a - 0.5) * 3)], "G")
    p.ellipse(6, 6, 3.6, 3.6, "g")
    p.rect(5, 5, 7, 7, "r", flat=True); p.px(5, 5, "f", flat=True)
    return {"boss_dungeon3": c.finish(), "thorn_pod": p.finish()}


def mirefang():
    """Level 4: the thing from the well; its fins sweep and spray."""
    c = Canvas()
    c.poly([(16, 2), (10, 11), (22, 11)], "T")
    c.ellipse(16, 18, 12, 10, "w")
    c.ellipse(16, 23, 8, 4.5, "e")
    c.ellipse(16, 21, 7, 3, "k", flat=True)
    for x in (11, 14, 18, 21):
        c.poly([(x - 1, 19), (x + 1, 19), (x, 23)], "i", flat=True)
    c.rect(8, 12, 12, 16, "W", flat=True); c.rect(10, 13, 12, 16, "k", flat=True)
    c.rect(20, 12, 24, 16, "W", flat=True); c.rect(20, 13, 22, 16, "k", flat=True)
    for (x, y) in [(7, 9), (25, 10), (13, 27), (20, 27)]:
        c.px(x, y, "e", flat=True)
    f = Canvas(12, 16)                               # left fin
    f.poly([(11, 3), (0, 0), (2, 8), (0, 15), (11, 12)], "T")
    for y in (4, 8, 12):
        f.line(10, y - 1, 3, y, "e", 1, flat=True)
    return {"boss_dungeon4": c.finish(dither_from=0.75), "mire_fin": f.finish()}


def ashwing():
    """Level 5: the beacon fire taken wing; its burning wings shield its body."""
    c = Canvas()
    c.poly([(13, 26), (16, 31), (11, 31)], "E")
    c.mirror()
    c.ellipse(16, 18, 6, 9, "r")
    c.ellipse(16, 9, 4.5, 4.5, "r")
    c.poly([(14, 10), (18, 10), (16, 14)], "y")
    c.ellipse(16, 20, 3, 5, "a")
    c.px(14, 8, "f", flat=True); c.px(18, 8, "f", flat=True)
    c.poly([(14, 4), (16, 0), (18, 4)], "E")
    w = Canvas(16, 20)                               # left wing
    w.poly([(15, 6), (2, 0), (0, 7), (2, 13), (5, 18), (15, 15)], "o")
    for (a, b) in [(2, 1), (0, 7), (2, 13), (5, 17)]:
        w.line(a, b, a + 4, b + 2, "E", 1, flat=True)
    w.line(14, 8, 6, 5, "O", 1, flat=True)
    return {"boss_dungeon5": c.finish(dither_from=0.8), "ash_wing": w.finish()}


def dunewyrm():
    """Level 6: a sand worm; armoured segments trail behind its round maw."""
    c = Canvas()
    c.ellipse(16, 16, 13, 12.5, "d")
    c.ellipse(16, 16, 8.5, 8, "k", flat=True)
    for k in range(12):
        a = k * math.tau / 12
        c.poly([(16 + math.cos(a) * 8.6, 16 + math.sin(a) * 8.2), (16 + math.cos(a + 0.18) * 6.2, 16 + math.sin(a + 0.18) * 6),
                (16 + math.cos(a - 0.18) * 6.2, 16 + math.sin(a - 0.18) * 6)], "i", flat=True)
    c.ellipse(16, 16, 3, 2.8, "E", flat=True)
    c.px(15, 15, "f", flat=True)
    sg = Canvas(16, 16)                              # body segment
    sg.ellipse(8, 8, 7.5, 7, "d")
    sg.line(2, 6, 14, 6, "D", 1, flat=True)
    sg.line(2, 10, 14, 10, "D", 1, flat=True)
    return {"boss_dungeon6": c.finish(dither_from=0.6), "dune_segment": sg.finish(dither_from=0.7)}


def rotheart():
    """Level 7: the sickness of the first tree; its branch arms guard the rotten heart."""
    c = Canvas()
    c.poly([(9, 31), (10, 6), (22, 6), (23, 31)], "n")
    c.poly([(9, 31), (3, 31), (9, 26)], "n")
    c.poly([(23, 31), (29, 31), (23, 26)], "n")
    c.line(16, 6, 16, 1, "N", 2)
    c.ellipse(12, 13, 2.5, 2.2, "k", flat=True)
    c.ellipse(20, 13, 2.5, 2.2, "k", flat=True)
    c.px(12, 13, "u", flat=True); c.px(20, 13, "u", flat=True)
    c.ellipse(16, 22, 3.5, 4, "k", flat=True)
    c.ellipse(16, 22, 2.2, 2.8, "v", flat=True)
    c.px(15, 21, "u", flat=True)
    for (x, y) in [(10, 27), (21, 18), (12, 8), (22, 28)]:
        c.rect(x, y, x + 2, y + 1, "G", flat=True)
    b = Canvas(16, 16)                               # left branch arm
    b.line(15, 13, 4, 4, "n", 3)
    b.line(7, 7, 1, 8, "N", 1); b.line(5, 5, 4, 0, "N", 1); b.line(10, 10, 9, 14, "N", 1)
    b.rect(8, 7, 10, 8, "G", flat=True)
    return {"boss_dungeon7": c.finish(dither_from=0.7), "rot_branch": b.finish()}


def brineclaw():
    """Level 8: the smugglers' crab; its claws must break before its shell."""
    c = Canvas()
    for k in range(3):
        y = 19 + k * 3
        c.line(7, y, 1, y + 4, "R", 1)
    c.line(13, 13, 13, 7, "R", 1)
    c.mirror()
    c.ellipse(16, 19, 11, 7.5, "r")
    c.ellipse(16, 21, 6, 3, "o")
    c.rect(11, 5, 14, 8, "W", flat=True); c.rect(12, 6, 14, 8, "k", flat=True)
    c.rect(18, 5, 21, 8, "W", flat=True); c.rect(18, 6, 20, 8, "k", flat=True)
    c.rect(13, 22, 19, 23, "k", flat=True)
    c.line(22, 16, 25, 14, "x", 1, flat=True)
    cl = Canvas(16, 16)                              # left claw
    cl.ellipse(7, 7, 6.5, 6, "r")
    cl.poly([(0, 2), (7, 7), (0, 8)], ".")
    cl.line(11, 11, 15, 15, "r", 2)
    cl.px(3, 9, "t", flat=True)
    return {"boss_dungeon8": c.finish(dither_from=0.7), "brine_claw": cl.finish()}


def hollow_king():
    """Level 9: Corvan Vey; two gauntlets orbit him."""
    c = Canvas()
    c.poly([(6, 31), (10, 13), (16, 12), (16, 31)], "v")
    c.ellipse(10, 15, 4, 3, "X")
    c.mirror()
    c.ellipse(16, 11, 6, 6.5, "V")
    c.ellipse(16, 12, 4, 4.5, "k", flat=True)
    c.rect(13, 11, 15, 12, "W", flat=True)
    c.rect(17, 11, 19, 12, "W", flat=True)
    c.poly([(10, 6), (11, 1), (13, 4), (16, 0), (19, 4), (21, 1), (22, 6)], "y")
    c.px(16, 3, "r", flat=True)
    c.line(16, 15, 16, 30, "V", 1)
    c.poly([(16, 18), (19, 22), (16, 26), (13, 22)], "y")
    c.px(16, 21, "f", flat=True); c.px(15, 22, "f", flat=True)
    g = Canvas(12, 12)                               # gauntlet (a clenched fist)
    g.ellipse(6, 6, 5.5, 5, "x")
    for x in (2, 5, 8):
        g.line(x, 3, x + 1, 3, "X", 1, flat=True)
    g.rect(3, 7, 9, 9, "v", flat=True); g.px(5, 7, "u", flat=True)
    return {"boss_dungeon9": c.finish(dither_from=0.72), "hollow_gauntlet": g.finish()}


GUARDIANS = [
    ("Gorehorn", gorehorn), ("Cinderhorn", cinderhorn), ("Bramblejaw", bramblejaw),
    ("Mirefang", mirefang), ("Ashwing", ashwing), ("Dunewyrm", dunewyrm),
    ("Rotheart", rotheart), ("Brineclaw", brineclaw), ("the Hollow King", hollow_king),
]

if __name__ == "__main__":
    with open(OUT, "w") as f:
        f.write("; The nine dungeon guardians: a 32 x 32 core each, plus their parts (assembled by\n")
        f.write("; art/guardians.rig). Generated by tools/gen_guardian_sprites.py; edit by hand freely\n")
        f.write("; (running the script again overwrites this file).\n")
        for title, fn in GUARDIANS:
            for name, rows in fn().items():
                f.write(f"\n; {title}\nsprite {name}\n")
                f.write("\n".join(rows) + "\nend\n")
    print("wrote", os.path.abspath(OUT))
