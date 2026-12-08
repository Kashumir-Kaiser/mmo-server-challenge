import {coastalThemes,coastalMix} from './coastal-art.js';
// Explicit cosmetic plots, away from shared roads, NPC routes and shore.
export const cottagePlots=[[-2,-4],[0,-4],[2,-4],[-2,-2],[1,-2],[2,1],[0,2],[4,4],[-7,-7],[-5,-7],[-3,-7],[-1,-7],[1,-7],[3,-7],[5,-7],[7,-7],[-7,-4],[-7,-1],[-7,2],[-7,5],[-5,7],[-2,7],[0,7],[2,7],[4,7],[7,5],[7,7],[5,-6],[-1,-6],[-6,5],[8,4],[8,-5]];
// Roadside verges, never the road or patrol cells.
export const extraLamps=[[-7,-9,12,8],[-4,-9,12,8],[-1,-9,12,8],[2,-9,12,8],[5,-9,12,8],[-9,-7,12,8],[0,-7,12,8],[-7,-6,12,8],[-9,-4,12,8],[-7,-3,12,8],[-5,-2,12,8],[-9,-1,12,8],[-3,-1,12,8],[0,-1,12,8],[3,-1,12,8],[1,1,12,8],[-6,2,12,8],[5,3,12,8],[-9,5,12,8],[-7,6,12,8],[-4,6,12,8],[-1,6,12,8],[2,6,12,8],[5,6,12,8],[-7,9,12,8],[-4,9,12,8],[-1,9,12,8],[2,9,12,8]];
export function villageFill(village){
  const key=(x,y)=>x+','+y,blocked=new Set([...village.homes,...village.trees,...village.beds,...village.signs,[-2,1],[-1,2],[4,1]].map(([x,y])=>key(x,y)));
  for(const [x,y,X,Y] of village.roads)for(let i=x;i<=X;i++)for(let j=y;j<=Y;j++)blocked.add(key(i,j));
  for(const [x,y,length] of village.people)for(let i=Math.floor((x+12.5)/25);i<=Math.floor((x+length+12.5)/25);i++)blocked.add(key(i,Math.floor((y+12.5)/25)));
  const plots=new Map((village.cottages||cottagePlots).filter(([x,y])=>!blocked.has(key(x,y))).map(([x,y],i)=>[key(x,y),i]));
  const lamps=new Map((village.lamps||extraLamps).filter(([x,y])=>!blocked.has(key(x,y))&&!plots.has(key(x,y))).map(([x,y,u,v])=>[key(x,y),[u,v]]));
  return {plots,lamps};
}
export function createVillageFillArt(sprite,blit){
  const houses=coastalThemes.map(theme=>Array.from({length:4},(_,kind)=>sprite(28,30,(r,p)=>{
    const roof=coastalMix(theme.roof,['#aa7757','#687f85','#87684b','#947b99'][kind],.35),edge=coastalMix(roof,'#463d39',.48),hi=coastalMix(roof,'#f4d6a2',.35);
    const l=kind===1?5:2,w=kind===1?18:24,top=kind===2?12:8,base=kind===3?25:27;
    r(l,top+5,w,base-top-5,'#6d5745');r(l+1,top+6,w-2,base-top-7,kind===2?'#b88f62':'#d5bf96');
    for(let y=top+8;y<base-1;y+=4)r(l+2,y,w-4,1,'#ae9675');
    p([[l-2,top+7],[l+Math.floor(w/2),top-6],[l+w+2,top+7]],edge);
    p([[l,top+5],[l+Math.floor(w/2),top-4],[l+w,top+5]],roof);
    for(let y=top-1;y<=top+4;y+=3){const inset=Math.max(2,top-y);r(l+inset,y,w-inset*2,1,hi);}
    r(l-1,top+6,w+2,2,edge);r(l+Math.floor(w/2)-3,base-10,6,10,'#72523e');r(l+Math.floor(w/2)-2,base-9,4,9,'#9f7750');r(l+Math.floor(w/2)+1,base-5,1,1,'#e4c78d');
    for(const x of [l+3,l+w-7]){r(x,top+10,4,5,'#725b48');r(x+1,top+11,2,3,'#8db4b0');}
    if(kind===0){r(l+w-5,top-5,3,8,'#906a54');r(l+w-6,top-6,5,2,'#b58a68');}
    if(kind===2){r(l+2,base-5,5,4,'#96724c');r(l+3,base-4,3,1,'#e2b47c');}
    if(kind===3){r(l+2,base,2,4,'#78573d');r(l+w-4,base,2,4,'#78573d');r(l,base+2,w,2,'#9d7953');}
    else {r(l+Math.floor(w/2)-4,base,8,2,'#a28565');}
  })));
  const fence=sprite(24,8,r=>{for(const y of [3,5]){r(1,y,22,2,'#795638');r(1,y,22,1,'#c29b6a');}for(const x of [0,7,15,22]){r(x,1,2,7,'#76563d');r(x,0,2,2,'#c6a373');r(x,2,1,5,'#a48053');}});
  const barrel=sprite(8,10,r=>{r(1,1,6,8,'#614937');r(2,0,4,10,'#9b7249');r(1,2,6,1,'#d2a977');r(1,7,6,1,'#494c43');r(1,3,6,1,'#494c43');r(3,4,1,3,'#d2a977');});
  const crate=sprite(9,9,r=>{r(0,0,9,9,'#755438');r(1,1,7,7,'#b48a58');for(let i=1;i<8;i++)r(i,i,1,1,'#e0b57d');r(1,1,7,1,'#d8b07b');});
  function draw(g,item,x,y,light){
    if(item.kind==='cottage'){
      blit(g,houses[item.theme][item.variant],x,y);
      if(light.night>.02){const before=g.globalAlpha??1;g.globalAlpha=before*light.night;const l=item.variant===1?5:2,w=item.variant===1?18:24,top=item.variant===2?12:8;g.fillStyle='#ffda8e';for(const u of [l+4,l+w-6])g.fillRect(x+u,y+top+11,2,3);g.globalAlpha=before;}
    }else if(item.kind==='fence')blit(g,fence,x,y);
    else blit(g,item.kind==='barrel'?barrel:crate,x,y);
  }
  return {draw};
}
