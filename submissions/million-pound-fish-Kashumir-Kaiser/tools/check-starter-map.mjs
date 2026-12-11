import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {STARTER_SECTORS,HARBOR_SECTORS,districtCenter,districtCell,starterAt,mainland,pierPart,isSlipCell,fishingPier,nearestDistrict,nearestHarbor,arterialRoad,FERRY_FARE,ISLAND_BOUNDS,ABYSS_CELL,ABYSS_CENTER,abyssCell,ridgeHeight,mountainCell,palmCell,beachBand,oceanRock,STARTER_TOWN,starterBlocked,starterProp,STARTER_HEAD,STARTER_CAPTAIN,STARTER_FISHING,cellCenter,COAST_ACCESS,visualTerrainMask} from '../web/world-layout.js';
import {centralMask,CENTRAL_ISLANDS,centralPort,centralShop,centralPier,centralSlip,boardingLayer,ferryDestinations} from '../web/central-islands.js';
import {practiceReefCell} from '../web/depth-ecology.js';
const map=readFileSync(new URL('../terrain.txt',import.meta.url),'utf8').trim().split(/\r?\n/),rows=map.slice(2);

assert.equal(map[0],'free B');assert.equal(map[1],'hotspot B');
assert.equal(rows.length,400);assert(rows.every(row=>row.length===400));
assert.equal(STARTER_SECTORS.length,12);assert.equal(FERRY_FARE,25);

