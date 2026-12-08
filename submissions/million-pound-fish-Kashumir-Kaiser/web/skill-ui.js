// Presentation placeholder only. No skills, cooldowns or activation packets.
export function createSkillUI(find){
  const wheel=find('skill-wheel');
  function setFishing(active){wheel.hidden=!active;}
  function reset(){setFishing(false);}
  return {setFishing,reset};
}
// Preserve the seeded check placement unless the wheel overlaps it.
// On a tiny screen with no alternative, the real check stays in front.
export function checkPlacement(width,height,bw,bh,spot,hudBottom=0,wheel=null){
  const margin=6,loX=margin,hiX=Math.max(loX,width-bw-margin);
  const hiY=Math.max(margin,height-bh-margin),loY=Math.min(hiY,Math.max(margin,hudBottom?hudBottom+margin:margin));
  const x=loX+Math.round(spot[0]*(hiX-loX)),y=loY+Math.round(spot[1]*(hiY-loY));
  if(!wheel)return {x,y};
  const gap=6,block={left:wheel.left-gap,top:wheel.top-gap,right:wheel.right+gap,bottom:wheel.bottom+gap};
  const intersects=(x,y)=>x<block.right&&x+bw>block.left&&y<block.bottom&&y+bh>block.top;
  if(!intersects(x,y))return {x,y};
  const clamp=(v,a,b)=>Math.max(a,Math.min(b,v));
  const candidates=[
    {x:clamp(block.left-bw,loX,hiX),y},
    {x,y:clamp(block.top-bh,loY,hiY)},
    {x:clamp(block.right,loX,hiX),y},
    {x,y:clamp(block.bottom,loY,hiY)}
  ].filter(v=>!intersects(v.x,v.y));
  candidates.sort((a,b)=>(a.x-x)**2+(a.y-y)**2-((b.x-x)**2+(b.y-y)**2));
  return candidates[0]||{x,y};
}
