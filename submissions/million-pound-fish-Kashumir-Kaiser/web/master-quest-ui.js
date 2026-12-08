// Compact authoritative quest snapshots. Data definitions are shared with Rust.
import data from './quests.json' with {type:'json'};
import {skillById} from './skill-catalog.js';
export const QUESTS=data;
const byMaster=Array.from({length:5},(_,id)=>QUESTS.filter(q=>q.master===id));
export const questsForMaster=id=>byMaster[id]??[];
export const questById=id=>QUESTS[id-1]?.id===id?QUESTS[id-1]:null;
export function schoolProgress(inventory,q,tick=0){
  const p=inventory?.school_quests?.[q.id-1];
  if(!Array.isArray(p)||p.length!==5||!p.every(Number.isInteger)||p.some(n=>n<0)||p[0]>4)return null;
  if(p[1]>q.objectives[0].goal||p[2]>(q.objectives[1]?.goal??0))return null;
  let state=['locked','available','active','ready','complete'][p[0]];
  if(state==='complete'&&q.repeat_ticks)state=tick>=p[4]?'available':'cooldown';
  const counts=q.objectives.map((_,i)=>state==='available'?0:p[i+1]);
  return {state,counts,cycle:p[3],availableAt:p[4]};
}
export function schoolStatus(p,tick=0){
  return p?.state==='locked'?'Locked':p?.state==='available'?'Available':p?.state==='active'?'In progress':p?.state==='ready'?'Ready to report':p?.state==='complete'?'Completed':p?.state==='cooldown'?'Cooldown · '+Math.max(0,Math.ceil((p.availableAt-tick)/20))+'s':'Waiting for server';
}
export function schoolMarker(p){return p?.state==='available'?'!':p?.state==='ready'?'?':'';}
export function schoolAction(p){return p?.state==='available'?{label:'Accept quest',turn_in:false,cycle:p.cycle}:p?.state==='ready'?{label:'Report success & claim reward',turn_in:true,cycle:p.cycle}:null;}
export function schoolFocus(inventory,master,tick=0){
  const qs=questsForMaster(master.id);
  let best=null,bestRank=Infinity;
  for(const q of qs){
    const p=schoolProgress(inventory,q,tick),rank=({ready:0,active:1,available:2,cooldown:3,complete:4,locked:5})[p?.state]??6;
    if(rank<bestRank){best=q;bestRank=rank;}
  }
  return best;
}
export function schoolRequirements(q){
  const parts=q.prerequisites.map(id=>questById(id)?.title).filter(Boolean);
  if(q.min_blank)parts.push('Rod blank level '+(q.min_blank+1));
  if(q.min_line)parts.push('Fishing line level '+(q.min_line+1));
  return parts.length?'Requires · '+parts.join(' · '):'Requires · Skiff license';
}
export function schoolReward(q){
  const skill=skillById(q.id);
  return 'Reward · '+q.coins+' coins + '+q.materials+' materials'+(skill?' + '+skill.name:'')+(q.unlock?' + school training seal':'');
}

export function schoolGuide(inventory,master,tick=0){
  const q=schoolFocus(inventory,master,tick),p=q&&schoolProgress(inventory,q,tick);
  if(!p||p.state==='ready'||p.state==='available')return {kind:'master',label:master.name+(p?.state==='ready'?' · Report success':' · Training')};
  if(p.state==='active'){
    // Prioritize equipment upgrades, then a harvest if a fish is in the creel.
    // An empty creel needs a fishing trip, not a visit to the empty market.
    const incomplete=q.objectives.filter((o,i)=>p.counts[i]<o.goal);
    if(incomplete.some(o=>o.kind==='equipment'))return {kind:'market',label:master.name+' · Upgrade equipment'};
    if(incomplete.some(o=>o.kind==='harvest')&&(inventory?.count??0)>0)return {kind:'market',label:master.name+' · Harvest catches'};
    return {kind:'pier',label:master.name+' · Fishing trial'};
  }
  return {kind:'ferry',label:'Ferry landing'};
}
