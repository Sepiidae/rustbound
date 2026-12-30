#!/usr/bin/env python3
"""Bootstrap generator for the whole world: maps/overworld.map (16 x 8 screens, like the
1986 original) and maps/dungeon1.map .. maps/dungeon9.map.

The overworld keeps the hand-made 3x3 "home" block (start, sword, Mossy Hollow cave)
and fills in the other 119 screens by region: forest, mountains, shore, dunes, plains.

Dungeon sizes follow the original game: each dungeon fits within 8x8 rooms (the in-game
dungeon map), levels 1-6 together fit in one 16x8 grid of 128 rooms, and levels 7-9 fit
in a second one. Locked doors sit only on the path to the boss, and each door's key is
placed in a room you can reach before that door.

It is deterministic (fixed seeds). Seams between screens always match and every screen
is connected.

This script only makes the first version. After that, edit the map files by hand.
Running the script again OVERWRITES all ten map files.

    python3 tools/gen_world.py
    cargo test        # checks seams, warps, reachability and dungeon solvability
"""
import os
import random
import sys

R = random.Random(1986)
RW, RH = 16, 11          # tiles per room
GW, GH = 16, 8           # rooms in the overworld
HX, HY = 6, 5            # top-left room of the hand-made home block
SOLID = set("T^~b#BL")

HOME = {
    (0, 0): [  # Mossy Hollow cave (dungeon 1)
        "TTTTTTTTTTTTTTTT",
        "T^^^^^TTTTTTTTTT",
        "T^^D^^..TT....TT",
        "T^^,^^.......e..",
        "T...,.....TT....",
        "T....,,,,,,,,,,,",
        "T.e..........b..",
        "TT....TT........",
        "TT....TT....e...",
        "TTTT........TTTT",
        "TTTTTT,,,,TTTTTT",
    ],
    (1, 0): [
        "TT,,,,TTTTTTTTTT",
        "TT....~~~~....TT",
        "T.....~~~~.....T",
        "..s...~~~~...s.T",
        "................",
        ",,,,,,,,,,,,,,,,",
        ".....b....b.....",
        "..TT........TT..",
        "..TT...g....TT..",
        "T...............",
        "TTTTTT,,,,TTTTTT",
    ],
    (2, 0): [
        "TTTTTTTTTTTTTTTT",
        "T^^^^^^^^^^^^^^T",
        "T^^^^^^^^^^^^^^T",
        "T^^^^^^^^^^^^^^T",
        "......,,,.....^T",
        ",,,,,,,..v....^T",
        ".....v.....v..^T",
        "..^^.......^^.^T",
        "..^^..s....^^..T",
        "...............T",
        "TTTTTT,,,,TTTTTT",
    ],
    (0, 1): [
        "TTTTTT,,,,TTTTTT",
        "T.....,,,,.....T",
        "T..~~~~~......e.",
        "T..~~~~~~.......",
        "...~~~~~~...,,,,",
        "....~~~~....,...",
        "............,...",
        "T..b..e.....,...",
        "T.......TT..,...",
        "TT......TT.....T",
        "TTTTTT,,,,TTTTTT",
    ],
    (1, 1): [
        "TTTTTT,,,,TTTTTT",
        "T.....,,,,.....T",
        "..f...,,,,...f..",
        "..............s.",
        ",,,,,,,,,,,,,,,,",
        "......,,,,......",
        "...b..,,,,..b...",
        "..e...,,,,......",
        "..............e.",
        "T.....,,,,.....T",
        "TTTTTT,,,,TTTTTT",
    ],
    (2, 1): [
        "TTTTTT,,,,TTTTTT",
        "T.....,,,,..^^^T",
        "......,,,....^^T",
        ".........v...^^T",
        ",,,,,,,,,.......",
        ".......,.....v..",
        "..^^...,........",
        "..^^...,..s....T",
        ".......,.......T",
        "T......,.......T",
        "TTTTTT,,,,TTTTTT",
    ],
    (0, 2): [
        "TTTTTT,,,,TTTTTT",
        "T.....,,,,.....T",
        "T..TT.,,,,.TT...",
        "T..TT.,,,,.TT...",
        "T.....,,,,,,,,,,",
        "T..e..........e.",
        "T.......b.......",
        "T..TT......TT...",
        "T..TT......TT..T",
        "T..............T",
        "TTTTTTTTTTTTTTTT",
    ],
    (1, 2): [  # start: player + sword
        "TTTTTT,,,,TTTTTT",
        "T.....,,,,.....T",
        "..........f.....",
        ".....w..........",
        ",,,,,,,,,,,,,,,,",
        "........P.......",
        "...f............",
        ".TT..........TT.",
        "TTT..........TT.",
        "T..............T",
        "TTTTTTTTTTTTTTTT",
    ],
    (2, 2): [
        "TTTTTT,,,,TTTTTT",
        "T.....,,,,.....T",
        "..........~~~~TT",
        "....s.....~~~~TT",
        ",,,,,,,,,,,~~~TT",
        "..........~~~~TT",
        "....b.....~~~~TT",
        "..........g...TT",
        "..v...........TT",
        "T.............TT",
        "TTTTTTTTTTTTTTTT",
    ],
}

