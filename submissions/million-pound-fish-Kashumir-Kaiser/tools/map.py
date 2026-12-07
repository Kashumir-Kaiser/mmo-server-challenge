"""Generate the archipelago. The bridge serves this same map to the browser."""
from pathlib import Path
root = Path(__file__).resolve().parents[1]
rows = []
for y in range(400):
    row = []
    for x in range(400):
        dx, dy = x % 50 - 24, y % 50 - 24
        mask = 6 if (x-200)**2 + (y-200)**2 <= 32**2 else 2
        if abs(dx) + abs(dy) <= 6:
            mask = 1
        if dy == 0 and 3 <= dx <= 8:
            mask = 3
        row.append(format(mask, 'X'))
    rows.append(''.join(row))
(root/'terrain.txt').write_text('free 3\nhotspot 2\n'+'\n'.join(rows)+'\n')
