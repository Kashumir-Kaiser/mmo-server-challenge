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
assert.equal(leviathan,96);
assert(bosses.every(b=>b.phases.reduce((a,p)=>a+p.pulls,0)<leviathan));
console.log('Shared upgrade costs, quality-gated rods, weight progression and Leviathan budgets passed.');
