import assert from 'node:assert/strict';
import {TRIALS,trialFor,validTitles,earnedTitles,validTrialBoard,trialView,createLegendaryUI} from '../web/legendary-ui.js';
import species from '../web/species.json' with {type:'json'};
import skills from '../web/skills.json' with {type:'json'};
import quests from '../web/quests.json' with {type:'json'};
const board=(guest,request,state)=>({guest,request,state});
assert.equal(TRIALS.length,4);assert.equal(new Set(TRIALS.map(t=>t.title)).size,4);
assert.deepEqual(earnedTitles(0),[]);assert.equal(earnedTitles(15).length,4);
assert(!validTitles(16));assert(!validTitles(-1));assert(!validTrialBoard(board(4,0,1)));assert(!validTrialBoard(board(5,1,6)));
for(const t of TRIALS){
 const fish=species.find(s=>s.id===t.secret),boss=species.find(s=>s.id===t.boss),skill=skills.find(s=>s.id===t.skill),q=quests.find(q=>q.id===t.prerequisite);
 assert(fish.secret&&fish.region===t.region&&t.weight>=fish.min&&t.weight<=fish.max);
 assert.equal(boss.region,t.region);assert.equal(q.giver,t.guest);assert(skill&&skill.rank<=t.rank);
 for(let state=0;state<=5;state++){
  const b=board(t.guest,1,state),v=trialView(t,b);assert(validTrialBoard(b));
  assert.equal(v.ready,state===1||state===4);assert.equal(v.visible,state!==0);
  if(state===0){assert(!v.reward);assert(!v.objective1);assert.notEqual(v.title,t.name);}
  else{assert(v.objective1.includes(fish.name)&&v.objective2.includes(boss.name)&&v.reward.includes(t.title));}
 }
}
const nodes=new Map(),$=id=>{if(!nodes.has(id))nodes.set(id,{});return nodes.get(id);};
let now=0;const actions=[],ui=createLegendaryUI($,(op,args)=>actions.push({op,...args}),()=>now);
ui.open(1);assert.equal(actions.length,0);assert($('legendary-card').hidden);
ui.open(5);assert.deepEqual(actions.at(-1),{op:'legendary_board',guest:5,request:1});
assert(!ui.receive(board(6,1,1)));assert(!ui.receive(board(5,0,1)));assert(ui.receive(board(5,1,0)));assert(!ui.interact());
assert(ui.refresh());assert(ui.receive(board(5,2,1)));assert(ui.interact());assert(!ui.interact());
assert.deepEqual(actions.at(-1),{op:'legendary_trial',guest:5,request:3,state:1,claim:false});
assert(ui.receive(board(5,3,2)));assert(!ui.interact());
assert(ui.refresh());assert(ui.receive(board(5,4,3)));assert(!ui.interact());
assert(ui.refresh());assert(ui.receive(board(5,5,4)));assert(ui.interact());
assert.deepEqual(actions.at(-1),{op:'legendary_trial',guest:5,request:6,state:4,claim:true});
assert(ui.titles(1));assert(ui.receive(board(5,6,5)));assert(!ui.interact());assert($('legendary-titles').textContent.includes(TRIALS[0].title));
assert(ui.refresh());now=8001;ui.tick();assert($('legendary-feedback').textContent.includes('No confirmation'));assert(!ui.interact());
ui.close();assert(!ui.receive(board(5,7,5)));assert($('legendary-card').hidden);ui.reset();assert.equal($('legendary-titles').textContent,'None yet');
console.log('Four hidden trials, ordered feats, title ledger and request isolation passed.');
