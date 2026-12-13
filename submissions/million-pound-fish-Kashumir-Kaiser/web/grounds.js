// A single authored surface serves both chart and world. Never use its
// categories as layer permissions or to guess a future hotspot.
import rows from './surface.json' with {type:'json'};
export const surface=(x,y)=>rows[y]?.[x];
export function travelAt(x,y){
  const c=surface(Math.min(399,Math.floor(x/25)),Math.min(399,Math.floor(y/25)));
  return c==='D'||c==='L'?0:c==='C'||c==='d'?3:1;
}
export const grounds=[
 {x:1625,y:4775,name:'Lantern Shoal',color:'#ffbe68',icon:'☾'},
 {x:4625,y:4775,name:'Glasswater Station',color:'#86e0d0',icon:'Ⅱ'},
 {x:7625,y:4775,name:'Marlin Exchange',color:'#ff967c',icon:'⚑'}
];
export const groundAt=x=>grounds[x<3125?0:x<6125?1:2];
export const inBerth=(x,y)=>surface(Math.floor(x/25),Math.floor(y/25))==='P';
export function paintGrounds(g,cx,cy){
  // Chunk coordinates are integers. Clip automatically at the canvas edge.
  if(cy<23||cy>24)return;
  for(const [id,site] of grounds.entries()){
    const dx=site.x*1.28-64-cx*256,dy=189*32-cy*256;
    if(dx>=256||dx<=-128)continue;
    const r=(x,y,w,h,c)=>{g.fillStyle=c;g.fillRect(dx+x,dy+y,w,h);};
    const ink='#203e44',rope='#d7b078',ivory='#fff0b6',c=site.color;
    function beam(x,y,w,h){
      r(x-1,y+3,w+2,h+1,'#254f58');r(x-1,y-1,w+2,h+2,ink);
      r(x,y,w,h,'#996446');r(x,y,w,2,'#edbf82');
      for(let u=2;u<w;u+=6){r(x+u,y+2,1,h-2,'#67493d');r(x+u+1,y+2,1,h-2,'#c78a58');}
      for(let u of [x+1,x+w-5]){r(u,y-2,4,h+3,ink);r(u,y-3,4,4,rope);r(u+1,y-2,2,2,'#805438');}
    }
    function float(x,y){
      r(x-3,y+3,7,2,'#29515a');r(x-2,y-3,5,6,ink);r(x-1,y-2,3,4,c);r(x-1,y,3,1,ivory);
    }
    for(let x of [2,125])for(let y of [2,125]){
      r(x===2?x:x-9,y,10,1,c);r(x,y===2?y:y-9,1,10,c);
      float(x===2?6:121,y===2?7:119);
    }
    if(id===0){
      beam(32,19,64,10);
      for(let x of [37,88]){r(x,3,3,20,ink);r(x,3,1,18,rope);}
      for(let j=0;j<5;j++)for(let i=0;i<=48;i++){
        const y=5+Math.round(6*Math.sin(i/48*Math.PI))+j*2+(i%4===0?1:0);
        r(40+i,y,1,1,(i+j)%2?rope:'#845a43');
      }
      for(const x of [39,63,87]){
        r(x-4,9,9,10,ink);r(x-3,10,7,8,'#e57e42');r(x-1,10,3,8,ivory);r(x,19,1,3,c);
      }
      for(let i=0;i<13;i++){
        const x=16+i*8,y=96+Math.round(Math.sin(Math.PI*i/12)*20);
        float(x,y);if(i%2){r(x,y-12,7,2,'#97c6b2');r(x-2,y-13,2,4,'#6aada8');}
      }
    }else if(id===1){
      for(let y of [20,103]){
        beam(23,y,82,8);r(32,y+2,64,3,'#208878');r(36,y+2,56,1,c);
        for(const x of [37,87]){
          r(x,y-16,4,20,ink);r(x+1,y-15,2,17,ivory);
          for(let i=0;i<4;i++)r(x+1,y-i*4,3,2,'#ce7049');
          r(x-1,y-17,6,3,c);
        }
      }
      r(55,9,18,17,ink);r(57,11,14,12,c);r(59,13,10,8,'#1c5158');r(63,15,3,3,ivory);
    }else{
      beam(23,20,83,9);beam(42,105,44,9);
      r(39,1,3,22,ink);r(40,2,1,19,rope);
      for(let j=0;j<10;j++)r(42,2+j,22-2*j,1,j===3?ivory:c);
      r(72,7,3,16,ink);r(60,7,28,2,rope);
      for(let x of [62,85]){r(x,9,1,6,ink);r(x-5,15,11,2,c);r(x-3,17,7,1,rope);}
      for(let i=0;i<39;i++){
        const h=Math.round(Math.sin(Math.PI*i/39)*4);
        r(45+i,100-h,1,h+1,ink);r(45+i,101,1,h,ivory);
      }
      for(let i=0;i<7;i++){r(42+i,93+i,1,15-2*i,ink);r(59+i,89+i,1,9-i,c);}
      r(78,99,17,1,ivory);r(74,98,2,2,c);
    }
  }
}
export function paintFrenzy(g,x,y,ox,oy,now,reduced,track,radius=200){
  const px=Math.round(x*1.28+ox),py=Math.round(y*1.28+oy),w=g.canvas.width,h=g.canvas.height;
  const size=radius*1.28;
  if(track&&(px<12||py<12||px>w-12||py>h-12)){
    const dx=px-w/2,dy=py-h/2;
    const t=Math.min((w/2-14)/Math.abs(dx),(h/2-14)/Math.abs(dy));
    g.save();g.translate(Math.round(w/2+t*dx),Math.round(h/2+t*dy));g.rotate(Math.atan2(dy,dx));
    g.beginPath();g.moveTo(6,0);g.lineTo(-5,-5);g.lineTo(-2,0);g.lineTo(-5,5);g.closePath();
    g.strokeStyle='#152e32';g.lineWidth=3;g.stroke();g.fillStyle='#ffe6ab';g.fill();g.restore();
  }
  if(px < -size||px>w+size||py < -size||py>h+size)return;
  g.save();
  g.strokeStyle='#ffe6ab';g.lineWidth=1;
  g.setLineDash([9,10]);g.beginPath();g.arc(px,py,size,0,Math.PI*2);g.stroke();g.setLineDash([]);
  if(px>=6&&py>=6&&px<w-6&&py<h-6){
    g.translate(px,py);g.rotate(Math.PI/4);
    g.strokeStyle='#152e32';g.lineWidth=3;g.strokeRect(-4,-4,8,8);
    g.strokeStyle='#ffe6ab';g.lineWidth=1;g.strokeRect(-4,-4,8,8);
  }
  g.restore();
  const site=groundAt(x),u=Math.round(site.x*1.28+ox),v=Math.round(site.y*1.28+oy);
  const f=reduced?1:Math.floor(now/250)%4;
  g.fillStyle=site.color;
  if(site===grounds[0]){g.fillRect(u-24+f*7,v+35,10,1);g.fillRect(u-12+f*7,v+32,5,1);}
  else if(site===grounds[1]){g.fillRect(u+(f%2?22:-28),v-63,6,2);g.fillRect(u+(f%2?-28:22),v+20,6,2);}
  else {g.fillRect(u-20,v-61+(f%2),10,1);g.fillRect(u+18,v-50,6,1);}
}
