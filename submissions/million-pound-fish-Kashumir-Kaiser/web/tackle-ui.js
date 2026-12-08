import data from './tackle.json' with {type:'json'};
export const COMPONENTS=data;
export const SLOTS=['Reel','Hook','Line spool','Rod handle'];
export const REGIONS=['Any market','Dragonhook','Yin-Yang','Jade Current','Stormfang'];
export const componentById=id=>COMPONENTS[id-1]?.id===id?COMPONENTS[id-1]:null;
export function kitView(m){const [owned=0,active=[0,0,0,0],revision=0,rank=0]=m?.kit??[];return {owned,active,revision,rank};}
export const CORE_NAMES=['Dragonheart Core','Twin-Soul Pearl Core','Jade Guardian Core','Thunderjaw Core'];
export function refinementView(m){const [packed=0,cores=[0,0,0,0]]=m?.refine??[];return {packed,cores};}
export function componentLevel(m,id){return (refinementView(m).packed>>>((id-1)*2))&3;}
export function refinementState(m,d,region){
  const level=componentLevel(m,d.id),next=d.refinements[level],owned=!!(kitView(m).owned&(1<<(d.id-1)));
  const core=refinementView(m).cores[d.region-1]??0,location=region===d.region;
  const gear=!!next&&!!m?.boat&&kitView(m).rank>=next.min_rank&&m.blank>=d.min_blank&&m.line>=d.min_line;
  const boss=!!next&&(!next.cores||!!(m?.boss_cleared&(1<<(d.region-1))));
  const affordable=!!next&&!!m&&m.cash>=next.coins&&m.material>=next.materials&&(m.regional_parts?.[d.region-1]??0)>=next.parts&&core>=next.cores;
  return {level,next,core,location,gear,boss,affordable,canRefine:!!m?.kit&&!!m?.refine&&owned&&location&&gear&&boss&&affordable};
}
export function componentState(m,d,region){
  const k=kitView(m),owned=!!(k.owned&(1<<(d.id-1))),equipped=k.active[d.slot]===d.id,bit=1<<(d.region-1);
  const blueprint=d.tier===0||!!(m?.blueprints&bit),boss=d.tier<2||!!(m?.boss_cleared&bit);
  const location=d.tier===0||region===d.region,gear=!!m?.boat&&k.rank>=d.min_rank&&m.blank>=d.min_blank&&m.line>=d.min_line;
  const affordable=!!m&&m.cash>=d.coins&&m.material>=d.materials&&(m.regional_parts?.[d.region-1]??0)>=d.parts;
  return {owned,equipped,blueprint,boss,location,gear,affordable,canForge:!!m?.kit&&!owned&&blueprint&&boss&&location&&gear&&affordable,canEquip:owned&&!equipped};
}
export function createTackleUI($,send,clock=()=>performance.now()){
  let pending=null,stamp='',lastInventory=null,lastRegion=0,summaryStamp=null;
  function summary(m){
    const k=kitView(m);
    const ref=refinementView(m);const key=k.active.join(',')+'|'+ref.packed+'|'+ref.cores.join(',');if(key===summaryStamp)return;summaryStamp=key;
    $('tackle-summary').textContent=SLOTS.map((s,i)=>{const d=componentById(k.active[i]),l=d?componentLevel(m,d.id):0;return s+': '+(d?.name??'Standard')+(l?' +'+l:'');}).join(' · ');
    const cores=CORE_NAMES.map((n,i)=>n+' ×'+(ref.cores[i]??0)).join(' · ');$('guardian-cores').textContent=cores;$('workshop-cores').textContent=cores;
  }
  function render(m,region,now=clock()){
    lastInventory=m;lastRegion=region;summary(m);const k=kitView(m);
    if(pending&&k.revision!==pending.revision){
      const confirmed=pending.op==='forge_component'?!!(k.owned&(1<<(pending.component-1))):pending.op==='refine_component'?componentLevel(m,pending.component)===pending.level+1:k.active[pending.slot]===pending.component;
      pending=null;$('tackle-feedback').textContent=confirmed?'Component transaction confirmed.':'Loadout changed. Review before retrying.';
    }else if(pending&&now-pending.at>8000){pending=null;$('tackle-feedback').textContent='No confirmation. Review inventory before retrying.';}
    const key=JSON.stringify([m?.kit,m?.refine,m?.boat,m?.cash,m?.material,m?.regional_parts,m?.blank,m?.line,m?.blueprints,m?.boss_cleared,region,pending]);
    if(key===stamp)return;stamp=key;
    function submit(op,slot,component){
      if(pending||!m?.kit)return;
      pending={op,slot,component,revision:k.revision,level:op==='refine_component'?componentLevel(m,component):0,at:clock()};$('tackle-feedback').textContent='Requesting component transaction…';
      send(op,op==='equip_component'?{slot,component,revision:k.revision}:{component,revision:k.revision});render(m,region);
    }
    $('tackle-list').replaceChildren(...SLOTS.map((name,slot)=>{
      const section=document.createElement('section'),head=document.createElement('h4'),remove=document.createElement('button');
      section.className='tackle-slot';head.textContent=name+' · '+(componentById(k.active[slot])?.name??'Standard')+(k.active[slot]&&componentLevel(m,k.active[slot])?' +'+componentLevel(m,k.active[slot]):'');section.append(head);
      remove.type='button';remove.textContent='Use standard '+name.toLowerCase();remove.disabled=!!pending||!k.active[slot];remove.onclick=()=>submit('equip_component',slot,0);section.append(remove);
      for(const d of COMPONENTS.filter(c=>c.slot===slot)){
        const s=componentState(m,d,region),card=document.createElement('article'),title=document.createElement('strong'),desc=document.createElement('p'),req=document.createElement('small'),button=document.createElement('button');
        card.className='fitting-card tackle-card';card.dataset.rarity=d.rarity.toLowerCase();card.dataset.state=s.equipped?'equipped':s.owned?'owned':'locked';
        const ref=refinementState(m,d,region);
        title.textContent=d.rarity+' · '+d.name+(ref.level?' +'+ref.level:'');desc.textContent=ref.level?d.refinements[ref.level-1].description:d.description;card.dataset.masterwork=String(ref.level===3);
        req.textContent=s.owned?(s.equipped?'Equipped':'Owned · equip at any market'):[d.coins+' coins + '+d.materials+' materials'+(d.parts?' + '+d.parts+' '+REGIONS[d.region]+' parts':''),'Rank '+(d.min_rank+1)+' · blank '+(d.min_blank+1)+' · line '+(d.min_line+1),d.tier?REGIONS[d.region]+' rare blueprint'+(d.tier===2?' + guardian clear':''):'Any market',!s.gear?'Gear or cultivation locked':!s.blueprint?'Blueprint locked':!s.boss?'Guardian clear required':!s.location?'Visit home market':!s.affordable?'Insufficient supplies':'Ready to craft'].join(' · ');
        button.type='button';button.textContent=s.equipped?'Equipped':s.owned?'Equip':'Craft component';button.disabled=!!pending||!(s.canForge||s.canEquip);
        button.onclick=()=>{if(!button.disabled)submit(s.owned?'equip_component':'forge_component',slot,d.id);};
        card.append(title,desc,req,button);
        if(s.owned&&ref.next){
          const n=ref.next,detail=document.createElement('small'),upgrade=document.createElement('button');
          detail.className='refine-preview';detail.textContent='Next +'+(ref.level+1)+': '+n.description+' · '+n.coins+' coins + '+n.materials+' materials + '+n.parts+' local parts'+(n.cores?' + '+CORE_NAMES[d.region-1]:'')+' · '+REGIONS[d.region]+' market · Rank '+(n.min_rank+1)+' · '+(!ref.location?'Visit home market':!ref.gear?'Cultivation or gear locked':!ref.boss?'Guardian clear required':!ref.affordable?'Insufficient supplies':'Ready to refine');
          upgrade.type='button';upgrade.textContent='Refine +'+(ref.level+1);upgrade.disabled=!!pending||!ref.canRefine;
          upgrade.onclick=()=>{if(!upgrade.disabled)submit('refine_component',slot,d.id);};
          card.append(detail,upgrade);
        }else if(s.owned&&ref.level===3){const label=document.createElement('small');label.className='refine-preview';label.textContent='Masterwork · Maximum refinement';card.append(label);}
        section.append(card);
      }
      return section;
    }));
  }
  function notice(text){if(!text.startsWith('Tackle:'))return;pending=null;stamp='';$('tackle-feedback').textContent=text.slice(7).trim();if(lastInventory)render(lastInventory,lastRegion);}
  function tick(m,region,now=clock()){if(m!==lastInventory||region!==lastRegion||(pending&&now-pending.at>8000))render(m,region,now);}
  function reset(){pending=null;stamp='';lastInventory=null;lastRegion=0;summaryStamp=null;$('tackle-feedback').textContent='';summary(null);}
  return {render,summary,notice,reset,tick};
}
