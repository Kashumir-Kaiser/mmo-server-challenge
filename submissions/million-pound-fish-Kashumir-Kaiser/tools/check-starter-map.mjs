import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {STARTER_SECTORS,HARBOR_SECTORS,districtCenter,districtCell,starterAt,mainland,pierPart,isSlipCell,fishingPier,nearestDistrict,nearestHarbor,arterialRoad,FERRY_FARE,ISLAND_BOUNDS,ABYSS_CELL,ABYSS_CENTER,abyssCell,ridgeHeight,mountainCell,palmCell,beachBand,oceanRock,STARTER_TOWN,starterBlocked,starterProp,STARTER_HEAD,STARTER_CAPTAIN,STARTER_FISHING,cellCenter} from '../web/world-layout.js';
import {centralMask,CENTRAL_ISLANDS,centralPort,centralShop,centralPier,centralSlip,boardingLayer,ferryDestinations} from '../web/central-islands.js';
const map=readFileSync(new URL('../terrain.txt',import.meta.url),'utf8').trim().split(/\r?\n/),rows=map.slice(2);

assert.equal(map[0],'free 1');assert.equal(map[1],'hotspot 1');
assert.equal(rows.length,400);assert(rows.every(row=>row.length===400));
assert.equal(STARTER_SECTORS.length,12);assert.equal(FERRY_FARE,25);

