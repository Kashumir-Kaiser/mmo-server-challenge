import assert from 'node:assert/strict';
import {createWorldArt} from '../web/art.js';
let canvases=0, draws=0;
const noop=()=>{};
const finite=(...args)=>assert(args.every(Number.isFinite));
const fake=()=>({save:noop,restore:noop,translate:finite,beginPath:noop,rect:finite,clip:noop,fillRect:finite,moveTo:finite,lineTo:finite,quadraticCurveTo:finite,stroke:noop,fillText(s,x,y){finite(x,y);},drawImage(...a){finite(...a.slice(1));draws++;}});
globalThis.document={createElement(type){assert.equal(type,'canvas');canvases++;return {getContext:fake}}};
const mask=(x,y)=>{assert(x>=0&&x<400&&y>=0&&y<400);const dx=x%50-24,dy=y%50-24;if(dy===0&&dx>=3&&dx<=8)return 3;if(Math.abs(dx)+Math.abs(dy)<=6)return 1;return (x-200)**2+(y-200)**2<=32**2?6:2;};
const a=createWorldArt(fake(),mask);
for(let n=0;n<150;n++){a.world(n*17,(n*183)%10000,(n*317)%10000,n%3);a.town(n*17,(n*183)%10000,(n*317)%10000,n%3);}
for(let layer=0;layer<3;layer++)for(let role=0;role<4;role++)for(let dir=0;dir<4;dir++)for(let f=0;f<9;f++)a.actor(192,128,layer|(role<<2),false,'Test',1234,0,0,{dir,distance:f*3.25,moving:f!==8});
for(let i=0;i<64;i++)for(let time=0;time<11000;time+=257)a.town(time,(i%8*50+24.5)*25,(Math.floor(i/8)*50+24.5)*25,0);
for(let layer=0;layer<3;layer++)for(const weight of [1,350,12000,1000000])for(let age=0;age<5000;age+=79){
  const pose=a.fishingPose(age,weight,age,layer,age-100);
  assert(pose.tension>=0&&pose.tension<=1);
  a.catchFish(age,192,128,weight,pose);a.actor(192,128,layer|4,true,'You',age,0,0,null,pose);
  a.landed(age,192,128,weight,age);
}
assert(canvases<=17,'Canvas allocation cap exceeded');
console.log('Renderer smoke passed; '+canvases+' allocated canvases including atlas; '+draws+' finite draw calls.');
