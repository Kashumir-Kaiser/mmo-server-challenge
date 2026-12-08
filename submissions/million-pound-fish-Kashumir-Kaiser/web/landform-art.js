// Continuous world-space materials, baked into the normal terrain chunks.
// Edges follow the union of cells, never an independently outlined tile.
const clamp=(n,a,b)=>Math.max(a,Math.min(b,n));
export function noise(x,y){let a=(Math.imul(x|0,374761393)^Math.imul(y|0,668265263))>>>0;a=Math.imul(a^(a>>>13),1274126177);return ((a^(a>>>16))>>>0)/4294967295;}
function smooth(x,y,scale){
 const a=Math.floor(x/scale),b=Math.floor(y/scale),u=x/scale-a,v=y/scale-b,f=t=>t*t*(3-2*t),s=f(u),t=f(v);
 return (noise(a,b)*(1-s)+noise(a+1,b)*s)*(1-t)+(noise(a,b+1)*(1-s)+noise(a+1,b+1)*s)*t;
}
export const materialNoise=(x,y)=>smooth(x,y,55)*.64+smooth(x+117,y-82,19)*.26+noise(x>>1,y>>1)*.10;
export function edgeField(x,y,occupied){
 // Precompute only exposed boundaries. A neighbor that belongs to the
 // same formation cannot introduce a seam, even across a chunk boundary.
 const edges=[];for(let j=-2;j<=2;j++)for(let i=-2;i<=2;i++){
   if(!occupied(x+i,y+j))continue;
   const u=i*32,v=j*32;
   if(!occupied(x+i-1,y+j))edges.push([u,v,u,v+32]);
   if(!occupied(x+i+1,y+j))edges.push([u+32,v,u+32,v+32]);
   if(!occupied(x+i,y+j-1))edges.push([u,v,u+32,v]);
   if(!occupied(x+i,y+j+1))edges.push([u,v+32,u+32,v+32]);
 }
 return (u,v)=>{let d=128,dy=0,dx=0;for(const [a,b,c,e] of edges){
   const X=clamp(u,a,c),Y=clamp(v,b,e),D=(u-X)**2+(v-Y)**2;
   if(D<d*d){d=Math.sqrt(D);dx=u-X;dy=v-Y;}
 }return {d,dx,dy};};
}
// Plan-oblique terrain: square collision footprints, vertically extruded art.
const volumes={
 cliff:{fringe:['#74776a','#898978'],foot:'#555b50',wall:['#494f47','#606358','#777769','#8e8b7a','#a6a08c'],cap:['#9c9d89','#b2b29f','#c6c2ac'],lip:'#ded1b4',side:'#828374'},
 sea:{fringe:['#4d8584','#568e89'],foot:'#426769',wall:['#384e51','#526467','#6a7875','#87908a','#a3a69a'],cap:['#8c9a91','#a8afa0','#c0c0ab'],lip:'#d4d5be',side:'#71817c'}
};
// Interpolating cell-center occupancy gives rounded/chamfered contours.
// Art is clipped to the original occupied cells. Fringe represents scree
// or submerged stone, not a new walkable area.
function footprint(x,y,occupied){
 const grid=Array.from({length:11},(_,j)=>Array.from({length:5},(_,i)=>+Boolean(occupied(x+i-2,y+j-5))));
 return (u,v)=>{
  const a=(u-16)/32,b=(v-16)/32,i=Math.floor(a),j=Math.floor(b),f=a-i,t=b-j;
  const l=grid[j+5],r=grid[j+6];
  return (l[i+2]*(1-f)+l[i+3]*f)*(1-t)+(r[i+2]*(1-f)+r[i+3]*f)*t;
 };
}
// The south edge is the foot of an extrusion. The top/face break is
// displaced north from it by a compressed visual height across cell seams.
function profile(sample,u,maxHeight){
 const rows=112,start=-95,parts=new Array(16).fill(null);let k=0;
 while(k<rows){
  if(sample(u,start+k*2)<.48){k++;continue;}
  const first=k;while(k<rows&&sample(u,start+k*2)>=.48)k++;
  const span=(k-first)*2,height=Math.min(maxHeight,Math.max(8,Math.floor(span*.56)));
  for(let j=Math.max(first,48);j<Math.min(k,64);j++)parts[j-48]={south:(k-j)*2-1,north:(j-first)*2+1,height};
 }
 return parts;
}
export function paintProjectedFormation(g,sx,sy,x,y,occupied,kind){
 if(!occupied(x,y))return;
 const sample=footprint(x,y,occupied),p=volumes[kind],maxHeight=kind==='cliff'?56:24;
 const columns=Array.from({length:16},(_,i)=>profile(sample,i*2+1,maxHeight));
 for(let j=0;j<16;j++){
  const v=j*2+1;let previous='',start=0;
  for(let i=0;i<=16;i++){
   let color='';
   if(i<16){
    const u=i*2+1,X=x*32+u,Y=y*32+v,z=columns[i][j];
    if(!z){
     color=p.fringe[sample(u,v)>.38?0:1];
    }else if(z.south<3){
     color=p.foot;
    }else if(z.south<z.height){
     const depth=z.height-z.south,lipY=Y-depth;
     // Vertical clefts stay in the same x-column as they descend. Offset the
     // strata by a few pixels, so the stone reads as broken layers.
     const column=smooth(X,lipY,24),ledge=(smooth(X,lipY,40)-.5)*7;
     const band=depth+ledge;
     let tone=band<6?3:band<10?1:band<20?3:band<25?2:band<31?1:band<41?3:band<47?2:1;
     tone=clamp(tone+(column>.64?1:column<.33?-1:0),0,4);
     if(depth>8&&Math.abs(smooth(X+depth*.13,lipY,13)-.5)<.045)tone=0;
     if(z.south<7)tone=Math.min(tone,1);
     color=p.wall[tone];
    }else{
     const plane=smooth(X,Y,52)*.75+smooth(X+17,Y-21,23)*.25;
     const side=sample(u+5,v)<.48||sample(u-5,v)<.48;
     color=z.south-z.height<3?p.lip:side?p.side:p.cap[plane<.39?0:plane<.68?1:2];
     if(z.south-z.height>8&&z.north>6&&plane<.48&&Math.abs(Math.sin(X*.047+Y*.029+smooth(X,Y,70)*2))<.045)color=p.cap[0];
    }
   }
   if(color!==previous){if(previous){g.fillStyle=previous;g.fillRect(sx+start*2,sy+j*2,(i-start)*2,2);}start=i;previous=color;}
  }
 }
}
// Reefs remain below the water; never give them the wall of a solid rock.
export function paintSubmergedShelf(g,sx,sy,x,y,occupied){
 const sample=footprint(x,y,occupied),palette=['#43888a','#4b9290','#548f85','#609b8c','#6ba493'];
 for(let v=0;v<32;v+=2){let previous='',start=0;
  for(let u=0;u<=32;u+=2){let color='';
   if(u<32){const a=sample(u+1,v+1);if(a>.36){const n=smooth(x*32+u,y*32+v,45);color=palette[a<.52?0:a<.72?1:n<.38?2:n<.67?3:4];}}
   if(color!==previous){if(previous){g.fillStyle=previous;g.fillRect(sx+start,sy+v,u-start,2);}start=u;previous=color;}
  }
 }
}
export function paintFormation(g,sx,sy,x,y,occupied,kind){
 if(kind==='reef')paintSubmergedShelf(g,sx,sy,x,y,occupied);
 else paintProjectedFormation(g,sx,sy,x,y,occupied,kind);
}
export function paintSlope(g,sx,sy,x,y,level,height,theme=0){
 // Bilinear heights sampled from real neighbors, including tree cells.
 const samples=Array.from({length:3},(_,j)=>Array.from({length:3},(_,i)=>height(x+i-1,y+j-1)));
 const low=[['#91a36a','#8a9c65','#80905d'],['#78a593','#779d8d','#718e80'],['#65a36c','#709a68','#799363'],['#64766f','#6c7a71','#78867e']][theme]??['#91a36a','#8a9c65','#80905d'];
 const high=['#888a79','#929386','#a4a396','#b5b2a3','#c4c0af','#d3cdba'];
 for(let v=0;v<32;v+=2)for(let u=0;u<32;u+=2){
   const a=(u+1)/32-.5,b=(v+1)/32-.5,i=a<0?0:1,j=b<0?0:1,f=a<0?a+1:a,t=b<0?b+1:b;
   const z=(samples[j][i]*(1-f)+samples[j][i+1]*f)*(1-t)+(samples[j+1][i]*(1-f)+samples[j+1][i+1]*f)*t;
   const X=x*32+u,Y=y*32+v,n=materialNoise(X,Y),s=z+(n-.5)*1.5;
   g.fillStyle=s<4?low[clamp(Math.floor(s),0,2)]:high[clamp(Math.floor((s-4)*.72),0,5)];
   g.fillRect(sx+u,sy+v,2,2);
 }
}
