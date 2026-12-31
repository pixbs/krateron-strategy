"""Cuts planet-1.png to planet-3.png again: python -I planets.py. They come out the same to the pixel, at any time.
map.png is the look picture of the scene `map`, phone, of 2026-12-29, at the size of the game. It was never in
the repository at its full size, and the map of today draws another picture: the 32 are approved, so they stay.
A new planet for a picture: its middle below, from map.png. From the map of today: `cargo x look map phone`,
then python -I planets.py <its look picture>, with the middles found anew and all 32 looked at again."""
import sys
from pathlib import Path
from PIL import Image

HERE = Path(__file__).parent
# The map on a phone, in pixels of the game. A look picture shows each of them several times.
WIDE = 260
# The middle of each planet, and half the side of a cut.
MIDDLES, HALF = {1: (102, 298), 2: (35, 182), 3: (190, 244)}, 22

look = Image.open(sys.argv[1] if len(sys.argv) > 1 else HERE / "map.png").convert("RGB")
times = look.width // WIDE
game = look.resize((WIDE, look.height // times), Image.NEAREST)
for number, (x, y) in MIDDLES.items():
    game.crop((x - HALF, y - HALF, x + HALF, y + HALF)).save(HERE / f"planet-{number}.png", optimize=True)