let zero=0,land=0,slips=0,palms=0,summits=0,beaches=0,foothills=0,deep=0;
for(let y=0;y<400;y++)for(let x=0;x<400;x++){
  const d=districtCell(x,y),part=pierPart(x,y),dx=d?x-d.cx:999,dy=d?y-d.cy:999;
  const expected=centralMask(x,y)??(oceanRock(x,y)||starterBlocked(x,y)||part==='ferry'?0:
    part==='pier'?1:part==='slip'?3:mainland(x,y)?(mountainCell(x,y)||palmCell(x,y)?0:1):abyssCell(x,y)?6:2);
  assert.equal(parseInt(rows[y][x],16),expected,'Map cell '+x+','+y);
  if(expected===0)zero++;if(expected===1)land++;
  if(expected===3){assert(isSlipCell(x,y),'No causeway or other shared cells');slips++;}
  if(expected&1)assert(x>=ISLAND_BOUNDS.left&&y>=ISLAND_BOUNDS.top,'Free terrain must stay inside southeast island');
  if(palmCell(x,y)){assert.equal(expected,0);palms++;}
  if(mountainCell(x,y)){assert.equal(expected,0);summits++;}
  if(expected===1&&beachBand(x,y))beaches++;
  if(expected===1&&ridgeHeight(x,y)>0)foothills++;
  if(expected===6){assert(x<100&&y<100);deep++;}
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
 if(kind==='lamp'){assert.equal(rows[y][x],'1');assert([[1,0],[-1,0],[0,1],[0,-1]].some(([a,b])=>arterialRoad(x+a,y+b)));}
}
for(const p of STARTER_TOWN.spawns){const [x,y]=p,w=cellCenter(p);assert.equal(rows[y][x],'1');assert(starterAt(w.x,w.y));assert(STARTER_TOWN.settlements.some(s=>{const h=cellCenter(s.head);return Math.hypot(w.x-h.x,w.y-h.y)<180;}));}
assert.equal(STARTER_TOWN.actors.filter(a=>a.job===4).length,3);
assert.equal(STARTER_TOWN.actors.filter(a=>a.job===3).length,3);
assert.equal(STARTER_TOWN.actors.filter(a=>a.job===0).length,4);
assert(STARTER_TOWN.actors.filter(a=>a.job===9||a.job===10).length>=4);
for(const a of STARTER_TOWN.actors)for(let j=0;j<a.path.length;j++){const [x,y]=a.path[j],[u,v]=a.path[j-1]??a.path[j];assert(x===u||y===v);for(let i=Math.min(x,u);i<=Math.max(x,u);i++)for(let b=Math.min(y,v);b<=Math.max(y,v);b++){assert.equal(rows[b][i],'1');assert(arterialRoad(i,b)||pierPart(i,b)==='pier');}}
assert(fishingPier(STARTER_FISHING.x,STARTER_FISHING.y));assert(!fishingPier(STARTER_CAPTAIN.x,STARTER_CAPTAIN.y));
// The generated beach list must match every eligible dry coastal cell.
const shoreKeys=new Set(STARTER_TOWN.shoreFishing.map(([x,y])=>y*400+x));
for(let y=244;y<=398;y++)for(let x=252;x<=395;x++){
 const eligible=rows[y][x]==='1'&&!STARTER_TOWN.docks.some(d=>Math.abs(y-d.row)<=3&&x>=d.start-2&&x<=d.end+2)&&[[1,0],[0,1],[-1,0],[0,-1]].some(([u,v])=>rows[y+v]?.[x+u]==='2'&&rows[y+2*v]?.[x+2*u]==='2');
 assert.equal(shoreKeys.has(y*400+x),eligible,'Shore fishing parity '+x+','+y);
}
assert.equal(rows[180][200],'2','Central open water is navigable but not diveable');
assert.equal(rows[ABYSS_CELL.y][ABYSS_CELL.x],'6');assert.equal(rows[200][200],'2');
assert(palms>=150&&summits>=400&&beaches>=2000&&foothills>=1800&&deep===3625);
console.log('Tropical terrain: '+palms+' solid palms, '+summits+' solid summits, '+beaches+' walkable beach cells, '+foothills+' foothill cells, '+deep+' northwest dive cells.');
console.log('One southeast starter island; three villages, '+slips+' eastern boarding slips, '+land+' dry cells and '+zero+' blocked cells. All 160,000 terrain cells match geometry.');
// Approximate the official chase requirement with actual seeded hotspot
// points and four-neighbour free-layer path lengths. This does not replace
// the live official hold, which also measures crowd behaviour and latency.
const core=JSON.parse(readFileSync(new URL('../data/core.json',import.meta.url),'utf8'));
function random(seed){
  let state=BigInt(seed),mask=(1n<<64n)-1n;
  return ()=>{state=(state+0x9E3779B97F4A7C15n)&mask;let z=state;
    z=((z^(z>>30n))*0xBF58476D1CE4E5B9n)&mask;z=((z^(z>>27n))*0x94D049BB133111EBn)&mask;z^=z>>31n;
    return Number(z>>11n)/2**53;};
}
const freeCell=(x,y)=>Boolean(parseInt(rows[y]?.[x],16)&1);
function hotspotPoint(next,previous){
  const lo=core.hotspot.margin,hi=core.world.size-lo,span=hi-lo;
  const reflect=v=>{const t=((v-lo)%(2*span)+2*span)%(2*span);return lo+(t>span?2*span-t:t);};
  let x,y;
  for(let i=0;i<1000;i++){
    if(!previous){x=lo+span*next();y=lo+span*next();}
    else{const angle=next()*Math.PI*2;x=reflect(previous[0]+Math.cos(angle)*core.hotspot.max_jump);y=reflect(previous[1]+Math.sin(angle)*core.hotspot.max_jump);}
    if(freeCell(Math.floor(x/25),Math.floor(y/25)))return[x,y];
  }
  let best=Infinity,result=null;
  for(let y0=ISLAND_BOUNDS.top;y0<=ISLAND_BOUNDS.bottom;y0++)for(let x0=ISLAND_BOUNDS.left;x0<=ISLAND_BOUNDS.right;x0++)if(freeCell(x0,y0)){
    const cx=(x0+.5)*25,cy=(y0+.5)*25,d=(cx-x)**2+(cy-y)**2;
    if(d<best){best=d;result=[cx,cy];}
  }
  assert(result);return result;
}
function pathDistance(a,b){
  const ax=Math.floor(a[0]/25),ay=Math.floor(a[1]/25),bx=Math.floor(b[0]/25),by=Math.floor(b[1]/25);
  const d=new Int16Array(160000);d.fill(-1);const start=ay*400+ax,q=[start];d[start]=0;
  for(let i=0;i<q.length;i++){
    const c=q[i],x=c%400,y=Math.floor(c/400);
    if(x===bx&&y===by)return d[c]*25;
    for(const [xx,yy] of [[x+1,y],[x-1,y],[x,y+1],[x,y-1]])if(xx>=0&&xx<400&&yy>=0&&yy<400&&freeCell(xx,yy)){
      const n=yy*400+xx;if(d[n]<0){d[n]=d[c]+1;q.push(n);}
    }
  }
  throw Error('Disconnected hotspot');
}
let maxPath=0,routeCount=0;
for(const seed of [42,1,2,3,4,5,6,7,8,9]){
  const next=random(seed);let a=hotspotPoint(next,null);
  for(let i=0;i<5;i++){
    const b=hotspotPoint(next,a),distance=pathDistance(a,b);
    maxPath=Math.max(maxPath,distance);routeCount++;a=b;
  }
}
assert(maxPath<=core.world.speed*(core.hotspot.every_ticks/core.world.tick_hz-1),'Sampled chase route exceeds travel budget');
console.log(routeCount+' seeded hotspot routes; longest '+maxPath+' units. Official live hold still required.');
