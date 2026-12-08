import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {CENTRAL_ISLANDS,centralCell} from '../web/central-islands.js';
import {createSchoolArt,paintSchoolGround} from '../web/school-art.js';
import {paintOceanRock,paintReef,offshoreBird,reefCell} from '../web/ocean-art.js';
import {edgeField} from '../web/landform-art.js';
import {oceanRock} from '../web/world-layout.js';
import rocks from '../web/ocean-rocks.json' with {type:'json'};
import {actorBounds,arrangePlayers} from '../web/visibility.js';
const rows=readFileSync(new URL('../terrain.txt',import.meta.url),'utf8').trim().split(/\r?\n/).slice(2);
let canvases=0,writes=0,blits=0;
globalThis.document={createElement:()=>{canvases++;return {getContext(){const c=this;return {fillRect(x,y,w,h){assert([x,y,w,h].every(Number.isFinite));assert(x>=0&&y>=0&&w>=0&&h>=0&&x+w<=c.width&&y+h<=c.height);writes++;}}}}}};
const art=createSchoolArt();
const ctx={globalAlpha:1,fillRect(...args){assert(args.every(Number.isFinite));writes++},drawImage(c,x,y,w,h,...d){assert(x>=0&&y>=0&&w>0&&h>0&&x+w<=c.width&&y+h<=c.height);assert(d.every(Number.isFinite));blits++}};
const kinds=new Set();
for(const i of CENTRAL_ISLANDS){
 assert(i.features.length>=20);assert(i.plots.length>=16);assert(i.trees.length>=20);kinds.add(i.plaza);
 for(let j=0;j<7;j++)art.house(ctx,i.theme,j,100,100);
 art.tree(ctx,i.theme,100,100);
 for(const [x,y,k] of i.features){const wx=i.cx+x,wy=i.cy+y;assert.equal(rows[wy][wx],'0');assert.equal(centralCell(wx,wy).feature,k);if(k!=='pond')art.feature(ctx,i.theme,k,100,100);paintSchoolGround(ctx,0,0,wx,wy,centralCell(wx,wy),123);}
 for(let x=-3;x<=3;x++)for(let y=-3;y<=3;y++)paintSchoolGround(ctx,0,0,i.cx+x,i.cy+y,centralCell(i.cx+x,i.cy+y),13);
}
assert.equal(kinds.size,4);
// Shared interior edges cannot create individual tile outlines.
const occupied=(x,y)=>x>=0&&x<3&&y>=0&&y<3;
const left=edgeField(0,1,occupied),right=edgeField(1,1,occupied);
assert(left(31,16).d>30);assert(right(1,16).d>30);assert(Math.abs(left(31,16).d-right(1,16).d)<=2);
assert(left(1,16).d<=1);
assert.equal(new Set(rocks.map(([x,y])=>y*400+x)).size,rocks.length);
for(const [x,y] of rocks){assert(oceanRock(x,y));assert.equal(rows[y][x],'0');paintOceanRock(ctx,0,0,x,y,42);}
for(let x=0;x<100;x++)for(let y=0;y<100;y++)if(reefCell(x,y))paintReef(ctx,0,0,x,y,88);
for(let d=0;d<4;d++)art.ocean.ferry(ctx,200,200,d,300,true,true);
for(let t=0;t<3000;t+=100){const b=offshoreBird(t,5000,5000);assert(Number.isFinite(b.wx)&&Number.isFinite(b.wy)&&b.frame>=0&&b.frame<8);art.ocean.sky(ctx,t,5000,5000,-6200,-6200,384,256,0,false);art.ocean.sky(ctx,t,5000,5000,-6200,-6200,384,256,0,true);}
assert.equal(canvases,1);assert(writes>10000&&blits>=100);
const ship=actorBounds(100,100,1,false,true);assert(ship.right-ship.left>=112);
const layout=arrangePlayers([{id:2,x:100,y:100,layer:1,flags:17}],{id:1,x:100,y:100,layer:1,flags:17});
assert(layout.display.length===1);assert(Math.abs(layout.display[0].dx)>=72||Math.abs(layout.display[0].dy)>=32);
console.log('Four school environments, '+rocks.length+' solid ocean rock cells, shared environment atlas, four ferry orientations and sky motion passed.');
