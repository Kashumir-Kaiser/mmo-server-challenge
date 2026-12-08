"""Generate the terrain shared by server movement, browser art and challenge bots."""
import json
from pathlib import Path

# Sector-relative cells, measured from the village square. The blue shop
# sits on pilings beside the pier. The moored ferry occupies three cells.
root = Path(__file__).resolve().parents[1]
village = json.loads((root / 'web' / 'village.json').read_text())
HOUSES = {tuple(cell) for cell in village['homes']}
TREES = {(x, y) for x, y, _ in village['trees']}

def terrain(x, y):
    dx, dy = x % 50 - 24, y % 50 - 24
    if (dx, dy) in HOUSES or (dx, dy) in TREES or (9 <= dx <= 11 and dy == -1):
        return 0
    if max(abs(dx), abs(dy)) <= 6 or (dy == 0 and 7 <= dx <= 12):
        return 1
    if (dx, dy) == (12, 1):
        return 3  # Shared boarding slip alongside the solid pier tip
    return 6 if (x - 200)**2 + (y - 200)**2 <= 32**2 else 2

rows = [''.join(str(terrain(x, y)) for x in range(400)) for y in range(400)]
(Path(__file__).resolve().parents[1] / 'terrain.txt').write_text(
    'free 3\nhotspot 2\n' + '\n'.join(rows) + '\n'
)
