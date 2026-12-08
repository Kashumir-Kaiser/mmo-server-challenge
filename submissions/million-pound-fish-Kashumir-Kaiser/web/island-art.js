// Static terrain art and animated palm silhouettes for Ternhaven.
import { ridgeHeight, ABYSS_CELL } from './world-layout.js';
const sands=['#90a36a','#ead1a0','#ead1a0','#e4c993','#d9c18d','#bcb681'];
const hills=['#90a36a','#85995f','#7e925e','#7f905f','#828b65','#8d8b72','#929182','#a2a093','#b0ab9c','#bbb7a8','#bbb6ab','#cbc6b7','#d6d0c2'];
const soil=['#8f9e68','#82925c','#718451','#aab27d'];
function islandHash(x,y){return (Math.imul(x+31,73856093)^Math.imul(y+97,19349663))>>>0;}
function islandMix(a,b,t){const u=[1,3,5].map(i=>parseInt(a.slice(i,i+2),16)),v=[1,3,5].map(i=>parseInt(b.slice(i,i+2),16));return '#'+u.map((x,i)=>Math.round(x+(v[i]-x)*t).toString(16).padStart(2,'0')).join('');}
export function trenchDepth(x,y){return Math.max(0,Math.min(11,Math.floor((1-Math.hypot(x-ABYSS_CELL.x,y-ABYSS_CELL.y)/ABYSS_CELL.radius)*12)));}
export const trenchSurfaceColors=['#326c7a','#306674','#2b606f','#285969','#245263','#214c5d','#1c4658','#1a4052','#17394c','#153345','#122e40','#10283b'];
export function paintTrenchSurface(g,sx,sy,x,y,h){
  const depth=trenchDepth(x,y),col=trenchSurfaceColors[depth],r=(u,v,w,z,c)=>{g.fillStyle=c;g.fillRect(sx+u,sy+v,w,z);};
  r(0,0,32,32,col);
  for(let i=0;i<6;i++){const k=islandHash(h%997+i,x+y);r(2+k%24,2+(k>>>9)%26,2+k%5,1,islandMix(col,i%3===0?'#80b5ba':'#0b293b',i%3===0?.24:.18));}
  if(trenchDepth(x+1,y)!==depth||trenchDepth(x,y+1)!==depth){
    r(4+h%9,7+(h>>>8)%16,10,1,islandMix(col,'#87bbc1',.18));
    r(12+h%7,9+(h>>>8)%16,6,1,islandMix(col,'#87bbc1',.11));
  }
}
export function paintBeach(g,sx,sy,x,y,h,band){
  const r=(u,v,w,z,c)=>{g.fillStyle=c;g.fillRect(sx+u,sy+v,w,z);},base=sands[band];
  r(0,0,32,32,base);
  for(let i=0;i<13;i++){
    const k=islandHash(x*17+i,y*11),u=2+k%28,v=2+(k>>>9)%28;
    r(u,v,1+k%3,1,islandMix(base,i%3?'#b29e76':'#fff1c5',i%3?.32:.58));
  }
  if(band>=4){
    for(let i=0;i<5;i++){const k=islandHash(x+i*7,y+i*13),u=3+k%25,v=4+(k>>>7)%24;r(u,v,2,2,soil[k%4]);r(u+1,v-2,1,3,'#a4ae73');}
  }else if(h%7===0){
    const u=6+h%18,v=6+(h>>>8)%18;
    if(h%2){r(u,v,5,3,'#d3ac86');r(u+1,v-1,3,1,'#fff0cb');r(u+1,v+1,1,2,'#b48c6a');r(u+3,v,1,2,'#e6cfac');}
    else {r(u-2,v,7,2,'#ae8a60');r(u+1,v-2,2,5,'#bd9a6c');r(u,v,2,1,'#ead1a0');}
  }
}
export function paintHighland(g,sx,sy,x,y,h,level){
  const r=(u,v,w,z,c)=>{g.fillStyle=c;g.fillRect(sx+u,sy+v,w,z);};
  const n=ridgeHeight(x,y-1),e=ridgeHeight(x+1,y),s=ridgeHeight(x,y+1),w=ridgeHeight(x-1,y);
  // Continuous height shading with rocky ledges on the downhill edges.
  for(let v=0;v<32;v+=4)for(let u=0;u<32;u+=4){
    const fx=(u+2-16)/32,fy=(v+2-16)/32;
    const z=Math.max(0,Math.min(12,level+(fx<0?-fx*(w-level):fx*(e-level))+(fy<0?-fy*(n-level):fy*(s-level))));
    let col=islandMix(hills[Math.floor(z)],hills[Math.ceil(z)],z-Math.floor(z));
    if(level>=10)col=islandMix(col,'#89877f',.15);
    const k=islandHash(x*8+u/4,y*8+v/4);
    if(k%5===0)col=islandMix(col,k%2?'#e1d7bc':'#4e5a50',.13);
    r(u,v,4,4,col);
  }
  const base=hills[level];
  if(level>=5){
    if(n<level||w<level){r(0,0,32,2,islandMix(base,'#eee1c8',.46));r(0,2,2,18,islandMix(base,'#e9dfc9',.23));}
    if(s<level){
      const cliff=level>=10?11:5;
      for(let i=0;i<32;i+=4){const d=cliff+islandHash(x*8+i/4,y)%3;r(i,32-d,4,d,islandMix(base,'#46504a',level>=10?.56:.37));r(i,32-d,3,1,islandMix(base,'#f1e7cf',.23));}
    }
    if(e<level)r(29,6,3,26,islandMix(base,'#51564e',.36));
    for(let i=0;i<5;i++){const k=islandHash(x*13+i,y),u=3+k%24,v=5+(k>>>9)%19;r(u,v,4+k%4,1,islandMix(base,'#525a52',.32));if(i%2===0)r(u+1,v-1,3,1,islandMix(base,'#e4ddc7',.30));}
    if(level>=11){r(9,7,13,2,'#e2ddcf');r(12,5,7,2,'#e9e2d3');}
  }else{
    for(let i=0;i<10;i++){const k=islandHash(x*17+i,y*13),u=2+k%28,v=3+(k>>>9)%25;r(u,v,2,1,soil[k%4]);}
    if(h%7===0){r(14,13,4,2,'#6d8155');r(15,10,2,4,'#9fb178');}
  }
}
export function createPalmArt(sprite){
  return Array.from({length:3},(_,frame)=>sprite(32,44,(r,p)=>{
    const c=17+[-1,0,1][frame];
    p([[13,42],[11,35],[12,27],[14,20],[16,13],[20,12],[18,21],[16,29],[16,36],[19,42]],'#77553d');
    p([[15,40],[13,34],[14,27],[17,18],[19,14],[18,23],[16,30],[17,37],[18,40]],'#b88e60');
    for(let j=0;j<4;j++)r(14+(j>1?2:0),21+j*5,3,1,'#d8b17a');
    const fronds=[
      [[c,14],[c-7,6],[3,5],[0,9],[6,8],[11,10],[c-3,16]],
      [[c,13],[c-8,13],[3,17],[1,24],[6,21],[11,18],[c,17]],
      [[c,13],[c-2,4],[c+2,0],[c+5,3],[c+4,9],[c+2,14]],
      [[c,13],[c+6,5],[29,5],[32,10],[26,8],[22,11],[c+2,17]],
      [[c,14],[c+8,14],[30,19],[31,27],[27,24],[23,19],[c+2,18]],
      [[c,15],[c+4,21],[c+5,29],[c+2,24],[c-1,19],[c-2,16]]
    ];
    fronds.forEach((q,i)=>{p(q,'#315e48');p(q.map(([x,y],j)=>j===0?[x,y]:[x+(x<c?1:x>c?-1:0),y+1]),i%2?'#52835b':'#81a75f');});
    r(c-2,12,5,3,'#b4c67b');r(c-2,15,3,3,'#987045');r(c+1,16,2,3,'#b38b53');r(c,14,2,1,'#e0bf76');
  }));
}
