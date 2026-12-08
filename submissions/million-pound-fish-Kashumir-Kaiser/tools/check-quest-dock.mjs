import assert from 'node:assert/strict';
import {atVillageHead,createQuestUI} from '../web/quest-ui.js';
import {STARTER_SECTORS,starterSector,mainland,isCausewayCell,isSlipCell} from '../web/world-layout.js';
import {castAvailability} from '../web/cast-state.js';
import {readFileSync} from 'node:fs';
const terrain=readFileSync(new URL('../terrain.txt',import.meta.url),'utf8').trim().split(/\r?\n/).slice(2);
for(const [ix,iy] of STARTER_SECTORS){
  const x=ix*1250,y=iy*1250;
  assert(atVillageHead(x+537.5,y+687.5,0));
  assert(atVillageHead(x+581.5,y+687.5,0));
  assert(!atVillageHead(x+581.6,y+687.5,0));
  assert(!atVillageHead(x+537.5,y+687.5,1));
  const cx=ix*50+36,cy=iy*50+24;
  assert.equal(terrain[cy][cx],'1');assert.equal(terrain[cy][cx-1],'1');assert.equal(terrain[cy+1][cx],'3');
  assert.equal(castAvailability(x+912.5,y+612.5,0),'ready');
  assert.equal(castAvailability(x+925,y+612.5,0),'location');
  assert.equal(castAvailability(x+912.5,y+637.5,0),'location');
  assert.equal(castAvailability(x+912.5,y+637.5,1),'ready');
}
// All allowed terrain/layer pairs and free layers remain connected.
function checkConnectivity(layers){
  const seen=new Uint8Array(400*400*layers),queue=[24*400+24];seen[queue[0]]=1;
  for(let i=0;i<queue.length;i++){
    const z=queue[i],layer=Math.floor(z/160000),cell=z%160000,x=cell%400,y=Math.floor(cell/400);
    const visit=(c,l)=>{const k=l*160000+c;if(!seen[k]&&(parseInt(terrain[Math.floor(c/400)][c%400],16)&(1<<l))){seen[k]=1;queue.push(k);}};
    for(let l=0;l<layers;l++)visit(cell,l);
    if(x>0)visit(cell-1,layer);if(x<399)visit(cell+1,layer);if(y>0)visit(cell-400,layer);if(y<399)visit(cell+400,layer);
  }
  let allowed=0;for(const row of terrain)for(const c of row)for(let l=0;l<layers;l++)if(parseInt(c,16)&(1<<l))allowed++;
  assert.equal(queue.length,allowed,"All allowed cell/layer pairs reachable");
  return allowed;
}
console.log('Connected free layers: '+checkConnectivity(1)+'; all layers: '+checkConnectivity(3));
assert.equal(STARTER_SECTORS.length,12);
assert(!atVillageHead(1250+537.5,1250+687.5,0));
assert.equal(castAvailability(1250+812.5,1250+612.5,0),'location');
const els=new Map();
const fake=()=>({dataset:{},children:[],textContent:'',disabled:false});
const find=id=>{if(!els.has(id))els.set(id,fake());return els.get(id);};
find('quest-steps').children=Array.from({length:4},fake);
let near=true,clock=0,calls=[];
const ui=createQuestUI(find,(op,args)=>calls.push({op,...args}),()=>near,()=>clock);
ui.reset();assert(find('quest-choice').disabled);assert(!ui.click());
ui.receive('available');ui.open();assert(!find('quest-choice').disabled);
assert.equal(find('quest-action').textContent,'Accept quest');
near=false;assert(!ui.click());assert.equal(calls.length,0);near=true;
assert(ui.click());assert.equal(find('quest-choice').disabled,true);
assert(!ui.click());assert.deepEqual(calls,[{op:'first_fish',turn_in:false}]);
assert.equal(find('quest-action').textContent,'Sending request…');
ui.receive('active');assert.equal(find('quest-feedback').textContent,'Quest accepted.');
assert.equal(find('quest-status').dataset.state,'active');assert(!ui.click());assert.equal(calls.length,1);
ui.receive('ready');assert.equal(find('quest-action').textContent,'Report catch & claim reward');
assert(ui.click());assert.deepEqual(calls[1],{op:'first_fish',turn_in:true});
ui.receive('complete');assert.equal(find('quest-feedback').textContent,'Reward received: 1 crafting material and your skiff license.');
assert(find('quest-steps').children.every(c=>c.dataset.state==='done'));
assert(!ui.click());assert.equal(calls.length,2);
ui.reset();ui.receive('available');ui.click();assert(ui.notice('Speak to Old Tern on the village green.'));assert(!find('quest-choice').disabled);
ui.click();clock=8001;ui.frame();assert.equal(find('quest-feedback').textContent,'No confirmation received. Try again.');assert(!find('quest-choice').disabled);
ui.reset();ui.receive('available');ui.click();ui.receive('ready');assert.equal(find('quest-action').textContent,'Report catch & claim reward');
console.log('Quest UI acceptance, redemption, rejection, duplicate protection, timeout and boarding boundaries passed.');
