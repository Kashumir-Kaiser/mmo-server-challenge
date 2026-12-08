import assert from 'node:assert/strict';
import {MASTERS} from '../web/masters.js';
import {QUESTS,questsForMaster,questById,schoolProgress,schoolStatus,schoolAction,schoolMarker,schoolFocus,schoolRequirements,schoolReward,schoolGuide} from '../web/master-quest-ui.js';
assert.equal(QUESTS.length,16);
const snapshot={school_quests:QUESTS.map(q=>[q.prerequisites.length?0:1,0,0,0,0])};
for(const m of MASTERS){
 const qs=questsForMaster(m.id);assert.equal(qs.length,4);assert.equal(schoolFocus(snapshot,m).id,m.id);
 for(const q of qs){
   assert.equal(questById(q.id),q);assert(q.prerequisites.every(id=>id<q.id&&questById(id)));
   assert(q.objectives.length>=1&&q.objectives.length<=2);assert(schoolRequirements(q));assert(schoolReward(q));
   const row=(s,a=0,b=0,g=0,t=0)=>{snapshot.school_quests[q.id-1]=[s,a,b,g,t];return schoolProgress(snapshot,q,0);};
   assert.equal(schoolStatus(row(0)),'Locked');assert.equal(schoolAction(row(0)),null);
   assert.equal(schoolMarker(row(1)),'!');assert.deepEqual(schoolAction(row(1)),{label:'Accept quest',turn_in:false,cycle:0});
   assert.equal(schoolAction(row(2)),null);
   const a=q.objectives[0].goal,b=q.objectives[1]?.goal??0;
   assert.equal(schoolMarker(row(3,a,b)),'?');assert.equal(schoolAction(row(3,a,b)).turn_in,true);
   const done=row(4,a,b,1,q.repeat_ticks??0);
   assert.equal(schoolAction(done),null);
   if(q.repeat_ticks){assert.equal(done.state,'cooldown');assert.equal(schoolProgress(snapshot,q,1199).state,'cooldown');const next=schoolProgress(snapshot,q,1200);assert.equal(next.state,'available');assert.equal(schoolAction(next).cycle,1);assert(next.counts.every(n=>n===0));}
   assert.equal(row(99),null);assert.equal(row(3,999),null);assert.equal(schoolProgress(null,q),null);
   row(q.prerequisites.length?0:1);
 }
}
console.log('16 quest definitions, prerequisites, multi-objective snapshots, selection, reward cycles and cooldowns passed.');

const state={school_quests:QUESTS.map(q=>[0,0,0,0,0]),count:0};
state.school_quests[0]=[1,0,0,0,0];assert.equal(schoolGuide(state,MASTERS[0]).kind,'master');
state.school_quests[0]=[3,2,0,0,0];assert.equal(schoolGuide(state,MASTERS[0]).kind,'master');
state.school_quests[0]=[4,2,0,1,0];state.school_quests[4]=[2,0,0,0,0];assert.equal(schoolGuide(state,MASTERS[0]).kind,'market');
state.school_quests[4]=[2,1,0,0,0];assert.equal(schoolGuide(state,MASTERS[0]).kind,'pier');
state.school_quests[6]=[2,0,0,0,0];assert.equal(schoolGuide(state,MASTERS[2]).kind,'pier');state.count=1;assert.equal(schoolGuide(state,MASTERS[2]).kind,'market');
state.school_quests[6]=[2,2,0,0,0];assert.equal(schoolGuide(state,MASTERS[2]).kind,'pier');
state.school_quests[6]=[4,2,2,1,0];assert.equal(schoolGuide(state,MASTERS[2]).kind,'ferry');
console.log('Compass selects master, equipment shop, harvest shop, fishing pier and ferry as appropriate.');
