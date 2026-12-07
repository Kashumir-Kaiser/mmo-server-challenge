import { createWorldArt, CAST_MS } from "./art.js";
import { paintIcons, positionCheck, sizeScene } from "./hud.js";
import { harborChart } from "./chart.js";
import { fieldPack } from "./pack.js";
import { sequence, needle, quality, checkPosition } from "./check.js";
const $ = (id) => document.getElementById(id),
  ctx = $("sea").getContext("2d");
const enc = new TextEncoder(),
  dec = new TextDecoder();
let sock,
  me = 0,
  tick = 0,
  seq = 0,
  x = 812.5,
  y = 612.5,
  layer = 0,
  hx = 5000,
  hy = 5000,
  buffer = new Uint8Array(),
  fight = null,
  log = [],
  sent = false,
  lastMove = "",
  invite = 0;
const peers = new Map(),
  keys = new Set();
const [mapText,village]=await Promise.all([
  fetch("terrain.txt").then(r=>r.text()),fetch("village.json").then(r=>r.json())
]);
const terrain = mapText
  .trim()
  .split(/\r?\n/)
  .slice(2);
const mask = (cx, cy) =>
  parseInt(
    terrain[Math.max(0, Math.min(399, cy))]?.[Math.max(0, Math.min(399, cx))] ||
      "2",
    16,
  );
let inventory=null, panel=null, bagPage=0, checkSpot=[0.5,0.5], mapAt=-Infinity;
const chart=harborChart($("minimap"),$("big-map"),localStorage);
const pack=fieldPack($);
paintIcons($);
function resize(){
  sizeScene($("sea"));
  if(fight)positionCheck($("check"),$("scene"),checkSpot);
}
window.addEventListener("resize",resize);
new ResizeObserver(()=>{
  if(fight)positionCheck($("check"),$("scene"),checkSpot);
}).observe($("check"));
resize();
const harbor=()=>({x:Math.floor(x/1250)*1250,y:Math.floor(y/1250)*1250});
function atShop(){
  const h=harbor();
  return layer===0&&Math.hypot(x-h.x-812.5,y-h.y-587.5)<=39;
}
function atCaptain(){
  const h=harbor();
  return layer===0&&Math.hypot(x-h.x-887.5,y-h.y-612.5)<=26;
}
function showPanel(id){
  panel=id;
  $("panel").hidden=!id;
  for(const name of ["inventory","shop","social","chart","head-chat"])$(name).hidden=name!==id;
  if(!id){document.activeElement?.blur();return;}
  closeTalk();keys.clear();move();
  $("panel-title").textContent={inventory:"Angler’s pack",shop:"Pier shop",social:"Nearby anglers",chart:"Harbor chart","head-chat":"Old Tern · Village head"}[id];
  if(id==="inventory"){
    act("bag",{page:0});
    const slot=$("inventory").querySelector('[data-slot="0"]');
    if(slot){slot.focus({preventScroll:true});return;}
  }
  if(id==="chart")chart.recenter(x,y);
  if(id==="head-chat"){headMenu();$("quest-choice").focus({preventScroll:true});return;}
  $("close").focus({preventScroll:true});
}
$("map-toggle").onclick=()=>{if(me&&!fight)showPanel(panel==="chart"?null:"chart");};
$("zoom-in").onclick=()=>chart.zoom(.8);
$("zoom-out").onclick=()=>chart.zoom(1.25);
$("map-center").onclick=()=>chart.recenter(x,y);
function headMenu(){
  const status=inventory?.quest||"available";
  const choices={
    available:["Quest: Your first fish","Welcome to the green. Would you bring me news of your first catch? The fishing pier lies east."],
    active:["Quest: Your first fish","Stand on the pier, cast with Space and land a fish. Then come tell me how it went."],
    ready:["Quest: Report your first catch","You landed one! Tell me about it and take a crafting material. The fish stays in your pack."],
    complete:["Quest: Your first fish ✓","The village has another angler. The pier workshop can put that material to good use."]
  };
  $("quest-choice").textContent=choices[status][0];$("head-speech").textContent=choices[status][1];
}
$("quest-choice").onclick=()=>{
  const status=inventory?.quest;
  if(status==="available"||status==="ready")act("first_fish",{turn_in:status==="ready"});
  else headMenu();
};
$("help-choice").onclick=()=>{
  $("head-speech").textContent="Walk with WASD or arrows. E talks or reads a sign. Space casts or strikes. Use 1–9 for patterns, I for your pack, M for your chart and Esc to close. On touch, use the on-screen controls.";
};
$("bye-choice").onclick=()=>showPanel(null);
$("pack").onclick=()=>showPanel(panel==="inventory"?null:"inventory");
$("crew").onclick=()=>showPanel(panel==="social"?null:"social");
$("close").onclick=()=>showPanel(null);
$("fight-crew").onclick=()=>showPanel("social");
$("leave-line").onclick=()=>act("leave");
$("prev").onclick=()=>act("bag",{page:bagPage-1});
$("next").onclick=()=>act("bag",{page:bagPage+1});
function frame(op, p = new Uint8Array()) {
  if (sock?.readyState !== 1) return;
  const b = new Uint8Array(3 + p.length);
  new DataView(b.buffer).setUint16(0, p.length + 1, true);
  b[2] = op;
  b.set(p, 3);
  sock.send(b);
}
const act = (op, args = {}) =>
  frame(176, enc.encode(JSON.stringify({ op, ...args })));