# level, name, rooms, locked doors, overworld cave room (None = hand-made home cave), boss
DUNGEONS = [
    (1, "Mossy Hollow", 18, 1, None, "Gorehorn"),
    (2, "Ember Crag", 18, 2, (11, 0), "Cinderhorn"),
    (3, "Thornmaze", 18, 2, (1, 3), "Bramblejaw"),
    (4, "Tidewell", 22, 3, (14, 2), "Mirefang"),
    (5, "Cinder Spire", 24, 3, (6, 0), "Ashwing"),
    (6, "Sandglass Vault", 24, 3, (11, 6), "Dunewyrm"),
    (7, "Gloomroot", 34, 4, (0, 6), "Rotheart"),
    (8, "Saltfang Grotto", 30, 4, (15, 4), "Brineclaw"),
    (9, "Hollow Throne", 52, 5, (8, 0), "the Hollow King"),
]
CAVE_ROOMS = {d[4]: d[0] for d in DUNGEONS if d[4]}
cave_at = {}  # level -> global (x, y) of its D tile
HEART_ROOMS = [(1, 1), (14, 6), (4, 0)]  # hidden heart containers (ringed by bushes)


def fixed(rx, ry):
    return HOME.get((rx - HX, ry - HY))


def biome(rx, ry):
    if HX <= rx <= HX + 2 and HY <= ry <= HY + 2:
        return "home"
    if rx <= 3:
        return "forest"
    if rx >= 13:
        return "shore"
    if ry <= 1:
        return "mountains"
    if 10 <= rx <= 12 and ry >= 5:
        return "dunes"
    return "plains"


REGIONS = [
    (HX, HY, HX + 2, HY + 2, "Greenreach Meadow"),
    (0, 0, 3, 7, "Whispering Wood"),
    (13, 0, 15, 7, "Glasswater Shore"),
    (4, 0, 12, 1, "Ashen Peaks"),
    (10, 5, 12, 7, "Sunscar Dunes"),
    (0, 0, 15, 7, "Greenreach Plains"),
]

BORDER = {"forest": "T", "plains": "T", "shore": "T", "mountains": "^", "dunes": "^"}
GROUND = {"forest": ".", "plains": ".", "shore": ".", "mountains": ".", "dunes": ","}
PATH = {"forest": ",", "plains": ",", "shore": ",", "mountains": ",", "dunes": "."}
ENEMIES = {"forest": "ees", "plains": "ees", "shore": "vve", "mountains": "ssv", "dunes": "svv"}


# ---------------------------------------------------------------- seams
class DSU:
    def __init__(self):
        self.p = {}

    def find(self, a):
        self.p.setdefault(a, a)
        while self.p[a] != a:
            self.p[a] = self.p[self.p[a]]
            a = self.p[a]
        return a

    def union(self, a, b):
        a, b = self.find(a), self.find(b)
        if a == b:
            return False
        self.p[a] = b
        return True


