#!/usr/bin/env python3
"""Drive the real game over its control port and capture the screenshots used in docs/.

    cargo build --release
    python3 tools/doc_screenshots.py [out_dir]       (Pillow optional: pip install pillow)

Starts target/release/rustbound with RUSTBOUND_DEBUG=1 (which turns on the debug
commands screenshot / warp / give / god), on a spare port and with a throw-away save
folder, so your own saves are never touched. A game window opens while it runs.
Default out_dir: docs/images/shots. With Pillow, every shot is scaled to 768x672.
"""
import json
import os
import socket
import subprocess
import sys
import tempfile
import time

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.join(HERE, "..")
OUT = os.path.abspath(sys.argv[1] if len(sys.argv) > 1 else os.path.join(ROOT, "docs", "images", "shots"))
PORT = 47813
EXE = os.path.join(ROOT, "target", "release", "rustbound" + (".exe" if os.name == "nt" else ""))
RW, RH = 16, 11

sys.path.insert(0, HERE)
from render_maps import load  # noqa: E402  (map parser; needs Pillow only for drawing)


class Game:
    def __init__(self):
        env = dict(os.environ, RUSTBOUND_DEBUG="1", RUSTBOUND_PORT=str(PORT),
                   RUSTBOUND_SAVE_DIR=tempfile.mkdtemp(prefix="rustbound-docs-"))
        self.proc = subprocess.Popen([EXE], env=env, cwd=ROOT, stderr=subprocess.DEVNULL)
        for _ in range(100):
            try:
                self.sock = socket.create_connection(("127.0.0.1", PORT))
                break
            except OSError:
                time.sleep(0.1)
        else:
            raise SystemExit("the game did not open its control port")
        self.f = self.sock.makefile("rw")

    def cmd(self, line):
        self.f.write(line + "\n")
        self.f.flush()
        r = json.loads(self.f.readline())
        if not r.get("ok"):
            raise RuntimeError(f"{line}: {r.get('error')}")
        return r

    def shot(self, name, wait=0.0):
        time.sleep(wait)
        path = os.path.join(OUT, name + ".png")
        self.cmd(f"screenshot {path}")
        shrink(path)
        print("  ", name)

    def warp(self, m, x, y, wait=0.9):
        self.cmd(f"warp {m} {x} {y}")
        time.sleep(wait)

    def give(self, *items):
        for it in items:
            self.cmd(f"give {it}")

    def face(self, d):
        # a 1-frame tap turns her without moving far
        self.cmd(f"hold {d} 30")
        time.sleep(0.12)

    def walk(self, d, ms):
        self.cmd(f"hold {d} {ms}")
        time.sleep(ms / 1000 + 0.1)

    def close(self):
        self.proc.terminate()
        self.proc.wait(timeout=10)


def shrink(path):
    try:
        from PIL import Image
    except ImportError:
        return
    im = Image.open(path)
    if im.size != (768, 672):
        im.resize((768, 672), Image.NEAREST).save(path)


def boss_spot(level):
    """A floor tile near the bottom-middle of the boss room."""
    _, _, grid, *_ = load(f"dungeon{level}")
    bx, by = [(x, y) for y, r in enumerate(grid) for x, c in enumerate(r) if c == "X"][0]
    rx, ry = bx // RW, by // RH
    for dy in (8, 7, 9, 6):
        for dx in (7, 8, 6, 9, 5, 10):
            x, y = rx * RW + dx, ry * RH + dy
            if grid[y][x] in "_ ":
                return x, y
    return rx * RW + 7, ry * RH + 8


