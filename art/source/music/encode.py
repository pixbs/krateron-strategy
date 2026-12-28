"""Makes the file of a song for the game. Blender runs it, it brings the encoder:

    blender -b --factory-startup --python encode.py -- <song.wav> <song.mp3>

A song is a ring. An MP3 begins and ends a little beside the first and last sample, so a file cut at the loop point would click.
So the file holds the last second of the song before it and the first second after it. A player loops from 1 second to
1 second plus the length of the song: any stretch of just that length is seamless, wherever the decoder begins.
"""

import sys
import tempfile
import wave
from pathlib import Path

import aud

RATE, BITS = 32_000, 80_000

song, file = (Path(name) for name in sys.argv[sys.argv.index("--") + 1 :][:2])
with wave.open(str(song)) as read:
    shape, second = read.getparams(), read.getframerate() * 4
    sound = read.readframes(read.getnframes())
with tempfile.TemporaryDirectory() as folder:
    ring = Path(folder) / "ring.wav"
    with wave.open(str(ring), "wb") as write:
        write.setparams(shape)
        write.writeframes(sound[-second:] + sound + sound[:second])
    aud.Sound(str(ring)).write(str(file), RATE, 2, aud.FORMAT_S16, aud.CONTAINER_MP3, aud.CODEC_MP3, BITS, 4096)
print(f"{file.name}: {file.stat().st_size / 1e6:.2f} MB")
