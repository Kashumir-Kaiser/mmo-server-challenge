"""Independent finite checks for the current, packet and deadline models."""
import hashlib, json, struct
from collections import Counter
from itertools import product
from math import hypot, ceil
from pathlib import Path

root = Path(__file__).resolve().parents[1]
def read(name):
    return (root / name).read_text()
if not __debug__:
    raise RuntimeError("Checks require Python assertions")
cfg = json.loads(read('data/core.json'))
for section, values in {'world':dict(size=10000,tick_hz=20,speed=100,near=50,aoi=150,aoi_keep=155,far_every=4),
                        'terrain':dict(cell=25,grid=400,layers=4),
                        'hotspot':dict(every_ticks=1200,radius=200,margin=500,max_jump=3000)}.items():
    assert values.items() <= cfg[section].items()
rust = read('crates/server/src/game/current.rs')
proof = read('verified/Current.lean')
for fragment in ('52usize..10000','step_by(140)','step_by(160)','52+80*(j%2)',
                 '[1625,4625,7625]', '450*450..=3900*3900','abs_diff(4775)',
                 'phase>=1196','tick>=1200&&phase<700','self.safe<8','peak>=143',
                 'max(0.)','2500.125','2499.875'):
    assert fragment in rust, fragment
for fragment in ('t % 1200','1196 ≤ phase t','phase t < 700','min (n+1) 8',
                 '6430776000','1028966400','308874','26773','66000000','22937600'):
    assert fragment in proof, fragment
for f, parts in [('crates/common/src/map.rs',['if d<best.0','(0..self.cells.len()).filter']),
                 ('crates/server/src/udp/port_queue.rs',['P:usize=16','DEPTH:usize=4','LIMIT:usize=256*DGRAM_MAX']),
                 ('config/threshold.env',['TIDE_CURRENT=on','TIDE_PORT_PIPELINE=on'])]:
    assert all(p in read(f) for p in parts)
