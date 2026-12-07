// A shared explored-cell atlas drives both map views. Panning only samples it.
const GRID=400,CELL=25,FOG="#283b40";
const colors=["#795c48","#afba7c","#397481","#ddc99e","","","#254958"];
const clamp=(n,lo,hi)=>Math.max(lo,Math.min(hi,n));
export function harborChart(mini,chart,storage){
  const atlas=document.createElement("canvas");
  atlas.width=atlas.height=GRID;
  const ink=atlas.getContext("2d");
  let seen=new Uint8Array(GRID*GRID/8),key="",last=-1,dirty=false,timer;
  let centerX=200,centerY=200,span=72,drag=null;
  function save(){
    clearTimeout(timer);timer=undefined;
    if(!dirty||!key)return;
    try{storage.setItem(key,btoa(String.fromCharCode(...seen)));dirty=false;}catch{}
  }
  function paint(x,y,mask){ink.fillStyle=colors[mask(x,y)];ink.fillRect(x,y,1,1);}
  function reset(token,mask){
    save();key=token?"mpf-chart-v1-"+token:"";last=-1;dirty=false;
    seen=new Uint8Array(GRID*GRID/8);ink.fillStyle=FOG;ink.fillRect(0,0,GRID,GRID);
    if(!key)return;
    try{
      const raw=atob(storage.getItem(key)||"");
      if(raw.length!==seen.length)return;
      for(let i=0;i<raw.length;i++)seen[i]=raw.charCodeAt(i);
      for(let i=0;i<GRID*GRID;i++)if(seen[i>>3]&(1<<(i&7)))paint(i%GRID,Math.floor(i/GRID),mask);
    }catch{}
  }
  function discover(wx,wy,mask){
    if(!key)return;
    const cx=clamp(Math.floor(wx/CELL),0,399),cy=clamp(Math.floor(wy/CELL),0,399),here=cy*GRID+cx;
    if(here===last)return;
    last=here;
    for(let y=Math.max(0,cy-2);y<=Math.min(399,cy+2);y++)
      for(let x=Math.max(0,cx-2);x<=Math.min(399,cx+2);x++){
        const i=y*GRID+x,bit=1<<(i&7);
        if((cx-x)**2+(cy-y)**2>4||(seen[i>>3]&bit))continue;
        seen[i>>3]|=bit;paint(x,y,mask);dirty=true;
      }
    if(dirty&&timer===undefined)timer=setTimeout(save,900);
  }
  function view(canvas,x,y,w){
    const h=w*canvas.height/canvas.width;
    return {left:clamp(x-w/2,0,GRID-w),top:clamp(y-h/2,0,GRID-h),w,h};
  }
  function draw(canvas,v,wx,wy,peers,goal){
    const pen=canvas.getContext("2d"),scale=canvas.width/v.w;
    pen.imageSmoothingEnabled=false;pen.drawImage(atlas,v.left,v.top,v.w,v.h,0,0,canvas.width,canvas.height);
    function dot(x,y,color,size){
      if(!Number.isFinite(x)||!Number.isFinite(y))return;
      const i=clamp(Math.floor(y/CELL),0,399)*GRID+clamp(Math.floor(x/CELL),0,399);
      if(!(seen[i>>3]&(1<<(i&7))))return;
      pen.fillStyle=color;
      pen.fillRect(Math.round((x/CELL-v.left)*scale-size/2),Math.round((y/CELL-v.top)*scale-size/2),size,size);
    }
    for(const p of peers.values())dot(p.x,p.y,"#81e3d9",3);
    if(goal)dot(goal.x,goal.y,"#efb263",5);
    dot(wx,wy,"#152b31",7);dot(wx,wy,"#fff2c8",3);
  }
  function pan(dx,dy){
    const v=view(chart,centerX,centerY,span);
    centerX=clamp(v.left+v.w/2+dx,v.w/2,GRID-v.w/2);
    centerY=clamp(v.top+v.h/2+dy,v.h/2,GRID-v.h/2);
  }
  function zoom(factor){span=clamp(span*factor,18,400);pan(0,0);}
  chart.onpointerdown=e=>{drag=[e.clientX,e.clientY];chart.setPointerCapture(e.pointerId);};
  chart.onpointermove=e=>{
    if(!drag)return;
    const units=span/chart.getBoundingClientRect().width;
    pan((drag[0]-e.clientX)*units,(drag[1]-e.clientY)*units);drag=[e.clientX,e.clientY];
  };
  chart.onlostpointercapture=()=>{drag=null;};
  chart.addEventListener("wheel",e=>{e.preventDefault();zoom(e.deltaY<0?.8:1.25);},{passive:false});
  window.addEventListener("pagehide",save);
  reset(null);
  return {reset,discover,save,pan,zoom,recenter(x,y){centerX=x/CELL;centerY=y/CELL;},
    render(x,y,peers,goal,expanded){
      draw(mini,view(mini,x/CELL,y/CELL,30),x,y,peers,goal);
      if(expanded)draw(chart,view(chart,centerX,centerY,span),x,y,peers,goal);
    }
  };
}
