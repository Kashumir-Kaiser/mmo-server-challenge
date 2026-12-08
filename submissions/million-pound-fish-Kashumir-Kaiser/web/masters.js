// Stable NPC ids and positions, shared with Rust quest validation.
import data from './masters.json' with {type:'json'};
import {CENTRAL_ISLANDS,centralCell} from './central-islands.js';
export const MASTERS=data;
export const masterById=id=>MASTERS.find(m=>m.id===id)??null;
export const masterForIsland=id=>MASTERS.find(m=>m.island===id)??null;
export function masterPosition(m){
  const i=CENTRAL_ISLANDS.find(i=>i.id===m.island);
  return {x:(i.cx+m.stand[0]+.5)*25,y:(i.cy+m.stand[1]+.5)*25};
}
export function masterHomeAt(cx,cy){
  const c=centralCell(cx,cy);if(c?.kind!=='home')return null;
  const m=masterForIsland(c.island.id);
  return m&&cx===c.island.cx+m.home[0]&&cy===c.island.cy+m.home[1]?m:null;
}
export function masterNear(x,y,layer){
  if(layer!==3||!Number.isFinite(x)||!Number.isFinite(y))return null;
  for(const m of MASTERS){
    const p=masterPosition(m);
    if((x-p.x)**2+(y-p.y)**2<=44**2)return m;
  }
  return null;
}