const coastKeys=new Set(COAST_ACCESS.map(([x,y])=>y*400+x));
let zero=0,land=0,slips=0,palms=0,summits=0,beaches=0,foothills=0,deep=0,practice=0;
for(let y=0;y<400;y++)for(let x=0;x<400;x++){
  const d=districtCell(x,y),part=pierPart(x,y),dx=d?x-d.cx:999,dy=d?y-d.cy:999;
  const expected=centralMask(x,y)??(oceanRock(x,y)||starterBlocked(x,y)||part==='ferry'?0:
    part==='pier'?1:part==='slip'?3:mainland(x,y)?(mountainCell(x,y)||palmCell(x,y)?0:1):abyssCell(x,y)||practiceReefCell(x,y)?6:2);
  const actual=parseInt(rows[y][x],16);
  assert.equal(actual,coastKeys.has(y*400+x)?expected|2:expected,'Map cell '+x+','+y);
  assert.equal(visualTerrainMask(actual,x,y),expected,'Original painted cell '+x+','+y);
  if(expected===0)zero++;if(expected===1)land++;
  if(expected===3){assert(isSlipCell(x,y),'No causeway or other shared cells');slips++;}
  if(expected&1)assert(x>=ISLAND_BOUNDS.left&&y>=ISLAND_BOUNDS.top,'Free terrain must stay inside southeast island');
  if(palmCell(x,y)){assert.equal(expected,0);palms++;}
  if(mountainCell(x,y)){assert.equal(expected,0);summits++;}
  if(expected===1&&beachBand(x,y))beaches++;
  if(expected===1&&ridgeHeight(x,y)>0)foothills++;
  if(expected===6){if(practiceReefCell(x,y))practice++;else{assert(x<100&&y<100);deep++;}}
  if(arterialRoad(x,y))assert(expected&1,'Main street blocked at '+x+','+y);
}
assert(zero<=32000);assert.equal(slips,4);
for(let y=0;y<400;y+=10)for(let x=0;x<400;x+=10)assert(rows.slice(y,y+10).some(row=>/[1-9A-F]/.test(row.slice(x,x+10))));
const road=new Set(STARTER_TOWN.roads.map(([x,y])=>y*400+x)),seen=new Set(),queue=[STARTER_TOWN.roads[0]];
seen.add(queue[0][1]*400+queue[0][0]);
for(let j=0;j<queue.length;j++){const [x,y]=queue[j];for(const [a,b] of [[x-1,y],[x+1,y],[x,y-1],[x,y+1]]){const k=b*400+a;if(road.has(k)&&!seen.has(k)){seen.add(k);queue.push([a,b]);}}}
assert.equal(seen.size,road.size,'Single connected street network');
for(const [x,y,kind] of STARTER_TOWN.props){
 assert(!arterialRoad(x,y),'Prop obstructs a road');
 if(kind==='home'||kind==='cottage'){assert.equal(rows[y][x],'0');assert(arterialRoad(x,y+1),'Door does not meet road');}
 if(kind==='tree'){assert.equal(rows[y][x],'0');assert(ridgeHeight(x,y)<3);}
 if(kind==='lamp'){assert(parseInt(rows[y][x],16)&1);assert([[1,0],[-1,0],[0,1],[0,-1]].some(([a,b])=>arterialRoad(x+a,y+b)));}
}
for(const p of STARTER_TOWN.spawns){const [x,y]=p,w=cellCenter(p);assert(parseInt(rows[y][x],16)&1);assert(starterAt(w.x,w.y));assert(STARTER_TOWN.settlements.some(s=>{const h=cellCenter(s.head);return Math.hypot(w.x-h.x,w.y-h.y)<180;}));}
assert.equal(STARTER_TOWN.actors.filter(a=>a.job===4).length,3);
assert.equal(STARTER_TOWN.actors.filter(a=>a.job===3).length,3);
assert.equal(STARTER_TOWN.actors.filter(a=>a.job===0).length,4);
assert(STARTER_TOWN.actors.filter(a=>a.job===9||a.job===10).length>=4);
for(const a of STARTER_TOWN.actors)for(let j=0;j<a.path.length;j++){const [x,y]=a.path[j],[u,v]=a.path[j-1]??a.path[j];assert(x===u||y===v);for(let i=Math.min(x,u);i<=Math.max(x,u);i++)for(let b=Math.min(y,v);b<=Math.max(y,v);b++){assert(parseInt(rows[b][i],16)&1);assert(arterialRoad(i,b)||pierPart(i,b)==='pier');}}
assert(fishingPier(STARTER_FISHING.x,STARTER_FISHING.y));assert(!fishingPier(STARTER_CAPTAIN.x,STARTER_CAPTAIN.y));
// The generated beach list must match every eligible dry coastal cell.
const shoreKeys=new Set(STARTER_TOWN.shoreFishing.map(([x,y])=>y*400+x));
for(let y=244;y<=398;y++)for(let x=252;x<=395;x++){
 const eligible=visualTerrainMask(parseInt(rows[y][x],16),x,y)===1&&!STARTER_TOWN.docks.some(d=>Math.abs(y-d.row)<=3&&x>=d.start-2&&x<=d.end+2)&&[[1,0],[0,1],[-1,0],[0,-1]].some(([u,v])=>rows[y+v]?.[x+u]==='2'&&rows[y+2*v]?.[x+2*u]==='2');
 assert.equal(shoreKeys.has(y*400+x),eligible,'Shore fishing parity '+x+','+y);
}
assert.equal(rows[180][200],'2','Central open water is navigable but not diveable');
assert.equal(rows[ABYSS_CELL.y][ABYSS_CELL.x],'6');assert.equal(rows[200][200],'2');
assert(palms>=150&&summits>=400&&beaches>=2000&&foothills>=1800&&deep===3625&&practice===13);
console.log('Tropical terrain: '+palms+' solid palms, '+summits+' solid summits, '+beaches+' walkable beach cells, '+foothills+' foothill cells, '+deep+' northwest dive cells.');
console.log('One southeast starter island; three villages, '+slips+' eastern boarding slips, '+land+' dry cells and '+zero+' blocked cells. All 160,000 terrain cells match geometry.');
// Exhaustive connectivity over the actual surface/underwater masks.
const cells=rows.join('').split('').map(c=>parseInt(c,16));
function visit(mask,seeds){
 const d=new Int32Array(640000).fill(-1),q=new Int32Array(640000);
 let size=0;
 function add(cell,layer,depth){
   const id=cell*4+layer;
   if((cells[cell]&mask&(1<<layer))&&d[id]<0){d[id]=depth;q[size++]=id;}
 }
 for(const [c,l] of seeds)add(c,l,0);
 for(let k=0;k<size;k++){
   const s=q[k],c=s>>2,l=s&3,x=c%400,y=Math.floor(c/400),depth=d[s]+1;
   for(let j=0;j<4;j++)add(c,j,depth);
   if(x>0)add(c-1,l,depth);if(x<399)add(c+1,l,depth);
   if(y>0)add(c-400,l,depth);if(y<399)add(c+400,l,depth);
 }
 return {size,d};
}
const [sx,sy]=STARTER_TOWN.spawns[0];
for(const mask of [0xB,0xF]){
 const count=cells.reduce((n,c)=>n+[0,1,2,3].filter(l=>(c&mask&(1<<l))!==0).length,0);
 assert.equal(visit(mask,[[sy*400+sx,0]]).size,count);
}
const locked=cells.flatMap((c,i)=>(c&4)?[[i,1]]:[]);
const {d}=visit(0xB,locked);
for(const [x,y] of STARTER_TOWN.spawns){
 const distance=d[(y*400+x)*4]*25;
 assert(distance>=0&&distance<=10000,'Locked dive access too distant from starter spawn');
}
assert.equal(cells.filter(c=>(c&0xB)!==0).length,157751);
console.log('All free and unlocked terrain states connected; coastal dive practice reachable; 98.59% of world open to surface travel.');