header,hot,*rows=read('terrain.txt').splitlines()
surface=json.loads(read('web/surface.json'))
assert (header,hot)==('free 3','hotspot 2')
assert all(len(a)==400 and all(len(r)==400 for r in a) for a in [rows,surface])
masks=''.join(rows)
kinds=''.join(surface)
assert Counter(masks)=={'1':156314,'3':48,'5':3638}
assert set(kinds)==set('WVPDSsdLCRF')
assert all(m=={'P':'3','V':'5'}.get(k,'1') for m,k in zip(masks,kinds))
anchors=[(i%400,i//400) for i,c in enumerate(masks) if c=='3']
expected=[(x+a,y) for y in range(189,193) for x in (63,183,303) for a in range(4)]
assert anchors==expected
# A spanning tree over all layer-0 cells (left, else up) plus one
# vertical edge per other legal state. Each edge decreases this rank.
states=0
for i,m in enumerate(map(int,masks)):
    assert m&1
    if i:
        parent=i-1 if i%400 else i-400
        assert parent<i and int(masks[parent])&1
    for l in range(4):
        if m&(1<<l):
            states+=1
            if l: assert l in (1,2) and m&1
            for target in range(4):
                for unlocked in (False,True):
                    result=16 if not m&(1<<target) else 17 if target==2 and not unlocked else 0
                    assert (result==0)==(target==0 or (m==3 and target==1) or (m==5 and target==2 and unlocked))
assert states==163686
# Every representable f32 straddling a boundary in the closed world.
# Monotonic division and truncation cover the intervening intervals.
def single(x):
    return struct.unpack('<f',struct.pack('<f',x))[0]
for t in range(0,10001,25):
    bits=struct.unpack('<I',struct.pack('<f',t))[0]
    for b in range(max(0,bits-1),bits+2):
        x=struct.unpack('<f',struct.pack('<I',b))[0]
        if 0<=x<=10000:
            assert min(399,int(single(x/25)))==min(399,int(x//25)),(t,x)
# A horizontal displacement of at most 3000 plus a generous f64 guard
# cannot reach the far site. Pair every far-center candidate with its
# nearer same-row candidate. Squared-distance margins are huge even
# after allowing 0.01 units for reflection and comparison error.
for c,r in anchors:
    if c>=303:
        assert (c-120,r) in anchors and (c+0.5)*25-1500>4675.01
    if c<67:
        assert (c+120,r) in anchors and (c+0.5)*25+1500<4574.99
assert hypot(3087.5,87.5)+1e-6<3088.74
assert hypot(2350.01,100.01)<2999.99 and 3650>3000.01
assert 4725-3000.01>500 and 4825+3000.01<9500
# Every half-unit jitter box is contained in open water. Check all
# crossed rows/columns, including boxes straddling a cell boundary.
sites=[]
for j,y in enumerate(range(52,10000,140)):
    for x in range(52+80*(j%2),10000,160):
        cols=range((2*x-3)//50,(2*x+3)//50+1)
        lines=range((2*y-3)//50,(2*y+3)//50+1)
        if all(surface[v][u]=='W' for u,v in product(cols,lines)):
            sites.append((x,y))
            assert min(x,y)>=2 and max(x,y)<=9998
counts=[]
for cx in (1625,4625,7625):
    fleet=[p for p in sites if 450<=hypot(p[0]-cx,p[1]-4775)<=3900]
    counts.append(len(fleet))
    assert len(set(fleet))==len(fleet)
    for i,(x,y) in enumerate(fleet):
        for a,b in fleet[:i]:
            if y-b>160:continue
            assert hypot(max(0,abs(a-x)-3),max(0,abs(b-y)-3))>155
assert counts==[1437,1887,1433]
assert 3900+51.5*2**0.5<3973
print('Map',states,'states, fleet',counts,'anchors',len(anchors),'SHA256',hashlib.sha256(masks.encode()).hexdigest())
# Exact pooled samples. Each representative stands for 5500 connections.
def replay(swap):
    hist=Counter()
    for first in [10,40]:
        stamp=debt=0
        last=current=10**9
        for t in range(6000):
            w=70 if 100<=t<104 else 40 if 244<=t<252 else 50
            offset=50-first if swap and 104<=t<244 else first
            value=debt+offset
            if t-stamp>=600:stamp,last,current=t,current,10**9
            current=min(current,value)
            hist[1+min(2000,value-min(last,current))]+=5500
            debt=max(0,debt+w-50)
    n=sum(hist.values())
    assert n==66000000
    return [next(b for b in sorted(hist) if sum(v for k,v in hist.items() if k<=b)>=(p*n+99)//100) for p in (95,99)]
assert replay(False)==[1,81] and replay(True)==[1,111]
for n,target in [(4400,257259200),(8000,850544000),(8800,1028966400),(11000,1607738000),(22000,6430776000)]:
    assert n*(13*(n-1)+30*ceil((n-1)/105)+21)==target
assert 13*142*141<256*1024<13*143*142
assert 13*4*142*141<2**20<13*568*567
print('Both 66M-sample schedules, UDP floors and boundary crowd passed.')

# Independent models. The Rust tests also compare actual emitted bytes.
def planned(room,rows):
    first=min(rows,max(0,room-9)//13)
    if first:
        room-=9+13*first
    extra=(rows-first+104)//105
    if extra:
        room=1379-9-13*(rows-first-105*(extra-1))
    return 1+extra+(room<21)

def packed(room,rows):
    segments=1
    while rows:
        if room<22:
            segments+=1
            room=1379
        take=min(rows,(room-9)//13)
        room-=9+13*take
        rows-=take
    return segments+(room<21)

cases=0
for room in range(1380):
    for rows in (0,1,2,102,103,104,105,106,208,209,210,211,4199,4200,21999,26773,26774):
        assert planned(room,rows)==packed(room,rows)
        cases+=1
assert planned(1379,26773)==255 and planned(1379,26774)==256
# Every possible ready subset on both parity lanes and every starting
# cursor. A blocked first socket stays ready at every subsequent turn.
cycles=0
for lane in range(2):
    for mask in range(1,256):
        ready={lane+2*i for i in range(8) if mask>>i&1}
        for cursor in range(16):
            order=sorted(ready,key=lambda p:(p-cursor)%16)
            actual=[]
            for _ in range(2*len(ready)):
                while cursor not in ready:
                    cursor=(cursor+1)%16
                actual.append(cursor)
                cursor=(cursor+1)%16
            assert actual==order*2
            cycles+=1
# All pair permutations cover exactly the twelve unsplit ranks.
from itertools import permutations
for ranks in permutations(range(6)):
    jobs=[j for i in ranks for j in (4+i,15-i)]+[0,1,2,3]
    assert sorted(jobs)==list(range(16))
    assert set(jobs[12:])==set(range(4))
assert Counter(p%4 for p in range(16))=={k:4 for k in range(4)}
print(cases,'packet layouts,',cycles,'ready-lane rotations, 720 split schedules passed.')
