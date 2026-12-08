import data from './progression.json' with {type:'json'};
export const RANKS=data.ranks;
export const ATTRIBUTES=['Strength','Control','Endurance','Focus','Luck'];
export const ATTRIBUTE_RULES=data.attributes;
export function buildView(record){
  const a=record?.attributes??[0,0,0,0,0],r=ATTRIBUTE_RULES;
  const points=(record?.rank??0)*r.points_per_rank;
  return {a,points,free:points-a.reduce((n,v)=>n+v,0),revision:record?.build_revision??0,
    effects:[`+${Math.floor(a[0]/r.strength_step)} pulls at quality ${r.strength_quality}+`,`+${a[1]*r.control_pct}% contribution`,`+${Math.floor(a[2]/r.endurance_step)} line damage capacity`,`Start ${60+a[3]*r.focus_start} · recover ${15+Math.floor(a[3]/r.focus_regen_step)} per hit`,`+${a[4]*r.luck_pct} percentage points regional rare chance` ]};
}
export function rankView(record){
  const p=record??{xp:0,rank:0,catches:0,shares:0,best:0,crew_best:0};
  const current=RANKS[p.rank]??RANKS[0],next=RANKS[current.id+1]??null;
  const best=Math.max(p.best,p.crew_best);
  return {p,current,next,best,progress:next?Math.max(0,Math.min(1,(p.xp-current.xp)/(next.xp-current.xp))):1,
    ready:!!next&&p.xp>=next.xp&&best>=next.weight};
}
export function createProgressionUI($,send){
  let record=null,pending=false;
  const number=n=>n.toLocaleString();
  function render(){
    const v=rankView(record),{p,current,next}=v;
    $('rank-name').textContent=current.name+' · '+current.title;
    $('rank-xp').textContent=number(p.xp)+' XP'+(next?' / '+number(next.xp):' · highest rank');
    $('rank-bar').style.transform='scaleX('+v.progress+')';
    $('rank-catches').textContent=number(p.catches);$('rank-shares').textContent=number(p.shares);
    $('rank-best').textContent=p.best?number(p.best)+' lb':'—';
    $('rank-crew-best').textContent=p.crew_best?number(p.crew_best)+' lb':'—';
    $('rank-next').textContent=next?'Next: '+next.name+' · '+next.title:'Highest rank achieved';
    $('rank-conditions').textContent=next?'Experience: '+number(p.xp)+' / '+number(next.xp)+' XP · qualifying catch: '+number(v.best)+' / '+number(next.weight)+' lb':'Continue fishing to improve your record.';
    $('rank-breakthrough').disabled=!record||!v.ready||pending;
    $('rank-breakthrough').hidden=!next;
    const build=buildView(record);
    $('attribute-points').textContent=build.free+' / '+build.points+' points available';
    for(let i=0;i<ATTRIBUTES.length;i++){
      $('attribute-value-'+i).textContent=build.a[i]+' / '+ATTRIBUTE_RULES.cap;
      $('attribute-effect-'+i).textContent=build.effects[i];
      $('attribute-add-'+i).disabled=!record||pending||build.free<1||build.a[i]>=ATTRIBUTE_RULES.cap;
    }
    $('attribute-reset').disabled=!record||pending||build.free===build.points;
  }
  $('rank-breakthrough').onclick=()=>{
    const v=rankView(record);
    if(!record||!v.ready||pending)return;
    pending=true;$('rank-feedback').textContent='Requesting breakthrough…';render();send('breakthrough',{rank:v.next.id});
  };
  function allocate(attributes){
    if(!record||pending)return;
    pending=true;render();$('rank-feedback').textContent='Requesting attribute allocation…';
    send('set_build',{revision:buildView(record).revision,attributes});
  }
  for(let i=0;i<ATTRIBUTES.length;i++)$('attribute-add-'+i).onclick=()=>{
    const b=buildView(record);if(!record||pending||b.free<1||b.a[i]>=ATTRIBUTE_RULES.cap)return;
    const a=b.a.slice();a[i]++;allocate(a);
  };
  $('attribute-reset').onclick=()=>{const b=buildView(record);if(b.free!==b.points)allocate([0,0,0,0,0]);};
  return {
    receive(p){record=p;pending=false;render();},
    reset(){record=null;pending=false;$('rank-feedback').textContent='';render();},
    notice(text){if(!text.startsWith('Rank:'))return;pending=false;$('rank-feedback').textContent=text.slice(5).trim();render();}
  };
}
