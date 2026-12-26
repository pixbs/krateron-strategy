# Cities for the planet

Turns the capital and the towns of the kit into `kit.json`, the shapes the planet draws: the capital and eleven layouts of a town. Needs Blender 5.3 and a few seconds. Run it in this folder:

    & "C:\Program Files\Blender Foundation\Blender 5.3\blender.exe" --background --factory-startup --python-exit-code 3 --python export.py

It reads `../lab.py`, `../13/` and `town.py` here and writes `kit.json` here. The game holds a copy of it. Nobody needs Blender to build or check the game.
