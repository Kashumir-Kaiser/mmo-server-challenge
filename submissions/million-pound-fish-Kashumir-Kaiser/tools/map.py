"""Generate the one shared starter archipelago; no per-player terrain."""
import json
from pathlib import Path

root = Path(__file__).resolve().parents[1]
village = json.loads((root / 'web' / 'village.json').read_text())
AXES = (0, 2, 5, 7)
SECTORS = {(x, y) for x in AXES for y in AXES if x in (0, 7) or y in (0, 7)}
LINES = tuple(i * 50 + 16 for i in AXES)
BLOCKED = {tuple(c[:2]) for c in village['homes'] + village['trees'] + village['cottages']}

def mainland(dx, dy):
    return max(abs(dx), abs(dy)) <= 10 and abs(dx) + abs(dy) <= 17 and not (dx >= 7 and abs(dy) <= 2)

def causeway(x, y):
    return (x in LINES and LINES[0] <= y <= LINES[-1]) or (y in LINES and LINES[0] <= x <= LINES[-1])

def terrain(x, y):
    dx, dy = x % 50 - 24, y % 50 - 24
    if (x // 50, y // 50) in SECTORS:
        if (dx, dy) in BLOCKED or (9 <= dx <= 11 and dy == -1):
            return 0
        if mainland(dx, dy) or (dy == 0 and 7 <= dx <= 12):
            return 1
        if (dx, dy) == (12, 1):
            return 3
    if causeway(x, y):
        return 3  # raised pedestrian deck, navigable water underneath
    return 6 if (x - 200)**2 + (y - 200)**2 <= 32**2 else 2

rows = [''.join(str(terrain(x, y)) for x in range(400)) for y in range(400)]
(root / 'terrain.txt').write_text('free 1\nhotspot 1\n' + '\n'.join(rows) + '\n')
