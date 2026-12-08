// Fixed-size shared environment atlas. Landscape tiles are baked into
// existing terrain chunks. Props and houses are single cached blits.
import {CENTRAL_ISLANDS,centralCell} from './central-islands.js';
import {createOceanArt} from './ocean-art.js';
const styles=[
 {wall:'#e0b483',shade:'#a87957',roof:'#a73f36',hi:'#dc8351',edge:'#693d32',trim:'#f1c16c',stone:'#b5a08b',path:'#a96042'},
 {wall:'#e0e5cf',shade:'#adbaa6',roof:'#36786c',hi:'#8cb69b',edge:'#375d55',trim:'#d7d8ab',stone:'#97b0a7',path:'#a5bab0'},
 {wall:'#d9b886',shade:'#9e794f',roof:'#3a8174',hi:'#9bc7a0',edge:'#4b6554',trim:'#ebcc89',stone:'#899d82',path:'#c4a174'},
 {wall:'#a4afb1',shade:'#717e87',roof:'#414e65',hi:'#7e8f9e',edge:'#303b4a',trim:'#d8b875',stone:'#8c989e',path:'#6e828c'}
];
const ink='#344345',wood='#785b42';
function rasterPoly(r,points,c){
 const lo=Math.min(...points.map(p=>p[1])),hi=Math.max(...points.map(p=>p[1]));
 for(let y=lo;y<hi;y++){const xs=[];for(let i=0,j=points.length-1;i<points.length;j=i++){const [a,b]=points[j],[d,e]=points[i];if((b>y+.5)!==(e>y+.5))xs.push(a+(y+.5-b)*(d-a)/(e-b));}xs.sort((a,b)=>a-b);for(let i=0;i+1<xs.length;i+=2){const a=Math.ceil(xs[i]-.5),b=Math.ceil(xs[i+1]-.5);if(b>a)r(a,y,b-a,1,c);}}
}
function paintHouse(r,p,t,job){
 const s=styles[t],base=41;
 r(2,base-2,28,4,'#536c59');r(4,19,24,21,s.edge);r(6,21,20,18,s.wall);
 if(t===0){
  // Double-eaved martial halls, red columns, gold filigree.
  p([[0,22],[4,17],[9,15],[13,8],[19,8],[23,15],[28,17],[32,22]],s.edge);
  p([[1,20],[7,16],[11,15],[14,10],[18,10],[21,15],[25,16],[31,20]],s.roof);
  r(2,20,28,2,s.hi);r(5,22,2,17,s.roof);r(25,22,2,17,s.roof);
  r(11,5,10,2,s.trim);r(14,3,4,2,s.trim);r(6,24,20,1,s.trim);
 }else if(t===1){
  // Layered upturned pavilion, pale screens and open lattice.
  p([[0,22],[3,17],[8,18],[13,11],[19,11],[24,18],[29,17],[32,22]],s.edge);
  p([[2,20],[8,19],[13,13],[19,13],[24,19],[30,20]],s.roof);r(2,21,28,2,s.hi);
  p([[8,13],[12,9],[14,4],[18,4],[20,9],[24,13]],s.edge);p([[9,11],[14,6],[18,6],[23,11]],s.roof);
  r(8,12,16,1,s.hi);r(7,24,1,15,s.shade);r(24,24,1,15,s.shade);
 }else if(t===2){
  // Raised timber sheds with asymmetrical awnings, ropes and deck stairs.
  r(3,36,26,4,wood);for(const x of [6,24])r(x,38,2,5,s.edge);
  p([[0,20],[7,10],[22,7],[32,18],[32,22],[0,22]],s.edge);
  p([[2,19],[8,11],[22,9],[30,18],[30,20],[2,20]],s.roof);
  for(let x=6;x<29;x+=5)r(x,17,2,3,s.hi);r(1,25,30,2,s.trim);
  for(let x=0;x<30;x+=4)r(x,27,3,4,x%8?s.roof:s.trim);
  r(9,40,14,2,s.shade);r(7,42,18,2,s.wall);
 }else{
  // Battlement roof, slate buttresses, narrow lighted arrow-slit windows.
  r(3,14,26,8,s.roof);for(let x=3;x<30;x+=6)r(x,10,4,5,s.edge);
  r(4,16,24,2,s.hi);r(2,18,5,22,s.shade);r(25,18,5,22,s.shade);
  r(3,18,2,19,s.stone);r(27,18,2,19,s.stone);
  for(const y of [24,30,36]){r(7,y,18,1,s.shade);r(8+(y%4),y+1,1,4,s.shade);}
 }
 r(12,29,8,12,s.edge);r(14,30,4,10,wood);r(16,34,1,1,s.trim);
 for(const x of [8,22]){r(x,27,3,6,s.edge);r(x+1,28,1,4,'#d8c492');}
 if(job===0||job===1){r(4,34,5,5,wood);r(5,35,3,1,s.trim);r(23,34,6,5,wood);r(24,35,4,1,s.trim);}
 if(job===3){r(14,22,4,5,s.trim);r(15,23,2,3,s.edge);}
 if(job===4||job===6){r(1,36,4,3,s.stone);r(27,36,4,3,s.stone);}
}
function paintTree(r,p,t,v){
 const s=styles[t],trunk=t===1?'#708d58':'#725942';
 r(7,40,18,3,'#536b56');
 if(t===1){ // bamboo grove with spaced nodes and leaf clusters
  for(const [x,h] of [[8,29],[14,37],[20,33],[25,25]]){r(x,42-h,2,h,trunk);r(x,42-h,1,h,'#b4ca80');for(let y=44-h;y<39;y+=6)r(x-1,y,4,1,'#4c7255');for(let y=43-h;y<32;y+=8){p([[x,y],[x-8,y-4],[x-4,y+1],[x,y+2]],'#487b5c');p([[x+1,y+2],[x+8,y-2],[x+5,y+3]],'#83a96c');}}
 }else if(t===2){ // broad tropical canopy
  p([[13,43],[11,31],[15,17],[19,16],[16,30],[19,43]],trunk);r(15,22,2,17,'#b59a65');
  for(const q of [[[16,17],[5,7],[0,10],[4,15],[15,20]],[[16,17],[10,2],[16,1],[21,8],[19,17]],[[16,17],[27,5],[32,9],[27,13],[19,21]],[[16,17],[27,18],[32,28],[25,25],[19,21]],[[16,17],[6,18],[0,28],[7,25],[16,21]]]){p(q,'#386b50');p(q.map(([x,y],j)=>[j?x:16,y+2]),'#77a964');}
 }else{
  const leaves=t===0?['#485e48','#896441','#be7950']:['#394f4c','#537268','#8caaa0'];
  r(14,23,4,19,trunk);r(15,25,1,15,'#a78b63');
  for(let y=0;y<3;y++){const top=2+y*9,w=7+y*4;p([[16,top],[16+w,top+13],[16+w-3,top+15],[16-w,top+15],[16-w-2,top+13]],leaves[0]);p([[16,top+2],[16+w-2,top+11],[16,top+12],[16-w+2,top+11]],leaves[1]);r(13,top+7,6,2,leaves[2]);}
 }
}
export const SCHOOL_FEATURES=['dragon','drum','dummy','forge','anvil','gate','weapon','lantern','pagoda','incense','zenstone','moonarch','nets','crates','barrels','workbench','crane','spire','trophy','ribs','scoreboard','stormgate','banner'];
function feature(r,p,k,t){
 const s=styles[t];r(3,40,26,3,'#526c5a');
 if(k==='dragon'){ // crouching carved dragon and plinth
  r(3,34,26,8,s.edge);r(5,34,22,4,s.stone);p([[5,34],[5,27],[10,23],[15,25],[21,18],[20,11],[25,8],[29,12],[28,18],[24,20],[24,27],[19,33]],ink);
  p([[7,31],[7,27],[11,25],[16,27],[23,19],[22,12],[25,10],[27,13],[25,19],[22,26],[18,31]],'#bba77f');r(25,13,2,1,'#f4df94');r(24,7,2,4,s.trim);r(10,23,4,2,s.trim);r(18,29,6,4,s.stone);
 }else if(k==='gate'||k==='stormgate'){
  r(4,15,4,26,s.edge);r(24,15,4,26,s.edge);r(5,17,2,23,s.roof);r(25,17,2,23,s.roof);
  p([[1,17],[5,10],[10,12],[16,5],[22,12],[27,10],[31,17]],s.edge);p([[3,15],[11,13],[16,7],[21,13],[29,15]],s.roof);r(1,17,30,2,s.trim);r(12,19,8,5,s.trim);r(14,20,4,3,s.roof);r(2,38,8,3,s.stone);r(22,38,8,3,s.stone);
 }else if(k==='dummy'){r(13,8,6,32,wood);r(8,14,16,3,s.edge);r(5,18,22,5,s.trim);r(6,19,4,3,s.roof);r(22,19,4,3,s.roof);r(10,10,12,11,s.trim);r(13,12,6,5,wood);r(10,27,12,6,s.roof);r(5,38,22,3,s.stone);}
 else if(k==='drum'){r(6,24,4,17,wood);r(22,24,4,17,wood);p([[4,16],[9,10],[23,10],[28,16],[28,28],[23,34],[9,34],[4,28]],s.edge);p([[6,16],[10,12],[22,12],[26,16],[26,28],[22,32],[10,32],[6,28]],s.roof);r(7,17,18,2,s.trim);r(7,27,18,2,s.trim);r(13,21,6,3,s.trim);}
 else if(k==='forge'){r(3,23,26,18,s.edge);r(6,25,20,14,s.stone);r(11,29,10,10,'#5a342c');r(13,32,6,5,'#e2783d');r(15,34,3,3,'#f5c56b');r(20,9,7,17,s.shade);r(18,8,11,3,s.edge);r(4,21,24,3,s.roof);}
 else if(k==='anvil'){r(5,31,22,10,wood);r(8,27,16,5,s.edge);p([[2,20],[30,20],[25,25],[20,26],[20,31],[12,31],[12,26],[5,25]],'#606d70');r(4,20,24,2,'#a6b6b0');}
 else if(k==='weapon'){r(4,13,3,27,wood);r(25,13,3,27,wood);r(4,20,24,2,wood);for(let x=9;x<25;x+=5){r(x,7,2,31,s.trim);r(x-1,7,4,10,s.stone);r(x,9,1,7,'#e6dfc8');}}
 else if(k==='lantern'||k==='banner'){r(14,8,3,33,wood);r(10,38,11,4,s.stone);r(9,7,15,3,s.edge);if(k==='lantern'){r(9,11,13,13,s.edge);r(10,12,11,11,t===0?'#d45642':'#c4b471');r(12,13,2,9,s.trim);r(8,24,15,2,s.trim);r(14,26,2,4,s.roof);}else{r(17,10,12,20,s.roof);p([[17,30],[29,30],[23,35]],s.roof);r(18,11,2,18,s.trim);r(22,15,5,2,s.trim);r(24,17,2,6,s.trim);}}
 else if(k==='pagoda'){r(8,26,16,15,s.stone);for(const [y,w] of [[6,9],[15,19],[24,29]]){const x=(32-w)>>1;p([[x,y+5],[x+4,y+2],[16,y-3],[x+w-4,y+2],[x+w,y+5]],s.edge);r(x+1,y+4,w-2,2,s.roof);r(x+2,y+5,w-4,1,s.hi);r(13,y+6,6,4,s.wall);}r(12,33,8,8,s.edge);}
 else if(k==='incense'){r(8,35,16,6,s.stone);r(11,23,10,12,s.edge);p([[4,22],[10,17],[22,17],[28,22],[24,28],[8,28]],s.roof);r(10,20,12,3,s.trim);r(14,12,1,9,s.trim);r(18,11,1,10,s.trim);r(15,8,2,4,'#b5c9bf');r(18,5,3,3,'#b5c9bf');}
 else if(k==='zenstone'||k==='spire'){const z=k==='spire'?5:17;p([[2,40],[4,29],[11,24],[13,z],[17,z+2],[22,22],[26,27],[31,40]],s.edge);p([[4,39],[7,29],[13,24],[15,z+2],[17,z+4],[21,26],[25,31],[28,39]],s.stone);p([[8,30],[15,z+2],[17,z+4],[15,27],[12,33]],s.hi);r(8,37,8,1,s.shade);}
 else if(k==='moonarch'){for(let y=8;y<39;y++){const v=y-24,outer=Math.sqrt(Math.max(0,16*16-v*v)),inner=Math.sqrt(Math.max(0,10*10-v*v));const a=Math.floor(outer),b=Math.ceil(inner);if(a>b){r(16-a,y,a-b,1,s.edge);r(16+b,y,a-b,1,s.edge);r(17-a,y,Math.max(0,a-b-1),1,s.stone);r(16+b,y,Math.max(0,a-b-1),1,s.stone);}}r(3,38,26,3,s.stone);}
 else if(k==='nets'){r(3,13,3,28,wood);r(26,13,3,28,wood);r(3,14,26,2,s.trim);for(let x=6;x<28;x+=5)for(let y=17;y<35;y+=5){r(x,y,1,4,s.trim);r(x,y,5,1,s.trim);}r(7,35,18,3,s.roof);}
 else if(k==='crates'||k==='barrels'){for(const [x,y] of [[3,25],[17,27],[9,15]]){r(x,y,12,13,s.edge);r(x+1,y+1,10,11,wood);r(x+2,y+2,8,2,s.trim);r(x+1,y+8,10,1,s.trim);if(k==='crates')r(x+5,y+3,1,9,s.trim);else r(x+2,y+5,8,2,s.shade);}}
 else if(k==='workbench'){r(4,28,3,12,wood);r(25,28,3,12,wood);r(1,23,30,6,s.edge);r(2,23,28,3,s.trim);r(5,19,17,2,s.stone);r(6,17,2,6,s.edge);r(23,17,5,6,s.roof);}
 else if(k==='crane'){r(5,8,5,33,wood);r(6,8,2,30,s.trim);r(5,8,24,4,s.edge);r(7,8,21,2,s.trim);for(let a=0;a<12;a++)r(10+a,21-a,2,2,wood);r(26,12,1,17,s.trim);r(24,28,5,3,s.edge);r(18,31,12,10,wood);r(19,32,10,2,s.trim);}
 else if(k==='trophy'){r(4,33,24,8,s.edge);r(6,33,20,3,s.stone);p([[4,30],[8,12],[16,8],[24,12],[28,30],[23,33],[9,33]],s.stone);p([[8,27],[12,16],[20,16],[24,27],[20,30],[12,30]],s.edge);r(10,12,4,4,s.trim);r(18,12,4,4,s.trim);r(13,21,6,2,'#e8d9b0');}
 else if(k==='ribs'){for(let y=7;y<40;y++){const u=y-23,w=Math.floor(12*Math.sqrt(Math.max(0,1-u*u/256)));if(w>0){r(15-w,y,3,1,'#d0cbb1');r(15+w,y,3,1,'#e1d9bd');}}r(4,38,24,3,s.stone);r(15,12,2,24,'#a6a18e');}
 else if(k==='scoreboard'){r(3,16,3,25,wood);r(26,16,3,25,wood);r(1,9,30,25,s.edge);r(3,11,26,21,s.roof);r(4,12,24,3,s.trim);for(let j=0;j<4;j++){r(5,17+j*3,4,1,s.trim);r(12,17+j*3,12-j*2,1,s.wall);}}
}
// Connected pond: only exposed banks receive a rim. World-space ripples
// continue across cells and chunk boundaries; the collision mask is unchanged.
export function paintConnectedPond(r,x,y,seed,connected,stone){
  const n=connected(x,y-1),s=connected(x,y+1),w=connected(x-1,y),e=connected(x+1,y);
  const nw=n&&w&&!connected(x-1,y-1),ne=n&&e&&!connected(x+1,y-1),sw=s&&w&&!connected(x-1,y+1),se=s&&e&&!connected(x+1,y+1);
  const distance=(u,v)=>Math.min(n?64:v,s?64:32-v,w?64:u,e?64:32-u,nw?Math.hypot(u,v):64,ne?Math.hypot(32-u,v):64,sw?Math.hypot(u,32-v):64,se?Math.hypot(32-u,32-v):64);
  for(let v=0;v<32;v+=2){
    let start=0,prev='';
    for(let u=0;u<=32;u+=2){
      let color='';
      if(u<32){
        const d=distance(u+1,v+1),X=x*32+u,Y=y*32+v,phase=(Math.imul(Math.floor(Y/12)+7,17)>>>0)%47;
        color=d<2?stone:d<5?'#416b68':d<9?'#527f7b':Y%12<2&&(X+phase)%47<10?'#85b3a4':'#609b91';
      }
      if(color!==prev){if(prev)r(start,v,u-start,2,prev);start=u;prev=color;}
    }
  }
  if(seed%5===0&&distance(16,16)>10){
    r(11,15,9,5,'#497c58');r(12,14,6,2,'#82ad74');r(15,15,2,2,'#e5c4be');r(16,18,3,1,'#385f4e');
  }
}
// Material footprints for scenery; rasterized once per cached terrain chunk.
export function paintGroundPatch(r,cx,cy,rx,ry,colors,seed){
 for(let v=-ry;v<=ry;v++){
  const half=Math.floor(rx*Math.sqrt(Math.max(0,1-(v/(ry+.5))**2)));
  const left=Math.max(0,cx-half),right=Math.min(32,cx+half+1),y=cy+v;
  if(right<=left||y<0||y>=32)continue;
  r(left,y,right-left,1,colors[0]);
  if(right-left>4&&Math.abs(v)<ry)r(left+2,y,right-left-4,1,colors[1]);
 }
 for(let j=0;j<5;j++){
  const u=((seed>>>((j*5)%25))%rx)-Math.floor(rx/2),v=((seed>>>((j*3+7)%25))%ry)-Math.floor(ry/2);
  const x=cx+u,y=cy+v;
  if(x>=0&&x+2<=32&&y>=0&&y<32)r(x,y,2,1,colors[2]);
 }
}
const gardenSoils=[['#9d8955','#b6a06a','#d1bb7e'],['#678f7a','#819b79','#b2c795'],['#548b5c','#72945c','#a1b877'],['#53665e','#708174','#a1a796']];
// Road entrances share the exact palette and width of the adjoining path.
export function paintPlazaApproach(r,side,style){
  for(const [inset,c] of [[0,style.edge],[2,style.path],[4,style.stone]]){
    const lo=8+inset,wide=16-2*inset;
    if(side==='n'){r(lo,0,wide,10,c);r(lo-2,8,wide+4,4,c);}
    else if(side==='s'){r(lo,22,wide,10,c);r(lo-2,20,wide+4,4,c);}
    else if(side==='w'){r(0,lo,10,wide,c);r(8,lo-2,4,wide+4,c);}
    else if(side==='e'){r(22,lo,10,wide,c);r(20,lo-2,4,wide+4,c);}
  }
}
export function paintSchoolGround(g,sx,sy,x,y,region,seed){
 const i=region.island,t=i.theme,s=styles[t],dx=x-i.cx,dy=y-i.cy;
 const r=(a,b,w,h,c)=>{g.fillStyle=c;g.fillRect(sx+a,sy+b,w,h);};
 if(region.kind==='road'){
  if(region.plaza){
   for(let v=0;v<32;v+=2)for(let u=0;u<32;u+=2){
    const a=dx*32+u-15,b=dy*32+v-15,d=Math.hypot(a,b);let c=s.path;
    if(t===0){const border=Math.max(Math.abs(a),Math.abs(b));if(border>100||border>86&&border<91)c=s.trim;else if(d<61&&d>56)c=s.trim;else if(d<52){const wave=Math.sin((a+b*.4)/13)*19;if(Math.abs(b-wave)<11||a>24&&a<42&&Math.abs(b)<24)c=s.trim;else c='#85433c';}}
    else if(t===1){if(d<87){let side=a<0;if(Math.hypot(a,b+43)<43)side=false;if(Math.hypot(a,b-43)<43)side=true;if(Math.hypot(a,b+43)<11)side=true;if(Math.hypot(a,b-43)<11)side=false;c=side?'#405b59':'#e5e2ca';}else if(d<92)c=s.edge;else if(d<100)c=s.trim;}
    else if(t===2){if(Math.abs(a)%36<3||Math.abs(b)%36<3)c=s.edge;else if(Math.abs(a)<8||Math.abs(b)<8||Math.abs(a-b)<4||Math.abs(a+b)<4)c=s.trim;else if(d<65&&d>59)c=s.roof;}
    else {const border=Math.max(Math.abs(a),Math.abs(b));if(border>100||d<81&&d>76)c=s.trim;else if(Math.abs(a-(b<0?b*.45+22:b*.45-22))<9&&Math.abs(b)<71||Math.abs(b)<7&&Math.abs(a)<26)c=s.trim;else if(d<76)c='#485969';}
    r(u,v,2,2,c);
   }
   for(const [side,a,b] of [['n',0,-1],['s',0,1],['w',-1,0],['e',1,0]]){
    const neighbor=centralCell(x+a,y+b);
    if(neighbor?.island===i&&['road','pier'].includes(neighbor.kind)&&!neighbor.plaza)paintPlazaApproach(r,side,s);
   }
  }else{
   const path=(a,b)=>{const c=centralCell(a,b);return c?.island===i&&['road','pier'].includes(c.kind);};
   const N=path(x,y-1)||centralCell(x,y-1)?.kind==='home',S=path(x,y+1),W=path(x-1,y),E=path(x+1,y);
   for(const [inset,c] of [[0,s.edge],[2,s.path],[4,s.stone]]){
     const lo=8+inset,hi=24-inset;
     r(W?0:lo,lo,(E?32:hi)-(W?0:lo),hi-lo,c);
     r(lo,N?0:lo,hi-lo,(S?32:hi)-(N?0:lo),c);
   }
  }
 }else if(region.kind==='home'){
  // Footings blend with soil and the doorstep matches the south road.
  paintGroundPatch(r,16,24,15,7,[s.shade,s.stone,s.path],seed);
  for(const [inset,c] of [[0,s.edge],[2,s.path],[4,s.stone]])r(8+inset,23,16-2*inset,9,c);
 }else if(region.kind==='tree'){
  paintGroundPatch(r,16,25,11,5,gardenSoils[t],seed);
  r(11,24,4,1,'#705e48');r(17,26,4,1,'#705e48');
 }else if(region.kind==='feature'&&region.feature==='pond'){
  paintConnectedPond(r,x,y,seed,(a,b)=>{const c=centralCell(a,b);return c?.island===i&&c.feature==='pond';},s.stone);
 }else if(region.kind==='feature'){
  const work=['nets','crates','barrels','workbench','crane','forge','anvil','dummy','weapon'].includes(region.feature);
  const small=['lantern','banner'].includes(region.feature);
  const natural=['zenstone','spire','ribs'].includes(region.feature);
  const colors=natural?gardenSoils[t]:work?[s.shade,s.wall,s.edge]:[s.edge,s.stone,s.trim];
  paintGroundPatch(r,16,25,small?7:14,small?3:6,colors,seed);
 }else if(region.kind==='land'&&!region.height){
  // Small irregular clusters instead of stamped full-cell rectangles.
  const col=t===0?'#c6ae72':t===1?'#aab99c':t===2?'#9fc17b':'#99a69d';
  for(let j=0;j<6;j++){const a=3+(seed+j*13)%26,b=3+((seed>>>8)+j*17)%26;r(a,b,2+(seed+j)%3,1,col);}
 }
}
export function createSchoolArt(){
 const atlas=Object.assign(document.createElement('canvas'),{width:512,height:512}),g=atlas.getContext('2d');
 let slot=0;const bake=(paint)=>{const x=(slot%16)*32,y=Math.floor(slot++/16)*48;const r=(a,b,w,h,c)=>{const l=Math.max(0,a),t=Math.max(0,b),rr=Math.min(32,a+w),bb=Math.min(48,b+h);if(rr<=l||bb<=t)return;g.fillStyle=c;g.fillRect(x+l,y+t,rr-l,bb-t);};paint(r,(pts,c)=>rasterPoly(r,pts,c));return {x,y,w:32,h:48};};
 const houses=styles.map((s,t)=>Array.from({length:7},(_,j)=>bake((r,p)=>paintHouse(r,p,t,j))));
 const trees=styles.map((s,t)=>bake((r,p)=>paintTree(r,p,t)));
 const props=styles.map((s,t)=>Object.fromEntries([...new Set(CENTRAL_ISLANDS[t].features.map(a=>a[2]))].filter(k=>k!=='pond').map(k=>[k,bake((r,p)=>feature(r,p,k,t))])));
 if(slot>128)throw Error('School atlas overflow');
 const ocean=createOceanArt(atlas,g,Math.ceil(slot/16)*48);
 const draw=(ctx,s,x,y)=>ctx.drawImage(atlas,s.x,s.y,s.w,s.h,x,y-16,s.w,s.h);
 return {ocean,house:(ctx,t,j,x,y)=>draw(ctx,houses[t][j]??houses[t][0],x,y),tree:(ctx,t,x,y)=>draw(ctx,trees[t],x,y),feature:(ctx,t,k,x,y)=>{const s=props[t][k];if(s)draw(ctx,s,x,y);},slots:slot};
}
