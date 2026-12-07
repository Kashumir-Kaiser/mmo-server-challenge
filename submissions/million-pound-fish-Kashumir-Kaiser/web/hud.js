const iconColors = { o:"#382e29", g:"#b67c4d", l:"#e1b576", b:"#537d85", w:"#f3ddaf" };
const icons = {
  pack:["............","....oooo....","...og..go...","..oooooooo..","..ogllllgo..",".oggggggggo.",".ollllllllo.",".ogggwwgggo.",".ogggwwgggo.",".oggggggggo.","..oooooooo..","............"],
  crew:["............","...ooo..oo..","..owwwoowwo.","..owwwoowwo.","...ooo..oo..","..obbbobbbo.",".obbbbbobbbo",".obbbbbobbbo",".ooooooooooo","............","............","............"]
};

export function paintIcons(find){
  for(const [id,rows] of Object.entries(icons)){
    const pen=find(id).querySelector("canvas").getContext("2d");
    rows.forEach((row,y)=>[...row].forEach((c,x)=>{
      if(iconColors[c]){pen.fillStyle=iconColors[c];pen.fillRect(x,y,1,1);}
    }));
  }
}

export function sizeScene(canvas){
  const box=canvas.getBoundingClientRect();
  if(!box.width||!box.height)return;
  const zoom=Math.max(1,Math.min(box.width,box.height)/400);
  canvas.width=Math.round(box.width/zoom);
  canvas.height=Math.round(box.height/zoom);
}

// Separate coincident portraits visually, leaving movement and interaction
// coordinates authoritative. In large crowds show the remaining stack count.
export function portraitLayout(cx,cy){
  const occupied=new Map(), counts=new Map();
  const offsets=[[0,0],[-20,0],[20,0],[0,-22],[0,22],[-20,-22],[20,-22],[-20,22],[20,22]];
  function cell(x,y){return Math.floor(x/20)+","+Math.floor(y/22);}
  function reserve(x,y){
    const key=cell(x,y),points=occupied.get(key)||[];
    points.push([x,y]);occupied.set(key,points);
  }
  function fits(x,y){
    for(let i=-1;i<=1;i++)for(let j=-1;j<=1;j++){
      const near=occupied.get(cell(x+i*20,y+j*22));
      if(near?.some(([px,py])=>Math.abs(px-x)<19&&Math.abs(py-y)<21))return false;
    }
    return true;
  }
  reserve(cx,cy);
  return {
    place(x,y){
      for(const [dx,dy] of offsets){
        if(fits(x+dx,y+dy)){reserve(x+dx,y+dy);return [x+dx,y+dy];}
      }
      const k=cell(x,y),group=counts.get(k)||{x,y,total:0};
      group.total++;counts.set(k,group);
      return [x,y];
    },
    labels(pen){
      pen.textAlign="center";pen.font="bold 9px monospace";
      for(const {x,y,total} of counts.values()){
        const label="+"+total,w=label.length*6+4;
        pen.fillStyle="#15393e";pen.fillRect(x-w/2,y+3,w,12);
        pen.fillStyle="#fff0bc";pen.fillText(label,x,y+12);
      }
    }
  };
}

export function localMap(canvas,mask){
  const atlas=document.createElement("canvas");
  atlas.width=atlas.height=400;
  const map=atlas.getContext("2d");
  const palette=["#795c48","#afba7c","#356a73","#ddc99e","","","#254958"];
  for(let y=0;y<400;y++){
    for(let x=0;x<400;){
      const m=mask(x,y),start=x++;
      while(x<400&&mask(x,y)===m)x++;
      map.fillStyle=palette[m];map.fillRect(start,y,x-start,1);
    }
  }
  const pen=canvas.getContext("2d");
  return (x,y,peers,target)=>{
    const sx=Math.max(0,Math.min(370,Math.floor(x/25)-15));
    const sy=Math.max(0,Math.min(370,Math.floor(y/25)-15));
    pen.imageSmoothingEnabled=false;pen.drawImage(atlas,sx,sy,30,30,0,0,90,90);
    const dot=(wx,wy,size,color)=>{
      pen.fillStyle=color;
      pen.fillRect(Math.round((wx/25-sx)*3-size/2),Math.round((wy/25-sy)*3-size/2),size,size);
    };
    for(const p of peers.values())if(Number.isFinite(p.x))dot(p.x,p.y,2,"#8ae5df");
    dot(target.x,target.y,4,"#efb263");dot(x,y,5,"#243e41");dot(x,y,3,"#fff2c8");
  };
}

export function positionCheck(box,scene,spot){
  const width=scene.clientWidth,height=scene.clientHeight;
  const margin=6,roomX=Math.max(0,width-box.offsetWidth-margin*2);
  const hud=scene.querySelector("#fight-hud");
  const maxTop=Math.max(margin,height-box.offsetHeight-margin);
  const top=hud&&!hud.hidden?Math.min(maxTop,hud.offsetTop+hud.offsetHeight+margin):margin;
  box.style.left=(margin+Math.round(spot[0]*roomX))+"px";
  box.style.top=(top+Math.round(spot[1]*(maxTop-top)))+"px";
}
