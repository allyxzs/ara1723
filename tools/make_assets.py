#!/usr/bin/env python3
"""Generate print.png and demo.gif (PIL only, offline, deterministic)."""
import math, os
from PIL import Image, ImageDraw, ImageFont
ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
ACCENT = "#f472b6"; ACCENT2 = "#fb923c"; BG = "#170812"; TITLE = 'ARA 1723 · Tennis Match Notebook'; SUB = 'Clay court diagram'; CARDS = [('RESULT', '2–1 sets'), ('WINNERS / ERRORS', '28 / 22'), ('BREAKS', '4/9')]; HERO = "clay"
def font(size, bold=False):
    p = "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf" if bold else "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"
    return ImageFont.truetype(p, size) if os.path.exists(p) else ImageFont.load_default()
def hx(c): return tuple(int(c[i:i+2], 16) for i in (1, 3, 5))
def frame(t=0.0):
    W, H = 1200, 750
    img = Image.new("RGB", (W, H), hx(BG)); d = ImageDraw.Draw(img, "RGBA")
    for y in range(H):
        f = y / H; d.line([(0, y), (W, y)], fill=tuple(int(hx(BG)[i] + 26 * f) for i in range(3)))
    d.ellipse([-200, -240, 440, 300], fill=hx(ACCENT) + (52,))
    d.ellipse([840, 430, 1380, 920], fill=hx(ACCENT2) + (42,))
    d.rounded_rectangle([48, 36, 620, 92], 28, fill=(255, 255, 255, 18), outline=(255, 255, 255, 45))
    d.text((72, 50), TITLE, font=font(25, True), fill=(240, 248, 255))
    for i, lab in enumerate(["EN", "PT", "ES"]):
        x = 930 + i * 72
        d.rounded_rectangle([x, 36, x + 60, 92], 28, fill=hx(ACCENT) if i == 0 else (255, 255, 255, 20))
        d.text((x + 16, 52), lab, font=font(20, True), fill=(8, 12, 16) if i == 0 else (225, 240, 250))
    d.text((52, 118), SUB, font=font(30, True), fill=(242, 250, 255))
    d.rounded_rectangle([48, 180, 700, 690], 32, fill=(255, 255, 255, 15), outline=hx(ACCENT) + (140,), width=2)
    hero(d, t)
    for i, (lab, val) in enumerate(CARDS):
        y = 180 + i * 132
        d.rounded_rectangle([732, y, 1152, y + 112], 28, fill=(255, 255, 255, 17), outline=(255, 255, 255, 45))
        d.text((762, y + 18), lab, font=font(19, True), fill=hx(ACCENT))
        d.text((762, y + 48), val, font=font(38, True), fill=(255, 255, 255))
    d.rounded_rectangle([732, 576, 1152, 690], 28, fill=hx(ACCENT) + (36,), outline=hx(ACCENT) + (150,))
    d.text((762, 600), "127.0.0.1 · EN / PT / ES", font=font(23, True), fill=(240, 250, 255))
    d.text((762, 640), "local · private · offline", font=font(20), fill=(205, 225, 240))
    return img
def hero(d, t):
    # clay court with rally arcs and set scores
    d.rounded_rectangle([120, 240, 640, 650], 18, fill=(124, 45, 18, 235), outline=(255, 240, 246, 235), width=5)
    d.rectangle([185, 240, 575, 650], outline=(255, 240, 246, 220), width=4)
    for y in (345, 545):
        d.line([(185, y), (575, y)], fill=(255, 240, 246, 220), width=4)
    d.line([(380, 345), (380, 545)], fill=(255, 240, 246, 220), width=4)
    d.rectangle([120, 432, 640, 458], fill=(0, 0, 0, 130))
    pts = [(180 + i * 11, 600 - int(280 * math.sin(i / 42 * math.pi)) - int(10 * t)) for i in range(43)]
    for i in range(0, 42, 2):
        d.line([pts[i], pts[i + 1]], fill=hx(ACCENT), width=6)
    bx, by = pts[-1]
    d.ellipse([bx - 16, by - 16, bx + 16, by + 16], fill=(217, 249, 157), outline=(54, 83, 20), width=4)
    d.text((142, 272), "6-4", font=font(30, True), fill=(255, 240, 246))
    d.text((142, 592), "3-6", font=font(30, True), fill=(255, 240, 246))
    d.text((548, 592), "7-6", font=font(30, True), fill=hx(ACCENT2))

def main():
    os.makedirs(os.path.join(ROOT, "assets"), exist_ok=True)
    frame(0.35).save(os.path.join(ROOT, "assets", "print.png"))
    frames = [frame(i / 11) for i in range(12)]
    frames[0].save(os.path.join(ROOT, "assets", "demo.gif"), save_all=True, append_images=frames[1:], duration=140, loop=0)
    print("assets ok")
if __name__ == "__main__": main()
