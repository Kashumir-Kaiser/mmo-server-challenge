import assert from 'node:assert/strict';
import {MASTERS} from '../web/masters.js';
import {schoolProgress,schoolStatus,schoolAction,schoolMarker} from '../web/master-quest-ui.js';
const snapshot={master_quests:MASTERS.map(()=>({state:'available',count:0}))};
for(const m of MASTERS){
 const p=schoolProgress(snapshot,m);
 assert.equal(schoolStatus(p),'Available');assert.equal(schoolMarker(p),'!');
 assert.deepEqual(schoolAction(p),{label:'Accept quest',turn_in:false});
 snapshot.master_quests[m.id-1]={state:'active',count:0};assert.equal(schoolAction(schoolProgress(snapshot,m)),null);
 snapshot.master_quests[m.id-1]={state:'ready',count:m.quest.goal};
 assert.equal(schoolMarker(schoolProgress(snapshot,m)),'?');assert.equal(schoolAction(schoolProgress(snapshot,m)).turn_in,true);
 snapshot.master_quests[m.id-1]={state:'complete',count:m.quest.goal};assert.equal(schoolAction(schoolProgress(snapshot,m)),null);
 snapshot.master_quests[m.id-1]={state:'forged',count:999};assert.equal(schoolProgress(snapshot,m),null);
 assert.equal(schoolProgress(null,m),null);
}
console.log('Four school quest snapshot state transitions and action gates verified.');
