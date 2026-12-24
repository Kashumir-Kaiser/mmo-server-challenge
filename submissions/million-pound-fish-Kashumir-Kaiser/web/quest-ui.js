// Mirror Place::village_head in fish.rs. Keep quest requests and rewards
// server-authoritative; the UI never advances the quest on its own.
import { starterHeadAt } from './world-layout.js';
export function atVillageHead(x,y,layer){
  return starterHeadAt(x,y,layer);
}
const states={
  available:['Available','Accept quest','Ever held a rod, angler? Show me your first fish and I’ll put in a good word at the four schools.'],
  active:['In progress','Quest in progress','The fishing pier is east of here. Stand still on the boards, cast with Space and bring me your catch.'],
  ready:['Ready to report','Report catch & claim reward','Now that’s a catch! Let me see it up close. You keep the fish, of course.'],
  complete:['Completed','Quest completed','You’ve earned your place at all four schools. Pick an island on your chart and say hello to its master for me.']
};
const keys=Object.keys(states);
export function createQuestUI(find,send,near,now){
  let state=null,pending=null,message='',radio=false,landed=false;
  function render(){
    const valid=Object.hasOwn(states,state),entry=valid?states[state]:['Waiting for quest data','Quest unavailable','Waiting for your character data. If this persists, reconnect to the updated server.'];
    const button=find('quest-choice');
    button.disabled=!!pending||!valid;
    // Once completed the main action already returns to the world.
    find('bye-choice').hidden=state==='complete';
    find('quest-status').textContent=pending?'Waiting for server…':entry[0];
    find('quest-status').dataset.state=valid?state:'loading';
    find('quest-action').textContent=pending?'Sending request…':entry[1];
    const speech=state==='available'&&landed?'You’ve got a fish already! Let’s make it official. Take my quest, then show me your catch.'
      :state==='active'&&radio?'Stop your skiff and cast. Once you’ve landed a fish, call me back on the radio.'
      :entry[2];
    find('head-speech').textContent=speech;
    find('quest-feedback').textContent=message;
    find('head-prize').hidden=state==='complete';
    find('local-choice').textContent=radio?'How do I land?':'Any local tips?';
    const step=keys.indexOf(state);
    for(let i=0;i<find('quest-steps').children.length;i++){
      find('quest-steps').children[i].dataset.state=step===3||i<step?'done':i===step?'current':'next';
    }
  }
  function open(atSea=false){radio=atSea;message='';render();}
  function receive(value,hasFish=false){
    landed=hasFish;
    const previous=state;state=Object.hasOwn(states,value)?value:null;
    if(pending&&state!==pending.from){
      message=state==='complete'?'Reward received: 1 crafting material. Advanced progression unlocked.':state==='active'||state==='ready'?'Quest accepted.':'Quest state updated.';
      pending=null;
    }else if(!pending&&previous!==state){message='';}
    render();
  }
  function click(){
    if(pending||!Object.hasOwn(states,state))return false;
    if(!near()){message='Move closer to a village head on the village green.';render();return false;}
    if(state!=='available'&&state!=='ready'){message=state==='active'?'Land a fish, then call the fleet guide from a stopped skiff or visit a village head.':'You have already claimed this reward.';render();return false;}
    pending={from:state,at:now()};message='';
    render();send('first_fish',{turn_in:state==='ready'});return true;
  }
  function notice(text){
    if((text.startsWith('Stop your skiff')||text==='Speak to a village head on the village green.'||text==='Speak to Old Tern on the village green.')&&pending){pending=null;message=text;render();return true;}
    return false;
  }
  function frame(){
    if(pending&&now()-pending.at>=8000){pending=null;message='No confirmation received. Try again.';render();}
  }
  function reset(){state=null;pending=null;message='';radio=false;landed=false;render();}
  return {open,receive,click,notice,frame,reset};
}
