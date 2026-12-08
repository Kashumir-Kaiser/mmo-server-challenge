// Presentation only. The server independently validates all check logs.
import { sequence, needle, quality, checkLimit } from "./check.js";
export function checkPresentation(fight,t,log,sent,sequence,needle,quality){
  const pattern=sequence(fight.seed),kind=fight.kind,limit=checkLimit(kind);
  const preparing=t<3,memorize=kind===2&&t>=3&&t<20;
  const showPattern=!sent&&((kind===1&&t>=3&&t<=120)||memorize);
  let cue,state;
  if(sent){const hit=quality(kind,fight.seed,log,t)>0;state=hit?"hit":"miss";cue=hit?"Input sent · predicted hit":"Input sent · predicted miss";}
  else if(preparing){state="ready";cue="Get ready…";}
  else if(t>limit){state="closed";cue="Input window closed · awaiting crew";}
  else if(kind===0){state="active";cue="Strike when the marker reaches the gold band.";}
  else if(kind===1){state="active";cue="Follow the trail in order.";}
  else if(kind===3){state="active";cue="Connect matching marks without crossing. Fill all 16 cells.";}
  else if(kind===4){state="active";cue="Tap each circle as its outer ring meets the edge.";}
  else if(memorize){state="memorize";cue="Memorize the three marks.";} 
  else{state="active";cue="Repeat the pattern from memory.";}
  return {state,cue,pattern:showPattern?pattern.map(i=>i+1):[],next:kind===1&&state==="active"?pattern[log.length]:-1,progress:Math.min(3,log.length),needle:needle(fight.seed,Math.max(0,t))/64*100,time:Math.max(0,Math.min(1,(limit-t)/(limit-3)))};
}
export function crewRows(members,me,nameFor){
  const total=members.reduce((sum,row)=>sum+row[2],0);
  return [...members].sort((a,b)=>b[2]-a[2]).map(([id,role,score])=>({id,name:id===me?"You":nameFor(id),role:["","Owner","Helper","Intruder"][role]||"Angler",score,share:total?score/total:0,self:id===me}));
}
export function resultPresentation(m,me,nameFor){
  if(m.type==="ended")return {tone:m.text.includes("snapped")?"loss":"neutral",title:m.text.includes("snapped")?"Line snapped":"Line ended",detail:m.text,weight:null,score:null};
  const win=m.winner===me;
  return {tone:win?"win":"share",title:win?(m.weight===1000000?"LEGEND LANDED":"Catch secured"):"Catch landed",detail:win?"Added to your creel":nameFor(m.winner)+" landed it · "+m.cash.toLocaleString()+" coins for you",weight:m.weight,score:m.score};
}
export function createFishingUI($,drawPortrait){
  const hud=$("fight-hud"),check=$("check"),result=$("catch-result");
  const pads=[...$("pads").children];
  const phases=[...$("fight-phases").children];
  const marks=[...$("check-pattern").children];
  const dots=[...$("check-progress").children];
  let until=-Infinity,lastState="";
  function reset(){hud.hidden=true;result.hidden=true;until=-Infinity;lastState="";}
  function begin(m,me,nameFor,fresh){
    hud.hidden=false;result.hidden=true;until=-Infinity;
    if(fresh){lastState="";check.dataset.state="ready";check.dataset.kind=["strike","trace","memory","flow","rhythm"][m.kind];}
    const boss=m.weight===1000000;
    hud.classList.toggle("legend",boss);
    $("fight-title").textContent=boss?"Million-Pound Fish":"Fish on the line";
    $("fight-weight").textContent=m.weight.toLocaleString()+" lb";
    $("fight-pulls").textContent=m.remaining+" pull"+(m.remaining===1?"":"s")+" left";
    $("fight-phases").hidden=!boss;
    phases.forEach((p,i)=>{p.dataset.phase=i<m.phase?"done":i===m.phase?"current":"next";});
    const rows=crewRows(m.members,me,nameFor).map(r=>{
      const row=document.createElement("li");
      row.className="crew-card";row.dataset.role=r.role.toLowerCase();
      const label=document.createElement("span"),score=document.createElement("b"),bar=document.createElement("i");
      label.textContent=r.name+" · "+r.role;score.textContent=r.score.toLocaleString();
      row.title=label.textContent+" · "+score.textContent+" contribution points";
      bar.style.width=(r.share*100)+"%";bar.setAttribute("aria-hidden","true");
      row.append(label,score,bar);return row;
    });
    $("fight-contrib").replaceChildren(...rows);
  }
  function update(fight,t,log,sent){
    const v=checkPresentation(fight,t,log,sent,sequence,needle,quality);
    const key=JSON.stringify([v.state,v.cue,v.pattern,v.next,v.progress,fight.kind]);
    if(lastState!==key){
      lastState=key;
      check.dataset.state=v.state;
      $("cue").textContent=v.cue;
      $("check-pattern").hidden=!v.pattern.length;
      marks.forEach((p,i)=>{p.textContent=v.pattern[i]??"";});
      $("check-progress").hidden=fight.kind===0||fight.kind>=3||v.state==="memorize"||v.state==="ready";
      dots.forEach((p,i)=>p.classList.toggle("filled",i<v.progress));
      pads.forEach((b,i)=>b.classList.toggle("lit",i===v.next));
    }
    if(fight.kind===0)$("gauge").querySelector("b").style.left=v.needle+"%";
    $("check-time").style.transform="scaleX("+v.time+")";
  }
  function finish(){hud.hidden=true;lastState="";}
  function showResult(m,me,nameFor,now){
    const v=resultPresentation(m,me,nameFor);
    result.dataset.tone=v.tone;
    $("catch-title").textContent=v.title;
    $("catch-detail").textContent=v.detail;
    $("catch-weight").textContent=v.weight===null?"":v.weight.toLocaleString()+" lb";
    $("catch-score").textContent=v.score===null?"":"Contribution "+v.score.toLocaleString();
    const canvas=$("catch-art");canvas.hidden=v.weight===null;
    if(v.weight!==null)drawPortrait(canvas,v.weight);
    // Reinsert the animation state on each confirmed outcome.
    result.hidden=true;result.dataset.show="";result.hidden=false;
    until=now+4200;
  }
  function frame(now){if(now>=until)result.hidden=true;}
  return {reset,begin,update,finish,showResult,frame};
}
