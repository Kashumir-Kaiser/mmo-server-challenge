import data from './progression.json' with {type:'json'};
export const RANKS=data.ranks;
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
  }
  $('rank-breakthrough').onclick=()=>{
    const v=rankView(record);
    if(!record||!v.ready||pending)return;
    pending=true;$('rank-feedback').textContent='Requesting breakthrough…';render();send('breakthrough',{rank:v.next.id});
  };
  return {
    receive(p){record=p;pending=false;render();},
    reset(){record=null;pending=false;$('rank-feedback').textContent='';render();},
    notice(text){if(!text.startsWith('Rank:'))return;pending=false;$('rank-feedback').textContent=text.slice(5).trim();render();}
  };
}