def fixed_edge(room, side):
    """Passable mask of a fixed room's edge (list of bools)."""
    g = fixed(*room)
    if side == "W":
        return [g[y][0] not in SOLID for y in range(RH)]
    if side == "E":
        return [g[y][RW - 1] not in SOLID for y in range(RH)]
    if side == "N":
        return [c not in SOLID for c in g[0]]
    return [c not in SOLID for c in g[RH - 1]]


# seam masks: key ((rx,ry),(rx2,ry2)) with a left/top of b -> list of bools along the seam
seams = {}
dsu = DSU()
for ry in range(HY, HY + 3):
    for rx in range(HX, HX + 3):
        dsu.union((rx, ry), (HX, HY))

edges = []
for ry in range(GH):
    for rx in range(GW):
        for (dx, dy) in ((1, 0), (0, 1)):
            a, b = (rx, ry), (rx + dx, ry + dy)
            if b[0] >= GW or b[1] >= GH:
                continue
            fa, fb = fixed(*a), fixed(*b)
            if fa and fb:
                continue
            if fa or fb:
                if dx == 1:
                    mask = fixed_edge(a, "E") if fa else fixed_edge(b, "W")
                else:
                    mask = fixed_edge(a, "S") if fa else fixed_edge(b, "N")
                seams[(a, b)] = mask
                if any(mask):
                    dsu.union(a, b)
                continue
            edges.append((a, b, dx == 1))

R.shuffle(edges)


def new_mask(horizontal_neighbour):
    if horizontal_neighbour:  # vertical seam -> rows
        n, start = RH, R.randint(2, 6)
        return [start <= i < start + 3 for i in range(n)]
    start = R.randint(2, 10)
    return [start <= i < start + 4 for i in range(RW)]


extra = []
for a, b, horiz in edges:
    if dsu.union(a, b):
        seams[(a, b)] = new_mask(horiz)
    else:
        extra.append((a, b, horiz))
for a, b, horiz in extra:
    seams[(a, b)] = new_mask(horiz) if R.random() < 0.4 else [False] * (RH if horiz else RW)

assert len({dsu.find((x, y)) for x in range(GW) for y in range(GH)}) == 1, "world not connected"

# ---------------------------------------------------------------- rooms
W, H = GW * RW, GH * RH
grid = [[None] * W for _ in range(H)]


def put(rx, ry, x, y, c):
    grid[ry * RH + y][rx * RW + x] = c


def get(rx, ry, x, y):
    return grid[ry * RH + y][rx * RW + x]


def openings(rx, ry):
    """List of (side, mask)."""
    out = []
    for side, other, key in (
        ("W", (rx - 1, ry), lambda o: (o, (rx, ry))),
        ("E", (rx + 1, ry), lambda o: ((rx, ry), o)),
        ("N", (rx, ry - 1), lambda o: (o, (rx, ry))),
        ("S", (rx, ry + 1), lambda o: ((rx, ry), o)),
    ):
        if 0 <= other[0] < GW and 0 <= other[1] < GH:
            m = seams.get(key(other))
            if m and any(m):
                out.append((side, m))
    return out


def carve(rx, ry, cells, reserved, c):
    for (x, y) in cells:
        if 1 <= x <= RW - 2 and 1 <= y <= RH - 2:
            put(rx, ry, x, y, c)
            reserved.add((x, y))


def line(x0, y0, x1, y1, xfirst):
    pts = []
    x, y = x0, y0
    if xfirst:
        while x != x1:
            pts.append((x, y))
            x += 1 if x1 > x else -1
        while y != y1:
            pts.append((x, y))
            y += 1 if y1 > y else -1
    else:
        while y != y1:
            pts.append((x, y))
            y += 1 if y1 > y else -1
        while x != x1:
            pts.append((x, y))
            x += 1 if x1 > x else -1
    pts.append((x1, y1))
    return pts


def free_cells(rx, ry, reserved, pad=1):
    return [(x, y) for y in range(pad, RH - pad) for x in range(pad, RW - pad) if (x, y) not in reserved]


