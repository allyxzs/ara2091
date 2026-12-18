#!/usr/bin/env python3
"""Generate assets/print.png and assets/demo.gif with PIL.

Mirrors the real studio UI: dark lime room, easel canvas with generative
arcs, articulated robot arm holding the brush, paint pots, work cards.
Deterministic: fixed fictional demo values, no randomness.
"""
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont

ROOT = Path(__file__).resolve().parent.parent
ASSETS = ROOT / "assets"

BG = (11, 18, 3)
PANEL = (24, 38, 10)
LINE = (63, 98, 18)
LIME = (163, 230, 53)
LIME2 = (190, 242, 100)
TEXT = (236, 252, 203)
MUTED = (169, 196, 138)
RED = (248, 113, 113)
CANVAS = (247, 254, 231)

# (id, title, overall, verdict) — same values as the demo.
ROWS = [
    ("W4", "Curated Machine Garden", 79.1, "exhibit-ready"),
    ("W1", "Arm Study in Lime", 74.8, "exhibit-ready"),
    ("W2", "Plotter Coastlines", 74.2, "exhibit-ready"),
    ("W6", "Studio Assistant Etchings", 59.8, "exhibit-with-disclosure"),
    ("W3", "Dream Harvest 400", 41.2, "rework"),
    ("W5", "First Print, Signed", 28.5, "rework"),
]


def font(size, bold=False):
    names = [
        "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf" if bold
        else "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
        "/usr/share/fonts/truetype/liberation/LiberationSans-Bold.ttf" if bold
        else "/usr/share/fonts/truetype/liberation/LiberationSans-Regular.ttf",
    ]
    for n in names:
        if Path(n).exists():
            return ImageFont.truetype(n, size)
    return ImageFont.load_default()


def studio(d, x, y, s, reach):
    """Easel canvas + robot arm, top-left (x, y), scale s, brush reach px."""
    def R(box, r, **kw):
        d.rounded_rectangle([x + box[0] * s, y + box[1] * s,
                             x + box[2] * s, y + box[3] * s], radius=r * s, **kw)
    def E(box, **kw):
        d.ellipse([x + box[0] * s, y + box[1] * s,
                   x + box[2] * s, y + box[3] * s], **kw)
    def L(p1, p2, fill, width):
        d.line([x + p1[0] * s, y + p1[1] * s, x + p2[0] * s, y + p2[1] * s],
               fill=fill, width=max(2, int(width * s)))
    L((120, 420), (190, 350), (63, 98, 18), 12)
    L((360, 420), (300, 350), (63, 98, 18), 12)
    L((240, 420), (240, 360), (63, 98, 18), 12)
    R([96, 70, 396, 362], 14, fill=CANVAS, outline=LIME, width=4)
    d.arc([x + 110 * s, y + 150 * s, x + 330 * s, y + 360 * s], 200, 340,
          fill=(101, 163, 13), width=max(3, int(13 * s)))
    d.arc([x + 130 * s, y + 110 * s, x + 390 * s, y + 330 * s], 160, 320,
          fill=LIME, width=max(3, int(10 * s)))
    E([146, 116, 214, 184], outline=(132, 204, 22), width=max(3, int(9 * s)))
    E([294, 288, 338, 332], fill=LIME)
    E([131, 101, 149, 119], fill=(54, 83, 20))
    # robot arm
    R([486, 372, 590, 420], 16, fill=(38, 61, 13))
    R([500, 336, 576, 380], 14, fill=(63, 98, 18))
    L((538, 336), (470, 220), (217, 249, 157), 30)
    E([512, 310, 564, 362], fill=LIME)
    E([527, 325, 549, 347], fill=(26, 46, 5))
    E([446, 196, 494, 244], fill=LIME)
    E([460, 210, 480, 230], fill=(26, 46, 5))
    tip = (386 - reach, 168 - reach // 2)
    L((470, 220), tip, TEXT, 22)
    E([tip[0] - 17, tip[1] - 17, tip[0] + 17, tip[1] + 17], fill=LIME2)
    L(tip, (tip[0] - 30, tip[1] - 22), (54, 83, 20), 10)
    L((tip[0] - 30, tip[1] - 22), (tip[0] - 46, tip[1] - 28), LIME, 13)
    # paint pots
    for i, color in enumerate([LIME, (101, 163, 13), CANVAS]):
        px = 96 + i * 56
        R([px, 396, px + 44, 430], 8, fill=(38, 61, 13))
        E([px + 2, 391, px + 42, 405], fill=color)


def frame(w, h, highlight=0, reach=0):
    img = Image.new("RGB", (w, h), BG)
    d = ImageDraw.Draw(img)
    d.ellipse([-w * 0.2, -h * 0.45, w * 0.45, h * 0.25], fill=(26, 46, 5))
    d.rounded_rectangle([28, 24, 300, 66], radius=21, outline=LINE, fill=PANEL)
    d.text((48, 34), "ARA 2091", font=font(22, True), fill=TEXT)
    for i, lang in enumerate(["EN", "PT", "ES"]):
        bx = w - 252 + i * 76
        d.rounded_rectangle([bx, 24, bx + 64, 66], radius=21,
                            fill=LIME if i == 0 else PANEL, outline=LINE)
        d.text((bx + 18, 34), lang, font=font(20, True),
               fill=(26, 46, 5) if i == 0 else TEXT)
    d.text((36, 86), "Autonomous Art Studio Lab", font=font(40, True), fill=TEXT)
    d.text((36, 138), "Authorship, curation and provenance for generative art",
           font=font(21), fill=MUTED)
    d.rounded_rectangle([36, 182, 640, 640], radius=28, fill=PANEL, outline=LINE)
    d.text((62, 202), "The studio canvas", font=font(24, True), fill=TEXT)
    studio(d, 62, 238, 0.86, reach)
    cx = 672
    d.rounded_rectangle([cx, 182, w - 36, 640], radius=28, fill=PANEL, outline=LINE)
    d.text((cx + 26, 202), "Work cards", font=font(24, True), fill=TEXT)
    for i, (wid, title, score, verdict) in enumerate(ROWS):
        y = 246 + i * 64
        sel = i == highlight
        d.rounded_rectangle([cx + 22, y, w - 58, y + 54], radius=16,
                            fill=(42, 66, 14) if sel else (18, 30, 6),
                            outline=LIME if sel else LINE, width=2 if sel else 1)
        d.text((cx + 40, y + 8), f"{wid} · {title}", font=font(19, True), fill=TEXT)
        d.text((cx + 40, y + 32), verdict, font=font(16),
               fill=RED if verdict == "rework" else MUTED)
        d.text((w - 140, y + 10), f"{score:.1f}", font=font(28, True), fill=LIME2)
    d.text((36, h - 44), "127.0.0.1:20910 · fictional demo data · not legal advice",
           font=font(18), fill=MUTED)
    return img


def main():
    ASSETS.mkdir(exist_ok=True)
    frame(1280, 800, highlight=0, reach=0).save(ASSETS / "print.png")
    frames = [frame(960, 600, highlight=i % len(ROWS), reach=(i % 4) * 12)
              for i in range(12)]
    frames[0].save(ASSETS / "demo.gif", save_all=True, append_images=frames[1:],
                   duration=420, loop=0)
    print("wrote", ASSETS / "print.png", "and", ASSETS / "demo.gif")


if __name__ == "__main__":
    main()
