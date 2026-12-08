import data from './tackle.json' with {type:'json'};
export const COMPONENTS=data;
export const SLOTS=['Reel','Hook','Line spool','Rod handle'];
export const REGIONS=['Any market','Dragonhook','Yin-Yang','Jade Current','Stormfang'];
export const componentById=id=>COMPONENTS[id-1]?.id===id?COMPONENTS[id-1]:null;
export function kitView(m){const [owned=0,active=[0,0,0,0],revision=0,rank=0]=m?.kit??[];return {owned,active,revision,rank};}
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
    const key=k.active.join(',');if(key===summaryStamp)return;summaryStamp=key;
    $('tackle-summary').textContent=SLOTS.map((s,i)=>s+': '+(componentById(k.active[i])?.name??'Standard')).join(' · ');
  }
  function render(m,region,now=clock()){
    lastInventory=m;lastRegion=region;summary(m);const k=kitView(m);
    if(pending&&k.revision!==pending.revision){
      const confirmed=pending.op==='forge_component'?!!(k.owned&(1<<(pending.component-1))):k.active[pending.slot]===pending.component;
      pending=null;$('tackle-feedback').textContent=confirmed?'Component transaction confirmed.':'Loadout changed. Review before retrying.';
    }else if(pending&&now-pending.at>8000){pending=null;$('tackle-feedback').textContent='No confirmation. Review inventory before retrying.';}
    const key=JSON.stringify([m?.kit,m?.boat,m?.cash,m?.material,m?.regional_parts,m?.blank,m?.line,m?.blueprints,m?.boss_cleared,region,pending]);
    if(key===stamp)return;stamp=key;
    function submit(op,slot,component){
      if(pending||!m?.kit)return;
      pending={op,slot,component,revision:k.revision,at:clock()};$('tackle-feedback').textContent='Requesting component transaction…';
      send(op,op==='forge_component'?{component,revision:k.revision}:{slot,component,revision:k.revision});render(m,region);
    }
    $('tackle-list').replaceChildren(...SLOTS.map((name,slot)=>{
      const section=document.createElement('section'),head=document.createElement('h4'),remove=document.createElement('button');
      section.className='tackle-slot';head.textContent=name+' · '+(componentById(k.active[slot])?.name??'Standard');section.append(head);
      remove.type='button';remove.textContent='Use standard '+name.toLowerCase();remove.disabled=!!pending||!k.active[slot];remove.onclick=()=>submit('equip_component',slot,0);section.append(remove);
      for(const d of COMPONENTS.filter(c=>c.slot===slot)){
        const s=componentState(m,d,region),card=document.createElement('article'),title=document.createElement('strong'),desc=document.createElement('p'),req=document.createElement('small'),button=document.createElement('button');
        card.className='fitting-card tackle-card';card.dataset.rarity=d.rarity.toLowerCase();card.dataset.state=s.equipped?'equipped':s.owned?'owned':'locked';
        title.textContent=d.rarity+' · '+d.name;desc.textContent=d.description;
        req.textContent=s.owned?(s.equipped?'Equipped':'Owned · equip at any market'):[d.coins+' coins + '+d.materials+' materials'+(d.parts?' + '+d.parts+' '+REGIONS[d.region]+' parts':''),'Rank '+(d.min_rank+1)+' · blank '+(d.min_blank+1)+' · line '+(d.min_line+1),d.tier?REGIONS[d.region]+' rare blueprint'+(d.tier===2?' + guardian clear':''):'Any market',!s.gear?'Gear or cultivation locked':!s.blueprint?'Blueprint locked':!s.boss?'Guardian clear required':!s.location?'Visit home market':!s.affordable?'Insufficient supplies':'Ready to craft'].join(' · ');
        button.type='button';button.textContent=s.equipped?'Equipped':s.owned?'Equip':'Craft component';button.disabled=!!pending||!(s.canForge||s.canEquip);
        button.onclick=()=>{if(!button.disabled)submit(s.owned?'equip_component':'forge_component',slot,d.id);};
        card.append(title,desc,req,button);section.append(card);
      }
      return section;
    }));
  }
  function notice(text){if(!text.startsWith('Tackle:'))return;pending=null;stamp='';$('tackle-feedback').textContent=text.slice(7).trim();if(lastInventory)render(lastInventory,lastRegion);}
  function tick(m,region,now=clock()){if(m!==lastInventory||region!==lastRegion||(pending&&now-pending.at>8000))render(m,region,now);}
  function reset(){pending=null;stamp='';lastInventory=null;lastRegion=0;summaryStamp=null;$('tackle-feedback').textContent='';summary(null);}
  return {render,summary,notice,reset,tick};
}
