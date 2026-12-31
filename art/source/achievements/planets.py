"""Cuts planet-1.png to planet-3.png again, out of the look picture of the scene `map`, phone.
From the root: cargo x look map phone. Then here: python -I planets.py. Another picture: its path behind it.
Needed only when the map draws its planets in another way. Then the middles below are found anew, and badges.py
places the planets by their land, so its 32 are looked at again."""
import sys
from pathlib import Path
from PIL import Image

HERE = Path(__file__).parent
# A look picture shows each pixel of the game three times. Half the side of a cut, in pixels of the game.
TIMES, HALF = 3, 22
# The middle of each planet, in pixels of the game.
MIDDLES = {1: (102, 298), 2: (35, 182), 3: (190, 244)}

look = Image.open(sys.argv[1] if len(sys.argv) > 1 else HERE / "../../../.look/map-phone.png").convert("RGB")
game = look.resize((look.width // TIMES, look.height // TIMES), Image.NEAREST)
for number, (x, y) in MIDDLES.items():
    game.crop((x - HALF, y - HALF, x + HALF, y + HALF)).save(HERE / f"planet-{number}.png", optimize=True)
