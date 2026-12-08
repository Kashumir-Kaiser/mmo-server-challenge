import assert from 'node:assert/strict';
import {CENTRAL_ISLANDS,centralCell} from '../web/central-islands.js';
import {MASTERS,masterById,masterForIsland,masterPosition,masterNear,masterHomeAt} from '../web/masters.js';
import {createMasterArt} from '../web/master-art.js';
assert.equal(MASTERS.length,4);assert.equal(new Set(MASTERS.map(m=>m.id)).size,4);
let draws=0,rects=0;
const fake={fillRect(...a){assert(a.every(Number.isFinite));rects++},clearRect(){},drawImage(...a){assert(a.slice(1).every(Number.isFinite));draws++}};
globalThis.document={createElement:()=>({getContext:()=>fake})};
const art=createMasterArt();
for(const m of MASTERS){
 const i=CENTRAL_ISLANDS.find(i=>i.id===m.island),p=masterPosition(m);
 assert.equal(masterById(m.id),m);assert.equal(masterForIsland(i.id),m);
 assert.equal(centralCell(Math.floor(p.x/25),Math.floor(p.y/25)).mask,8);
 assert.equal(masterHomeAt(i.cx+m.home[0],i.cy+m.home[1]),m);
 assert.equal(masterNear(p.x,p.y,3),m);assert.equal(masterNear(p.x+44,p.y,3),m);
 assert.equal(masterNear(p.x+45,p.y,3),null);assert.equal(masterNear(p.x,p.y,1),null);assert.equal(masterNear(p.x,p.y,0),null);
 for(const t of [0,700,4100])art.drawActor(fake,m,100,100,t);
 art.drawHall(fake,m,0,0);art.portrait({width:72,height:84,getContext:()=>fake},m);art.portrait({width:48,height:56,getContext:()=>fake},m,1);
}
assert(rects>100);assert.equal(draws,24);
console.log('Four master homes, positions, proximity gates, all cached portraits and idle frames verified.');