def main():
    os.makedirs(OUT, exist_ok=True)
    g = Game()
    try:
        print("story")
        g.shot("01_title", 1.5)
        g.cmd("new_game")
        g.shot("02_start", 2.2)
        g.warp("overworld", 117, 82, 0.6)
        g.walk("up", 420)
        g.shot("03_dawnblade", 0.1)
        g.cmd("god on")
        g.give("sword")
        g.warp("overworld", 99, 60, 2.4)
        g.face("up")
        g.shot("04_cave_mossy_hollow")
        g.warp("dungeon1", 23, 63, 1.4)
        g.shot("05_inside_dungeon")
        g.warp("dungeon1", 28, 51, 1.2)
        g.shot("06_small_key")
        g.warp("dungeon1", 23, 36, 1.2)
        g.face("up")
        g.shot("07_locked_door")
        g.give("key")
        g.walk("up", 400)
        g.shot("08_door_opened", 0.2)
        g.warp("dungeon1", 55, 19, 1.2)
        g.face("up")
        g.shot("09_treasure_waiting")
        g.walk("up", 500)
        g.shot("10_treasure_found", 0.1)

        print("gates")
        # 2: bomb the cracked rock
        g.give("bomb_satchel")
        g.warp("overworld", 183, 4, 1.0)
        g.face("up")
        g.shot("gate2_cracked_rock")
        g.cmd("item")
        g.shot("gate2_bomb_lit", 0.4)
        g.shot("gate2_opened", 1.4)
        # 3: burn the thicket
        g.give("ember_wand")
        g.warp("overworld", 25, 37, 1.0)
        g.face("up")
        g.shot("gate3_thicket")
        select(g, "ember")
        g.cmd("item")
        g.shot("gate3_burning", 0.15)
        g.shot("gate3_opened", 1.2)
        # 4: shove the boulder
        g.give("strength_ring")
        g.warp("overworld", 231, 26, 1.0)
        g.face("up")
        g.shot("gate4_boulder")
        g.walk("up", 260)
        g.walk("down", 100)
        g.shot("gate4_opened", 0.5)
        # 5: swim the moat
        g.give("flippers")
        g.warp("overworld", 103, 6, 1.0)
        g.face("up")
        g.shot("gate5_moat")
        g.cmd("hold up 3000")
        g.shot("gate5_swimming", 0.62)
        g.cmd("release")
        # 6/7: shoot the eye-stone
        g.give("bow", *["gem"] * 6)
        g.warp("overworld", 179, 70, 1.0)
        g.face("up")
        g.shot("gate6_eye_stone")
        select(g, "bow")
        g.cmd("item")
        g.shot("gate6_arrow", 0.06)
        g.shot("gate6_opened", 1.2)
        # 8: sail the raft
        g.give("raft")
        g.warp("overworld", 246, 52, 1.0)
        g.face("up")
        g.shot("gate8_dock")
        g.cmd("hold up 600")
        for i in range(5):
            g.shot(f"gate8_sail{i}", 0.12)
        g.shot("gate8_landed", 1.2)
        # 9: the seal
        g.warp("overworld", 135, 4, 1.0)
        g.face("up")
        g.shot("gate9_entrance")
        g.walk("up", 900)
        g.shot("gate9_sealed", 0.1)

        print("huts")
        g.warp("overworld", 107, 58, 2.3)
        g.face("up")
        g.shot("hut_outside")
        for hut in ["shop_meadow", "seer_meadow", "den_plains", "bazaar_shore",
                    "shrine_peaks", "smithy_peaks", "hermit_wood", "spring_dunes"]:
            g.warp(hut, 7, 8, 0.9)
            g.shot(f"hut_{hut}")

        print("hud")
        g.warp("overworld", 120, 80, 2.4)
        g.give("buckler", "boomerang", "frost_tome", "mend_tome", "heart_container")
        select(g, "bombs")
        g.shot("hud_full", 0.3)

        print("shield")
        g.give("tower_shield")
        x, y = boss_spot(3)
        g.warp("dungeon3", x, y + 1, 0.2)
        g.face("up")
        for i in range(14):
            g.shot(f"shield_try{i:02}", 0.2)

        print("bosses")
        for lv in range(1, 10):
            g.warp(f"dungeon{lv}", *boss_spot(lv), 0.2)
            g.face("up")
            g.shot(f"boss{lv}", 0.75)
    finally:
        g.close()
    print("wrote", OUT)


def select(g, gear):
    """Press 'switch' until the given gear is selected."""
    for _ in range(8):
        st = g.cmd("state")["world"]["player"]
        if st.get("selected_item") == gear:
            return
        g.cmd("switch")
        time.sleep(0.08)


if __name__ == "__main__":
    main()
