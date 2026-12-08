// Ternhaven: one mainland, twelve districts, four eastern harbors.
// Coordinates agree with tools/map.py and server harbor.rs.
import {centralSlip} from './central-islands.js';
import rocks from './ocean-rocks.json' with {type:'json'};
const rockCells=new Set(rocks.map(([x,y])=>y*400+x));
export const oceanRock=(x,y)=>x>=0&&x<400&&y>=0&&y<400&&rockCells.has(y*400+x);
export const ISLAND_NAME="Ternhaven";
export const DISTRICT_COLS=[330,355,380],DISTRICT_ROWS=[305,330,355,380];
export const STARTER_SECTORS=DISTRICT_ROWS.flatMap((_,iy)=>DISTRICT_COLS.map((_,ix)=>[ix,iy]));
export const HARBOR_SECTORS=STARTER_SECTORS.filter(([ix])=>ix===2);
export const FERRY_FARE=25;
export const starterSector=(ix,iy)=>Number.isInteger(ix)&&Number.isInteger(iy)&&ix>=0&&ix<3&&iy>=0&&iy<4;
export const districtCenter=(ix,iy)=>({cx:DISTRICT_COLS[ix],cy:DISTRICT_ROWS[iy],x:(DISTRICT_COLS[ix]+.5)*25,y:(DISTRICT_ROWS[iy]+.5)*25,ix,iy,coastal:ix===2,id:iy*3+ix});
export function districtCell(x,y){
  const ix=Math.floor((x-318)/25),iy=Math.floor((y-293)/25);
  return starterSector(ix,iy)?districtCenter(ix,iy):null;
}
export const districtAt=(x,y)=>districtCell(Math.floor(x/25),Math.floor(y/25));
// Natural mainland outline, broad western beaches and a mountainous ridge.
export const ISLAND_BOUNDS={left:252,right:395,top:244,bottom:398};
export const COAST_PROFILE=[[244,322,328],[249,308,344],[257,294,353],[265,283,369],[275,276,379],[285,263,386],[295,260,393],[306,267,394],[317,278,391],[327,283,394],[337,274,392],[347,260,394],[357,254,393],[367,266,394],[377,283,394],[386,299,392],[392,309,390],[395,323,383],[398,341,364]];
export const RIDGE_PEAKS=[[296,279,12,15],[292,300,12,16],[305,321,11,16],[294,344,13,16],[283,358,11,12]];
export const ABYSS_CELL={x:42,y:42,radius:34};
export const ABYSS_CENTER={x:ABYSS_CELL.x*25,y:ABYSS_CELL.y*25};
export const ABYSS_NAME="The Leviathan Trench";
const coastRows=Array.from({length:400},(_,y)=>{
  if(y<COAST_PROFILE[0][0]||y>COAST_PROFILE.at(-1)[0])return null;
  let i=0;while(i<COAST_PROFILE.length-2&&y>COAST_PROFILE[i+1][0])i++;
  const [a,l,r]=COAST_PROFILE[i],[b,L,R]=COAST_PROFILE[i+1],dy=y-a,span=b-a;
  return [Math.floor((l*(span-dy)+L*dy)/span),Math.floor((r*(span-dy)+R*dy)/span)];
});
export function mainland(x,y){
  const bounds=coastRows[y];
  return !!bounds&&x>=bounds[0]&&x<=bounds[1]&&!(x>=387&&DISTRICT_ROWS.some(c=>Math.abs(y-c)<=2));
}
export const abyssCell=(x,y)=>(x-ABYSS_CELL.x)**2+(y-ABYSS_CELL.y)**2<=ABYSS_CELL.radius**2;
export function ridgeHeight(x,y){
  if(!mainland(x,y)||districtCell(x,y))return 0;
  let height=0;
  for(const [cx,cy,rx,ry] of RIDGE_PEAKS){
    const a=rx*rx,b=ry*ry,full=a*b,rest=full-(x-cx)**2*b-(y-cy)**2*a;
    if(rest>0)height=Math.max(height,Math.floor(12*rest/full));
  }
  return height;
}
export const mountainCell=(x,y)=>ridgeHeight(x,y)>=10;
// A small static cache of distance to the true shoreline, in terrain cells.
const beachCache=new Uint8Array(160000);
export function shoreDistance(x,y){
  if(!mainland(x,y))return 0;
  const k=y*400+x,prev=beachCache[k];
  if(prev)return prev;
  for(let r=1;r<=6;r++)for(let i=-r;i<=r;i++){
    if(!mainland(x+i,y-r)||!mainland(x+i,y+r)||!mainland(x-r,y+i)||!mainland(x+r,y+i)){
      beachCache[k]=r;return r;
    }
  }
  beachCache[k]=7;return 7;
}
export function beachBand(x,y){
  if(!mainland(x,y)||ridgeHeight(x,y)>=3)return 0;
  const d=shoreDistance(x,y);
  return districtCell(x,y)?(d===1?1:0):d<=5?d:0;
}
export function palmCell(x,y){
  if(districtCell(x,y)||!mainland(x,y)||ridgeHeight(x,y)>=3||x%3!==1||y%3!==1)return false;
  const d=shoreDistance(x,y);
  return d>=2&&d<=6&&(x*31+y*17)%7<5;
}
export function pierPart(x,y){
  const d=districtCell(x,y);if(!d?.coastal)return null;
  const dx=x-d.cx,dy=y-d.cy;
  return dy===0&&dx>=7&&dx<=12?"pier":dy===-1&&dx>=8&&dx<=11?"ferry":dx===12&&dy===1?"slip":null;
}
export const isSlipCell=(x,y)=>pierPart(x,y)==="slip"||centralSlip(x,y);
export const starterAt=(x,y)=>{if(!Number.isFinite(x)||!Number.isFinite(y))return false;const c=Math.floor(x/25),r=Math.floor(y/25);return mainland(c,r)||pierPart(c,r)!==null;};
export const fishingPier=(x,y)=>{const d=districtAt(x,y);return !!d?.coastal&&x>=d.x+162.5&&x<d.x+312.5&&y>=d.y-12.5&&y<d.y+12.5;};
export const arterialRoad=(x,y)=>mainland(x,y)&&((DISTRICT_ROWS.includes(y)&&x>=322&&x<=386)||(DISTRICT_COLS.some(c=>x===c-8)&&y>=297&&y<=388));
export function nearestDistrict(x,y){
  const ix=DISTRICT_COLS.reduce((best,c,i)=>Math.abs(x-(c+.5)*25)<Math.abs(x-(DISTRICT_COLS[best]+.5)*25)?i:best,0);
  const iy=DISTRICT_ROWS.reduce((best,c,i)=>Math.abs(y-(c+.5)*25)<Math.abs(y-(DISTRICT_ROWS[best]+.5)*25)?i:best,0);
  return districtCenter(ix,iy);
}
export const nearestHarbor=(x,y)=>districtCenter(2,nearestDistrict(x,y).iy);
