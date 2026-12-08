"""Exercise real game sessions against a local official bridge (pip install websockets)."""
import argparse
import asyncio
from collections import defaultdict, deque
from pathlib import Path
import json
import struct
import math

from websockets.asyncio.client import connect
from websockets.exceptions import ConnectionClosed


class Angler:
    def __init__(self, socket):
        self.socket = socket
        self.latest = {}
        self.tick = 0
        self.seq = 0
        self.id = None
        self.reader = asyncio.create_task(self.read())

    @classmethod
    async def open(cls, url, token=None):
        player = cls(await connect(url, proxy=None))
        await player.send(1, b'\x05Reeds')
        await player.until(lambda: player.id)
        await player.act('resume', token=token)
        await player.until(lambda: 'inventory' in player.latest)
        return player

    async def read(self):
        buf = bytearray()
        async for message in self.socket:
            buf.extend(message)
            while len(buf) >= 3:
                size, op = struct.unpack_from('<HB', buf)
                if len(buf) < size + 2:
                    break
                body = buf[3:size+2]
                del buf[:size+2]
                if op == 129:
                    self.id, self.tick, self.x, self.y = struct.unpack_from('<IIff', body)
                elif op == 135:
                    tick, _, x, y, _, layer = struct.unpack_from('<IIffBB', body)
                    if tick < self.tick:
                        continue
                    if tick > self.tick and self.id:
                        assert math.hypot(x-self.x,y-self.y) <= 5*(tick-self.tick)+0.05, 'Non-core movement detected'
                    self.tick, self.x, self.y, self.layer = tick, x, y, layer
                elif op == 136:
                    self.latest['reject'] = tuple(body)
                elif op == 177:
                    event = json.loads(body)
                    self.latest[event['type']] = event

    async def until(self, predicate, timeout=12):
        async with asyncio.timeout(timeout):
            while not predicate():
                if self.reader.done():
                    await self.reader
                    raise RuntimeError('bridge closed')
                await asyncio.sleep(.02)

    async def send(self, op, body):
        await self.socket.send(struct.pack('<HB', len(body)+1, op) + body)

    async def act(self, op, **args):
        await self.send(176, json.dumps(dict(op=op, **args)).encode())

    async def core(self, op, fmt, *args):
        self.seq += 1
        await self.send(op, struct.pack('<I'+fmt, self.seq, *args))

    async def walk(self, x, y):
        # Follow an exact axis-aligned route, stopping at each waypoint.
        for axis, target in [('x', x), ('y', y)]:
            current = getattr(self, axis)
            if abs(current-target) <= 5:
                continue
            sign = 1. if target > current else -1.
            await self.core(2, 'ff', sign if axis == 'x' else 0., sign if axis == 'y' else 0.)
            await self.until(lambda: (getattr(self, axis)-target)*sign >= -2.5, timeout=12+abs(target-current)/100)
            await self.core(2, 'ff', 0., 0.)
            await asyncio.sleep(.15)

    async def close(self):
        await self.socket.close()
        try:
            await self.reader
        except ConnectionClosed:
            # The reference bridge closes UDP and TCP immediately on a close frame.
            pass

