// Shared sector geometry, matching tools/map.py and server harbor.rs.
export const STARTER_AXES=[0,2,5,7];
export const STARTER_SECTORS=STARTER_AXES.flatMap(iy=>STARTER_AXES.filter(ix=>ix===0||ix===7||iy===0||iy===7).map(ix=>[ix,iy]));
export const FERRY_FARE=25;
export const starterSector=(ix,iy)=>STARTER_AXES.includes(ix)&&STARTER_AXES.includes(iy)&&(ix===0||ix===7||iy===0||iy===7);
export const starterAt=(x,y)=>Number.isFinite(x)&&Number.isFinite(y)&&starterSector(Math.floor(x/1250),Math.floor(y/1250));
export const mainland=(dx,dy)=>Math.max(Math.abs(dx),Math.abs(dy))<=10&&Math.abs(dx)+Math.abs(dy)<=17&&!(dx>=7&&Math.abs(dy)<=2);
const lines=STARTER_AXES.map(i=>i*50+16);
export const causewayAxes=(x,y)=>({vertical:lines.includes(x)&&y>=lines[0]&&y<=lines.at(-1),horizontal:lines.includes(y)&&x>=lines[0]&&x<=lines.at(-1)});
export const isCausewayCell=(x,y)=>{const a=causewayAxes(x,y);return a.vertical||a.horizontal;};
export const isSlipCell=(x,y)=>starterSector(Math.floor(x/50),Math.floor(y/50))&&x%50===36&&y%50===25;
export const fishingPier=(x,y)=>starterAt(x,y)&&x%1250>=775&&x%1250<925&&y%1250>=600&&y%1250<625;
export function nearestHarbor(x,y){
  let best=Infinity,result=STARTER_SECTORS[0];
  for(const [ix,iy] of STARTER_SECTORS){const d=(x-ix*1250-612.5)**2+(y-iy*1250-612.5)**2;if(d<best){best=d;result=[ix,iy];}}
  return {x:result[0]*1250,y:result[1]*1250,ix:result[0],iy:result[1]};
}
