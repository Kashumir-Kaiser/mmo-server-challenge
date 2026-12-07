// Client-only pixel art. All artwork is rasterized once into a shared atlas.
// Nothing here reads/writes network state, collision, or game rules.
const TILE = 32, CHUNK = 8, LIMIT = 16, SCALE = 1.28;
const W = 384, H = 256;
const hash = (x,y) => (Math.imul(x+17, 374761393) ^ Math.imul(y+31, 668265263)) >>> 0;
const canvas = (w,h) => Object.assign(document.createElement('canvas'), {width:w,height:h});

export function createWorldArt(ctx, mask) {
  const atlas = canvas(512,512), a = atlas.getContext('2d');
  let ax=0, ay=0, row=0;
  function sprite(w,h,paint) {
    if(ax+w>atlas.width){ax=0;ay+=row;row=0;}
    if(ay+h>atlas.height) throw Error('Pixel atlas overflow');
    const s={x:ax,y:ay,w,h};
    a.save();a.translate(ax,ay);a.beginPath();a.rect(0,0,w,h);a.clip();
    const r=(x,y,w,h,c)=>{a.fillStyle=c;a.fillRect(x,y,w,h);};
    // Integer scanlines preserve hard, hand-pixeled diagonals without AA.
    const poly=(points,c)=>{
      const min=Math.min(...points.map(p=>p[1])),max=Math.max(...points.map(p=>p[1]));
      for(let y=min;y<max;y++){
        const xs=[];
        for(let i=0,j=points.length-1;i<points.length;j=i++){
          const [x0,y0]=points[j],[x1,y1]=points[i];
          if((y0>y+.5)!==(y1>y+.5)) xs.push(x0+(y+.5-y0)*(x1-x0)/(y1-y0));
        }
        xs.sort((u,v)=>u-v);
        for(let i=0;i+1<xs.length;i+=2){const l=Math.ceil(xs[i]-.5),rr=Math.ceil(xs[i+1]-.5);if(rr>l)r(l,y,rr-l,1,c);}
      }
    };
    paint(r,poly);a.restore();ax+=w;row=Math.max(row,h);return s;
  }
  function blit(g,s,x,y,scale=1){g.drawImage(atlas,s.x,s.y,s.w,s.h,Math.round(x),Math.round(y),s.w*scale,s.h*scale);}
  const sea=[['#397f86','#40888b','#56a29e'],['#235964','#2d6973','#42818a'],['#143b4b','#194757','#286172']];
  const water=sea.map(([base,mid,light],type)=>Array.from({length:4},(_,v)=>sprite(32,32,r=>{
    r(0,0,32,32,base);
    // Quiet, seamless grain; animated highlights are separate.
    for(let i=0;i<5;i++){const h=hash(v*13+i,type*9+i);r(2+(h%25),2+((h>>>8)%27),2+(h%3),1,i===3?light:mid);}
    if(type===2){r(5+v*4,22,5,1,'#102f41');r(7+v*4,23,2,1,'#102f41');}
  })));
  const voidTile=sprite(32,32,r=>r(0,0,32,32,'#102d37'));
  const land=Array.from({length:16},(_,edge)=>Array.from({length:3},(_,v)=>sprite(32,32,(r)=>{
    r(0,0,32,32,['#8b9d61','#90a36a','#8da166'][v]);
    // Coast follows the authoritative 25-unit grid; no fake walkable extensions.
    for(let i=0;i<10;i++){
      const h=hash(i+v*7,edge);const x=6+h%21,y=6+(h>>>9)%21;
      r(x,y,2+(h%2),1,i%3?'#a8b779':'#718951');
      if(i%4===0)r(x+1,y-1,1,1,'#c8c58a');
    }
    const shore=(side)=>{
      const colors=['#a8d1b0','#d7c895','#ecd69d','#b8a16c','#a8ad70'];
      for(let i=0;i<5;i++){
        const start=[0,1,3,6,7][i],len=[1,2,3,1,1][i];
        if(side===0)r(start,0,len,32,colors[i]);
        if(side===1)r(32-start-len,0,len,32,colors[i]);
        if(side===2)r(0,start,32,len,colors[i]);
        if(side===3)r(0,32-start-len,32,len,colors[i]);
      }
    };
    for(let s=0;s<4;s++)if(edge&(1<<s))shore(s);
  })));
  const dock=Array.from({length:3},(_,v)=>sprite(32,32,r=>{
    r(0,0,32,32,sea[0][0]);r(0,2,32,28,'#315e61');r(0,1,32,27,'#73513b');
    for(let i=0;i<8;i++){
      const x=i*4;r(x,2,3,24,['#bc9368','#d2aa77','#b78a5e'][(i+v)%3]);
      r(x,2,3,1,'#e1bd8b');r(x+1,5+(i*7)%15,2,1,'#986f4d');r(x+1,23,1,1,'#694c3d');
    }
    r(0,26,32,2,'#8b6348');r(0,28,32,1,'#d4a97a');
    for(const y of [0,24]){r(1,y,4,6,'#4e4537');r(1,y,3,2,'#e1c18d');r(2,y+3,2,1,'#c99d6a');}
  }));
  // Four coastal roof palettes; these buildings are decorative backdrops.
  const houses=Array.from({length:4},(_,v)=>sprite(30,29,(r,p)=>{
    const roof=[['#714541','#ac6652','#d68e69'],['#385b59','#648b78','#91b69a'],['#66523d','#aa8a53','#d3b576'],['#4a5961','#6e8994','#a0b0ae']][v];
    r(3,24,26,4,'#6b8256');r(4,13,24,13,'#634e40');r(6,14,20,10,'#c5a780');
    r(6,15,20,2,'#e1bf91');r(25,15,2,10,'#967350');
    for(let y=19;y<25;y+=3)r(6,y,19,1,'#ae8964');
    r(12,18,6,8,'#6a513f');r(13,19,4,7,'#815a41');r(16,22,1,1,'#e2c27f');
    for(const x of [7,20]){r(x,17,5,5,'#5f5143');r(x+1,18,3,3,'#f1d78d');r(x+2,18,1,3,'#9c865f');}
    r(21,1,4,8,'#64564b');r(20,1,6,2,'#aa9782');
    p([[1,14],[8,3],[22,3],[29,14],[29,16],[1,16]],roof[0]);
    p([[3,13],[9,4],[21,4],[27,13]],roof[1]);
    r(9,4,12,1,roof[2]);
    for(let y=6;y<=12;y+=3){const inset=Math.max(3,9-(y-4));r(inset,y,30-2*inset,1,roof[2]);for(let x=inset+3+(y%2)*2;x<30-inset-1;x+=6)r(x,y+1,1,1,roof[0]);}
    r(2,14,26,1,roof[2]);r(2,15,26,1,'#513e36');r(10,26,10,1,'#dfbe8b');r(9,27,12,1,'#ad906d');
    if(v===1){r(5,25,4,3,'#76563e');r(5,25,4,1,'#dab27c');}
    if(v===3){r(24,20,3,5,'#4b6065');r(24,21,2,1,'#f0ce88');}
  }));
  const tree=Array.from({length:3},(_,v)=>sprite(17,23,(r,p)=>{
    const c=['#3e6550','#507b59','#679368','#8eaf75'];
    r(4,20,12,2,'#6b8452');r(7,15,3,7,'#705b43');r(7,16,1,5,'#ac875b');
    if(v===2){p([[8,1],[13,4],[16,10],[15,15],[11,18],[4,18],[1,14],[1,8],[4,3]],c[0]);p([[8,2],[13,5],[14,11],[10,15],[4,15],[3,10],[4,5]],c[1]);r(6,4,4,2,c[3]);r(4,8,4,2,c[2]);r(9,11,4,2,c[2]);}
    else for(let i=0;i<3;i++){const y=1+i*5,b=4+i*2;p([[8,y],[8+b,y+8],[8+b,y+10],[8-b,y+10],[8-b,y+8]],c[0]);p([[8,y+1],[8+b-2,y+8],[8-b+1,y+8]],c[1]);p([[8,y+1],[8,y+8],[8-b+1,y+8]],c[2]);}
    r(7,2,1,2,c[3]);
  }));
  const props=Array.from({length:4},(_,v)=>sprite(14,14,(r,p)=>{
    if(v===0){r(1,5,12,8,'#73573d');r(2,6,10,6,'#c09966');r(2,6,10,1,'#edd2a0');r(4,8,1,4,'#8c6b4b');r(9,8,1,4,'#8c6b4b');r(2,11,10,1,'#896347');}
    if(v===1){r(4,3,7,10,'#6b5140');r(5,4,5,8,'#bc9160');r(4,5,7,1,'#493f37');r(4,10,7,1,'#493f37');r(5,3,5,1,'#e2bf88');}
    if(v===2){p([[1,10],[4,5],[9,4],[13,8],[12,12],[3,12]],'#607a70');p([[3,9],[5,5],[9,5],[11,8],[8,9]],'#9eb2a0');r(5,10,5,1,'#7e9383');}
    if(v===3){r(2,9,10,4,'#768e54');for(let i=0;i<4;i++){r(3+i*2,5+(i%2)*2,1,6,'#527c54');r(2+i*2,5+(i%2)*2,2,2,i%2?'#e3bc79':'#f3d898');}}
  }));
  const sign=sprite(15,13,r=>{r(6,3,3,10,'#584a38');r(7,3,1,10,'#cfa77a');r(0,0,15,7,'#6b533b');r(1,1,13,5,'#e7c58b');r(4,3,7,1,'#4e766f');r(8,2,3,3,'#4e766f');});
  // Sprite actor palettes encode the existing self/role colors, not new roles.
  const clothes=[['#4e786d','#83b5a0','#b5d2aa'],['#a36838','#df9751','#f6cb77'],['#67505d','#bc8279','#eaa99a'],['#32696d','#69a4a8','#a3d1c3']];
  const people=clothes.map(([shade,body,hat],palette)=>Array.from({length:4},(_,dir)=>Array.from({length:3},(_,step)=>sprite(16,19,(r,p)=>{
    const bob=step===1?1:0;
    r(3,17,10,1,'#4c6c60');r(5,18,6,1,'#4c6c60');
    r(5,13+bob,6,3,'#344950');r(4,15+(step===1?1:0),3,3,'#293c40');r(9,15+(step===2?1:0),3,3,'#293c40');
    r(4,8+bob,8,6,shade);r(5,8+bob,6,4,body);r(5,12+bob,6,1,'#d4b782');
    r(3,9+bob,2,4,body);r(11,9+bob,2,4,shade);r(3,12+bob,2,1,'#e9b48c');r(11,12+bob,2,1,'#e9b48c');
    r(5,4+bob,6,4,dir===3?'#715340':'#e5af87');
    if(dir!==3){r(dir===1?6:dir===2?10:7,6+bob,1,1,'#3c4545');if(dir===0)r(9,6+bob,1,1,'#3c4545');}
    p([[3,4+bob],[5,1+bob],[11,1+bob],[13,4+bob],[13,5+bob],[3,5+bob]],shade);
    r(5,1+bob,6,3,hat);r(4,4+bob,8,1,body);r(dir===1?2:4,5+bob,dir===0||dir===3?8:10,1,shade);
    if(palette===1)r(6,2+bob,3,1,'#fff0b2');
  }))));
  const skiffs=Array.from({length:4},(_,dir)=>sprite(26,20,(r,p)=>{
    if(dir===1||dir===2){p([[1,10],[5,5],[19,5],[25,9],[21,15],[6,15]],'#294c54');p([[1,8],[6,3],[20,4],[25,8],[21,13],[5,13]],'#684837');p([[3,8],[7,5],[19,6],[23,8],[20,11],[6,11]],'#d5ad79');r(7,7,12,3,'#976e4f');r(9,5,2,7,'#f0d19a');r(17,6,2,5,'#e6c18c');r(dir===1?3:22,7,2,2,'#fae5ab');}
    else{p([[13,0],[19,5],[20,13],[16,19],[10,19],[6,13],[7,5]],'#294c54');p([[13,0],[19,5],[19,12],[16,17],[10,17],[7,12],[7,5]],'#684837');p([[13,2],[17,6],[17,12],[15,15],[11,15],[9,12],[9,6]],'#d5ad79');r(10,7,6,2,'#946a47');r(10,12,6,2,'#edc78e');r(12,dir===3?2:15,2,2,'#f4daa3');}
  }));
  const diver=clothes.map(([shade,body,hat])=>Array.from({length:4},(_,dir)=>Array.from({length:2},(_,step)=>sprite(20,22,(r,p)=>{
    r(6,4,8,11,'#294954');r(7,5,6,8,body);r(8,6,4,7,shade);
    r(5,5,2,8,'#a0a99a');r(13,5,2,8,'#627e7b');r(7,2,6,5,'#36515c');r(8,2,4,1,hat);
    if(dir!==3){r(7,4,6,2,'#152f3c');r(8,4,4,1,'#95cfc4');}
    r(3,8+step,3,5,shade);r(14,8+(1-step),3,5,shade);r(7,14,3,4,'#233e49');r(10,14,3,4,'#233e49');
    r(5,17+step,5,3,hat);r(10,17+(1-step),5,3,hat);r(15,1,1,1,'#88c4bf');r(17,3,2,1,'#88c4bf');
  }))));
  const ripple=Array.from({length:4},(_,i)=>sprite(13,5,r=>{const x=i%2,y=i===2?1:0;r(x+1,y+1,7+i%2,1,'#76b4ad');r(x+4,y,5,1,'#a0cfc0');r(x+8,y+3,3,1,'#4c9396');}));
  const wake=Array.from({length:3},(_,i)=>sprite(27,14,r=>{r(3+i,3,6,1,'#73b3ac');r(16-i,3,6,1,'#73b3ac');r(0+i,7,5,1,'#5b9fa0');r(22-i,7,5,1,'#5b9fa0');r(7,10+i,12,1,'#92c3b4');}));
  const fish=Array.from({length:2},(_,boss)=>Array.from({length:3},(_,f)=>sprite(38,20,(r,p)=>{
    const dark=boss?'#263e50':'#326169',mid=boss?'#557781':'#679b91',light=boss?'#96ab9d':'#d1bd7d',belly=boss?'#7f9692':'#a5b997';
    const t=f-1;
    p([[1,4+t],[10,8],[15,6],[20,3],[29,4],[36,8],[37,11],[33,15],[24,17],[17,16],[10,12],[1,16-t],[4,10]],dark);
    p([[10,9],[17,6],[25,5],[31,6],[35,9],[34,13],[30,15],[21,15],[15,12]],mid);
    p([[15,11],[24,12],[33,11],[31,14],[23,15],[17,13]],belly);p([[17,7],[21,2],[25,3],[25,6]],dark);p([[19,13],[24,18],[26,14]],dark);
    r(21,7,7,1,light);r(18,9,5,1,light);r(25,10,3,1,dark);r(31,7,2,2,'#203740');r(31,7,1,1,'#f5d18a');r(35,11,2,1,dark);
    if(boss){r(25,4,3,1,'#d4b27c');r(15,8,1,2,light);r(22,10,1,1,light);}
  })));

  // The bounded chunk cache keeps static terrain/decoration off the frame's draw loop.
  const chunks=new Map(),pool=[];let submerged=false;
  const inside=(x,y)=>x>=0&&y>=0&&x<400&&y<400;
  const tileMask=(x,y)=>inside(x,y)?mask(x,y):0;
  function chunk(cx,cy){
    const key=cy*64+cx;let c=chunks.get(key);
    if(c){chunks.delete(key);chunks.set(key,c);return c;}
    if(chunks.size>=LIMIT){const k=chunks.keys().next().value;pool.push(chunks.get(k));chunks.delete(k);}
    c=pool.pop()||canvas(CHUNK*TILE,CHUNK*TILE);const g=c.getContext('2d');g.imageSmoothingEnabled=false;
    for(let j=0;j<CHUNK;j++)for(let i=0;i<CHUNK;i++){
      const x=cx*CHUNK+i,y=cy*CHUNK+j,sx=i*TILE,sy=j*TILE,m=tileMask(x,y),h=hash(x,y);
      if(!m){blit(g,voidTile,sx,sy);continue;}
      if(m===1){
        let edge=0;if(tileMask(x-1,y)!==1&&tileMask(x-1,y)!==3)edge|=1;if(tileMask(x+1,y)!==1&&tileMask(x+1,y)!==3)edge|=2;
        if(tileMask(x,y-1)!==1)edge|=4;if(tileMask(x,y+1)!==1)edge|=8;
        blit(g,land[edge][h%3],sx,sy);
        const dx=x%50-24,dy=y%50-24;
        // Keep island centers and the east approach to the pier visibly open.
        if((dx===2&&dy===-1)||(dx===-2&&dy===-2)||(dx===-2&&dy===2))blit(g,houses[(h>>>4)%4],sx+1,sy+1);
        else if((dx===2&&dy===1)||(dx===0&&dy===-2))blit(g,props[h%2],sx+9,sy+9);
        else if(Math.abs(dx)+Math.abs(dy)>2&&!(dy===0&&dx>=0)&&h%4===0)blit(g,tree[(h>>>3)%3],sx+7,sy+4);
        else if(h%7===0&&Math.abs(dx)+Math.abs(dy)>1)blit(g,props[2+h%2],sx+9,sy+10);
      } else if(m===3){blit(g,dock[h%3],sx,sy);if(x%50===31)blit(g,sign,sx+10,sy);if(x%50===29)blit(g,props[0],sx+12,sy+3);}
      else blit(g,water[submerged&&m===6?2:m===6?1:0][h%4],sx,sy);
    }
    chunks.set(key,c);return c;
  }
  function world(now,x,y,layer){
    const deep=layer===2;if(deep!==submerged){for(const c of chunks.values())pool.push(c);chunks.clear();submerged=deep;}
    const ox=Math.round(W/2-x*SCALE),oy=Math.round(H/2-y*SCALE),size=CHUNK*TILE;
    ctx.imageSmoothingEnabled=false;ctx.fillStyle='#102d37';ctx.fillRect(0,0,W,H);
    const x0=Math.max(0,Math.floor(-ox/size)),x1=Math.min(49,Math.floor((W-1-ox)/size));
    const y0=Math.max(0,Math.floor(-oy/size)),y1=Math.min(49,Math.floor((H-1-oy)/size));
    for(let cy=y0;cy<=y1;cy++)for(let cx=x0;cx<=x1;cx++)ctx.drawImage(chunk(cx,cy),cx*size+ox,cy*size+oy);
    const phase=Math.floor(now/180);
    // One small animated wave/bubble sprite per selected visible water tile.
    for(let ty=Math.floor(-oy/TILE);ty<=Math.floor((H-1-oy)/TILE);ty++)for(let tx=Math.floor(-ox/TILE);tx<=Math.floor((W-1-ox)/TILE);tx++){
      const h=hash(tx,ty);if(h%3!==0)continue;const m=tileMask(tx,ty);if(m!==2&&m!==6)continue;
      const f=(phase+(h>>>12))%4,sx=tx*TILE+ox+(h%17),sy=ty*TILE+oy+3+((h>>>8)%23);
      if(deep&&m===6){ctx.fillStyle='#69a69f';ctx.fillRect(sx+f,sy-f,1,1);ctx.fillRect(sx+4,sy-3-f,1,1);}
      else blit(ctx,ripple[f],sx,sy);
    }
  }
  function actor(px,py,flags,self,name,now,dx=0,dy=0){
    if(px<-40||px>W+40||py<-40||py>H+40)return;
    const layer=flags&3,role=flags>>2,pal=role===3?2:self?1:role===2?3:0;
    const moving=Math.abs(dx)+Math.abs(dy)>.01;
    const dir=!moving?0:Math.abs(dx)>Math.abs(dy)?(dx<0?1:2):dy<0?3:0;
    const f=moving?1+(Math.floor(now/145)%2):0;
    px=Math.round(px);py=Math.round(py);
    if(layer===2){blit(ctx,diver[pal][dir][Math.floor(now/220)%2],px-10,py-18);}
    else{
      if(layer===1){if(moving)blit(ctx,wake[Math.floor(now/160)%3],px-13,py-3);blit(ctx,skiffs[dir],px-13,py-9);}
      blit(ctx,people[pal][dir][layer===1?0:f],px-8,py-18-(layer===1?3:0));
    }
    if(role){const bob=Math.floor(now/220)%2;ctx.strokeStyle=role===3?'#ee9a88':'#e0d6a4';ctx.beginPath();ctx.moveTo(px+4,py-10);ctx.lineTo(px+10,py-23);ctx.lineTo(px+23,py+6+bob);ctx.stroke();ctx.fillStyle='#e9a16e';ctx.fillRect(px+21,py+6+bob,4,2);}
    if(name){ctx.font='8px monospace';ctx.textAlign='center';ctx.fillStyle='#18363b';ctx.fillText(name,px+1,py-27);ctx.fillStyle='#f8e8c2';ctx.fillText(name,px,py-28);}
  }
  function catchFish(now,x,y,weight){
    const boss=Number(weight===1000000),scale=boss?3:1,phase=Math.floor(now/180)%3;
    const s=fish[boss][phase],px=x+53+Math.round(Math.sin(now*.002)*8),py=y+16+Math.round(Math.cos(now*.003)*5);
    blit(ctx,s,px-s.w*scale/2,py-s.h*scale/2,scale);
    ctx.strokeStyle='#e0d6a4';ctx.beginPath();ctx.moveTo(x+10,y-23);ctx.lineTo(px+17*scale,py);ctx.stroke();
  }
  return {world,actor,catchFish};
}
