import assert from 'node:assert/strict';
import {COMPONENTS,SLOTS,componentState,kitView,createTackleUI} from '../web/tackle-ui.js';
assert.equal(COMPONENTS.length,12);assert.equal(SLOTS.length,4);
for(const d of COMPONENTS){
 const m={boat:true,kit:[0,[0,0,0,0],7,8],cash:d.coins,material:d.materials,regional_parts:[12,12,12,12],blank:4,line:4,blueprints:15,boss_cleared:15};
 assert(componentState(m,d,d.region).canForge);
 assert(!componentState({...m,cash:d.coins-1},d,d.region).canForge);
 assert(!componentState({...m,material:d.materials-1},d,d.region).canForge);
 assert(!componentState({...m,boat:false},d,d.region).canForge);
 assert(!componentState({...m,kit:[0,[0,0,0,0],7,0]},d,d.region).canForge);
 if(d.tier){assert(!componentState({...m,blueprints:0},d,d.region).canForge);assert(!componentState(m,d,0).canForge);}
 else assert(componentState(m,d,0).canForge);
 if(d.tier===2)assert(!componentState({...m,boss_cleared:0},d,d.region).canForge);
 const owned={...m,kit:[1<<(d.id-1),[0,0,0,0],8,8]};
 assert(!componentState(owned,d,d.region).canForge);assert(componentState(owned,d,0).canEquip);
}
const node=()=>({children:[],dataset:{},append(...v){this.children.push(...v)},replaceChildren(...v){this.children=v}});
globalThis.document={createElement:node};
const map=new Map(),$=id=>{if(!map.has(id))map.set(id,node());return map.get(id)};
let now=0;const actions=[],ui=createTackleUI($,(op,args)=>actions.push({op,...args}),()=>now);
let m={boat:true,kit:[0,[0,0,0,0],0,8],cash:5000,material:100,regional_parts:[20,20,20,20],blank:4,line:4,blueprints:15,boss_cleared:15};
ui.reset();assert.equal(kitView(null).owned,0);
ui.render(m,1);assert.equal($('tackle-list').children.length,4);
let btn=$('tackle-list').children[0].children[4].children[3];assert(!btn.disabled);btn.onclick();btn.onclick();
assert.deepEqual(actions,[{op:'forge_component',component:3,revision:0}]);
m={...m,kit:[4,[0,0,0,0],1,8]};ui.render(m,1);
btn=$('tackle-list').children[0].children[4].children[3];assert.equal(btn.textContent,'Equip');btn.onclick();
assert.deepEqual(actions.at(-1),{op:'equip_component',slot:0,component:3,revision:1});
m={...m,kit:[4,[3,0,0,0],2,8]};ui.render(m,0);assert($('tackle-summary').textContent.includes('Dragonheart Flywheel'));
$('tackle-list').children[0].children[1].onclick();assert.deepEqual(actions.at(-1),{op:'equip_component',slot:0,component:0,revision:2});
ui.notice('Tackle: Loadout changed. Review your components.');assert(!$('tackle-list').children[0].children[1].disabled);
const original=$('tackle-list').children;ui.tick(m,0);assert.equal($('tackle-list').children,original);
$('tackle-list').children[0].children[1].onclick();assert($('tackle-list').children[0].children[1].disabled);now=8001;ui.tick(m,0,now);assert(!$('tackle-list').children[0].children[1].disabled);
console.log('12 component recipes, rarity gates, exclusive slots, revision confirmations and removal passed.');
