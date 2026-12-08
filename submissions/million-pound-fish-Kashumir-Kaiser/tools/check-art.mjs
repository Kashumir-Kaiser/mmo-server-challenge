import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {createWorldArt, CAST_MS} from '../web/art.js';
import {fishFamily,SPECIES} from '../web/fish-visuals.js';
import {lakeDepth,lakeDepthName} from '../web/deep-art.js';
import {landingDuration} from '../web/boss-art.js';
import {DAY_MS,islandIdentity,coastalLight,depthOrder,createCoastalArt,gullPose,GULL_COUNT,waveMotion} from '../web/coastal-art.js';
import {hatStyles,equipmentLook,visualIndex,idleFrame,recordLayer,transitionPose,transitionDuration,createFootprints,paintGear} from '../web/character-art.js';
import {villageFill,cottagePlots,extraLamps} from '../web/village-fill.js';
import {paintIcons} from '../web/hud.js';
import {STARTER_SECTORS,HARBOR_SECTORS,districtCenter,DISTRICT_COLS,DISTRICT_ROWS,mainland,isSlipCell,arterialRoad,ABYSS_CELL,ABYSS_CENTER,palmCell,beachBand,ridgeHeight} from '../web/world-layout.js';
let canvases=0, draws=0, maskReads=0, shoreCanvases=0, shoreWrites=0, shoreBlits=0;
const coastPixels=new Array(512*1024).fill(null);
const atlasRects=[],boardBlits=[],gullPaints=[];let atlasOrigin=[0,0],boardSource=null;
const noop=()=>{};
const finite=(...args)=>assert(args.every(Number.isFinite));
const fake=(isShore=false,isAtlas=false)=>({clearRect:finite,save:noop,restore:noop,translate(...args){finite(...args);if(isAtlas)atlasOrigin=args;},beginPath:noop,rect:finite,clip:noop,fillRect(...a){finite(...a);if(!isAtlas&&!isShore&&this.fillStyle==='#f6edda')gullPaints.push(a);if(isAtlas)atlasRects.push([atlasOrigin[0],atlasOrigin[1],...a]);if(isShore){shoreWrites++;const [x,y,w,h]=a;for(let v=Math.max(0,y);v<Math.min(1024,y+h);v++)for(let u=Math.max(0,x);u<Math.min(512,x+w);u++)coastPixels[v*512+u]=this.fillStyle;}},moveTo:finite,lineTo:finite,quadraticCurveTo:finite,stroke:noop,fillText(s,x,y){finite(x,y);},drawImage(...a){finite(...a.slice(1));draws++;if(a[0]?.width===512&&a[0]?.height===1024)shoreBlits++;if(boardSource&&a[0]?.width===512&&a[1]===boardSource.x&&a[2]===boardSource.y&&a[3]===32&&a[4]===32)boardBlits.push(a.slice(5));}});
globalThis.document={createElement(type){assert.equal(type,'canvas');canvases++;const c={getContext(){if(c.width===512&&c.height===1024){shoreCanvases++;return fake(true);}return fake(false,c.width===512&&c.height===1280);}};return c}};
const terrain=readFileSync(new URL('../terrain.txt',import.meta.url),'utf8').trim().split(/\r?\n/).slice(2);
const mask=(x,y)=>{maskReads++;assert(x>=0&&x<400&&y>=0&&y<400);return parseInt(terrain[y][x],16);};
const village=JSON.parse(readFileSync(new URL('../web/village.json',import.meta.url),'utf8'));
const fill=villageFill(village);
assert.equal(fill.plots.size,cottagePlots.length);
assert.equal(fill.lamps.size,extraLamps.length);
const roadCells=new Set();
for(const [x0,y0,x1,y1] of village.roads)for(let x=x0;x<=x1;x++)for(let y=y0;y<=y1;y++)roadCells.add(x+','+y);
for(const [key,[u,v]] of fill.lamps){
  assert(!roadCells.has(key)&&!fill.plots.has(key),"Lamp must not occupy road or house");
  const [x,y]=key.split(',').map(Number);
  assert([[1,0],[-1,0],[0,1],[0,-1]].some(([dx,dy])=>roadCells.has((x+dx)+','+(y+dy))),"Lamp site must be a roadside verge");
  assert(u>=0&&u+8<=32&&v>=0&&v+16<=32,"Lamp footprint outside road");
  for(const [ix,iy] of STARTER_SECTORS)assert.equal(mask(DISTRICT_COLS[ix]+x,DISTRICT_ROWS[iy]+y),1);
}
const iconPixels={pack:[],crew:[],"skill-tree":[]};
paintIcons(id=>({querySelector:()=>({getContext:()=>({fillRect(x,y,w,h){iconPixels[id].push([x,y,w,h]);}})})}));
const crew=iconPixels.crew;const xs=crew.map(v=>v[0]),ys=crew.map(v=>v[1]);
assert.equal(Math.min(...xs)+Math.max(...xs),11);assert.equal(Math.min(...ys)+Math.max(...ys),11);
assert(crew.every(([x,y,w,h])=>x>=0&&x<12&&y>=0&&y<12&&w===1&&h===1));
console.log('Roadside lamp verges and centered party icon verified.');
for(const [ix,iy] of STARTER_SECTORS)for(const [x,y] of cottagePlots)assert.equal(mask(DISTRICT_COLS[ix]+x,DISTRICT_ROWS[iy]+y),0,'Cottages have real collision');
const a=createWorldArt(fake(),mask,village);
const bakedShoreWrites=shoreWrites;
assert.equal(shoreCanvases,1);assert(bakedShoreWrites>0);
// Verify the actual atlas raster and actual terrain chunk blits, not just
// the intended geometry. The solid pier cap must be wood, not the slip.
boardSource=a.boardingSprite();
assert.equal(boardSource.w,32);assert.equal(boardSource.h,32);
assert(atlasRects.some(([ox,oy,x,y,w,h])=>ox===boardSource.x&&oy===boardSource.y&&x===0&&y===0&&w===32&&h===32),"Boarding tile fully covered by base");
for(const [ix,iy] of HARBOR_SECTORS){
  const cx=DISTRICT_COLS[ix]+12,cy=DISTRICT_ROWS[iy];
  assert.equal(mask(cx,cy),1);
  assert.equal(mask(cx,cy+1),3);
  assert.equal(mask(cx,cy)&2,0);
  assert.equal(mask(cx-1,cy),1);
  assert.equal(mask(cx+1,cy)&1,0);
  const before=boardBlits.length;
  a.world(0,(cx+.5)*25,(cy+.5)*25,0);
  assert(boardBlits.slice(before).some(([x,y,w,h])=>x===(cx%8)*32&&y===(cy%8)*32&&w===32&&h===32),"Full solid pier cap blitted at "+ix+","+iy);
  assert(!boardBlits.slice(before).some(([x,y,w,h])=>x===(cx%8)*32&&y===((cy+1)%8)*32&&w===32&&h===32),"Shared slip must not have solid deck");
}
console.log('Solid pier caps and separate water slips verified at all four Ternhaven quays.');
for(const [ix,iy] of HARBOR_SECTORS)for(let bird=0;bird<GULL_COUNT;bird++){
  const period=bird===0?32000:27000,first=gullPose(0,ix,iy,bird),frames=new Set();
  let previous=first,minX=first.wx,maxX=first.wx,minY=first.wy,maxY=first.wy;
  for(let time=0;time<=period;time+=100){
    const g=gullPose(time,ix,iy,bird);finite(g.wx,g.wy,g.alt,g.heading);
    assert(Math.hypot(g.wx-previous.wx,g.wy-previous.wy)<10,"Gull route jumps");
    assert(g.wx>=0&&g.wx<=10000&&g.wy>=0&&g.wy<=10000);
    frames.add(g.frame);minX=Math.min(minX,g.wx);maxX=Math.max(maxX,g.wx);minY=Math.min(minY,g.wy);maxY=Math.max(maxY,g.wy);previous=g;
  }
  const loop=gullPose(period,ix,iy,bird);
  assert(Math.hypot(loop.wx-first.wx,loop.wy-first.wy)<.000001);
  assert(maxX-minX>260&&maxY-minY>280&&frames.size===8,"Full flight circuit and wing cycle");
}
const g0=gullPose(1000,2,0,0);gullPaints.length=0;
a.world(1000,g0.wx,g0.wy,0,false,DAY_MS*.5);assert(gullPaints.length>0,"Flying gull rendered");
const gdraw=gullPaints[0].slice();gullPaints.length=0;
a.world(2000,g0.wx,g0.wy,0,false,DAY_MS*.5);assert(gullPaints.length>0);assert(Math.hypot(gullPaints[0][0]-gdraw[0],gullPaints[0][1]-gdraw[1])>5,"Gull actually moves on screen");
gullPaints.length=0;a.world(2000,g0.wx,g0.wy,0,false,0);assert.equal(gullPaints.length,0);
for(const kind of [0,1])for(const seed of [0,1,5,17]){
  const period=kind===1?2300+(seed%5)*140:3100+seed%1300,start=-seed*137;
  const first=waveMotion(start,seed,kind,1,0,38),last=waveMotion(start+period,seed,kind,1,0,38);
  assert.equal(first.opacity,0);assert.equal(last.opacity,0);
  const frames=new Set();let min=Infinity,max=-Infinity;
  for(let t=0;t<period;t+=35){const m=waveMotion(start+t,seed,kind,1,0,38);finite(m.dx,m.dy,m.opacity);assert(m.opacity>=0&&m.opacity<=1);frames.add(m.frame);min=Math.min(min,m.dx);max=Math.max(max,m.dx);}
  assert.equal(frames.size,6);assert(max-min>(kind===1?8:35),"Wave must travel, not only cycle sprite");
}
console.log('8 gull circuits, eight wing silhouettes and moving wave routes verified.');
// Pixel-level classification checks the actual raster, including decals.
const dry=new Set(['#a7aa8c','#bdad87','#d1b58d','#e1c392','#eed6a3','#edd3a0','#ebd09c','#ead1a0','#fff0c4','#bba77f','#e9d7a6','#b69d7e']);
const wet=new Set(['#a0c3af','#96bdaa','#83b2a3','#70a69a','#5e9c92','#4d908b','#43868a','#a4cbb2','#6ba89b']);
let parityPixels=0;
for(let v=0;v<1024;v++)for(let u=0;u<512;u++){
  const pattern=(u>>5)+(v>>5)*16,color=coastPixels[v*512+u];
  if(color===null)continue;
  assert(pattern&16?dry.has(color):wet.has(color),'Coast atlas material mismatch at '+u+','+v+': '+color);
  parityPixels++;
}
assert(parityPixels>10000,'Insufficient shoreline coverage');
console.log('Coast collision parity passed for '+parityPixels+' painted pixels.');
for(let n=0;n<150;n++){a.world(n*17,(n*183)%10000,(n*317)%10000,n%3);a.town(n*17,(n*183)%10000,(n*317)%10000,n%3);}
for(let layer=0;layer<4;layer++)for(let role=0;role<4;role++)for(let dir=0;dir<4;dir++)for(let f=0;f<9;f++)a.actor(192,128,layer|(role<<2),false,'Test',1234,0,0,{dir,distance:f*3.25,moving:f!==8});
for(const [ix,iy] of STARTER_SECTORS)for(let time=0;time<11000;time+=257)a.town(time,districtCenter(ix,iy).x,districtCenter(ix,iy).y,0);
for(let layer=0;layer<4;layer++)for(const weight of [1,350,12000,1000000])for(let age=0;age<5000;age+=79){
  const pose=a.fishingPose(age,weight,age,layer,age-100);
  assert(pose.tension>=0&&pose.tension<=1);
  a.catchFish(age,192,128,weight,pose);a.actor(192,128,layer|4,true,'You',age,0,0,null,pose);
  a.landed(age,192,128,weight,age);
}
const familyWeights=new Map();for(let w=1;w<1000;w++)familyWeights.set(fishFamily(w),w);
assert.equal(familyWeights.size,4);familyWeights.set(4,1000000);
for(const w of familyWeights.values()){a.fishPortrait({width:114,height:60,getContext:()=>fake()},w);const pose=a.fishingPose(1500,w,1500,1);a.catchFish(1500,192,128,w,pose);a.landed(400,192,128,w,400);}
const beforeSpecies=canvases;
for(const s of SPECIES){
  a.fishPortrait({width:114,height:60,getContext:()=>fake()},s.min,s.id);
  const pose=a.fishingPose(1500,s.min,1500,1,-Infinity,0,1500,s.id);a.catchFish(1500,192,128,s.min,pose,s.id);a.landed(400,192,128,s.min,400,s.id);
}
assert.equal(canvases,beforeSpecies,'Species rendering must reuse cached atlases');
// All four underwater depth zones and transitions, using the real terrain.
assert.equal(lakeDepth(ABYSS_CELL.x,ABYSS_CELL.y),11);assert.equal(lakeDepth(ABYSS_CELL.x+ABYSS_CELL.radius,ABYSS_CELL.y),0);
for(const [offset,name] of [[33,'Sunlit shelf'],[21,'Kelp gardens'],[13,'Twilight reef'],[1,'Abyssal basin']]){
  const cell=ABYSS_CELL.x+offset;
  assert.equal(lakeDepthName(cell*25,ABYSS_CENTER.y),name);
  a.world(0,cell*25,ABYSS_CENTER.y,2);const before=maskReads;
  for(let t=0;t<2400;t+=93)a.world(t,cell*25,ABYSS_CENTER.y,2);
  assert.equal(maskReads,before,'Warm underwater wildlife must not query terrain');
  a.world(0,cell*25,ABYSS_CENTER.y,1);a.world(0,cell*25,ABYSS_CENTER.y,2);
}
// Natural feature rendering uses actual blocked summit and palm cells.
let foundPalm=false,foundPeak=false,foundBeach=false;
for(let y=244;y<=398;y++)for(let x=254;x<=394;x++){
  if(!foundPalm&&palmCell(x,y)){assert.equal(mask(x,y),0);const items=a.world(0,(x+.5)*25,(y+.5)*25,0,true,DAY_MS*.5);assert(items.some(i=>i.kind==='palm'));foundPalm=true;}
  if(!foundPeak&&ridgeHeight(x,y)>=10){assert.equal(mask(x,y),0);a.world(0,(x+.5)*25,(y+.5)*25,0);foundPeak=true;}
  if(!foundBeach&&beachBand(x,y)===4&&mask(x,y)===1){a.world(0,(x+.5)*25,(y+.5)*25,0);foundBeach=true;}
}
assert(foundPalm&&foundPeak&&foundBeach);
// Phase-specific boss pose, actor/line, sprite, and extended confirmed landing.
for(let stage=0;stage<3;stage++)for(let layer=0;layer<4;layer++)for(let t=0;t<5000;t+=71){
  const pose=a.fishingPose(t+CAST_MS,1000000,t+CAST_MS,layer,t,stage,t);
  assert.equal(pose.bossStage,stage);assert(pose.tension>=0&&pose.tension<=1);
  assert(pose.dx>pose.hookOffset&&pose.tail>=0&&pose.tail<5);
  a.catchFish(t,192,128,1000000,pose);a.actor(192,128,layer|4,true,'You',t,0,0,null,pose);
}
assert.equal(landingDuration(350),780);assert.equal(landingDuration(1000000),1800);
for(let t=0;t<=1800;t+=43)a.landed(t,192,128,1000000,t);
// Island identities, regional palettes, bounded light and actual sorted draws.
const names=new Set(),regions=new Set();
for(const [x,y] of STARTER_SECTORS){const v=islandIdentity(x,y);names.add(v.name);regions.add(v.theme);assert.equal(v.id,y*3+x);}
assert.equal(names.size,12);assert.equal(regions.size,4);
assert.equal(coastalLight(0).period,'Night');assert.equal(coastalLight(DAY_MS*.24).period,'Dawn');
assert.equal(coastalLight(DAY_MS*.50).period,'Day');assert.equal(coastalLight(DAY_MS*.76).period,'Dusk');
assert.equal(coastalLight(0).color,coastalLight(DAY_MS).color);
const lamps=createCoastalArt();
for(const fraction of [.24,.50,.76,.82,0,.10,.90]){
  const light=coastalLight(DAY_MS*fraction),calls=[],g={globalAlpha:1,globalCompositeOperation:'source-over',fillStyle:'',fillRect(...args){finite(...args);calls.push([this.fillStyle,this.globalAlpha,this.globalCompositeOperation,...args]);}};
  lamps.lantern(g,20,20,light,500,3);
  const base=calls.length;lamps.lampLight(g,20,20,light,500,3);
  assert(calls.some(c=>c[0]==='#40585e'),'Lamp housing stays visible');
  if(light.period==='Night'){assert(calls.some(c=>c[0]==='#fff0b6'));assert(calls.length>base);assert(calls.slice(base).every(c=>c[2]==='screen'));}
  else {assert(!calls.some(c=>c[0]==='#fff0b6'));assert.equal(calls.length,base,'No daytime glow');}
  assert.equal(g.globalAlpha,1);assert.equal(g.globalCompositeOperation,'source-over');
}

