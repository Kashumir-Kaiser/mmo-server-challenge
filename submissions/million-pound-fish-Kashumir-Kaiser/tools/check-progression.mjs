import assert from 'node:assert/strict';
import {RANKS,rankView,createProgressionUI} from '../web/progression-ui.js';
assert.equal(RANKS.length,9);
for(let i=0;i<RANKS.length;i++){
  const r=RANKS[i];assert.equal(r.id,i);
  if(i>0){assert(r.xp>RANKS[i-1].xp);assert(r.weight>RANKS[i-1].weight);}
}
const base={xp:0,rank:0,catches:0,shares:0,best:0,crew_best:0};
assert.equal(rankView(null).current.name,'Novice');
assert(!rankView({...base,xp:80,best:99}).ready);
assert(!rankView({...base,xp:79,best:100}).ready);
assert(rankView({...base,xp:80,crew_best:100}).ready);
assert.equal(rankView({...base,xp:40}).progress,.5);
assert.equal(rankView({...base,rank:8,xp:16000}).next,null);
const dom=new Map(),$=id=>{if(!dom.has(id))dom.set(id,{style:{}});return dom.get(id);};
const actions=[],ui=createProgressionUI($,(op,args)=>actions.push({op,...args}));
ui.reset();assert($('rank-breakthrough').disabled);
ui.receive({...base,xp:100,best:200,catches:3});assert(!$('rank-breakthrough').disabled);
$('rank-breakthrough').onclick();$('rank-breakthrough').onclick();
assert.deepEqual(actions,[{op:'breakthrough',rank:1}]);assert($('rank-breakthrough').disabled);
ui.notice('Rank: Stand still outside a fishing encounter.');assert(!$('rank-breakthrough').disabled);
$('rank-breakthrough').onclick();
ui.receive({...base,xp:100,rank:1,best:200,catches:3});assert($('rank-breakthrough').disabled);
assert.equal($('rank-name').textContent,'Apprentice · Điếu Đồ');
ui.receive({...base,rank:8,xp:16000,best:1000000});assert($('rank-breakthrough').hidden);
ui.reset();assert.equal($('rank-name').textContent,'Novice · Tân Thủ');
console.log('Nine cultivation ranks, dual milestone gates, pending state and reconnect reset passed.');