def ferry_waypoints(start, goal):
    """Four-neighbour terrain search; compact straight legs, preserve switches."""
    rows = (Path(__file__).resolve().parents[1] / 'terrain.txt').read_text().splitlines()[2:]
    cell = lambda v: max(0, min(399, int(v//25)))
    root = (cell(start[0]), cell(start[1]), start[2])
    end = (cell(goal[0]), cell(goal[1]), goal[2])
    queue = deque([root])
    prev = {root: None}
    while queue and end not in prev:
        x, y, layer = current = queue.popleft()
        neighbors = [(x-1,y,layer),(x+1,y,layer),(x,y-1,layer),(x,y+1,layer)]
        neighbors += [(x,y,l) for l in (0,1,3) if l != layer]
        for n in neighbors:
            a,b,l = n
            if 0<=a<400 and 0<=b<400 and n not in prev and int(rows[b][a],16)&(1<<l):
                prev[n] = current
                queue.append(n)
    assert end in prev, 'No physical ferry route'
    raw = []
    while end is not None:
        raw.append(end)
        end = prev[end]
    route = []
    for b in reversed(raw):
        if len(route)>=2:
            z,a = route[-2:]
            if z[2]==a[2]==b[2] and (z[0]==a[0]==b[0] or z[1]==a[1]==b[1]):
                route[-1]=b
                continue
        route.append(b)
    return [((x+.5)*25,(y+.5)*25,l) for x,y,l in route]

async def physical_ferry(player, goal):
    for x,y,layer in ferry_waypoints((player.x,player.y,player.layer),goal):
        await player.walk(x,y)
        if player.layer != layer:
            await player.core(4,'B',layer)
            await player.until(lambda:player.layer==layer)
    assert player.layer==goal[2] and math.hypot(player.x-goal[0],player.y-goal[1])<=26
    await player.core(2,'ff',0.,0.)
    await asyncio.sleep(.15)

FLOW_TEMPLATES = [[5,11,0,1,2,3,7,6,10,11,15,14,13,12,8,9,5,4],[5,11,0,4,5,1,2,3,7,6,10,11,15,14,13,9,8,12],[6,11,0,4,8,12,13,14,15,11,7,6,10,9,5,1,2,3],[4,10,1,0,4,8,12,13,14,15,11,7,3,2,6,10,9,5],[4,9,2,3,7,11,15,14,10,6,5,1,0,4,8,12,13,9],[5,11,3,2,1,0,4,8,12,13,9,5,6,7,11,15,14,10],[4,9,3,7,11,15,14,10,6,5,9,13,12,8,4,0,1,2],[4,9,4,8,12,13,14,15,11,7,3,2,6,10,9,5,1,0],[5,10,6,5,9,13,12,8,4,0,1,2,3,7,11,10,14,15],[4,10,8,12,13,14,15,11,7,6,10,9,5,4,0,1,2,3],[4,9,11,15,14,13,12,8,4,5,9,10,6,7,3,2,1,0],[4,10,14,15,11,7,3,2,1,0,4,5,6,10,9,13,12,8]]
def flow_solution(seed):
    row = FLOW_TEMPLATES[seed % len(FLOW_TEMPLATES)]
    sym = (seed // len(FLOW_TEMPLATES)) % 8
    def transform(cell):
        x, y = cell % 4, cell // 4
        if sym & 4:
            x = 3 - x
        for _ in range(sym & 3):
            x, y = 3 - y, x
        return y * 4 + x
    return [transform(c) for c in row[2:]]


def rhythm_targets(seed):
    state = seed ^ 0x9e3779b9
    previous = 12
    result = []
    for i in range(4):
        state = (state * 1664525 + 1013904223) & 0xffffffff
        zone = (state >> 16) % 12
        if zone == previous:
            zone = (zone + 1 + state % 11) % 12
        result.append([26 + i * 26 + (state >> 24) % 5, zone])
        previous = zone
    return result


async def fish(crew, leader, boss=False):
    """Solve the same checks as a player. Delay receipt of the fastest input."""
    seen = set()
    kinds = set()
    previous = None
    for p in crew:
        p.latest.pop('payout', None)
    while 'payout' not in crew[0].latest:
        await crew[0].until(lambda: 'payout' in crew[0].latest or crew[0].latest['fight']['round'] not in seen)
        if 'payout' in crew[0].latest:
            break
        f = crew[0].latest['fight']
        seen.add(f['round'])
        assert f['kind'] in (0, 2, 3, 4)
        assert f['kind'] != previous
        previous = f['kind']
        kinds.add(previous)
        logs = []
        for p in crew:
            earliest = 5 if p is leader else 35
            if f['kind'] == 0:
                last = next(t for t in range(earliest, 115) if abs((f['seed'] + 3*t) % 64 - 32) < 3)
                log = [[last, 0]]
            elif f['kind'] == 2:
                start = max(earliest, 27)
                log = [[start+i, (f['seed'] // (9**i)) % 9] for i in range(3)]
            elif f['kind'] == 3:
                log = [[earliest+2*i, c] for i, c in enumerate(flow_solution(f['seed']))]
            else:
                log = [[t if p is leader else t+5, zone] for t, zone in rhythm_targets(f['seed'])]
            logs.append((p, log))
        last = max(log[-1][0] for _, log in logs)
        await crew[0].until(lambda: crew[0].tick >= f['start'] + last)
        for p, log in sorted(logs, key=lambda row: row[0] is leader):
            await p.act('check', round=f['round'], log=log)
            await p.act('check', round=f['round'], log=log)
    for p in crew:
        await p.until(lambda: 'payout' in p.latest)
    if boss:
        # The bag carries across catches; six rounds can straddle two bags.
        assert len(kinds) >= 3
        assert crew[0].latest['payout']['weight'] == 1_000_000


async def main(url):
    players = []
    docks = defaultdict(list)
    deep = None
    try:
        for _ in range(400):
            p = await Angler.open(url)
            players.append(p)
            # Use only the four real eastern quay districts for fishing fixtures.
            if p.x != 9512.5:
                continue
            docks[p.x, p.y].append(p)
            group = max(docks.values(), key=len)
            if len(group) >= 6 and len(docks) >= 2:
                deep = next(p for p in players if p.x == 9512.5 and p not in group)
                break
        else:
            raise AssertionError('insufficient co-located players')
        owner, helper, thief, *party = group[:6]
        keep = set(group[:6] + [deep])
        await asyncio.gather(*(p.close() for p in players if p not in keep))
        players = list(keep)
        assert all(not p.latest['inventory']['boat'] for p in players)
        await asyncio.gather(*(p.walk(p.x+200,p.y) for p in group[:6]))
        for partner, invited in [(helper, True), (thief, False)]:
            owner.latest.pop('fight', None)
            await owner.act('cast')
            await owner.until(lambda: 'fight' in owner.latest)
            if invited:
                await owner.act('invite', target=partner.id)
                await partner.until(lambda: 'invite' in partner.latest)
            await partner.act('join', target=owner.id)
            await owner.until(lambda: len(owner.latest['fight']['members']) == 2)
            await fish([owner, partner], partner)
            expected = owner if invited else partner
            assert owner.latest['payout']['winner'] == expected.id
            assert expected.latest['inventory']['count'] == 1
            loser = partner if invited else owner
            assert loser.latest['payout']['cash'] > 0
        await owner.act('cast')
        for p in [helper, thief, *party[:2]]:
            p.latest.pop('invite', None)
            await owner.act('invite', target=p.id)
            await p.until(lambda: 'invite' in p.latest)
            await p.act('join', target=owner.id)
            await p.until(lambda: any(m[0] == p.id and m[1] == 2 for m in p.latest.get('fight', {}).get('members', [])))
        await party[-1].act('join', target=owner.id)
        await party[-1].until(lambda: 'full' in party[-1].latest.get('notice', {}).get('text', ''))
        await owner.core(2, 'ff', 1., 0.)
        await owner.until(lambda: 'ended' in owner.latest)
        print('Helper protected owner, faster thief won, full party defended, movement cancelled, duplicate checks paid once.', flush=True)
        hx, hy = deep.x-612.5, deep.y-612.5
        # Accept on the green, then walk back along the main road to fish.
        await deep.walk(hx+562.5,hy+612.5)
        await deep.walk(hx+562.5,hy+687.5)
        await deep.walk(hx+537.5,hy+687.5)
        await deep.act('first_fish',turn_in=False)
        await deep.until(lambda: deep.latest['inventory']['quest']=='active')
        await deep.walk(hx+562.5,hy+687.5)
        await deep.walk(hx+562.5,hy+612.5)
        await deep.walk(hx+887.5,hy+612.5)
        await deep.act('travel',destination=4,order=deep.latest['inventory']['ferry_order'])
        await deep.until(lambda: 'Complete Old Tern' in deep.latest.get('notice',{}).get('text',''))
        await deep.walk(hx+912.5,hy+612.5)
        await deep.walk(hx+912.5,hy+637.5)
        await deep.core(4,'B',1)
        await deep.until(lambda: deep.latest.get('reject')==(4,17))
        assert deep.layer==0
        await deep.walk(hx+912.5,hy+612.5)
        await deep.act('cast')
        await deep.until(lambda: 'fight' in deep.latest)
        await fish([deep], deep)
        await deep.until(lambda: deep.latest['inventory']['quest']=='ready')
        assert not deep.latest['inventory']['boat']
        await deep.walk(hx+562.5,hy+612.5)
        await deep.walk(hx+562.5,hy+687.5)
        await deep.walk(hx+537.5,hy+687.5)
        await deep.act('first_fish',turn_in=True)
        await deep.until(lambda: deep.latest['inventory']['boat'])
        await deep.walk(hx+562.5,hy+687.5)
        await deep.walk(hx+562.5,hy+612.5)
        await deep.walk(hx+812.5,hy+612.5)
        await deep.act('craft',part='blank')
        await deep.until(lambda: deep.latest['inventory']['finish'])
        await deep.until(lambda: deep.tick>=deep.latest['inventory']['finish'])
        await deep.act('claim')
        await deep.until(lambda: deep.latest['inventory']['deep'])
        while deep.latest['inventory']['cash']<25:
            if deep.latest['inventory']['count']==0:
                deep.latest.pop('fight',None)
                await deep.act('cast')
                await deep.until(lambda:'fight' in deep.latest)
                await fish([deep],deep)
            count=deep.latest['inventory']['count']
            await deep.act('sell')
            await deep.until(lambda:deep.latest['inventory']['count']<count)
        cash=deep.latest['inventory']['cash']
        await deep.walk(hx+887.5,hy+612.5)
        start=(deep.x,deep.y,deep.layer)
        order=deep.latest['inventory']['ferry_order']
        await deep.act('travel',destination=4,order=order)
        await deep.until(lambda: deep.latest['inventory']['ferry_ticket']==4)
        assert (deep.x,deep.y,deep.layer)==start, 'Ticket purchase must not teleport'
        assert deep.latest['inventory']['cash']==cash-25
        await deep.act('travel',destination=4,order=order)
        await asyncio.sleep(.3)
        assert deep.latest['inventory']['cash']==cash-25, 'Duplicate ticket charged twice'
        await deep.act('finish_travel',order=order+1,cancel=False)
        await asyncio.sleep(.3)
        assert deep.latest['inventory']['ferry_ticket']==4, 'Remote arrival accepted'
        await physical_ferry(deep,(5537.5,2312.5,3))
        await deep.act('finish_travel',order=order+1,cancel=False)
        await deep.until(lambda:deep.latest['inventory']['ferry_ticket'] is None)
        print('Physical ferry crossing, duplicate ticket and destination arrival verified.',flush=True)
        # Central land is locked layer 3, connected to the sea only at slips.
        await deep.core(4, 'B', 2)
        await deep.until(lambda: deep.latest.get('reject')==(4,16))
        await deep.walk(5587.5,2312.5)
        await deep.walk(5587.5,2337.5)
        await deep.core(4,'B',1)
        await deep.until(lambda:deep.layer==1)
        # Clear the island's east coast before sailing north.
        await deep.walk(5712.5,2337.5)
        for target_y in [1837.5,1337.5,1050]:
            await deep.walk(5712.5,target_y)
        for target_x in [5212.5,4712.5,4212.5,3712.5,3212.5,2712.5,2212.5,1712.5,1212.5,1050]:
            await deep.walk(target_x,1050)
        await deep.core(4, 'B', 2)
        await deep.until(lambda: deep.layer == 2)
        deep.latest.pop('fight',None)
        await deep.act('cast')
        await deep.until(lambda: deep.latest['fight']['weight'] == 1_000_000)
        await fish([deep], deep, boss=True)
        token = deep.latest['token']['token']
        await deep.close()
        players.remove(deep)
        await asyncio.sleep(.25)
        restored = await Angler.open(url, token)
        players.append(restored)
        assert restored.latest['inventory']['fish'][0] == 1_000_000
        assert restored.latest['inventory']['boat'] and restored.latest['inventory']['deep']
        balance=restored.latest['inventory']['cash']
        await restored.walk(restored.x+200,restored.y)
        await restored.act('sell')
        await restored.until(lambda: restored.latest['inventory']['cash'] == balance+10_000)
        print('All three boss phases landed, reconnect restored the trophy, sale credited exactly once.')
    finally:
        await asyncio.gather(*(p.close() for p in players), return_exceptions=True)


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('url', help='WebSocket URL of the local test bridge')
    asyncio.run(main(parser.parse_args().url))
