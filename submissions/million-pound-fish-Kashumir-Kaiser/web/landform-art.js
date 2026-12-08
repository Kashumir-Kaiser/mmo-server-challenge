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
// Component-wide plan-oblique height fields: the perimeter is low, the
// interior rises in irregular tiers, and every descent exposes a rock face.
const palettes={
 cliff:{apron:['#93947c','#9c9d83','#858975'],top:['#a5a28a','#b7b29a','#c8c0a7','#dad0b6'],side:['#777969','#8b8977','#9f9a83'],face:['#4d5149','#626253','#797565','#908976','#ada38d'],lip:'#e5d8b8',foot:'#55594e'},
 sea:{apron:['#477c7d','#508783','#60908a'],top:['#8d9a8d','#a4ab9a','#bbbba4','#d2cbb0'],side:['#586d68','#72877d','#8e9a88'],face:['#344c4e','#4d6260','#62746b','#7e8b79','#9ba18d'],lip:'#dbd3b6',foot:'#3b5d5e'},
 reef:{apron:['#377c81','#3e8286','#438b88'],top:['#4a928e','#579b91','#68a396','#83ad9a'],side:['#438685','#4b8b86','#57968a'],face:['#3c7e81','#438985','#4d918a','#5d9b90','#6aa398'],lip:'#8bb5a4',foot:'#377c81'}
};
const formations=[],cellKey=(x,y)=>y*400+x,inside=(x,y)=>x>=0&&x<400&&y>=0&&y<400;
function makeFormation(x,y,occupied,kind){
 const cells=new Set(),queue=[[x,y]];cells.add(cellKey(x,y));let left=x,right=x,top=y,bottom=y;
 for(let i=0;i<queue.length;i++){
  const [a,b]=queue[i];left=Math.min(left,a);right=Math.max(right,a);top=Math.min(top,b);bottom=Math.max(bottom,b);
  for(const [u,v] of [[a-1,b],[a+1,b],[a,b-1],[a,b+1]])if(inside(u,v)&&!cells.has(cellKey(u,v))&&occupied(u,v)){cells.add(cellKey(u,v));queue.push([u,v]);}
 }
 const W=(right-left+1)*16+2,H=(bottom-top+1)*16+2,N=W*H,X0=left*32-2,Y0=top*32-2;
 const has=(a,b)=>inside(a,b)&&cells.has(cellKey(a,b)),shape=new Uint8Array(N),dist=new Uint16Array(N),levels=new Uint8Array(N),pixels=new Uint8Array(N);
 const p=palettes[kind],colors=[null,...p.apron,...p.top,...p.side,...p.face,p.lip,p.foot];
 // Palette indices: apron 1..3, caps 4..7, side facets 8..10,
 // walls 11..15, top lip 16, rock foot 17.
 const at=(u,v)=>{const a=u/32-.5,b=v/32-.5,i=Math.floor(a),j=Math.floor(b),f=a-i,t=b-j;return ((+has(i,j))*(1-f)+(+has(i+1,j))*f)*(1-t)+((+has(i,j+1))*(1-f)+(+has(i+1,j+1))*f)*t;};
 for(let j=1;j<H-1;j++)for(let i=1;i<W-1;i++){
  const X=X0+i*2+1,Y=Y0+j*2+1,k=j*W+i;
  if(!has(Math.floor(X/32),Math.floor(Y/32)))continue;
  const rough=smooth(X,Y,23)*.65+smooth(X+19,Y-7,10)*.35,coverage=at(X,Y);
  if(kind!=='reef'&&coverage>.35)pixels[k]=1+(rough>.68?1:rough<.30?2:0);
  const cutoff=kind==='reef'?.68+(rough-.5)*.42:.50+(rough-.5)*.23;
  if(coverage>=cutoff){shape[k]=1;dist[k]=30000;}
 }
 // Distance transform over the entire connected contour, not tile edges.
 for(let j=1;j<H-1;j++)for(let i=1;i<W-1;i++){
  const k=j*W+i;if(shape[k])dist[k]=Math.min(dist[k],dist[k-1]+10,dist[k-W]+10,dist[k-W-1]+14,dist[k-W+1]+14);
 }
 let deepest=0;
 for(let j=H-2;j>=1;j--)for(let i=W-2;i>=1;i--){const k=j*W+i;if(shape[k]){dist[k]=Math.min(dist[k],dist[k+1]+10,dist[k+W]+10,dist[k+W-1]+14,dist[k+W+1]+14);deepest=Math.max(deepest,dist[k]);}}
 // Adapt ledge height to the size of the formation.
 const tier=kind==='cliff'?Math.max(5,Math.round(deepest/60)):kind==='sea'?Math.max(3,Math.round(deepest/46)):Math.max(2,Math.round(deepest/60));
 let maxLevel=0;
 for(let j=1;j<H-1;j++)for(let i=1;i<W-1;i++){
  const k=j*W+i;if(!shape[k])continue;
  const X=X0+i*2+1,Y=Y0+j*2+1,relief=.65+.36*smooth(X,Y,70)+.20*smooth(X+81,Y-29,28),d=dist[k]/10;
  levels[k]=Math.min(kind==='reef'?15:70,Math.floor(d*relief/tier)*tier);
  maxLevel=Math.max(maxLevel,levels[k]);
 }
 // North-to-south painter's order. The rock is extruded upwards from each
 // height sample; descending steps expose vertical faces and occlude caps.
 for(let j=1;j<H-1;j++)for(let i=1;i<W-1;i++){
  const k=j*W+i;if(!shape[k])continue;
  const X=X0+i*2+1,Y=Y0+j*2+1,z=levels[k],south=levels[k+W],row=j-z;
  const topIndex=clamp(Math.floor(z/(tier*2)),0,2)+4,grain=smooth(X,Y,25),west=levels[k-1],east=levels[k+1];
  let col=clamp(topIndex+(grain>.76?1:grain<.20?-1:0),4,7);
  if(z>0&&east<z&&west>=z)col=8+(grain>.60?1:0);
  if(z>0&&west<z&&east>=z)col=7;
  if(z===0&&grain<.43)col=3;
  if(z>0&&south<z)col=16;
  if(z===0&&dist[k]<22)col=kind==='reef'?2:1;
  const put=(v,c)=>{const idx=v*W+i;if(v>=1&&v<H-1&&shape[idx])pixels[idx]=c;};
  put(row,col);
  if(south<z){
   const h=z-south;
   for(let v=1;v<=h;v++){
    const stepDepth=v/h,fracture=smooth(X+v*.8,Y-z*2,11);
    let tone=stepDepth<.27?4:stepDepth<.45?2:stepDepth<.7?3:1;
    if(fracture<.28)tone=Math.max(0,tone-2);
    if(fracture>.75)tone=Math.min(4,tone+1);
    if(v===h)tone=0;
    if(h>4&&v>1&&v<h&&Math.abs(fracture-.48)<.045)tone=0;
    put(row+v,11+tone);
   }
  }
 }
 // Retain indexed artwork only, discard temporary geometry arrays.
 return {occupied,kind,cells,left,top,W,H,pixels,colors,maxLevel,tier};
}
function formation(x,y,occupied,kind){
 const n=formations.findIndex(a=>a.kind===kind&&a.occupied===occupied&&a.cells.has(cellKey(x,y)));
 if(n>=0){const a=formations.splice(n,1)[0];formations.push(a);return a;}
 const a=makeFormation(x,y,occupied,kind);formations.push(a);if(formations.length>12)formations.shift();return a;
}
export function formationRelief(x,y,occupied,kind){
 if(!inside(x,y)||!occupied(x,y))return null;
 const a=formation(x,y,occupied,kind);
 return {height:a.maxLevel*2,step:a.tier*2,cells:a.cells.size};
}
// Extract only actual rock colors (not water or the submerged apron) from
// the exposed edge of the already generated formation. Six coarse reflected
// bands are enough at game scale; every color and span comes from its raster.
export function seaReflectionBands(x,y,occupied){
 if(!inside(x,y)||!occupied(x,y))return [];
 const a=formation(x,y,occupied,'sea'),ox=(x-a.left)*16+1,oy=(y-a.top)*16+1,rows=[];
 for(let i=0;i<6;i++){
  const v=oy+15-i*3,spans=[];
  if(v>=1&&v<a.H-1){
   let prev=0,start=0;
   for(let u=0;u<=16;u++){
    const n=u===16?0:a.pixels[v*a.W+ox+u],color=n>=4?n:0;
    if(color!==prev){if(prev)spans.push([start*2,(u-start)*2,a.colors[prev]]);start=u;prev=color;}
   }
  }
  rows.push(spans);
 }
 return rows;
}
function paintRelief(g,sx,sy,x,y,occupied,kind){
 if(!inside(x,y)||!occupied(x,y))return;
 const a=formation(x,y,occupied,kind),ox=(x-a.left)*16+1,oy=(y-a.top)*16+1;
 for(let v=0;v<16;v++){let prev=0,run=0;for(let u=0;u<=16;u++){const c=u===16?0:a.pixels[(oy+v)*a.W+ox+u];if(c!==prev){if(prev){g.fillStyle=a.colors[prev];g.fillRect(sx+run*2,sy+v*2,(u-run)*2,2);}prev=c;run=u;}}}
}
export function paintProjectedFormation(g,sx,sy,x,y,occupied,kind){paintRelief(g,sx,sy,x,y,occupied,kind);}
export function paintSubmergedShelf(g,sx,sy,x,y,occupied){paintRelief(g,sx,sy,x,y,occupied,'reef');}
export function paintFormation(g,sx,sy,x,y,occupied,kind){paintRelief(g,sx,sy,x,y,occupied,kind);}
// Walkable slopes are lit according to their normal instead of being painted
// in concentric elevation rings. Quantized palettes are built once per biome.
const slopePalettes=new Map();
function slopePalette(grass){
 let cached=slopePalettes.get(grass);if(cached)return cached;
 const rgb=c=>[1,3,5].map(i=>parseInt(c.slice(i,i+2),16));
 const a=rgb(grass),b=rgb('#9f9c88');
 cached=Array.from({length:13},(_,m)=>Array.from({length:11},(_,l)=>{
  const t=m/12,q=(l-5)*4;
  return '#'+a.map((c,i)=>clamp(Math.round(c+(b[i]-c)*t+q),0,255).toString(16).padStart(2,'0')).join('');
 }));
 slopePalettes.set(grass,cached);return cached;
}
export function paintSlope(g,sx,sy,x,y,level,height,theme=0,grass){
 const base=grass??['#90a36a','#78a593','#65a36c','#64766f'][theme]??'#90a36a';
 const palette=slopePalette(base);
 const samples=Array.from({length:5},(_,j)=>Array.from({length:5},(_,i)=>height(x+i-2,y+j-2)));
 const mix=(a,b,t)=>a+(b-a)*t;
 const at=(i,j)=>samples[j][i],gx=(i,j)=>(at(i+1,j)-at(i-1,j))*.5,gy=(i,j)=>(at(i,j+1)-at(i,j-1))*.5;
 for(let v=0;v<32;v+=2){
  let last='',run=0;
  for(let u=0;u<=32;u+=2){
   let c='';
   if(u<32){
    const a=(u+1)/32-.5,b=(v+1)/32-.5,i=a<0?1:2,j=b<0?1:2,f=a<0?a+1:a,t=b<0?b+1:b;
    const bilinear=fn=>mix(mix(fn(i,j),fn(i+1,j),f),mix(fn(i,j+1),fn(i+1,j+1),f),t);
    const z=bilinear(at),dx=bilinear(gx),dy=bilinear(gy),X=x*32+u,Y=y*32+v;
    const n=smooth(X,Y,46)*.75+smooth(X+37,Y-21,22)*.25;
    const material=clamp((z-1.4+(n-.5)*2.4)/7.6,0,1);
    const light=clamp(Math.round(5+dy*1.9+dx*.75+(n-.5)*2.4),0,10);
    c=palette[Math.round(material*12)][light];
   }
   if(c!==last){if(last){g.fillStyle=last;g.fillRect(sx+run,sy+v,u-run,2);}run=u;last=c;}
  }
 }
}