def reachable(rx, ry):
    start = None
    for y in range(RH):
        for x in range(RW):
            if (x in (0, RW - 1) or y in (0, RH - 1)) and get(rx, ry, x, y) not in SOLID:
                start = (x, y)
                break
        if start:
            break
    seen = {start} if start else set()
    st = [start] if start else []
    while st:
        x, y = st.pop()
        for nx, ny in ((x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)):
            if 0 <= nx < RW and 0 <= ny < RH and (nx, ny) not in seen and get(rx, ry, nx, ny) not in SOLID:
                seen.add((nx, ny))
                st.append((nx, ny))
    return seen


def stamp(rx, ry, reserved, w, h, c, tries=30):
    for _ in range(tries):
        x = R.randint(1, RW - 1 - w)
        y = R.randint(1, RH - 1 - h)
        cells = [(x + i, y + j) for i in range(w) for j in range(h)]
        if any(p in reserved for p in cells):
            continue
        for (a, b) in cells:
            put(rx, ry, a, b, c)
        return True
    return False


def build(rx, ry):
    b = biome(rx, ry)
    border, ground, path = BORDER[b], GROUND[b], PATH[b]
    for y in range(RH):
        for x in range(RW):
            edge = x in (0, RW - 1) or y in (0, RH - 1)
            put(rx, ry, x, y, border if edge else ground)
    reserved = set()
    cx, cy = 7, 5
    for side, m in openings(rx, ry):
        idx = [i for i, v in enumerate(m) if v]
        for i in idx:
            if side == "W":
                put(rx, ry, 0, i, path); reserved.add((1, i)); put(rx, ry, 1, i, path)
            elif side == "E":
                put(rx, ry, RW - 1, i, path); reserved.add((RW - 2, i)); put(rx, ry, RW - 2, i, path)
            elif side == "N":
                put(rx, ry, i, 0, path); reserved.add((i, 1)); put(rx, ry, i, 1, path)
            else:
                put(rx, ry, i, RH - 1, path); reserved.add((i, RH - 2)); put(rx, ry, i, RH - 2, path)
        mid = idx[len(idx) // 2]
        sx, sy = {"W": (1, mid), "E": (RW - 2, mid), "N": (mid, 1), "S": (mid, RH - 2)}[side]
        pts = line(sx, sy, cx, cy, xfirst=side in ("W", "E"))
        wide = pts + [(x + 1, y) for (x, y) in pts] + [(x, y + 1) for (x, y) in pts]
        carve(rx, ry, wide, reserved, path)

    if (rx, ry) in CAVE_ROOMS:
        spots = [x for x in range(3, RW - 4)
                 if not any((a, b) in reserved for a in range(x - 2, x + 3) for b in (1, 2))]
        assert spots, f"no room for a cave in {(rx, ry)}"
        x0 = min(spots, key=lambda x: abs(x - 7))
        for x in range(x0 - 2, x0 + 3):
            for y in (1, 2):
                put(rx, ry, x, y, "^")
                reserved.add((x, y))
        put(rx, ry, x0, 2, "D")
        cave_at[CAVE_ROOMS[(rx, ry)]] = (rx * RW + x0, ry * RH + 2)
        carve(rx, ry, line(x0, 3, cx, cy, False) + line(x0 + 1, 3, cx + 1, cy, False), reserved, path)

    # scenery
    if b == "forest":
        for _ in range(R.randint(9, 14)):
            stamp(rx, ry, reserved, *R.choice([(2, 2), (1, 1), (2, 1), (1, 2)]), "T")
        for _ in range(R.randint(1, 3)):
            stamp(rx, ry, reserved, 1, 1, "b")
    elif b == "plains":
        for _ in range(R.randint(2, 5)):
            stamp(rx, ry, reserved, 2, 2, "T")
        for _ in range(R.randint(2, 5)):
            stamp(rx, ry, reserved, 1, 1, "b")
        for _ in range(R.randint(2, 6)):
            stamp(rx, ry, reserved, 1, 1, "f")
    elif b == "mountains":
        for _ in range(R.randint(6, 10)):
            stamp(rx, ry, reserved, *R.choice([(2, 2), (3, 1), (1, 2), (1, 1)]), "^")
        for _ in range(R.randint(0, 2)):
            stamp(rx, ry, reserved, 1, 1, "T")
    elif b == "shore":
        for _ in range(R.randint(1, 2)):
            stamp(rx, ry, reserved, R.randint(3, 5), R.randint(2, 3), "~")
        for _ in range(R.randint(2, 5)):
            stamp(rx, ry, reserved, *R.choice([(2, 2), (1, 1)]), "T")
        for _ in range(R.randint(0, 3)):
            stamp(rx, ry, reserved, 1, 1, "f")
    elif b == "dunes":
        for _ in range(R.randint(3, 7)):
            stamp(rx, ry, reserved, *R.choice([(2, 1), (1, 1), (2, 2)]), "^")
        for _ in range(R.randint(0, 2)):
            stamp(rx, ry, reserved, 1, 1, "b")

    # hidden heart container ringed by bushes
    if (rx, ry) in HEART_ROOMS:
        reach = reachable(rx, ry)
        spots = []
        for (x, y) in free_cells(rx, ry, reserved, pad=2):
            ring = [(x + i, y + j) for i in (-1, 0, 1) for j in (-1, 0, 1)]
            if any(p in reserved for p in ring):
                continue
            if any((px + dx, py + dy) in reach and (px + dx, py + dy) not in ring
                   for (px, py) in ring for (dx, dy) in ((1, 0), (-1, 0), (0, 1), (0, -1))):
                spots.append((x, y))
        x, y = R.choice(spots)
        for i in (-1, 0, 1):
            for j in (-1, 0, 1):
                put(rx, ry, x + i, y + j, "b")
                reserved.add((x + i, y + j))
        put(rx, ry, x, y, "h")

    reach = reachable(rx, ry)
    open_spots = [(x, y) for (x, y) in reach if 2 <= x <= RW - 3 and 2 <= y <= RH - 3
                  and get(rx, ry, x, y) in ".,f"]
    R.shuffle(open_spots)

    # gem caches
    if R.random() < 0.12 and open_spots:
        x, y = open_spots.pop()
        put(rx, ry, x, y, "g")

    # enemies: tougher and more numerous farther from home
    dist = abs(rx - (HX + 1)) + abs(ry - (HY + 2))
    n = min(4, 1 + dist // 3 + R.randint(0, 1))
    for _ in range(n):
        if not open_spots:
            break
        x, y = open_spots.pop()
        put(rx, ry, x, y, R.choice(ENEMIES[b]))


for ry in range(GH):
    for rx in range(GW):
        f = fixed(rx, ry)
        if f:
            for y, row in enumerate(f):
                for x, c in enumerate(row):
                    put(rx, ry, x, y, c)
for ry in range(GH):
    for rx in range(GW):
        if not fixed(rx, ry):
            build(rx, ry)

# ---------------------------------------------------------------- dungeons
DW = 8  # dungeon grid is at most 8 x 8 rooms, like the in-game dungeon map


def gen_dungeon(level, name, n, locks, boss_name):
    rng = random.Random(4000 + level)

    # 1. shape: grow a left/right-symmetric blob upward from the entrance pair
    shape = {(3, 7), (4, 7)}
    while len(shape) < n:
        c = rng.choice(sorted(shape))
        dx, dy = rng.choice([(0, -1), (0, -1), (0, -1), (1, 0), (-1, 0), (0, 1)])
        nx, ny = c[0] + dx, c[1] + dy
        if not (0 <= nx < DW and 0 <= ny < DW) or (nx, ny) in shape:
            continue
        shape.add((nx, ny))
        shape.add((DW - 1 - nx, ny))
    entrance = (3, 7)

    def nbrs(c):
        for d in ((1, 0), (-1, 0), (0, 1), (0, -1)):
            o = (c[0] + d[0], c[1] + d[1])
            if o in shape:
                yield o

    # 2. spanning tree (randomised Prim) from the entrance
    tree = set()
    seen = {entrance}
    frontier = [(entrance, o) for o in nbrs(entrance)]
    while frontier:
        a, b = frontier.pop(rng.randrange(len(frontier)))
        if b in seen:
            continue
        seen.add(b)
        tree.add(frozenset((a, b)))
        frontier += [(b, o) for o in nbrs(b) if o not in seen]
    assert seen == shape

    adj = {c: [] for c in shape}
    for e in tree:
        a, b = tuple(e)
        adj[a].append(b)
        adj[b].append(a)
    parent, dist, order = {entrance: None}, {entrance: 0}, [entrance]
    for c in order:
        for o in adj[c]:
            if o not in dist:
                dist[o], parent[o] = dist[c] + 1, c
                order.append(o)
    boss = max(shape, key=lambda c: (dist[c], -c[1], c[0]))
    path = [boss]
    while parent[path[-1]] is not None:
        path.append(parent[path[-1]])
    path.reverse()
    path_edges = [frozenset((path[i], path[i + 1])) for i in range(len(path) - 1)]

    # 3. locked doors spread along the critical path (never into the entrance room)
    k = min(locks, max(0, len(path_edges) - 1))
    picks = sorted({1 + round((i + 1) * (len(path_edges) - 1) / (k + 1)) - 1 for i in range(k)})
    picks = [min(max(p, 1), len(path_edges) - 1) for p in picks]
    locked = [path_edges[p] for p in sorted(set(picks))]

    depth = {}
    for c in order:  # number of locked doors between the entrance and c
        p = parent[c]
        depth[c] = 0 if p is None else depth[p] + (frozenset((p, c)) in locked)

    # 4. a few extra doors make loops, but never around a lock
    doors = set(tree)
    for c in shape:
        for o in nbrs(c):
            e = frozenset((c, o))
            if e not in doors and depth[c] == depth[o] and rng.random() < 0.22:
                doors.add(e)

    # 5. items: key i lives where you can be before door i; heart; gems
    contents = {c: [] for c in shape}
    for i in range(len(locked)):
        cand = [c for c in shape if depth[c] <= i and c not in (boss, entrance) and not contents[c]]
        cand = [c for c in cand if depth[c] == i] or cand or [entrance]
        contents[rng.choice(cand)].append("k")
    if level < 9:
        leaves = [c for c in shape if len(adj[c]) == 1 and c not in (boss, entrance) and not contents[c]]
        cand = leaves or [c for c in shape if c not in (boss, entrance) and not contents[c]]
        contents[rng.choice(cand)].append("h")
    for _ in range(rng.randint(1, 2)):
        cand = [c for c in shape if c not in (boss, entrance) and not contents[c]]
        if cand:
            contents[rng.choice(cand)].append("g")

    # 6. rooms
    xs = [c[0] for c in shape]
    ys = [c[1] for c in shape]
    x0, y0 = min(xs), min(ys)
    w, h = max(xs) - x0 + 1, max(ys) - y0 + 1
    rooms = {}
    for c in shape:
        rooms[c] = [["#"] * RW for _ in range(RH)]
        for y in range(1, RH - 1):
            for x in range(1, RW - 1):
                rooms[c][y][x] = "_"

    def door(c, side, ch):
        g = rooms[c]
        if side == "N":
            for x in (7, 8):
                g[0][x] = ch
        elif side == "S":
            for x in (7, 8):
                g[RH - 1][x] = ch
        elif side == "W":
            for y in (4, 5, 6):
                g[y][0] = ch
        else:
            for y in (4, 5, 6):
                g[y][RW - 1] = ch

    sides = {c: [] for c in shape}
    for e in doors:
        a, b = sorted(tuple(e), key=lambda c: (c[1], c[0]))
        ch = "L" if e in locked else "_"
        if a[1] == b[1]:  # a left of b
            a, b = (a, b) if a[0] < b[0] else (b, a)
            door(a, "E", ch); door(b, "W", ch)
            sides[a].append("E"); sides[b].append("W")
        else:             # a above b
            door(a, "S", ch); door(b, "N", ch)
            sides[a].append("S"); sides[b].append("N")
    rooms[entrance][RH - 1][7] = rooms[entrance][RH - 1][8] = "S"
    sides[entrance].append("S")

    patterns = ["empty", "corners", "pillars", "moat", "columns", "pool", "scatter", "corners", "pillars"]
    for c in shape:
        g = rooms[c]
        reserved = {(x, y) for x in (7, 8) for y in (4, 5, 6)}
        for sd in sides[c]:
            if sd == "N":
                reserved |= {(x, y) for x in (7, 8) for y in range(1, 6)}
            if sd == "S":
                reserved |= {(x, y) for x in (7, 8) for y in range(5, RH - 1)}
            if sd == "W":
                reserved |= {(x, y) for x in range(1, 8) for y in (4, 5, 6)}
            if sd == "E":
                reserved |= {(x, y) for x in range(8, RW - 1) for y in (4, 5, 6)}
        pat = "corners" if c in (boss, entrance) else rng.choice(patterns)
        cells = []
        if pat == "corners":
            cells = [(x, y) for x in (2, 3, 12, 13) for y in (2, 3, 7, 8)]
        elif pat == "pillars":
            cells = [(x, y) for x in (3, 6, 9, 12) for y in (3, 7)]
        elif pat == "moat":
            cells = [(x, y) for x in range(4, 12) for y in range(2, 9) if x in (4, 11) or y in (2, 8)]
        elif pat == "columns":
            cells = [(x, y) for x in (4, 11) for y in range(2, 9)]
        elif pat == "pool":
            cells = [(x, y) for x in range(5, 11) for y in range(3, 8)]
        elif pat == "scatter":
            cells = [(rng.randint(2, 13), rng.randint(2, 8)) for _ in range(7)]
        tile = "~" if pat in ("moat", "pool") else "B"
        for (x, y) in cells:
            if (x, y) not in reserved:
                g[y][x] = tile

        # reachable floor (from the room centre)
        st, seen_r = [(7, 5)], {(7, 5)}
        while st:
            x, y = st.pop()
            for nx, ny in ((x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)):
                if 1 <= nx < RW - 1 and 1 <= ny < RH - 1 and (nx, ny) not in seen_r and g[ny][nx] == "_":
                    seen_r.add((nx, ny))
                    st.append((nx, ny))
        spots = [p for p in seen_r if 2 <= p[0] <= 13 and 2 <= p[1] <= 8 and p not in reserved]
        spots += [p for p in seen_r if p in reserved and p not in spots and 2 <= p[1] <= 8]
        rng.shuffle(spots)
        spots = [p for p in spots if not (c == entrance and p[1] >= 8)]

        if c == boss:
            g[5][7] = "X"
            continue
        for item in contents[c]:
            x, y = spots.pop()
            g[y][x] = item
        if c != entrance:
            kinds = "ev" if level == 1 else "eevs" if level < 5 else "evss"
            for _ in range(min(6, rng.randint(2, 3 + level // 3))):
                if spots:
                    x, y = spots.pop()
                    g[y][x] = rng.choice(kinds)

    ex, ey = entrance[0] - x0, entrance[1] - y0
    spawn = (ex * RW + 7, ey * RH + 9)
    stairs = [(ex * RW + 7, ey * RH + 10), (ex * RW + 8, ey * RH + 10)]
    grid_rooms = {}
    for ry in range(h):
        for rx in range(w):
            c = (rx + x0, ry + y0)
            grid_rooms[(rx, ry)] = ["".join(r) for r in rooms[c]] if c in rooms else ["#" * RW] * RH
    return dict(level=level, name=name, boss=boss_name, w=w, h=h, rooms=grid_rooms, spawn=spawn,
                stairs=stairs, n=len(shape), locks=len(locked))


# ---------------------------------------------------------------- output
here = os.path.dirname(os.path.abspath(__file__))
maps_dir = os.path.join(here, "..", "maps")
cave_at[1] = (HX * RW + 3, HY * RH + 2)  # hand-made Mossy Hollow cave
dungeons = [gen_dungeon(lv, nm, n, lk, boss) for (lv, nm, n, lk, _, boss) in DUNGEONS]

with open(os.path.join(maps_dir, "overworld.map"), "w") as o:
    o.write("""; Rustbound map file -----------------------------------------------------
; The world is a grid of rooms (screens). Each room is 16 columns x 11 rows.
; "room <col> <row>" is followed by exactly 11 lines of 16 characters.
; Lines starting with ';' are comments (only outside room blocks).
;
; Tiles:   . grass   , path   f flowers   T tree   ^ rock   ~ water
;          b bush (cut it with the sword)   D cave entrance (needs a warp)
; Markers: P player start   w sword   k key   h heart container
;          g gem cache   e blob   s spitter   v bat
;
; warp <x> <y> <target-map> <target-x> <target-y>   (global tile coordinates)
; region <x0> <y0> <x1> <y1> <name>   (room coordinates, first match wins)
;
; Greenreach is 16 x 8 screens, the same size as the 1986 original's overworld.
; It was bootstrapped by tools/gen_world.py; edit this file by hand from here on.
; -------------------------------------------------------------------------
name: Greenreach
kind: overworld
rooms: %d x %d

""" % (GW, GH))
    for (x0, y0, x1, y1, nm) in REGIONS:
        o.write(f"region {x0} {y0} {x1} {y1} {nm}\n")
    o.write("\n")
    for d in dungeons:
        cx, cy = cave_at[d["level"]]
        o.write(f"; Level {d['level']}: {d['name']}\nwarp {cx} {cy} dungeon{d['level']} {d['spawn'][0]} {d['spawn'][1]}\n")
    for ry in range(GH):
        for rx in range(GW):
            o.write(f"\n; {biome(rx, ry)}\nroom {rx} {ry}\n")
            for y in range(RH):
                o.write("".join(get(rx, ry, x, y) for x in range(RW)) + "\n")

for d in dungeons:
    lv = d["level"]
    cx, cy = cave_at[lv]
    with open(os.path.join(maps_dir, f"dungeon{lv}.map"), "w") as o:
        o.write(f"""; Level {lv}: {d['name']} ({d['n']} rooms, {d['locks']} locked doors) -----------------------
; Tiles:   # wall   _ floor   B block   ~ water   L locked door (opens with a key)
;          S stairs out (needs a warp)
; Markers: k key   h heart container   g gem cache
;          e blob   s spitter   v bat   X boss (drops a Sunstone Shard)
; Rooms that are solid wall are not part of the dungeon (they are not shown on the minimap).
; boss: <name>   boss_hp: <hits>   seal: <shards needed to enter>
; Bootstrapped by tools/gen_world.py; edit by hand from here on.
; ---------------------------------------------------------------------------
name: {d['name']}
kind: dungeon
rooms: {d['w']} x {d['h']}
boss: {d['boss']}
boss_hp: {6 + 2 * lv}
""")
        if lv == 9:
            o.write("seal: 8\n")
        o.write("\n; stairs lead back outside, just below the cave mouth\n")
        for (sx, sy) in d["stairs"]:
            o.write(f"warp {sx} {sy} overworld {cx} {cy + 1}\n")
        for ry in range(d["h"]):
            for rx in range(d["w"]):
                o.write(f"\nroom {rx} {ry}\n")
                o.write("\n".join(d["rooms"][(rx, ry)]) + "\n")

total_16 = sum(d["n"] for d in dungeons[:6])
total_79 = sum(d["n"] for d in dungeons[6:])
print("dungeon rooms:", [(d["level"], d["n"], f"{d['w']}x{d['h']}", d["locks"]) for d in dungeons], file=sys.stderr)
print(f"levels 1-6: {total_16}/128 rooms, levels 7-9: {total_79}/128 rooms", file=sys.stderr)
assert total_16 <= 128 and total_79 <= 128
