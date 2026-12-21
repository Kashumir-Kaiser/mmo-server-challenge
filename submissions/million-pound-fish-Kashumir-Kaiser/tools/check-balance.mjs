import assert from 'node:assert/strict';
import {BALANCE,upgradeCost,canUpgrade,rodPulls,openPulls,regionalPulls} from '../web/balance.js';
import {SPECIES} from '../web/fish-visuals.js';
import bosses from '../web/bosses.json' with {type:'json'};

assert.deepEqual(BALANCE.upgrades.map(c=>[c.materials,c.coins]),[[1,0],[4,50],[8,150],[14,350]]);
assert.equal(upgradeCost(4),null);
for(const part of ['blank','line'])for(let level=0;level<4;level++){
  const c=upgradeCost(level),m={[part]:level,cash:c.coins,material:c.materials,finish:null};
  assert(canUpgrade(m,part));assert(!canUpgrade({...m,material:c.materials-1},part));
  if(c.coins)assert(!canUpgrade({...m,cash:c.coins-1},part));
  assert(!canUpgrade({...m,finish:100},part));
}
for(let level=0;level<=4;level++){
  assert.equal(rodPulls(level,0),0);assert.equal(rodPulls(level,150),level+1);
}
assert.deepEqual([99,100,114,115].map(q=>rodPulls(4,q)),[3,4,4,5]);
assert.equal(openPulls(409),3);assert.equal(openPulls(4009),12);
for(let i=1;i<=4;i++){
  const [common,uncommon,rare]=SPECIES.filter(s=>s.region===i&&s.chance>0);
  assert(regionalPulls(common,common.max)<regionalPulls(uncommon,uncommon.max));
  assert(regionalPulls(uncommon,uncommon.max)<regionalPulls(rare,rare.min));
  assert.equal(regionalPulls(rare,rare.max),rare.pulls+2);
  assert(Math.ceil(rare.pulls/rodPulls(4,150))>=3);
}
assert.equal(SPECIES[16].pulls,BALANCE.leviathan_pulls[0]);
const leviathan=BALANCE.leviathan_pulls.reduce((a,b)=>a+b,0);
assert.equal(leviathan,180);assert.equal(BALANCE.leviathan_phases.length,5);assert.equal(BALANCE.leviathan_pulls.length,5);
assert(bosses.every(b=>b.phases.reduce((a,p)=>a+p.pulls,0)<leviathan));
// Exhaustively enumerate the starter rolls; do not assume a best-case reward.
const weights=Array.from({length:400},(_,i)=>i+10);
const average=xs=>xs.reduce((a,x)=>a+x,0)/xs.length;
assert.equal(average(weights.map(w=>10+Math.floor(w/4))),62);
assert.equal(average(weights.map(w=>Math.min(20,1+Math.floor(w/200)))),1.55);
assert.equal(average(weights.map(w=>Math.ceil(openPulls(w)/rodPulls(1)))),2);
assert.equal(BALANCE.upgrades.reduce((n,c)=>n+c.materials,0),27);
assert.equal(BALANCE.upgrades.reduce((n,c)=>n+c.coins,0),550);
assert.equal(BALANCE.leviathan_pulls.reduce((n,p)=>n+Math.ceil(p/rodPulls(1)),0),90);
assert.equal(BALANCE.leviathan_pulls.reduce((n,p)=>n+Math.ceil(p/rodPulls(4)),0),38);
console.log('Shared upgrade costs, quality-gated rods, weight progression, Leviathan budgets and progression model passed.');
