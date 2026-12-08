// Mirror the server's Place::dock and still requirements for immediate
// feedback. Only the server can accept a cast and create a fight.
export const CAST_REPLY_LIMIT=8000;
export function castAvailability(x,y,layer,moving=false){
  if(!Number.isFinite(x)||!Number.isFinite(y))return 'location';
  const px=x%1250,py=y%1250;
  if(layer!==1&&layer!==2&&!(layer===0&&px>=775&&px<900&&py>=600&&py<625))return 'location';
  return moving?'moving':'ready';
}
export const castNotice={
  location:'Cast from a fishing pier, a skiff or underwater in the central lake.',
  moving:'Stop moving before casting.'
};
export function createCastRequest(){
  let at=null;
  return {
    begin(now){if(at!==null)return false;at=now;return true;},
    confirm(own){const result=own?at:null;at=null;return result;},
    reject(text){
      if(at===null||!(text==='Stop at a pier or cast from a boat.'||
        text==='A line is already in the water here. Select the angler to join.'))return false;
      at=null;return true;
    },
    expire(now){if(at!==null&&now-at>=CAST_REPLY_LIMIT){at=null;return true;}return false;},
    clear(){at=null;},
    pending(){return at!==null;},
    age(now){return at===null?null:Math.max(0,now-at);}
  };
}
