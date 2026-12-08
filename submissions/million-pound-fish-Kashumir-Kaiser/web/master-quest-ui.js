// Server snapshots are the only source of school quest progress.
export function schoolProgress(inventory,master){
  const p=inventory?.master_quests?.[master.id-1];
  return p&&['available','active','ready','complete'].includes(p.state)&&Number.isInteger(p.count)&&p.count>=0&&p.count<=master.quest.goal?p:null;
}
export function schoolStatus(p){
  return p?.state==='available'?'Available':p?.state==='active'?'In progress':p?.state==='ready'?'Ready to report':p?.state==='complete'?'Completed':'Waiting for server';
}
export function schoolMarker(p){
  return p?.state==='available'?'!':p?.state==='ready'?'?':'';
}
export function schoolAction(p){
  return p?.state==='available'?{label:'Accept quest',turn_in:false}:p?.state==='ready'?{label:'Report success & claim reward',turn_in:true}:null;
}
