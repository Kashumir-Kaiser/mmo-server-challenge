import assert from 'node:assert/strict';
import {createCombatUI,validCombat,ATTACKS,COMBAT_PROFILES} from '../web/combat-ui.js';
const snapshot={stamina:24,stamina_max:24,intensity:4,attack:'steady',line:{tension:20,endurance:100,endurance_max:100,tactic:'reel',chosen:false,last_overload:false,last_exhausted:false,opening:false,reaction:'none'},damage:0,damage_limit:4};
assert(validCombat(snapshot));assert(!validCombat({...snapshot,stamina:25}));assert(!validCombat({...snapshot,line:{...snapshot.line,tension:100}}));
const nodes=new Map(),$=id=>{if(!nodes.has(id))nodes.set(id,{dataset:{},setAttribute(){}});return nodes.get(id);};
const actions=[],ui=createCombatUI($,(op,args)=>actions.push({op,...args}));
ui.reset();assert($('combat-hud').hidden);
ui.begin({round:5});assert($('combat-hud').hidden);
ui.begin({round:6,combat:snapshot});assert(!$('combat-hud').hidden);
assert.equal($('combat-stamina').value,24);assert.equal($('combat-endurance').max,100);assert.equal($('combat-choice').textContent,'Default: reel');
$('tactic-release').onclick();$('tactic-brace').onclick();
assert.deepEqual(actions,[{op:'tactic',round:6,tactic:'release'}]);assert($('tactic-reel').disabled);
assert(!ui.receive({round:5,combat:{...snapshot,line:{...snapshot.line,tactic:'release',chosen:true}}}));
assert(ui.receive({round:6,combat:{...snapshot,line:{...snapshot.line,tactic:'release',chosen:true}}}));
assert.equal($('combat-choice').textContent,'Locked: release');
ui.begin({round:6,combat:snapshot});assert.equal($('combat-choice').textContent,'Locked: release');assert(!ui.choose('reel'));
ui.begin({round:7,combat:{...snapshot,stamina:20,line:{...snapshot.line,tension:72,endurance:80}}});
assert.equal($('combat-tension').dataset.danger,'high');assert(!$('tactic-brace').disabled);
ui.update(true);assert(!ui.choose('brace'));assert($('tactic-brace').disabled);
ui.begin({round:8,combat:snapshot});assert(ui.choose('brace'));ui.notice('Combat: That fishing check has ended.');
ui.reset();assert($('combat-hud').hidden);assert(!ui.choose('release'));
assert.equal(COMBAT_PROFILES.length,13);
assert.equal(new Set(COMBAT_PROFILES.map(p=>p.species)).size,13);
for(const p of COMBAT_PROFILES){assert.equal(p.phases.length,p.intensity>=3?3:1);for(const pattern of p.phases){assert(pattern.length>0);for(const attack of pattern){assert(attack!=='steady'&&Object.hasOwn(ATTACKS,attack));}}}
assert(!validCombat({...snapshot,attack:'unknown'}));
assert(!validCombat({...snapshot,line:{...snapshot.line,opening:'yes'}}));
for(const attack of ['surge','dive','armor','lightning']){
  ui.begin({round:100+Object.keys(ATTACKS).indexOf(attack),combat:{...snapshot,attack}});
  assert.equal($('combat-attack').textContent,ATTACKS[attack].name);
  assert($('combat-counter').textContent.includes(ATTACKS[attack].counter));
  assert.equal($('combat-attack').dataset.attack,attack);
}
ui.begin({round:200,combat:{...snapshot,line:{...snapshot.line,opening:true,reaction:'countered'}}});
assert(!$('combat-opening').hidden);assert.equal($('combat-reaction').textContent,'Counter successful!');
ui.begin({round:201,combat:{...snapshot,line:{...snapshot.line,reaction:'exposed'}}});
assert($('combat-opening').hidden);assert.equal($('combat-reaction').textContent,'Opening exploited: +1 damage.');
ui.reset();assert($('combat-hud').hidden);
console.log('Advanced combat resource snapshots, 13 species profiles, attack telegraphs, openings, tactic locks and stale confirmations passed.');
