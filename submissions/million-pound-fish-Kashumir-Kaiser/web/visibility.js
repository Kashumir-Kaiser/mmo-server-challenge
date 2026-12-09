// Display-only crowd separation and foreground occlusion. Never feed these
// coordinates into movement, hit tests, charts, fishing or network packets.
export function actorBounds(x,y,layer,fishing=false,ferry=false){
  if(ferry&&layer===1)return {left:x-56,top:y-42,right:x+56,bottom:y+22};
  const half=layer===1?18:fishing?15:11,height=layer===1?24:layer===2?23:27;
  return {left:x-half,top:y-height,right:x+half,bottom:y+5};
}
const dims={stall:[30,30],home:[32,32],cottage:[28,30],tree:[19,23],palm:[32,44],lamp:[8,16],
  ferry:[32,32],well:[26,25],sign:[20,16],prop:[14,14],bench:[18,10],
  fence:[24,8],barrel:[8,10],crate:[9,9],flower:[13,13]};
export function sceneryBounds(kind,x,y){
  if(kind==='schoolhome'||kind==='schooltree'||kind==='schoolfeature')return {left:x,top:y-16,right:x+32,bottom:y+32};
  const [w,h]=dims[kind]||[16,16];return {left:x,top:y,right:x+w,bottom:y+h};
}
export function overlapArea(a,b){
  return Math.max(0,Math.min(a.right,b.right)-Math.max(a.left,b.left))*
    Math.max(0,Math.min(a.bottom,b.bottom)-Math.max(a.top,b.top));
}
export function coversFocus(item,focus){
  if(!focus||!item.bounds||item.self||item.y<=focus.y)return false;
  // Test the body rather than a wide nameplate or rod tip.
  return overlapArea(item.bounds,focus.bounds)>=12;
}
// Stable ID-ordered allocation, bounded candidate search, a local-first
// reservation and spatial buckets keep crowds from becoming quadratic.
export function arrangePlayers(players,self,canPlace=()=>true){
  const grid=new Map(),display=[],overflow=new Map(),cell=36;
  const range=(self?.flags&16)||players.some(p=>p.flags&16)?2:1;
  const key=(x,y)=>Math.floor(x/cell)+','+Math.floor(y/cell);
  const conflicts=(x,y,layer,flags)=>{
    const u=Math.floor(x/cell),v=Math.floor(y/cell);
    for(let j=-range;j<=range;j++)for(let i=-range;i<=range;i++){
      for(const other of grid.get((u+i)+','+(v+j))||[]){
        const boat=layer===1||other.layer===1;
        const ferry=Boolean((flags|other.flags)&16);if(Math.abs(other.x-x)<(ferry?72:boat?30:17)&&Math.abs(other.y-y)<(ferry?32:13))return true;
      }
    }
    return false;
  };
  const reserve=p=>{const k=key(p.x,p.y),bucket=grid.get(k)||[];bucket.push(p);grid.set(k,bucket);};
  if(self)reserve(self);
  const offsets=[[0,0],[-1,0],[1,0],[0,-1],[0,1],[-1,-1],[1,-1],[-1,1],[1,1],[-2,0],[2,0]];
  for(const p of [...players].sort((a,b)=>a.id-b.id)){
    const ferry=Boolean((p.flags|self?.flags)&16),sx=ferry?74:p.layer===1||self?.layer===1?36:22,sy=ferry?36:29;
    let placed=null;
    // Only substantially overlapping portraits move, not ordinary depth overlaps.
    for(const [i,j] of offsets){
      const dx=i*sx,dy=j*sy,x=p.x+dx,y=p.y+dy;
      if((dx||dy)&&!canPlace(p,dx,dy))continue;
      if(conflicts(x,y,p.layer,p.flags))continue;
      placed={...p,x,y,dx,dy};reserve(placed);display.push(placed);break;
    }
    if(!placed){
      const k=key(p.x,p.y),group=overflow.get(k)||{x:p.x,y:p.y,count:0};
      group.count++;overflow.set(k,group);
    }
  }
  return {display,overflow:[...overflow.values()]};
}
// Immediately reveal the local angler, then gently restore the foreground
// object when the player passes it. Keys are world anchored across camera motion.
export function createOcclusion(){
  let previous=new Map(),last=0;
  function draw(ctx,items,focus,now){
    const next=new Map(),dt=Math.max(0,Math.min(100,now-last));last=now;
    let covered=0;
    for(const item of items){
      const hit=coversFocus(item,focus);
      if(hit)covered++;
      const before=ctx.globalAlpha??1;
      const prior=item.key===undefined?1:previous.get(item.key)??1;
      const opacity=hit?.34:Math.min(1,prior+dt/180);
      if(item.key!==undefined&&opacity<1)next.set(item.key,opacity);
      ctx.globalAlpha=before*opacity;
      try{item.draw();}finally{ctx.globalAlpha=before;}
    }
    previous=next;return covered;
  }
  return {draw,reset(){previous.clear();last=0;}};
}
export function drawLocalMarker(ctx,x,y,layer){
  x=Math.round(x);y=Math.round(y);const w=layer===1?18:9;
  ctx.fillStyle='#19383e';ctx.fillRect(x-w-1,y+4,w*2+3,3);
  ctx.fillStyle='#fff0b6';ctx.fillRect(x-w,y+4,4,1);ctx.fillRect(x+w-3,y+4,4,1);
  ctx.fillRect(x-w,y+5,1,2);ctx.fillRect(x+w,y+5,1,2);
  ctx.fillStyle='#83d9c7';ctx.fillRect(x-3,y+5,7,1);
}
export function drawPlayerLabel(ctx,name,x,y,self=false){
  const title=self?'You':String(name||'Angler').slice(0,16);
  const w=title.length*5+8;x=Math.round(x);y=Math.round(y);
  ctx.font='8px monospace';ctx.textAlign='center';
  ctx.fillStyle=self?'#21494b':'#19383dd9';ctx.fillRect(x-Math.floor(w/2),y-8,w,11);
  ctx.fillStyle=self?'#ffe2a3':'#b4d1be';ctx.fillRect(x-Math.floor(w/2),y+2,w,1);
  ctx.fillStyle=self?'#fff2cc':'#f0e7d1';ctx.fillText(title,x,y);
}
export function drawCrowdCounts(ctx,groups){
  ctx.font='bold 8px monospace';ctx.textAlign='center';
  for(const {x,y,count} of groups){
    const label='+'+count,w=label.length*5+6;
    ctx.fillStyle='#17383d';ctx.fillRect(Math.round(x-w/2),Math.round(y+9),w,11);
    ctx.fillStyle='#f0d59c';ctx.fillText(label,Math.round(x),Math.round(y+17));
  }
}
