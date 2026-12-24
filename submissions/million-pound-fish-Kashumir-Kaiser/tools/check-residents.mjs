import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {createResidents} from '../web/residents.js';
import {CENTRAL_ISLANDS,centralCell,centralPort,centralShop} from '../web/central-islands.js';
import {STARTER_TOWN,arterialRoad,pierPart,starterProp,visualTerrainMask,coastalFishingAt} from '../web/world-layout.js';
import {compileTownSchedules,townActivityPose,paintTownActivity} from '../web/town-activity.js';
import {NPCS,masterPosition} from '../web/masters.js';
import taverns from '../web/taverns.json' with {type:'json'};
import specialists from '../web/specialists.json' with {type:'json'};

const terrain=readFileSync(new URL('../terrain.txt',import.meta.url),'utf8').trim().split(/\r?\n/).slice(2);
const mask=(x,y)=>visualTerrainMask(parseInt(terrain[y][x],16),x,y);
const locals=createResidents(CENTRAL_ISLANDS);
const all=[...STARTER_TOWN.actors,...locals],schedules=compileTownSchedules(all);
assert.equal(schedules.size,all.length,'Duplicate NPC identity');
assert.equal(new Set(locals.map(n=>n.lines[0])).size,locals.length,'Duplicate greeting');
const names=all.map(n=>n.name).filter(Boolean);
assert.equal(new Set(names).size,names.length,'Duplicate resident name');
assert(locals.filter(n=>n.layer===0).length>=60);
for(const i of CENTRAL_ISLANDS)assert(locals.filter(n=>centralCell(...n.path[0])?.island===i).length>=18);

// Service anchors and every cell along each additional walk are reserved.
// Existing long-distance walkers use the other side of shared roads.
const reserved=new Set();
const marketFloor=(u,v)=>!starterProp(u,v)&&STARTER_TOWN.marketAreas.some(area=>
  area.rects.some(([x,y,w,h])=>u>=x&&u<x+w&&v>=y&&v<y+h));
function reserve({x,y}){reserved.add(Math.floor(y/25)*400+Math.floor(x/25));}
for(const i of CENTRAL_ISLANDS){reserve(centralPort(i));reserve(centralShop(i));}
for(const master of NPCS)reserve(masterPosition(master));
for(const {cell:[x,y]} of [...taverns.inns,...specialists.sites])reserved.add(y*400+x);
for(const n of STARTER_TOWN.actors)if(n.path.length===1){
  const [[x,y]]=n.path;
  reserved.add(y*400+x);
}

let positions=0;
for(const n of locals){
  assert(n.name&&n.role&&n.lines.length===2&&n.lines.every(line=>line&&line.length<100));
  assert([5,6,9,10,11,12,13].includes(n.job),'Resident should use an ordinary civilian sprite');
  const [[x,y],[X,Y]]=n.path;
  assert((x===X)!==(y===Y),'Each new route needs distinct endpoints on a straight street');
  for(let u=Math.min(x,X);u<=Math.max(x,X);u++)for(let v=Math.min(y,Y);v<=Math.max(y,Y);v++){
    assert(!reserved.has(v*400+u),n.name+' crosses a reserved stop at '+[u,v]);
    reserved.add(v*400+u);
    assert(mask(u,v)&(n.layer===3?8:1));
    assert(n.layer===3?['road','pier'].includes(centralCell(u,v)?.kind):arterialRoad(u,v)||pierPart(u,v)==='pier'||marketFloor(u,v));
  }
  const schedule=schedules.get(n.id);
  for(const leg of schedule.segments){
    if(leg.activity==='fish'){
      assert(coastalFishingAt(leg.a.x,leg.a.y,n.layer));
      assert.equal(mask(X,Y+1),2,'Pier float should land on open water');
    }
    for(let phase=leg.start+1;phase<leg.end;phase+=293){
      const pose=townActivityPose(schedule,phase-schedule.offset);
      assert.equal(pose.activity,leg.activity);
      assert(mask(Math.floor(pose.wx/25),Math.floor(pose.wy/25))&(n.layer===3?8:1));
      let bodies=0;
      paintTownActivity({fillRect(x,y,w,h){
        assert([x,y,w,h].every(Number.isInteger)&&w>0&&h>0&&this.fillStyle);
        assert(x>=-32&&x+w<=32&&y>=-34&&y+h<=38,'Prop out of bounds');
      }},{...pose,job:n.job,resident:n.kind,accent:'#aaa',step:pose.frame,px:0,py:0,activityAge:pose.age},()=>bodies++);
      assert.equal(bodies,1);
      positions++;
    }
  }
}
console.log('Verified',locals.length,'residents across seven settlements and',positions,'poses.');