function core(op, size, write) {
  if (!me) return;
  const b = new Uint8Array(size);
  const v = new DataView(b.buffer);
  v.setUint32(0, ++seq, true);
  write?.(v);
  frame(op, b);
}
function move() {
  const dx = Number(keys.has("d")) - Number(keys.has("a")),
    dy = Number(keys.has("s")) - Number(keys.has("w"));
  if (lastMove === dx + "," + dy) return;
  lastMove = dx + "," + dy;
  core(2, 12, (v) => {
    v.setFloat32(4, dx, true);
    v.setFloat32(8, dy, true);
  });
}
const note = (t) => {
  $("notice").textContent = t;
};
function connect() {
  const ws = new WebSocket(
    (location.protocol === "https:" ? "wss://" : "ws://") +
      location.host +
      "/ws",
  );
  sock = ws;
  ws.binaryType = "arraybuffer";
  ws.onopen = () => {
    let n = enc.encode($("name").value.trim() || "Minnow");
    frame(1, Uint8Array.of(n.length, ...n));
  };
  ws.onmessage = (e) => {
    const b = new Uint8Array(buffer.length + e.data.byteLength);
    b.set(buffer);
    b.set(new Uint8Array(e.data), buffer.length);
    const v = new DataView(b.buffer);
    let i = 0;
    while (i + 2 <= b.length) {
      const n = v.getUint16(i, true);
      if (!n || i + n + 2 > b.length) break;
      read(b[i + 2], new DataView(b.buffer, i + 3, n - 1));
      i += 2 + n;
    }
    buffer = b.slice(i);
  };
  ws.onclose = () => {
    me = 0;
    peers.clear();
    keys.clear();
    lastMove = "";
    buffer = new Uint8Array();
    finish();
    visualCastAt=-Infinity; visualFight=null; visualLanding=null; closeTalk();
    invite = 0;
    $("invite").replaceChildren();
    chart.reset(null,mask);pack.reset();inventory=null;layer=0;showPanel(null);
    $("connection").textContent = "Disconnected";
    $("login").hidden = false;
    $("login").querySelector("button").disabled = false;
    note("Reconnect to recover your creel.");
  };
}
$("login").onsubmit = (e) => {
  e.preventDefault();
  $("login").querySelector("button").disabled = true;
  connect();
};
function read(op, v) {
  const u = (i) => v.getUint32(i, true),
    f = (i) => v.getFloat32(i, true),
    s = (i) =>
      dec.decode(new Uint8Array(v.buffer, v.byteOffset + i, v.byteLength - i));
  switch (op) {
    case 129:
      me = u(0);
      tick = u(4);
      x = f(8);
      y = f(12);
      $("login").hidden = true;
      document.activeElement?.blur();
      $("connection").textContent = "● Online";
      act("resume", { token: localStorage.getItem("mpf-token") });
      break;
    case 130:
      for (let i = 6; i + 13 <= v.byteLength; i += 13) {
        const id = u(i);
        let p = peers.get(id) || { name: "Angler " + id };
        p.oldX = p.x ?? f(i + 4);
        p.oldY = p.y ?? f(i + 8);
        p.x = f(i + 4);
        p.y = f(i + 8);
        p.at = performance.now();
        p.flags = v.getUint8(i + 12);
        peers.set(id, p);
      }
      break;
    case 131:
      for (let i = 6; i < v.byteLength; i += 4) peers.delete(u(i));
      break;
    case 132: {
      const id = u(0);
      peers.set(id, { ...peers.get(id), name: s(5) });
      break;
    }
    case 133:
      note(
        "Bait haul · " +
          ["common", "uncommon", "rare", "epic", "legendary", "mythic"][
            v.getUint16(4, true)
          ] +
          " · haul balance " +
          v.getBigUint64(6, true),
      );
      break;
    case 134:
      hx = f(4);
      hy = f(8);
      break;
    case 135:
      tick = u(0);
      x = f(8);
      y = f(12);
      layer = v.getUint8(17);
      break;
    case 136:
      note(
        {
          15: "Give the bait trap a second.",
          16: "Change layers at a pier or inside the central lake.",
          17: "Improve your rod blank to dive.",
        }[v.getUint8(1)] || "Action unavailable.",
      );
      break;
    case 177:
      game(JSON.parse(s(0)));
      break;
  }
}
function finish() {
  fight = null;
  $("scene").classList.remove("fighting");
  $("check").hidden = true;
  $("standings").hidden = true;
  $("activity").textContent = "Ready to cast";
  $("cast").textContent = "Cast a line";
}
function game(m) {
  if (m.type === "busy") {
    note(
      "Your creel is active in another connection. Waiting for it to close…",
    );
    const current = sock;
    setTimeout(() => {
      if (current === sock && me)
        act("resume", { token: localStorage.getItem("mpf-token") });
    }, 1500);
  }
  if (m.type === "token") {
    localStorage.setItem("mpf-token",m.token);chart.reset(m.token,mask);
  }
  if (m.type === "bag") {
    bagPage=m.page;
    $("page").textContent=(m.page+1)+" / "+m.pages;
    $("prev").disabled=!m.page;$("next").disabled=m.page+1>=m.pages;
    pack.bag(m);
  }
  if (m.type === "inventory") {
    inventory=m;pack.update(m);
    if(panel==="head-chat")headMenu();
    if(panel==="inventory")act("bag",{page:bagPage});
    for (const part of ["blank", "line"]) {
      const level = m[part];
      $(part).textContent =
        level >= 4
          ? part + " max"
          : (part === "blank" ? "Blank" : "Line") +
            " +1 · " +
            (level + 1) +
            " mat" +
            (level ? " / " + level * 10 + " coins" : "");
      $(part).disabled = level >= 4 || Boolean(m.finish);
    }
    $("cash").textContent = m.cash;
    $("catchCount").textContent = m.count;
    $("latest").textContent = m.fish
      ? "Latest catch · " +
        m.fish[0].toLocaleString() +
        " lb · " +
        m.fish[1] +
        " coins"
      : "Your creel is empty.";
    $("claim").hidden = !m.finish;
    $("goal").textContent = m.finish
      ? "Commission underway. Claim it after five seconds."
      : m.blank
        ? "Meet Captain Orin at the ferry for the central lake crossing."
        : "Harvest a catch and improve your blank to unlock the deep lake.";
  }
  if (m.type === "notice") note(m.text);
  if (m.type === "invite") {
    invite = m.owner;
    note("Helper invitation received. Press P to answer.");
    const b = document.createElement("button");
    b.textContent = "Accept helper invitation";
    b.onclick = () => act("join", { target: invite });
    $("invite").replaceChildren(b);
  }
  if (m.type === "fight") {
    const fresh = fight?.round !== m.round;
    if (fresh) {
      checkSpot=checkPosition(m.round,m.seed);
      if(panel)showPanel(null);
      $("scene").classList.add("fighting");
      log = [];
      sent = false;
    }
    if(fresh&&keys.size){keys.clear();move();}
    fight = m;
    $("check").hidden = false;
    $("standings").hidden = false;
    $("invite").replaceChildren();
    $("activity").textContent =
      (m.weight === 1000000
        ? ["Sounding", "Crosscurrent", "Final ascent"][m.phase] + " · "
        : "") +
      m.weight.toLocaleString() +
      " lb on the line";
    $("cast").textContent = "Leave line";
    $("scores").replaceChildren(
      ...[...m.members]
        .sort((a, b) => b[2] - a[2])
        .map(([id, r, score]) => {
          const li = document.createElement("li");
          li.textContent =
            (id === me ? "You" : peers.get(id)?.name || "Angler " + id) +
            " · " +
            ["", "owner", "helper", "intruder"][r] +
            " · " +
            score;
          return li;
        }),
    );
    $("gauge").hidden = m.kind !== 0;
    $("strike").hidden = m.kind !== 0;
    $("pads").hidden = m.kind === 0;
    $("check-title").textContent=["Strike · Space","Trace · 1–9","Memory · 1–9"][m.kind];
    if(fresh)positionCheck($("check"),$("scene"),checkSpot);
    note(
      m.remaining +
        " pull" +
        (m.remaining === 1 ? "" : "s") +
        " remaining · " +
        (m.members.length === 1 ? "Solo line" : m.members.length + " anglers"),
    );
  }
  if (m.type === "payout") {
    // Cosmetic landing only for a server-confirmed personal catch.
    if (m.winner === me) visualLanding = {weight:m.weight, at:performance.now()};
    finish();
    note(
      m.winner === me
        ? "Landed! Your " +
            m.weight.toLocaleString() +
            " lb fish is in the creel."
        : "Catch landed by " +
            (peers.get(m.winner)?.name || "Angler " + m.winner) +
            " · Your share: " +
            m.cash +
            " coins.",
    );
  }
  if (m.type === "ended") {
    finish();
    note(m.text);
  }
}
const elapsed = () => (fight ? tick - fight.start : -1);
function input(v) {
  if (!fight || sent) return;
  const t = elapsed();
  if (t < 3 || t > 120 || (fight.kind === 2 && t < 20) || log.at(-1)?.[0] === t)
    return;
  log.push([t, v]);
  if (fight.kind === 0 || log.length === 3) {
    sent = true;
    act("check", { round: fight.round, log });
  }
}
$("strike").onclick = () => input(0);
for (let i = 0; i < 9; i++) {
  let b = document.createElement("button");
  b.textContent = i + 1;
  b.onpointerdown = (e) => {
    e.preventDefault();
    input(i);
  };
  b.onpointerenter = (e) => {
    if (e.buttons === 1 && fight?.kind === 1) input(i);
  };
  $("pads").append(b);
}
function startCast(){
  if(me && !fight){visualCastAt=performance.now();closeTalk();}
  // Send the original server action immediately, never wait for the animation.
  act(fight ? "leave" : "cast");
}
$("cast").onclick = startCast;
$("boat").onclick = () => {
  if(mask(Math.floor(x/25),Math.floor(y/25))===3)core(4,5,v=>v.setUint8(4,layer===1?0:1));
  else note("Board or land at the marked water beside the pier tip.");
};
$("deep").onclick = () => core(4, 5, (v) => v.setUint8(4, layer === 2 ? 1 : 2));
$("use").onclick = () => core(3, 4);
for (const id of ["sell", "harvest", "claim"]) $(id).onclick = () => act(id);
for (const part of ["blank", "line"])
  $(part).onclick = () => act("craft", { part });
