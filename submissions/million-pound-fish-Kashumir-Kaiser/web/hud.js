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

export function positionCheck(box,scene,spot){
  const width=scene.clientWidth,height=scene.clientHeight;
  const margin=6,roomX=Math.max(0,width-box.offsetWidth-margin*2);
  const roomY=Math.max(0,height-box.offsetHeight-margin*2);
  box.style.left=(margin+Math.round(spot[0]*roomX))+"px";
  box.style.top=(margin+Math.round(spot[1]*roomY))+"px";
}
