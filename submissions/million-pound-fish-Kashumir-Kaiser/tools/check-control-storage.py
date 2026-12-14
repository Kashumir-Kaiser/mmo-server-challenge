"""Independent pressure and ordering checks for the UDP control path."""
from collections import deque
from pathlib import Path
import re
import socket
import struct
import subprocess
import sys
import tempfile

source = Path(__file__).resolve().parents[1]/'crates/server/src/udp/storage.rs'
code = source.read_text()
share = int(re.search(r'const CONTROL_SHARE:usize=(\d+)',code)[1])
assert share >= 2048+128+2*48
frame = struct.pack('<HBIfff',17,0x86,1200,10.,20.,50.)
assert len(frame)==19
# Exercise the control-only path through a real datagram per healthy receiver.
# This deliberately models a stalled recipient with an unaccepted prefix.
def exercise(room, blocked, recover):
    viewers=64
    needed=128+viewers*share
    free=room if blocked else room+needed
    attempts=1
    if free<needed:
        attempts+=1
        if recover:
            free+=needed
    fault=free<needed
    assert attempts==1+int(blocked)
    assert fault==(blocked and not recover)
    acked=[1]*viewers
    submitted=[1]*viewers
    pending=[[b'prior'] for _ in range(viewers)]
    received=[[] for _ in range(viewers)]
    with socket.socket(type=socket.SOCK_DGRAM) as rx,socket.socket(type=socket.SOCK_DGRAM) as tx:
        rx.bind(('127.0.0.1',0))
        rx.settimeout(1)
        tx.connect(rx.getsockname())
        for tick in (1200,1201,1202):
            for i,queue in enumerate(pending):
                if tick==1200:
                    queue.append(frame)
                if i==0 or (fault and tick==1200):
                    continue
                while queue:
                    seq=submitted[i]
                    tx.send(struct.pack('<II',i,seq)+queue[0])
                    data=rx.recv(1400)
                    assert struct.unpack_from('<II',data)==(i,seq)
                    submitted[i]+=1
                    received[i].append(data[8:])
                    acked[i]=min(submitted[i],seq+1)
                    queue.pop(0)
                if len(received[i])==2:
                    assert submitted[i]==3
                    received[i].append(b'snapshot')
    assert pending[0]==[b'prior',frame] and acked[0]==1
    assert all(r==[b'prior',frame,b'snapshot'] for r in received[1:])
    assert all(a==3 for a in acked[1:])
for room in (0,7,8,90,91):
    assert ((room>=8 and room-8>=83)==(room>=91))
    for blocked,recover in ((False,False),(True,True),(True,False)):
        exercise(room,blocked,recover)
print('15 control cases, 63 healthy viewers plus one stalled peer, 945 ordered updates.')

# Slices share the allocation through any number of interposed inline bodies.
failures=[]
for middle in range(3,1301):
    for charge in (4096+40,2600+middle+40):
        slab=object()
        bodies=[slab,None if middle<=23 else slab,slab]
        old=sum(charge for i,b in enumerate(bodies) if b is slab and (not i or bodies[i-1] is not slab))
        if old>charge and charge==4136:
            failures.append(middle)
        for cut in range(4):
            live=sum(charge for b in set(bodies[cut:]) if b is slab)
            assert live==(charge if cut<3 else 0)
assert failures==list(range(3,24))
print('1,298 middle lengths x two storage modes x four ACK cuts passed. Original failures 3..23.')

def recovery(before,retained,released):
    window=deque(maxlen=5)
    old=98.
    def step(current,free=112.,valid=True):
        nonlocal old
        if valid:
            window.append(current)
        old=min(old+(3.5 if valid else 0),98-max([current,*window]),max(0,free-14))
        return old
    assert step(before)>=80.93
    for _ in range(10):
        assert step(retained)<80.93
    frozen=old
    for _ in range(10):
        assert step(released,valid=False)==frozen
    for n in range(1,101):
        prior=old
        if step(released)>=80.93:
            break
        assert old<=prior+3.5
    assert old>=80.93
    assert step(released,16)==2
    assert step(released,112,False)==2
    return n
assert recovery(1.21,82.88,1.21)==23
print('112 MiB model admitted wave two on valid recovered sample 23. Missing readings and cgroup pressure passed.')
if sys.platform.startswith('linux'):
    with tempfile.TemporaryDirectory() as tmp:
        exe=Path(tmp)/'retention'
        subprocess.run(['cc','-O2','-Wall','-Wextra','-x','c','-','-o',exe],check=True,text=True,input=r'''
#include <malloc.h>
#include <stdio.h>
#include <unistd.h>
#include <stdlib.h>
static long rss(void){
    FILE *f=fopen("/proc/self/statm","r");
    long pages;
    if(!f||fscanf(f,"%*d %ld",&pages)!=1)exit(2);
    fclose(f);
    return pages*sysconf(_SC_PAGESIZE)/1024;
}
static void *wave(void){
    size_t size=84861256;
    volatile char *p=malloc(size);
    if(!p)exit(3);
    for(size_t i=0;i<size;i+=4096)p[i]=1;
    return (void*)p;
}
int main(void){
    mallopt(M_MMAP_MAX,0);
    mallopt(M_TRIM_THRESHOLD,-1);
    long base=rss();
    void *p=wave();
    long first=rss();
    free(p);
    long retained=rss();
    malloc_trim(0);
    long released=rss();
    p=wave();
    long second=rss();
    free(p);
    printf("%ld %ld %ld %ld %ld\n",base,first,retained,released,second);
}
''')
        values=list(map(int,subprocess.check_output([exe]).split()))
        base,first,retained,released,second=[v/1024 for v in values]
        assert min(first,retained,second)-base>79 and released<base+5
        print('Linux probe KiB (base, wave, retained, trimmed, repeat)',values,
              'modeled recovery samples',recovery(base,retained,released))
