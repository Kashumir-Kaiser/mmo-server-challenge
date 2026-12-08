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
const palettes={
 sea:['#72aaa1','#4b8586','#53696d','#798886','#929b90','#aeb3a5','#c2c2ae'],
 reef:['#4b9590','#468d87','#3d817e','#367573','#548c82','#669b88'],
 cliff:['#63745e','#606a60','#747c6e','#909287','#a5a597','#bcb9a8','#d5cfc0'],
};
export function paintFormation(g,sx,sy,x,y,occupied,kind){
 const field=edgeField(x,y,occupied),p=palettes[kind],step=2;
 for(let v=0;v<32;v+=step){
   let prev='',start=0;
   for(let u=0;u<=32;u+=step){
     let c='';
     if(u<32){
       const X=x*32+u+1,Y=y*32+v+1,{d,dx,dy}=field(u+1,v+1),grain=materialNoise(X,Y);
       const rough=(smooth(X,Y,17)-.5)*5,depth=d+rough;
       if(kind==='reef'){
         // A broad translucent shelf, with connected interior strata.
         const z=depth<3?0:depth<9?1:depth<16?2:grain<.43?3:grain<.65?4:5;c=p[z];
       }else if(kind==='sea'){
         const face=dy<0&&Math.abs(dy)>Math.abs(dx)*.7;
         const z=depth<2?0:depth<5?1:face&&depth<13?2:depth<10?3:grain<.35?3:grain<.58?4:grain<.78?5:6;c=p[z];
       }else{
         const face=dy<0&&Math.abs(dy)>Math.abs(dx)*.7;
         const z=depth<3?0:face&&depth<14?1:depth<11?2:grain<.35?2:grain<.53?3:grain<.7?4:grain<.85?5:6;c=p[z];
       }
       // Sparse diagonal fissures cross cell boundaries rather than
       // restarting every tile. No uniform tile-border outlines.
       if(depth>10&&kind!=='reef'&&Math.abs(Math.sin(X*.036+Y*.061+smooth(X,Y,70)*2))<.075&&grain<.58)c=p[2];
     }
     if(c!==prev){if(prev){g.fillStyle=prev;g.fillRect(sx+start,sy+v,u-start,step);}start=u;prev=c;}
   }
 }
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
