// Ternhaven: one mainland, twelve districts, four eastern harbors.
// Coordinates agree with tools/map.py and server harbor.rs.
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
export const mainland=(x,y)=>x>=316&&x<=391&&y>=291&&y<=393&&Math.max(0,322-x,x-385)+Math.max(0,297-y,y-387)<=6&&!(x>=387&&DISTRICT_ROWS.some(c=>Math.abs(y-c)<=2));
export function pierPart(x,y){
  const d=districtCell(x,y);if(!d?.coastal)return null;
  const dx=x-d.cx,dy=y-d.cy;
  return dy===0&&dx>=7&&dx<=12?"pier":dy===-1&&dx>=8&&dx<=11?"ferry":dx===12&&dy===1?"slip":null;
}
export const isSlipCell=(x,y)=>pierPart(x,y)==="slip";
export const starterAt=(x,y)=>{if(!Number.isFinite(x)||!Number.isFinite(y))return false;const c=Math.floor(x/25),r=Math.floor(y/25);return mainland(c,r)||pierPart(c,r)!==null;};
export const fishingPier=(x,y)=>{const d=districtAt(x,y);return !!d?.coastal&&x>=d.x+162.5&&x<d.x+312.5&&y>=d.y-12.5&&y<d.y+12.5;};
export const arterialRoad=(x,y)=>mainland(x,y)&&((DISTRICT_ROWS.includes(y)&&x>=322&&x<=386)||(DISTRICT_COLS.some(c=>x===c-8)&&y>=297&&y<=388));
export function nearestDistrict(x,y){
  const ix=DISTRICT_COLS.reduce((best,c,i)=>Math.abs(x-(c+.5)*25)<Math.abs(x-(DISTRICT_COLS[best]+.5)*25)?i:best,0);
  const iy=DISTRICT_ROWS.reduce((best,c,i)=>Math.abs(y-(c+.5)*25)<Math.abs(y-(DISTRICT_ROWS[best]+.5)*25)?i:best,0);
  return districtCenter(ix,iy);
}
export const nearestHarbor=(x,y)=>districtCenter(2,nearestDistrict(x,y).iy);
