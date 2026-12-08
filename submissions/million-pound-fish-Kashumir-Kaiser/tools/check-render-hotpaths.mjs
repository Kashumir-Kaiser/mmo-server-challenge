import assert from 'node:assert/strict';
import {createFrameDecoder,createTerrainMask} from '../web/wire.js';
import {arrangePlayers} from '../web/visibility.js';

function packet(op,data){
  const p=new Uint8Array(data.length+3),v=new DataView(p.buffer);
  v.setUint16(0,data.length+1,true);p[2]=op;p.set(data,3);return p;
}
const packets=[packet(129,[1,2,3]),packet(132,[4,5]),packet(177,[]),packet(130,Array.from({length:65534},(_,i)=>i&255))];
const total=new Uint8Array(packets.reduce((n,p)=>n+p.length,0));
let at=0;for(const p of packets){total.set(p,at);at+=p.length;}
const expected=packets.map(p=>[p[2],Array.from(p.subarray(3))]);
for(const sizes of [[total.length],[1,2,3,4,19,32768],[3,8,67,1000],[65535,1,1]]){
  let got=[],at=0,i=0;
  const decoder=createFrameDecoder((op,v)=>got.push([op,Array.from(new Uint8Array(v.buffer,v.byteOffset,v.byteLength))]));
  while(at<total.length){const n=sizes[i++%sizes.length];decoder.push(total.subarray(at,at+n));at+=n;}
  assert.deepEqual(got,expected);
  decoder.push(total.subarray(0,1));decoder.reset();got=[];decoder.push(total);assert.deepEqual(got,expected);
}
const decoder=createFrameDecoder(()=>{});
assert.throws(()=>decoder.push(Uint8Array.of(0,0)),RangeError);

const terrain=Array.from({length:400},(_,y)=>Array.from({length:400},(_,x)=>((x*3+y*7)&15).toString(16)).join(''));
const mask=createTerrainMask(terrain);
const old=(x,y)=>parseInt(terrain[Math.max(0,Math.min(399,y))]?.[Math.max(0,Math.min(399,x))]||"2",16);
for(let y=-1;y<=400;y++)for(let x=-1;x<=400;x++)assert.equal(mask(x,y),old(x,y));
for(const [x,y] of [[NaN,0],[1.5,3],[1,3.25],[Infinity,-Infinity]])assert.equal(mask(x,y),old(x,y));

// Independent baseline layout: exact same stable placement, overflow order,
// collision bounds and terrain predicate as the gameplay branch.
function reference(players,self,canPlace=()=>true){
  const reserved=self?[self]:[],display=[],groups=new Map();
  const offsets=[[0,0],[-1,0],[1,0],[0,-1],[0,1],[-1,-1],[1,-1],[-1,1],[1,1],[-2,0],[2,0]];
  for(const p of [...players].sort((a,b)=>a.id-b.id)){
    const sx=p.layer===1||self?.layer===1?36:22;
    let placed=false;
    for(const [i,j] of offsets){
      const dx=i*sx,dy=j*29,x=p.x+dx,y=p.y+dy;
      if((dx||dy)&&!canPlace(p,dx,dy))continue;
      if(reserved.some(other=>Math.abs(other.x-x)<(p.layer===1||other.layer===1?30:17)&&Math.abs(other.y-y)<13))continue;
      const value={...p,x,y,dx,dy};reserved.push(value);display.push(value);placed=true;break;
    }
    if(!placed){const k=Math.floor(p.x/36)+','+Math.floor(p.y/36);let g=groups.get(k);
      if(!g){g={x:p.x,y:p.y,count:0};groups.set(k,g);}g.count++;}
  }
  return {display,overflow:[...groups.values()]};
}
let seed=42;function rng(n){seed=(Math.imul(seed,1664525)+1013904223)>>>0;return seed%n;}
for(const count of [0,1,10,100,2000]){
  for(let trial=0;trial<8;trial++){
    const self={id:0,x:192,y:128,layer:trial%3};
    const players=Array.from({length:count},(_,i)=>({id:count-i,x:trial%2?192:rng(500)-50,y:trial%2?128:rng(400)-50,layer:rng(3),wx:rng(10000),wy:rng(10000)}));
    const canPlace=(p,dx,dy)=>((p.id+Math.abs(dx)+Math.abs(dy))%5)!==0;
    assert.deepEqual(arrangePlayers(players,self,canPlace),reference(players,self,canPlace));
  }
}
console.log('Frame fragmentation, all terrain cells, exact crowd layout parity passed.');
