import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {createWorldArt, CAST_MS} from '../web/art.js';
let canvases=0, draws=0, maskReads=0, shoreCanvases=0, shoreWrites=0, shoreBlits=0;
const coastPixels=new Array(480*480).fill(null);
const noop=()=>{};
const finite=(...args)=>assert(args.every(Number.isFinite));
const fake=(isShore=false)=>({save:noop,restore:noop,translate:finite,beginPath:noop,rect:finite,clip:noop,fillRect(...a){finite(...a);if(isShore){shoreWrites++;const [x,y,w,h]=a;for(let v=Math.max(0,y);v<Math.min(480,y+h);v++)for(let u=Math.max(0,x);u<Math.min(480,x+w);u++)coastPixels[v*480+u]=this.fillStyle;}},moveTo:finite,lineTo:finite,quadraticCurveTo:finite,stroke:noop,fillText(s,x,y){finite(x,y);},drawImage(...a){finite(...a.slice(1));draws++;if(a[0]?.width===480)shoreBlits++;}});
globalThis.document={createElement(type){assert.equal(type,'canvas');canvases++;const c={getContext(){if(c.width===480){shoreCanvases++;return fake(true);}return fake();}};return c}};
const terrain=readFileSync(new URL('../terrain.txt',import.meta.url),'utf8').trim().split(/\r?\n/).slice(2);
const mask=(x,y)=>{maskReads++;assert(x>=0&&x<400&&y>=0&&y<400);return parseInt(terrain[y][x],16);};
const village=JSON.parse(readFileSync(new URL('../web/village.json',import.meta.url),'utf8'));
const a=createWorldArt(fake(),mask,village);
const bakedShoreWrites=shoreWrites;
assert.equal(shoreCanvases,1);assert(bakedShoreWrites>0);
// Pixel-level classification checks the actual raster, including decals.
const dry=new Set(['#a7aa8c','#bdad87','#d1b58d','#e1c392','#eed6a3','#d9c58d','#b9b77a','#a4ad70','#fff0c4','#bba77f','#e9d7a6','#b69d7e']);
const wet=new Set(['#a0c3af','#96bdaa','#83b2a3','#70a69a','#5e9c92','#4d908b','#43868a','#a4cbb2','#6ba89b']);
let parityPixels=0;
for(let v=0;v<480;v++)for(let u=0;u<480;u++){
  const m=mask(17+(u>>5),17+(v>>5)),color=coastPixels[v*480+u];
  if((Math.floor(u/32)===14&&Math.floor(v/32)===7)||u===0||v===0||u===479||v===479)assert.equal(color,null,'Pier or stamp edge must be clear');
  if(color===null)continue;
  assert(m===1||m===0?dry.has(color):m!==3&&wet.has(color),'Coast material mismatch at '+u+','+v+': '+color);
  parityPixels++;
}
assert(parityPixels>10000,'Insufficient shoreline coverage');
console.log('Coast collision parity passed for '+parityPixels+' painted pixels.');
for(let n=0;n<150;n++){a.world(n*17,(n*183)%10000,(n*317)%10000,n%3);a.town(n*17,(n*183)%10000,(n*317)%10000,n%3);}
for(let layer=0;layer<3;layer++)for(let role=0;role<4;role++)for(let dir=0;dir<4;dir++)for(let f=0;f<9;f++)a.actor(192,128,layer|(role<<2),false,'Test',1234,0,0,{dir,distance:f*3.25,moving:f!==8});
for(let i=0;i<64;i++)for(let time=0;time<11000;time+=257)a.town(time,(i%8*50+24.5)*25,(Math.floor(i/8)*50+24.5)*25,0);
for(let layer=0;layer<3;layer++)for(const weight of [1,350,12000,1000000])for(let age=0;age<5000;age+=79){
  const pose=a.fishingPose(age,weight,age,layer,age-100);
  assert(pose.tension>=0&&pose.tension<=1);
  a.catchFish(age,192,128,weight,pose);a.actor(192,128,layer|4,true,'You',age,0,0,null,pose);
  a.landed(age,192,128,weight,age);
}
// All seven character roles must be reachable over their short patrol cycles.
const cx=24.5*25,cy=cx;
const positions=village.people;
for(let job=0;job<7;job++){
  const [bx,by]=positions[job];let found=false;
  for(let t=0;t<32000;t+=151){
    a.town(t,cx+bx,cy+by,0);
    const n=a.npcNear(cx+bx,cy+by,job,0);
    if(n){assert.equal(n.job,job);assert(n.character.name);assert.equal(n.character.lines.length,2);
      assert.equal(a.npcNear(cx+bx,cy+by,job,0,n.px,n.py-10),n);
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
for(let layer=0;layer<3;layer++){
  const frames=new Set();
  for(let t=0;t<=CAST_MS;t+=17){
    const p=a.castPose(t,t,layer);
    assert(p.cast&&p.frame>=0&&p.frame<6&&p.extension>=0&&p.extension<=1);
    frames.add(p.frame);a.actor(192,128,layer,true,'You',t,0,0,null,p);
  }
  assert.equal(frames.size,6);
}
assert(!a.fishingPose(CAST_MS,350,CAST_MS,0).cast);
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
// Existing cast/fight loops above exercise the seated upper-body crops.
assert.equal(shoreCanvases,1,'One shared shoreline canvas only');
assert.equal(shoreWrites,bakedShoreWrites,'Shoreline must never be rasterized again');
assert(shoreBlits>0,'Shared coastline texture must be reused');
assert(canvases<=18,'Canvas allocation cap exceeded');
console.log('Renderer smoke passed; '+canvases+' allocated canvases including atlas; '+draws+' finite draw calls.');
