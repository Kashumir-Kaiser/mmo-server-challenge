// A server capability message is the sole way to reveal this local UI.
import {CENTRAL_ISLANDS} from './central-islands.js';
import {BOSSES} from './boss-catalog.js';
import {DEPTH_BANDS} from './depth-ecology.js';
export const DEV_LOCATIONS=[
 {id:0,label:'Ternhaven — eastern quay',layer:0},
 ...CENTRAL_ISLANDS.map(i=>({id:i.id,label:i.name+' — ferry landing',layer:3})),
 ...BOSSES.map(b=>({id:b.id+4,label:b.name+' — challenge waters',layer:1})),
 {id:9,label:'Leviathan Trench — lair',layer:2},
 ...DEPTH_BANDS.map(b=>({id:10+b.id,label:'Leviathan Trench — '+b.name,layer:2}))
];
export function canDevJump(destination,inventory){
 const d=DEV_LOCATIONS.find(l=>l.id===destination);
 return !!d&&(d.layer===0||d.layer===2&&!!inventory?.deep||(d.layer===1||d.layer===3)&&!!inventory?.boat);
}
export function canDevPreset(preset,layer,available=true){
 if(!available)return false;
 switch(preset){
  case 'everything':case 'bosses':return true;
  case 'fresh':return layer===0;
  case 'progression':return layer!==2;
  default:return false;
 }
}