const direction = (k) =>
  ({ arrowup: "w", arrowleft: "a", arrowdown: "s", arrowright: "d" })[k] || k;
for (const event of ["keydown", "keyup"])
  window.addEventListener(event, (e) => {
    if (!me || e.target.tagName === "INPUT") return;
    const k = direction(e.key.toLowerCase());
    const press=event==="keydown"&&!e.repeat;
    if(k==="escape"&&press){e.preventDefault();if(panel)showPanel(null);else if(fight)act("leave");else closeTalk();return;}
    if(press&&(k==="p"||(!fight&&(k==="i"||k==="m")))){
      e.preventDefault();
      const id=k==="i"?"inventory":k==="m"?"chart":"social";
      showPanel(panel===id?null:id);return;
    }
    if(panel){
      if(e.key==="Tab"&&event==="keydown"){
        const options=[...$("panel").querySelectorAll("button:not(:disabled)")].filter(b=>b.offsetWidth);
        const idx=options.indexOf(document.activeElement);
        e.preventDefault();options[(idx+(e.shiftKey?-1:1)+options.length)%options.length]?.focus();
      }
      if(event==="keydown"&&panel==="inventory"&&pack.navigate(k))e.preventDefault();
      if(event==="keydown"&&panel==="chart"){
        const step=4;
        if(["w","s","a","d"].includes(k)){e.preventDefault();chart.pan(k==="a"?-step:k==="d"?step:0,k==="w"?-step:k==="s"?step:0);}
        if(k==="+"||k==="=")chart.zoom(.8);
        if(k==="-")chart.zoom(1.25);
      }
      if(press&&panel==="head-chat"){
        const choices=[...$("head-choices").querySelectorAll("button")];
        if(k==="w"||k==="s"){e.preventDefault();choices[(choices.indexOf(document.activeElement)+(k==="w"?2:1))%3].focus();}
        if(k==="e"&&choices.includes(document.activeElement)){e.preventDefault();document.activeElement.click();}
      }
      return;
    }
    if(fight){
      if(press&&k===" "){e.preventDefault();if(fight.kind===0)input(0);}
      if(press&&fight.kind!==0&&/^[1-9]$/.test(k)){e.preventDefault();input(Number(k)-1);}
      return;
    }
    if (["w","a","s","d"].includes(k)) {
      e.preventDefault();
      if(event==="keydown")keys.add(k);else keys.delete(k);
      move();
    }
    if(!press)return;
    if(k==="e"){e.preventDefault();interact();}
    if(k===" "){e.preventDefault();startCast();}
    if(k==="b")$("boat").click();
    if(k==="v")$("deep").click();
    if(k==="q")$("use").click();
  });
