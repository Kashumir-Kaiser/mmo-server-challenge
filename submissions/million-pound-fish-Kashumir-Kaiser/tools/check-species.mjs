import assert from 'node:assert/strict';
import {SPECIES,speciesById,fishName,fishArtKey,isDiscovered} from '../web/fish-visuals.js';
import {CENTRAL_ISLANDS,centralShoal,centralShoalAt,centralWaterRegion,centralCell} from '../web/central-islands.js';
import {createSpeciesArt} from '../web/species-art.js';
import {speciesRows} from '../web/species-ui.js';
assert.equal(SPECIES.length,21);
assert.equal(new Set(SPECIES.map(s=>s.name)).size,21);
assert.equal(new Set(SPECIES.map(s=>fishArtKey(s.min,s.id))).size,21);
for(let r=0;r<=5;r++){const list=SPECIES.filter(s=>s.region===r);assert.equal(list.reduce((a,s)=>a+s.chance,0),100);assert.equal(list.reduce((a,s)=>a+s.shoal_chance,0),100);}
for(const s of SPECIES){assert.equal(speciesById(s.id),s);assert.equal(fishName(s.min,s.id),s.name);assert(isDiscovered(1<<(s.id-1),s.id));}
assert.equal(speciesRows({species_seen:0}).filter(r=>r.known).length,0);
assert.equal(speciesRows({species_seen:0x1fffff}).filter(r=>r.known).length,21);
let fills=0,draws=0;const g={fillRect(x,y,w,h){assert(x>=0&&y>=0&&x+w<=190&&y+h<=420);fills++;},drawImage(...a){assert(a.slice(1).every(Number.isFinite));draws++;}};
globalThis.document={createElement:()=>({getContext:()=>g})};
const art=createSpeciesArt();for(const s of SPECIES.filter(s=>s.id!==17))for(let f=0;f<5;f++)assert(art.blit(g,s.id,f,0,0,2));assert(!art.blit(g,17,0,0,0));assert.equal(draws,100);assert(fills>100);
for(const i of CENTRAL_ISLANDS){const p=centralShoal(i);assert.equal(centralShoalAt(p.x,p.y,1),i);assert.equal(centralShoalAt(p.x,p.y,3),null);assert.equal(centralWaterRegion(p.x,p.y),i);for(let x=-75;x<=75;x+=25)for(let y=-75;y<=75;y+=25)if(x*x+y*y<=75**2){assert.equal(centralCell(Math.floor((p.x+x)/25),Math.floor((p.y+y)/25)),null);assert.equal(centralWaterRegion(p.x+x,p.y+y),i);}}
console.log('21 species identities, 100 cached animation frames, discovery mask and four regional shoals passed.');
