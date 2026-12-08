"""Generate Ternhaven's tropical mainland and the northwest Leviathan Trench."""
import json
from pathlib import Path

root = Path(__file__).resolve().parents[1]
village = json.loads((root / 'web' / 'village.json').read_text())
COLS = (330, 355, 380)
ROWS = (305, 330, 355, 380)
COAST_PROFILE = [[244,322,328],[249,308,344],[257,294,353],[265,283,369],[275,276,379],[285,263,386],[295,260,393],[306,267,394],[317,278,391],[327,283,394],[337,274,392],[347,260,394],[357,254,393],[367,266,394],[377,283,394],[386,299,392],[392,309,390],[395,323,383],[398,341,364]]
RIDGE_PEAKS = [[296,279,12,15],[292,300,12,16],[305,321,11,16],[294,344,13,16],[283,358,11,12]]
ABYSS_X, ABYSS_Y, ABYSS_RADIUS = 42, 42, 34
BLOCKED = {tuple(c[:2]) for c in village['homes'] + village['trees'] + village['cottages']}

def district(x, y):
    ix, iy = (x - 318) // 25, (y - 293) // 25
    return (COLS[ix], ROWS[iy], ix == 2) if 0 <= ix < 3 and 0 <= iy < 4 else None

def coast_row(y):
    if y < COAST_PROFILE[0][0] or y > COAST_PROFILE[-1][0]:
        return None
    for (a, l, r), (b, L, R) in zip(COAST_PROFILE, COAST_PROFILE[1:]):
        if a <= y <= b:
            dy, span = y-a, b-a
            return ((l*(span-dy)+L*dy)//span, (r*(span-dy)+R*dy)//span)

COAST_ROWS = [coast_row(y) for y in range(400)]

def mainland(x, y):
    bounds = COAST_ROWS[y] if 0 <= y < 400 else None
    return bool(bounds and bounds[0] <= x <= bounds[1]
                and not (x >= 387 and any(abs(y-c) <= 2 for c in ROWS)))

def ridge_height(x, y):
    if not mainland(x, y) or district(x, y):
        return 0
    height = 0
    for cx, cy, rx, ry in RIDGE_PEAKS:
        a, b = rx*rx, ry*ry
        full = a*b
        rest = full - (x-cx)**2*b - (y-cy)**2*a
        if rest > 0:
            height = max(height, 12*rest//full)
    return height

def shore_distance(x, y):
    for r in range(1, 7):
        for i in range(-r, r+1):
            if (not mainland(x+i,y-r) or not mainland(x+i,y+r)
                    or not mainland(x-r,y+i) or not mainland(x+r,y+i)):
                return r
    return 7

def palm_cell(x, y):
    return (not district(x,y) and mainland(x,y) and ridge_height(x,y)<3
            and x%3==1 and y%3==1 and 2<=shore_distance(x,y)<=6
            and (x*31+y*17)%7<5)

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
    if mainland(x,y):
        return 0 if ridge_height(x,y)>=10 or palm_cell(x,y) else 1
    return 6 if (x-ABYSS_X)**2+(y-ABYSS_Y)**2 <= ABYSS_RADIUS**2 else 2

rows = [''.join(str(terrain(x, y)) for x in range(400)) for y in range(400)]
(root / 'terrain.txt').write_text('free 1\nhotspot 1\n' + '\n'.join(rows) + '\n')