for(let t=0;t<DAY_MS;t+=521){const v=coastalLight(t);assert(v.alpha>=0&&v.alpha<=.37);assert(v.night>=0&&v.night<=1);}
const sortTrace=[];a.drawDepth([{y:100,draw:()=>sortTrace.push('tree')},{y:80,draw:()=>sortTrace.push('behind')},{y:120,draw:()=>sortTrace.push('front')}]);
assert.equal(sortTrace.join(','),'behind,tree,front');assert.equal(depthOrder([{y:2},{y:1}])[0].y,1);
let observed=new Set();
for(const [ix,iy] of STARTER_SECTORS){
  const {x,y}=districtCenter(ix,iy);
  for(const clock of [0,DAY_MS*.24,DAY_MS*.5,DAY_MS*.76]){
    const items=a.world(clock,x,y,0,true,clock);for(const item of items)observed.add(item.kind);
    const villagers=a.town(clock,x,y,0,true);for(const npc of villagers)items.push({y:npc.py,draw:()=>a.drawTownActor(npc)});
    a.drawDepth(items);a.finishWorld();for(const npc of villagers)a.townLabel(npc,npc.job===4?"!":"");
  }
}
assert(observed.has('home')&&observed.has('tree')&&observed.has('lamp')&&observed.has('well')&&observed.has('bench')&&observed.has('cottage')&&observed.has('fence')&&(observed.has('barrel')||observed.has('crate')));
// All seven character roles must be reachable over their short patrol cycles.
assert.equal(a.town(0,1862.5,1862.5,0,true).length,0,'No phantom villages in empty sectors');
const {x:cx,y:cy,id:localDistrict}=districtCenter(2,0);
const positions=village.people;
for(let job=0;job<7;job++){
  const [bx,by]=positions[job];let found=false;
  for(let t=0;t<32000;t+=151){
    a.town(t,cx+bx,cy+by,0);
    const n=a.npcNear(cx+bx,cy+by,job,localDistrict);
    if(n){assert.equal(n.job,job);assert(n.character.name);assert.equal(n.character.lines.length,2);
      assert.equal(a.npcNear(cx+bx,cy+by,job,localDistrict,n.px,n.py-10),n);
      if(job===4)assert.equal(a.npcNear(cx+bx,cy+by,job,localDistrict,n.px,n.py-39),n,"Quest marker is clickable");
      assert.equal(a.npcNear(cx+bx,cy+by,job,1),null);found=true;break;}
  }
  assert(found,'NPC not reachable: '+job);
}
let prior=null,entered=false,left=false;
for(let time=0;time<62000;time+=50){
  const kai=a.town(time,cx+95,cy,0,true).find(n=>n.job===5);
  assert(kai,'Dockhand disappeared along a continuous route');
  assert(mask(Math.floor(kai.wx/25),Math.floor(kai.wy/25))&1);
  if(prior!==null)assert(Math.abs(kai.wx-prior)<1.1,'Dockhand jumped');
  if(kai.wx>=cx+180)entered=true;
  if(entered&&kai.wx<=cx+15)left=true;
  prior=kai.wx;
}
assert(left,'Dockhand must leave the pier and reach the green');
a.town(0,cx,cy,2);assert.equal(a.npcNear(cx,cy),null);
a.town(0,cx,cy,0);assert.equal(a.npcNear(cx+1000,cy+1000),null);
for(let layer=0;layer<4;layer++){
  const frames=new Set();
  for(let t=0;t<=CAST_MS;t+=17){
    const p=a.castPose(t,t,layer);
    assert(p.cast&&p.frame>=0&&p.frame<6&&p.extension>=0&&p.extension<=1);
    frames.add(p.frame);a.actor(192,128,layer,true,'You',t,0,0,null,p);
  }
  assert.equal(frames.size,6);
}
assert(!a.fishingPose(CAST_MS,350,CAST_MS,0).cast);
for(const layer of [0,1,2]){
  for(const age of [CAST_MS,CAST_MS+100,CAST_MS+1000,CAST_MS+6000]){
    const pose=a.castPose(age,age,layer);
    assert.equal(pose.frame,5);assert.equal(pose.extension,1);assert.equal(pose.waitAge,age-CAST_MS);
    a.actor(192,128,layer,true,'You',age,0,0,null,pose);
  }
  for(const age of [CAST_MS,CAST_MS+1000,CAST_MS+20000]){
    const pose=a.fishingPose(age,350,age,layer);
    assert(!pose.cast);assert.equal(pose.extension,1);
    a.actor(192,128,layer|4,true,'You',age,0,0,null,pose);
  }
}
// Warm chunks must not re-query terrain masks for the wave overlay.
a.world(0,cx,cy,0);
const warmReads=maskReads;
for(let t=0;t<1800;t+=31)a.world(t,cx,cy,0);
assert.equal(maskReads,warmReads,'Warm wave overlay must use cached candidates');
// All seated travel directions, all rowing phases, and seated idle.
for(let dir=0;dir<4;dir++)for(let role=0;role<4;role++)for(let t=0;t<1200;t+=95){
  a.actor(192,128,1|(role<<2),true,'',t,0,0,{dir,distance:t/12,moving:true});
  a.actor(192,128,1,true,'',t,0,0,{dir,distance:0,moving:false});
}
// Every idle variation and confirmed transition, including cancellation on teleport.
const idle=new Set();for(let t=0;t<9000;t+=37)idle.add(idleFrame(t));assert.equal(idle.size,3);
for(let from=0;from<3;from++)for(let to=0;to<3;to++)if(Math.abs(from-to)===1){
  const motion={dir:2,distance:0,moving:false};recordLayer(motion,from,0);assert.equal(motion.transition,null);
  recordLayer(motion,to,100);assert.equal(motion.transition.from,from);assert.equal(motion.transition.to,to);
  const duration=transitionDuration(motion.transition);
  for(let t=0;t<duration;t+=17){assert(transitionPose(motion.transition,100+t));a.actor(192,128,to,true,'You',100+t,0,0,motion,null,null,{hat:3,blank:4,line:4});}
  recordLayer(motion,to,100+duration);assert.equal(motion.transition,null);
  recordLayer(motion,from,100+duration+1,true);assert.equal(motion.transition,null);
}
for(let dir=0;dir<4;dir++)for(let layer=0;layer<4;layer++)for(let t=0;t<4500;t+=197)a.actor(192,128,layer,true,'You',t,0,0,{dir,distance:0,moving:false},null,null,{hat:dir});
for(let i=0;i<5;i++)for(let j=0;j<5;j++){
  const look=equipmentLook(i,j);assert(look.blank.shaft&&look.line.color);paintGear({width:64,height:34,getContext:()=>fake()},i,j);
  for(let layer=0;layer<4;layer++){
    a.actor(192,128,layer,true,'You',400,0,0,null,a.castPose(400,400,layer),null,{hat:i%4,blank:i,line:j});
    a.actor(192,128,layer|4,true,'You',1500,0,0,null,a.fishingPose(1500,350,1500,layer),null,{hat:i%4,blank:i,line:j});
  }
}
for(let job=0;job<7;job++)for(let expression=0;expression<2;expression++)a.npcPortrait({width:32,height:32,getContext:()=>fake()},job,expression);
for(let i=0;i<hatStyles.length;i++)a.anglerPortrait({width:40,height:46,getContext:()=>fake()},i);
assert.equal(visualIndex(100,4),3);assert.equal(visualIndex(NaN,4),0);
const trail=createFootprints();trail.advance(600,600,625,600,0,0,()=>1);assert(trail.count()>0);const n=trail.count();
trail.advance(625,600,650,600,1,100,()=>1);assert.equal(trail.count(),n);trail.advance(650,600,680,600,0,100,()=>2);assert.equal(trail.count(),n);
for(let i=0;i<12;i++)trail.advance(600,600,640,600,0,100,()=>1);assert(trail.count()<=24);
trail.draw(fake(),100,0,0,1.28,1000,1000);trail.draw(fake(),3000,0,0,1.28,1000,1000);assert.equal(trail.count(),0);
// Existing cast/fight loops above exercise the seated upper-body crops.
assert.equal(shoreCanvases,1,'One shared shoreline canvas only');
assert.equal(shoreWrites,bakedShoreWrites,'Shoreline must never be rasterized again');
assert(shoreBlits>0,'Shared coastline texture must be reused');
// Two fixed cached atlases were added: characters (256x640) and named fish
// (190x420). The existing chunk pool and shoreline atlas caps stay unchanged.
assert(canvases<=21,'Canvas allocation cap exceeded');
console.log('Renderer smoke passed; '+canvases+' allocated canvases including atlas; '+draws+' finite draw calls.');
