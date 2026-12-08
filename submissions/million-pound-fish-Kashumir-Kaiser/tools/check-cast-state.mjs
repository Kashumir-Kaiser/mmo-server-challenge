import assert from 'node:assert/strict';
import {castAvailability,createCastRequest,CAST_REPLY_LIMIT} from '../web/cast-state.js';
import {STARTER_SECTORS,HARBOR_SECTORS,districtCenter,DISTRICT_COLS,DISTRICT_ROWS,mainland,isSlipCell,arterialRoad} from '../web/world-layout.js';
// Exact parity with server Place::dock's half-open rectangle on all islands.
for(const [ix,iy] of STARTER_SECTORS){
  const {x,y,coastal}=districtCenter(ix,iy);
  for(const [dx,dy] of [[162.5,-12.5],[200,0],[287.4,12.4],[300,0],[312.4,12.4]])assert.equal(castAvailability(x+dx,y+dy,0),ix===2&&iy===0?'ready':'location');
  for(const [dx,dy] of [[0,0],[162.4,0],[312.5,0],[300,25],[187.5,-12.6],[187.5,12.5],[200,-25]])assert.equal(castAvailability(x+dx,y+dy,0),'location');
}
assert.equal(castAvailability(9712.5,7637.5,0,true),'moving');
assert.equal(castAvailability(5000,5000,1),'ready');
assert.equal(castAvailability(5000,5000,2),'ready');
assert.equal(castAvailability(5000,5000,1,true),'moving');
const cast=createCastRequest();
assert.equal(cast.pending(),false);
assert(cast.begin(0));assert.equal(cast.begin(20),false);
assert.equal(cast.age(760),760);assert.equal(cast.age(2000),2000);assert(cast.pending());
assert.equal(cast.reject('Your creel is empty.'),false);assert(cast.pending());
assert.equal(cast.confirm(true),0);assert.equal(cast.pending(),false);assert.equal(cast.age(2001),null);
cast.begin(100);assert(cast.reject('Stop at a pier or cast from a boat.'));assert(!cast.pending());
cast.begin(100);assert(cast.reject('A line is already in the water here. Select the angler to join.'));assert(!cast.pending());
cast.begin(100);assert(!cast.expire(100+CAST_REPLY_LIMIT-1));assert(cast.expire(100+CAST_REPLY_LIMIT));assert(!cast.pending());
cast.begin(100);assert.equal(cast.confirm(false),null);assert(!cast.pending());
cast.begin(200);cast.clear();assert.equal(cast.age(201),null);
console.log('Cast location parity, duplicate prevention, delayed confirmation, rejection and timeout passed.');
