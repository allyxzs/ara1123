#!/usr/bin/env python3
"""Generate print.png and demo.gif (PIL only, offline, deterministic).

Reflects the real UI: dark teal glass dashboard, hero = interactive
5-4-3-2-1 grounding circles whose dots fill as you count, side cards with
the demo session (6:00 total, 12 breathing cycles, intensity 8/10).
"""
import os
from PIL import Image, ImageDraw, ImageFont

ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
ACCENT = "#2dd4bf"
ACCENT2 = "#0d9488"
SENSES = [("5", "SEE", 78), ("4", "TOUCH", 68), ("3", "HEAR", 58), ("2", "SMELL", 48), ("1", "TASTE", 40)]


def font(size, bold=False):
    p = "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf" if bold else \
        "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"
    if os.path.exists(p):
        return ImageFont.truetype(p, size)
    return ImageFont.load_default()


def hx(c):
    return tuple(int(c[i:i + 2], 16) for i in (1, 3, 5))


def frame(t=0.0):
    W, H = 1200, 750
    img = Image.new("RGB", (W, H), (3, 32, 28))
    d = ImageDraw.Draw(img, "RGBA")
    for y in range(H):
        r = int(3 + 6 * y / H); g = int(32 + 22 * y / H); b = int(28 + 18 * y / H)
        d.line([(0, y), (W, y)], fill=(r, g, b))
    d.ellipse([-180, -220, 420, 320], fill=hx(ACCENT2) + (70,))
    d.ellipse([820, 420, 1360, 900], fill=hx(ACCENT) + (40,))
    # top bar pills
    d.rounded_rectangle([48, 36, 580, 92], 28, fill=(255, 255, 255, 18), outline=(255, 255, 255, 45))
    d.text((72, 50), "ARA 1123 · Anxiety Support", font=font(26, True), fill=(236, 253, 249))
    for i, lab in enumerate(["EN", "PT", "ES"]):
        x = 930 + i * 72
        d.rounded_rectangle([x, 36, x + 60, 92], 28, fill=hx(ACCENT) if i == 0 else (255, 255, 255, 20))
        d.text((x + 16, 52), lab, font=font(20, True), fill=(4, 33, 29) if i == 0 else (204, 251, 241))
    d.text((52, 118), "Grounding 5-4-3-2-1 · tap to count", font=font(30, True), fill=(236, 253, 249))
    # hero panel with the five circles, dots fill with t (15 items total)
    d.rounded_rectangle([48, 180, 772, 690], 32, fill=(255, 255, 255, 16), outline=(255, 255, 255, 50), width=2)
    noticed = int(round(t * 15))
    seen = 0
    x = 76
    for num, lab, dia in SENSES:
        n = int(num)
        y1 = 580
        y0 = y1 - dia * 2
        d.ellipse([x, y0, x + dia * 2, y1], fill=(45, 212, 191, 36), outline=hx(ACCENT) + (230,), width=4)
        d.text((x + dia - 16, y0 + dia - 52), num, font=font(56, True), fill=(255, 255, 255))
        for j in range(n):
            dx = x + dia - (n - 1) * 13 + j * 26
            filled = seen + j < noticed
            d.ellipse([dx - 9, y0 + dia + 16, dx + 9, y0 + dia + 34],
                      fill=hx(ACCENT) if filled else (0, 0, 0, 0), outline=hx(ACCENT), width=3)
        seen += n
        d.text((x + dia - 30, y1 + 18), lab, font=font(19, True), fill=(153, 246, 228))
        x += dia * 2 + 16
    # progress bar
    d.rounded_rectangle([84, 632, 736, 652], 10, fill=(255, 255, 255, 35))
    if noticed:
        d.rounded_rectangle([84, 632, 84 + 652 * noticed / 15, 652], 10, fill=hx(ACCENT))
    d.text((84, 210), f"{noticed}/15 noticed", font=font(26, True), fill=(204, 251, 241))
    chips = [("GROUNDING", "2:06"), ("BREATHING", "2:06"), ("CARD", "0:54"), ("CLOSING", "0:54")]
    for i, (lab, val) in enumerate(chips):
        cx = 84 + i * 166
        d.rounded_rectangle([cx, 262, cx + 150, 352], 20, fill=(255, 255, 255, 14), outline=(94, 234, 212, 120), width=2)
        d.text((cx + 16, 278), lab, font=font(16, True), fill=hx(ACCENT))
        d.text((cx + 16, 302), val, font=font(32, True), fill=(255, 255, 255))
    # side cards
    cards = [("TOTAL", "6:00"), ("BREATHING CYCLES", "12"), ("INTENSITY", "8 / 10")]
    for i, (lab, val) in enumerate(cards):
        y = 180 + i * 132
        d.rounded_rectangle([804, y, 1152, y + 112], 28, fill=(255, 255, 255, 18), outline=(255, 255, 255, 45))
        d.text((834, y + 18), lab, font=font(19, True), fill=hx(ACCENT))
        d.text((834, y + 48), val, font=font(40, True), fill=(255, 255, 255))
    d.rounded_rectangle([804, 576, 1152, 690], 28, fill=(245, 158, 11, 40), outline=(245, 158, 11, 200), width=2)
    d.text((834, 596), "HIGH INTENSITY", font=font(20, True), fill=(252, 211, 77))
    d.text((834, 628), "support path · CVV 188 (BR)", font=font(19), fill=(255, 251, 235))
    return img


def main():
    os.makedirs(os.path.join(ROOT, "assets"), exist_ok=True)
    frame(0.6).save(os.path.join(ROOT, "assets", "print.png"))
    frames = [frame(i / 11) for i in range(12)]
    frames[0].save(os.path.join(ROOT, "assets", "demo.gif"), save_all=True,
                   append_images=frames[1:], duration=160, loop=0)
    print("assets ok")


if __name__ == "__main__":
    main()
