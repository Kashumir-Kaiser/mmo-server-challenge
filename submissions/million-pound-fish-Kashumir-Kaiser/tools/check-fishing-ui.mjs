import assert from 'node:assert/strict';
import {sequence,needle,quality} from '../web/check.js';
import {checkPresentation,crewRows,resultPresentation} from '../web/fishing-ui.js';
const view=(kind,t,log=[],sent=false,seed=73)=>checkPresentation({kind,seed},t,log,sent,sequence,needle,quality);
for(let seed=0;seed<729;seed++){
  const expected=sequence(seed).map(i=>i+1);
  assert.deepEqual(view(2,19,[],false,seed).pattern,expected);
  for(const t of [20,21,80,120,121]){const v=view(2,t,[],false,seed);assert.deepEqual(v.pattern,[]);assert.equal(v.next,-1);}
  assert.deepEqual(view(1,3,[],false,seed).pattern,expected);
  assert.equal(view(1,4,[[3,expected[0]-1]],false,seed).next,expected[1]-1);
}
assert.equal(view(0,2).state,'ready');assert.equal(view(0,121).state,'closed');
assert.equal(view(0,10,[[10,0]],true,2).state,'hit');
assert.equal(view(0,10,[[10,0]],true,0).state,'hit');
assert.equal(view(0,10,[[10,0]],true,30).state,'miss');
const rows=crewRows([[1,1,4],[2,2,6],[3,3,0]],1,id=>'P'+id);
assert.deepEqual(rows.map(r=>[r.name,r.role,r.share]),[['P2','Helper',.6],['You','Owner',.4],['P3','Intruder',0]]);
assert.equal(crewRows([[1,1,0]],1,()=>'?')[0].share,0);
assert.equal(resultPresentation({type:'payout',winner:1,weight:1000000,score:25,cash:0},1,String).tone,'win');
assert.equal(resultPresentation({type:'payout',winner:2,weight:350,score:25,cash:3},1,String).detail,'2 landed it · 3 coins for you');
assert.equal(resultPresentation({type:'ended',text:'Your line snapped.'},1,String).tone,'loss');
assert.equal(resultPresentation({type:'ended',text:'You left the fight.'},1,String).tone,'neutral');
console.log('Fishing presentation checks passed.');
