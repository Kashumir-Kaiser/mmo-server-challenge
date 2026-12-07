"""Exercise real game sessions against a local official bridge (pip install websockets)."""
import argparse
import asyncio
from collections import defaultdict
import json
import struct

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
                    self.tick, _, self.x, self.y, _, self.layer = struct.unpack_from('<IIffBB', body)
                elif op == 177:
                    event = json.loads(body)
                    self.latest[event['type']] = event

    async def until(self, predicate):
        async with asyncio.timeout(12):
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

    async def close(self):
        await self.socket.close()
        try:
            await self.reader
        except ConnectionClosed:
            # The reference bridge closes UDP and TCP immediately on a close frame.
            pass


async def fish(crew, leader, boss=False):
    """Solve the same checks as a player. Delay receipt of the fastest input."""
    seen = set()
    kinds = set()
    for p in crew:
        p.latest.pop('payout', None)
    while 'payout' not in crew[0].latest:
        await crew[0].until(lambda: 'payout' in crew[0].latest or crew[0].latest['fight']['round'] not in seen)
        if 'payout' in crew[0].latest:
            break
        f = crew[0].latest['fight']
        seen.add(f['round'])
        kinds.add(f['kind'])
        logs = []
        for p in crew:
            earliest = 5 if p is leader else 35
            if f['kind'] == 0:
                last = next(t for t in range(earliest, 115) if abs((f['seed'] + 3*t) % 64 - 32) < 3)
                log = [[last, 0]]
            else:
                start = max(earliest, 21 if f['kind'] == 2 else 3)
                log = [[start+i, (f['seed'] // (9**i)) % 9] for i in range(3)]
            logs.append((p, log))
        last = max(log[-1][0] for _, log in logs)
        await crew[0].until(lambda: crew[0].tick >= f['start'] + last)
        for p, log in sorted(logs, key=lambda row: row[0] is leader):
            await p.act('check', round=f['round'], log=log)
            await p.act('check', round=f['round'], log=log)
    for p in crew:
        await p.until(lambda: 'payout' in p.latest)
    if boss:
        assert kinds == {0, 1, 2}
        assert crew[0].latest['payout']['weight'] == 1_000_000


async def main(url):
    players = []
    docks = defaultdict(list)
    deep = None
    try:
        for _ in range(400):
            p = await Angler.open(url)
            players.append(p)
            docks[p.x, p.y].append(p)
            if p.x == 4562.5 and p.y in (4362.5, 5612.5):
                deep = p
            group = max(docks.values(), key=len)
            if len(group) >= 6 and deep and deep not in group[:6]:
                break
        else:
            raise AssertionError('insufficient co-located players')
        owner, helper, thief, *party = group[:6]
        keep = set(group[:6] + [deep])
        await asyncio.gather(*(p.close() for p in players if p not in keep))
        players = list(keep)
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
        await deep.act('cast')
        await deep.until(lambda: 'fight' in deep.latest)
        await fish([deep], deep)
        await deep.act('harvest')
        await deep.until(lambda: deep.latest['inventory']['material'] >= 1)
        await deep.act('craft', part='blank')
        await deep.until(lambda: deep.latest['inventory']['finish'])
        await deep.until(lambda: deep.tick >= deep.latest['inventory']['finish'])
        await deep.act('claim')
        await deep.until(lambda: deep.latest['inventory']['blank'] == 1)
        await deep.core(4, 'B', 1)
        # Solid planks reject boarding. Move to Orin beside the moored ferry.
        await deep.core(2, 'ff', 1., 0.)
        await deep.until(lambda: deep.x >= 4637.5)
        await deep.core(2, 'ff', 0., 0.)
        await deep.act('travel')
        await deep.until(lambda: deep.layer == 1 and deep.x == 5000 and deep.y == 4500)
        await deep.core(4, 'B', 2)
        await deep.until(lambda: deep.layer == 2)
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
        await restored.act('sell')
        await restored.until(lambda: restored.latest['inventory']['cash'] == 10_000)
        print('All three boss phases landed, reconnect restored the trophy, sale credited exactly once.')
    finally:
        await asyncio.gather(*(p.close() for p in players), return_exceptions=True)


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('url', help='WebSocket URL of the local test bridge')
    asyncio.run(main(parser.parse_args().url))
