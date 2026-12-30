"""Draws look/sheet.png: every picture of a text file big, in a circle at 60 points, and grey.
python -I sheet.py obsidian.txt"""
import sys
from pathlib import Path
from PIL import Image, ImageDraw

HERE = Path(__file__).parent
SPRITES = HERE / "../../../crates/kit/sprites"
# The letters of crates/kit/sprites, and four more for the tones of the five races.
TONES = {"n": "#0c0a1e", "s": "#363a82", "g": "#5f98a8", "w": "#eff9f7", "o": "#ff3b3b",
         "d": "#211f50", "t": "#4a6896", "p": "#8fbac4", "f": "#c3dcdf"}
GROUND, BIG, SMALL, GAP = "#28282c", 384, 120, 32


def sprites(path):
    found = {}
    for block in Path(path).read_text().split("\n\n"):
        head, *rows = block.strip("\n").split("\n")
        found[head.rsplit(" ", 2)[0]] = rows
    return found


def picture(rows, tones=TONES):
    im = Image.new("RGB", (len(rows[0]), len(rows)), GROUND)
    for y, row in enumerate(rows):
        for x, c in enumerate(row):
            if c in tones:
                im.putpixel((x, y), Image.new("RGB", (1, 1), tones[c]).getpixel((0, 0)))
    return im


def word(sheet, letters, text, x, y, size):
    for c in text:
        rows = letters["space" if c == " " else c]
        mark = picture(rows, {"n": TONES["w"]}).resize((len(rows[0]) * size, len(rows) * size), Image.NEAREST)
        sheet.paste(mark, (x, y))
        x += (len(rows[0]) + 2) * size


def circle(im, grey):
    # A store takes the picture at 1024 and shows it small: 60 points are 120 pixels on a phone.
    small = im.resize((1024, 1024), Image.NEAREST).resize((SMALL, SMALL), Image.LANCZOS)
    mask = Image.new("L", (SMALL * 4, SMALL * 4), 0)
    ImageDraw.Draw(mask).ellipse((0, 0, SMALL * 4 - 1, SMALL * 4 - 1), fill=255)
    return (small.convert("L").convert("RGB") if grey else small), mask.resize((SMALL, SMALL), Image.LANCZOS)


drawn = sprites(HERE / sys.argv[1])
letters = sprites(SPRITES / "letters-big.txt")
sheet = Image.new("RGB", (GAP + len(drawn) * (BIG + GAP), GAP * 6 + 78 + BIG + SMALL), GROUND)
for i, (name, rows) in enumerate(drawn.items()):
    x, im = GAP + i * (BIG + GAP), picture(rows)
    word(sheet, letters, f"{i + 1} {name.replace('-', ' ').capitalize()}", x, GAP, 2)
    sheet.paste(im.resize((BIG, BIG), Image.NEAREST), (x, GAP * 2 + 52))
    for k, grey in enumerate((False, True)):
        small, mask = circle(im, grey)
        sheet.paste(small, (x + k * (SMALL + GAP), GAP * 3 + 52 + BIG), mask)
word(sheet, sprites(SPRITES / "letters.txt"), "Below: in a circle at 60 points, and grey, as it looks before it is achieved.", GAP, GAP * 4 + 52 + BIG + SMALL, 2)
(HERE / "look").mkdir(exist_ok=True)
sheet.save(HERE / "look/sheet.png", optimize=True)
