"""The characters of Japanese, Korean and Chinese for `crates/kit/sprites`: only those that our words use, their upright
strokes made as wide as ours. One file for each file of words: `letters-ja/flint.txt` for `words/ja/flint.txt`. The rules: docs/letters.md.

    python3 art/source/letters/characters.py <folder> [language ...]

<folder>: the unpacked `fusion-pixel-font-12px-proportional-bdf-v2026.11.10.zip` of
https://github.com/TakWolf/fusion-pixel-font/releases/tag/2026.11.10
sha256 a578bd89ef70f7b17dd8208046de12e70925a4fbda7142242c03de6d8334a275
Run it again when a line of these languages changes: a test names each character that is missing.
"""
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
# Our name of a language, and that of its drawings in the font.
LANGUAGES = {"ja": "ja", "ko": "ko", "zh-Hans": "zh_hans", "zh-Hant": "zh_tw"}
# These have a drawing of ours too, but among characters without blanks they are as wide as those.
WIDE = "…—“”‘’·"
SIDE = 11


def used(language, file):
    """All characters of a file of words that are not ours."""
    lines = file.read_text("utf8").splitlines()
    text = "".join(line.split(": ", 1)[-1] for line in lines if not line.startswith("#"))
    wide = "" if language == "ko" else WIDE
    return {character for character in text if ord(character) >= 0x2E80 or character in wide}


def load(file, wanted):
    """The rows of these characters, 11 wide and 13 high: row 2 is the top of our capitals, row 10 stands on the line."""
    drawn = {}
    for block in file.read_text("utf8").split("STARTCHAR ")[1:]:
        lines = block.split("\n")
        head = {name: value.split() for name, _, value in (line.partition(" ") for line in lines)}
        character = chr(int(head["ENCODING"][0]))
        if character not in wanted:
            continue
        wide, high, left, low = map(int, head["BBX"])
        assert int(head["DWIDTH"][0]) == SIDE + 1 and left >= 0 and left + wide <= SIDE, f"{character} is wider"
        start = lines.index("BITMAP") + 1
        grid = [[False] * SIDE for _ in range(13)]
        for y, row in enumerate(lines[start:start + high]):
            bits = f"{int(row, 16):0{4 * len(row)}b}"
            for x in range(wide):
                grid[11 - low - high + y][left + x] = bits[x] == "1"
        drawn[character] = grid
    return drawn


def areas(grid):
    """How many free areas there are, the one outside too."""
    free = {(x, y) for y in range(15) for x in range(SIDE + 2)}
    free -= {(x + 1, y + 1) for y, row in enumerate(grid) for x, ink in enumerate(row) if ink}
    count = 0
    while free:
        count, ends = count + 1, [free.pop()]
        while ends:
            x, y = ends.pop()
            for near in ((x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)):
                if near in free:
                    free.remove(near)
                    ends.append(near)
    return count


def heavier(grid):
    """Each upright stroke of 3 pixels or more 2 wide, whole or not at all, where 1 pixel stays free beside it."""
    thin = grid
    for x in range(SIDE):
        column = "".join("#" if row[x] else " " for row in thin)
        y = 0
        for stroke in column.split(" "):
            run, y = range(y, y + len(stroke)), y + len(stroke) + 1
            ink = lambda at, row: 0 <= at < SIDE and grid[row][at]
            # The short step between two level strokes, as in `를`, would be a block.
            is_step = any(2 * sum(ink(x + side, row) for row in run) > len(run) for side in (1, -1))
            if len(run) < 3 or is_step:
                continue
            for near, far in ((x + 1, x + 2), (x - 1, x - 2)):
                # A tick of one pixel would be swallowed: `하` became `히`.
                if 0 <= near < SIDE and all(ink(near, row) == ink(far, row) for row in run):
                    wider = [[ink or at == near and y in run for at, ink in enumerate(row)] for y, row in enumerate(grid)]
                    if areas(wider) == areas(grid):
                        grid = wider
                        break
    return grid


def main(folder, languages):
    for language in languages or LANGUAGES:
        words = ROOT / "crates/game/words"
        files = {f"{language}.txt": words / f"{language}.txt"}
        files |= {f"{language}/{file.name}": file for file in sorted((words / language).glob("*.txt"))}
        uses = {name: used(language, file) for name, file in files.items()}
        wanted = set().union(*uses.values())
        drawn = load(Path(folder) / f"fusion-pixel-12px-proportional-{LANGUAGES[language]}.bdf", wanted)
        missing = "".join(sorted(wanted - drawn.keys()))
        print(f"{language}: {len(drawn)} characters" + (f", the font has no {missing}" if missing else ""))
        rows = lambda grid: "\n".join("".join("n" if ink else "." for ink in row) for row in grid)
        sprites = {name: f"{name} {SIDE} 13\n{rows(heavier(grid))}\n" for name, grid in drawn.items()}
        for name, own in uses.items():
            file = ROOT / f"crates/kit/sprites/letters-{name}"
            file.parent.mkdir(exist_ok=True)
            file.write_text("\n".join(sprites[one] for one in sorted(own & drawn.keys())), "utf8", newline="\n")


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2:])
