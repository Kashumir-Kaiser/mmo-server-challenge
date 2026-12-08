// World-space scenery is independent of the terrain canvas LRU. A roof,
 // pole or light may be visible while its supporting tile is offscreen.
import {sceneryBounds} from './visibility.js';
const SPAN=256,GRID=50;
const feet={stall:30,home:29,schoolhome:27,schoolfeature:27,ferry:28,prop:13,flower:13,sign:13,lamp:16,well:25,bench:10,cottage:29,fence:8,barrel:10,crate:9};
const intersects=(b,ox,oy,w,h)=>b.right+ox>0&&b.left+ox<w&&b.bottom+oy>0&&b.top+oy<h;
export function createSceneryIndex(items){
 const bins=new Map(),all=[];
 for(const item of items){
  const {x,y,kind}=item,plant=item.vegetationId!==undefined;
  const bounds=plant?{left:x-3,top:y,right:x+item.w+3,bottom:y+item.h}:item.w&&item.h?{left:x,top:y,right:x+item.w,bottom:y+item.h}:sceneryBounds(kind,x,y);
  const foot=y+(item.foot??feet[kind]??16);
  // Contact shadows can extend below narrow props, and glow extends well
  // beyond a lamp's body. Include these in the index, not the occluder.
  const reach=kind==='lamp'?{left:x-20,top:y-8,right:x+28,bottom:y+30}:
   {left:bounds.left-3,top:bounds.top-3,right:bounds.right+3,bottom:Math.max(bounds.bottom,foot+4)};
  const a={...item,foot,bounds,reach,plant,id:all.length,key:plant?'plant:'+item.vegetationId:'scenery:'+kind+':'+x+':'+y};
  all.push(a);
  for(let cy=Math.max(0,Math.floor(reach.top/SPAN));cy<=Math.min(GRID-1,Math.floor((reach.bottom-1)/SPAN));cy++)
   for(let cx=Math.max(0,Math.floor(reach.left/SPAN));cx<=Math.min(GRID-1,Math.floor((reach.right-1)/SPAN));cx++){
    const k=cy*64+cx,b=bins.get(k)||[];b.push(a);bins.set(k,b);
   }
 }
 return {all,bins};
}
export function visibleScenery(index,cx,cy,seen,ox,oy,w,h){
 const out=[];
 for(const a of index.bins.get(cy*64+cx)||[]){
  if(seen.has(a.id)||!intersects(a.reach,ox,oy,w,h))continue;
  seen.add(a.id);
  const b=a.bounds;
  out.push({item:a,x:a.x+ox,y:a.y+oy,foot:a.foot+oy,body:intersects(b,ox,oy,w,h),
   bounds:{left:b.left+ox,top:b.top+oy,right:b.right+ox,bottom:b.bottom+oy}});
 }
 return out;
}