window.onblur = () => {
  keys.clear();
  move();
};
for (const b of $("dpad").children) {
  b.onpointerdown = (e) => {
    if(!me||panel||fight)return;
    b.setPointerCapture(e.pointerId);
    keys.add(b.dataset.key);
    move();
  };
  b.onlostpointercapture = () => {
    keys.delete(b.dataset.key);
    move();
  };
}
let neighborhood = "";
setInterval(() => {
  const nearby = [...peers]
    .filter(([, p]) => Number.isFinite(p.x))
    .sort((a, b) => a[0] - b[0]);
  const signature =
    JSON.stringify(nearby.map(([id, p]) => [id, p.flags, p.name, p.flags%4===layer && Math.hypot(p.x-x,p.y-y)<=40])) +
    fight?.owner;
  if(panel!=="social"){neighborhood="";return;}
  if (neighborhood === signature) return;
  neighborhood = signature;
  $("neighbors").replaceChildren();
  for (const [id, p] of nearby) {
    const row = document.createElement("div");
    row.textContent = p.name;
    if ((p.flags&3)===layer && Math.hypot(p.x-x,p.y-y)<=40 && (
      (!fight && p.flags >> 2 === 1) ||
      (fight?.owner === me && p.flags >> 2 === 0)
    )) {
      const b = document.createElement("button");
      b.textContent = fight ? "Invite helper" : "Join line";
      b.onclick = () => act(fight ? "invite" : "join", { target: id });
      row.append(b);
    }
    $("neighbors").append(row);
  }
  if (!nearby.length)
    $("neighbors").textContent = "No other anglers in sight.";
}, 250);
const art = createWorldArt(ctx, mask, village);
let visualLanding = null, visualFight = null, visualCastAt = -Infinity;
const dialogue=$("npc-dialogue"), talkButton=$("talk");
let talking=null,lastBubblePosition="";
function closeTalk(){
  talking=null;lastBubblePosition="";dialogue.hidden=true;
}
function talkTo(npc){
  if(!me||fight||layer===2||!npc){closeTalk();return;}
  if(npc.job===4){showPanel("head-chat");return;}
  const same=talking?.job===npc.job&&talking?.village===npc.village;
  const line=same?talking.line+1:0;
  if(line>=npc.character.lines.length){closeTalk();return;}
  talking={job:npc.job,village:npc.village,line};
  $("npc-name").textContent=npc.character.name+" · "+npc.character.role;
  $("npc-line").textContent=npc.character.lines[line];
  lastBubblePosition="";dialogue.hidden=false;
  updateTalk();
}
function talkNearby(){
  const npc=talking?art.npcNear(x,y,talking.job,talking.village):art.npcNear(x,y);
  talkTo(npc);
}
function nearbySign(){
  const h=harbor();
  return village.signs.find(([dx,dy])=>Math.hypot(x-h.x-612.5-dx*25+6,y-h.y-612.5-dy*25+6)<17);
}
function interact(){
  if(!me||fight||panel)return;
  if(atCaptain()){
    if(inventory?.blank){keys.clear();move();act("travel");closeTalk();}
    else note("Captain Orin · Catch a fish, harvest it at the blue shop and claim your first blank. Then I can take you across.");
  }else if(atShop())showPanel("shop");
  else if(mask(Math.floor(x/25),Math.floor(y/25))===3)$("boat").click();
  else if(layer===0&&nearbySign()&&!talking)note(nearbySign()[2]);
  else talkNearby();
}
talkButton.onclick=interact;
dialogue.onclick=interact;
$("sea").addEventListener("click",e=>{
  if(!me||fight||layer===2||panel)return;
  const b=$("sea").getBoundingClientRect();
  if(!b.width||!b.height)return;
  const npc=art.npcNear(x,y,-1,-1,(e.clientX-b.left)*ctx.canvas.width/b.width,(e.clientY-b.top)*ctx.canvas.height/b.height);
  if(npc?.job===3&&atCaptain()||npc?.job===0&&atShop())interact();else if(npc)talkTo(npc);else if(talking)closeTalk();
});
function updateTalk(){
  const near=me&&!fight&&layer!==2?art.npcNear(x,y):null;
  const edge=mask(Math.floor(x/25),Math.floor(y/25))===3;
  const sign=layer===0&&nearbySign();
  const action=atCaptain()?"Ferry · E":atShop()?"Shop · E":edge?(layer?"Go ashore · E":"Board · E"):sign?"Read sign · E":near?"Talk · E":"Interact · E";
  talkButton.disabled=!me||(!near&&!sign&&!atCaptain()&&!atShop()&&!edge);
  if(talkButton.textContent!==action)talkButton.textContent=action;
  if(panel==="shop"&&!atShop())showPanel(null);
  if(panel==="head-chat"&&!art.npcNear(x,y,4))showPanel(null);
  if(!talking)return;
  const npc=near?art.npcNear(x,y,talking.job,talking.village):null;
  if(!npc){closeTalk();return;}
  const below=npc.py<105,top=below?npc.py+7:npc.py-34;
  const stamp=npc.px+":"+top+":"+below;
  if(lastBubblePosition!==stamp){
    dialogue.style.setProperty("--npc-x",npc.px/ctx.canvas.width*100+"%");
    dialogue.style.setProperty("--npc-y",top/ctx.canvas.height*100+"%");
    dialogue.classList.toggle("below",below);lastBubblePosition=stamp;
  }
}
const selfMotion = {dir:0,distance:0,moving:false};
const peerMotion = new WeakMap();
function motionAt(state,px,py,now) {
  const dx=px-(state.x??px),dy=py-(state.y??py),d=Math.hypot(dx,dy);
  if(d>.01 && d<100){
    state.dir=Math.abs(dx)>Math.abs(dy)?(dx<0?1:2):dy<0?3:0;
    state.distance=(state.distance+d*1.28)%26;
    state.at=now;
  } else if(d>=100){state.distance=0;state.at=-Infinity;}
  state.x=px;state.y=py;state.moving=now-(state.at??-Infinity)<170;
  return state;
}
function scene(now) {
  const W = ctx.canvas.width, H = ctx.canvas.height, scale = 1.28,
    ox = Math.round(W / 2 - x * scale),
    oy = Math.round(H / 2 - y * scale);
  art.world(now, x, y, layer);
  const villagers=art.town(now,x,y,layer,true);
  const actors=villagers.map(npc=>({y:npc.py,id:-10+npc.job,npc}));
  const playerSprites=[];
  // Existing interpolation and authoritative coordinates are untouched.
  for (const [id, p] of peers) {
    if (p.x == null) continue;
    const t = Math.max(0,Math.min(1,(now - p.at) / 100));
    const px=p.oldX+(p.x-p.oldX)*t,py=p.oldY+(p.y-p.oldY)*t;
    let state=peerMotion.get(p);
    if(!state){state={dir:0,distance:0,moving:false};peerMotion.set(p,state);}
    const entry={x:Math.round(ox+px*scale),y:Math.round(oy+py*scale),id,flags:p.flags,
      name:p.name,motion:motionAt(state,px,py,now),self:false};
    actors.push(entry);playerSprites.push(entry);
  }
  let pose=null;
  if(fight){
    if(!visualFight||visualFight.owner!==fight.owner||visualFight.weight!==fight.weight){
      const ownCast=fight.owner===me&&now-visualCastAt<2000;
      visualFight={owner:fight.owner,weight:fight.weight,at:ownCast?visualCastAt:now-CAST_MS,remaining:fight.remaining,pulseAt:-Infinity};
      visualCastAt=-Infinity;closeTalk();
    }
    if(fight.remaining<visualFight.remaining)visualFight.pulseAt=now;
    visualFight.remaining=fight.remaining;
    pose=art.fishingPose(now,fight.weight,now-visualFight.at,layer,visualFight.pulseAt);
    art.catchFish(now,W/2,H/2,fight.weight,pose);
  }else{
    visualFight=null;
    // The input feedback is cosmetic and expires even if the server rejects it.
    if(me&&now-visualCastAt<CAST_MS)pose=art.castPose(now,now-visualCastAt,layer);
  }
  const self={x:Math.round(ox+x*scale),y:Math.round(oy+y*scale),id:me,flags:layer|((fight?.members.find(r=>r[0]===me)?.[1]||0)<<2),
    self:true,name:me?"You":"",motion:motionAt(selfMotion,x,y,now),pose};
  actors.push(self);playerSprites.push(self);
  actors.sort((a,b)=>a.y-b.y||a.id-b.id);
  for(const entry of actors){
    if(entry.npc)art.drawTownActor(entry.npc);
    else art.actor(entry.x,entry.y,entry.flags,entry.self,entry.name,now,0,0,entry.motion,entry.pose);
  }
  for(const npc of villagers){
    // Composite the covered part once, even when several players overlap it.
    let intersects=false;
    ctx.save();ctx.beginPath();
    for(const p of playerSprites){
      const half=(p.flags&3)===1?17:10,head=p.y-23;
      if(p.y<npc.py||head>=npc.py+2||Math.abs(p.x-npc.px)>=half+12)continue;
      ctx.rect(p.x-half,head,half*2,26);intersects=true;
    }
    if(intersects){ctx.clip();ctx.globalAlpha=.72;art.drawTownActor(npc);}
    ctx.restore();
    if(Math.hypot(x-npc.wx,y-npc.wy)<95){
      const state=inventory?.quest;
      art.townLabel(npc,npc.job===4?(state==="ready"?"?":state==="available"?"!":""):"");
    }
  }
  if(visualLanding){
    art.landed(now,W/2,H/2,visualLanding.weight,now-visualLanding.at);
    if(now-visualLanding.at>780)visualLanding=null;
  }
  updateTalk();
  const h=harbor(),cell=mask(Math.floor(x/25),Math.floor(y/25));
  const seekHead=inventory?.quest==="ready"||inventory?.quest==="available";
  const target=seekHead?{x:h.x+537.5,y:h.y+687.5,label:"Old Tern"}:
    inventory?.quest==="active"?{x:h.x+812.5,y:h.y+612.5,label:"First catch"}:inventory?.blank
    ? layer===0?{x:h.x+887.5,y:h.y+612.5,label:"Captain Orin"}:
      layer===2?{x:hx,y:hy,label:"Shoal"}:{x:5000,y:5000,label:"Central lake"}
    : inventory?.finish||inventory?.count||inventory?.material
      ? {x:h.x+812.5,y:h.y+608,label:"Pier shop"}:{x:h.x+812.5,y:h.y+612.5,label:"Fishing pier"};
  $("objective").textContent=target.label;
  const angle=Math.atan2(target.y-y,target.x-x)*180/Math.PI+90;
  $("arrow").style.transform="rotate("+angle+"deg)";
  if(now-mapAt>=100){
    if(me)chart.discover(x,y,mask);
    chart.render(x,y,peers,target,panel==="chart");mapAt=now;
  }
  $("place").textContent=layer===2?"The deep lake":atShop()?"Blue-awning shop":atCaptain()?"Ferry landing":
    cell===3?"Skiff mooring":layer?"Open water":(x%1250>=775&&x%1250<900&&y%1250>=600&&y%1250<625)?"Fishing pier":"Harbor island";
  $("boat").hidden=cell!==3;
  $("boat").textContent=layer===1?"Go ashore · B":"Board · B";
  $("deep").hidden=!(cell&4);
  $("deep").textContent=layer===2?"Surface · V":"Dive · V";
  if (fight) {
    const t = elapsed(),
      s = sequence(fight.seed);
    $("cue").textContent = sent
      ? quality(fight.kind, fight.seed, log, t)
        ? "Check landed · waiting for the crew"
        : "Missed · waiting for the crew"
      : t < 0
        ? "Get ready…"
        : fight.kind === 0
          ? "Strike when the needle enters the green band."
          : fight.kind === 1
            ? "Trace the trail: " + s.map((n) => n + 1).join(" → ")
            : t < 20
              ? "Memorize: " + s.map((n) => n + 1).join(" · ")
              : "Repeat the pattern from memory.";
    $("gauge").querySelector("b").style.left =
      (needle(fight.seed, Math.max(0, t)) / 64) * 100 + "%";
    [...$("pads").children].forEach((b, i) =>
      b.classList.toggle(
        "lit",
        !sent && fight.kind === 1 && s[log.length] === i,
      ),
    );
  }
  requestAnimationFrame(scene);
}
requestAnimationFrame(scene);
