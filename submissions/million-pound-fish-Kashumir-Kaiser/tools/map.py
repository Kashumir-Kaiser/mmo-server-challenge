"""Generate Ternhaven, the single shared starter island in the southeast."""
import json
from pathlib import Path

root = Path(__file__).resolve().parents[1]
village = json.loads((root / 'web' / 'village.json').read_text())
COLS = (330, 355, 380)
ROWS = (305, 330, 355, 380)
BLOCKED = {tuple(c[:2]) for c in village['homes'] + village['trees'] + village['cottages']}

def district(x, y):
    ix, iy = (x - 318) // 25, (y - 293) // 25
    return (COLS[ix], ROWS[iy], ix == 2) if 0 <= ix < 3 and 0 <= iy < 4 else None

def mainland(x, y):
    return (316 <= x <= 391 and 291 <= y <= 393
            and max(0, 322-x, x-385) + max(0, 297-y, y-387) <= 6
            and not (x >= 387 and any(abs(y-c) <= 2 for c in ROWS)))

def terrain(x, y):
    d = district(x, y)
    if d:
        cx, cy, coastal = d
        dx, dy = x-cx, y-cy
        if (dx, dy) in BLOCKED:
            return 0
        if coastal:
            if dy == -1 and 9 <= dx <= 11:
                return 0
            if dy == 0 and 7 <= dx <= 12:
                return 1
            if dy == 1 and dx == 12:
                return 3
    return 1 if mainland(x,y) else 6 if (x-200)**2+(y-200)**2 <= 32**2 else 2

rows = [''.join(str(terrain(x, y)) for x in range(400)) for y in range(400)]
(root / 'terrain.txt').write_text('free 1\nhotspot 1\n' + '\n'.join(rows) + '\n')
