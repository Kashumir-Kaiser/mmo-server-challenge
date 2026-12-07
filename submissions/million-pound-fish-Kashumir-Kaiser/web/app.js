import { createWorldArt, CAST_MS } from "./art.js";
import { sequence, needle, quality } from "./check.js";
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
const terrain = (await (await fetch("terrain.txt")).text())
  .trim()
  .split(/\r?\n/)
  .slice(2);
const mask = (cx, cy) =>
  parseInt(
    terrain[Math.max(0, Math.min(399, cy))]?.[Math.max(0, Math.min(399, cx))] ||
      "2",
    16,
  );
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
  if (m.type === "token") localStorage.setItem("mpf-token", m.token);
  if (m.type === "inventory") {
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
    $("mat").textContent = m.material;
    $("catchCount").textContent = m.count;
    $("latest").textContent = m.fish
      ? "Latest catch · " +
        m.fish[0].toLocaleString() +
        " lb · " +
        m.fish[1] +
        " coins"
      : "Your creel is empty.";
    $("gear").textContent =
      "Blank " + (m.blank + 1) + " · Line " + (m.line + 1);
    $("claim").hidden = !m.finish;
    $("goal").textContent = m.finish
      ? "Commission underway. Claim it after five seconds."
      : m.blank
        ? "Deep lake unlocked. Sail to the center (5000, 5000) and dive."
        : "Harvest a catch and improve your blank to unlock the deep lake.";
  }
  if (m.type === "notice") note(m.text);
  if (m.type === "invite") {
    invite = m.owner;
    const b = document.createElement("button");
    b.textContent = "Accept helper invitation";
    b.onclick = () => act("join", { target: invite });
    $("invite").replaceChildren(b);
  }
  if (m.type === "fight") {
    const fresh = fight?.round !== m.round;
    if (fresh) {
      log = [];
      sent = false;
    }
    fight = m;
    $("check").hidden = false;
    $("standings").hidden = false;
    $("invite").replaceChildren();
    $("activity").textContent =
      (m.weight === 1000000
        ? ["Sounding", "Crosscurrent", "Final ascent"][m.kind] + " · "
        : "") +
      m.weight.toLocaleString() +
      " lb on the line";
    $("cast").textContent = "Reel in";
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
$("boat").onclick = () => core(4, 5, (v) => v.setUint8(4, layer === 1 ? 0 : 1));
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
    if (["w", "a", "s", "d"].includes(k)) {
      e.preventDefault();
      if (event === "keydown") keys.add(k);
      else keys.delete(k);
      move();
    }
    if(event==="keydown"&&!e.repeat&&k==="e"){e.preventDefault();talkNearby();}
    if(event==="keydown"&&k==="escape")closeTalk();
    if (k === " " && event === "keydown" && !e.repeat) {
      e.preventDefault();
      if (fight?.kind === 0) input(0);
      else if (!fight) startCast();
    }
  });
window.onblur = () => {
  keys.clear();
  move();
};
for (const b of $("dpad").children) {
  b.onpointerdown = (e) => {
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
    .filter(([, p]) => Math.hypot(p.x - x, p.y - y) <= 40)
    .sort((a, b) => a[0] - b[0]);
  const signature =
    JSON.stringify(nearby.map(([id, p]) => [id, p.flags, p.name])) +
    fight?.owner;
  if (neighborhood === signature) return;
  neighborhood = signature;
  $("neighbors").replaceChildren();
  for (const [id, p] of nearby) {
    const row = document.createElement("div");
    row.textContent = p.name;
    if (
      (!fight && p.flags >> 2 === 1) ||
      (fight?.owner === me && p.flags >> 2 === 0)
    ) {
      const b = document.createElement("button");
      b.textContent = fight ? "Invite helper" : "Join line";
      b.onclick = () => act(fight ? "invite" : "join", { target: id });
      row.append(b);
    }
    $("neighbors").append(row);
  }
  if (!nearby.length)
    $("neighbors").textContent = "No other anglers within 40 units.";
}, 250);
const art = createWorldArt(ctx, mask);
let visualLanding = null, visualFight = null, visualCastAt = -Infinity;
const dialogue=$("npc-dialogue"), talkButton=$("talk");
let talking=null,lastBubblePosition="";
function closeTalk(){
  talking=null;lastBubblePosition="";dialogue.hidden=true;
}
function talkTo(npc){
  if(!me||fight||layer===2||!npc){closeTalk();return;}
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
talkButton.onclick=talkNearby;
dialogue.onclick=talkNearby;
$("sea").addEventListener("click",e=>{
  if(!me||fight||layer===2)return;
  const b=$("sea").getBoundingClientRect();
  if(!b.width||!b.height)return;
  const npc=art.npcNear(x,y,-1,-1,(e.clientX-b.left)*384/b.width,(e.clientY-b.top)*256/b.height);
  if(npc)talkTo(npc);else if(talking)closeTalk();
});
function updateTalk(){
  const near=me&&!fight&&layer!==2?art.npcNear(x,y):null;
  if(talkButton.disabled!==!near)talkButton.disabled=!near;
  if(!talking)return;
  const npc=near?art.npcNear(x,y,talking.job,talking.village):null;
  if(!npc){closeTalk();return;}
  const below=npc.py<105,top=below?npc.py+7:npc.py-34;
  const stamp=npc.px+":"+top+":"+below;
  if(lastBubblePosition!==stamp){
    dialogue.style.setProperty("--npc-x",npc.px/384*100+"%");
    dialogue.style.setProperty("--npc-y",top/256*100+"%");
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
  const W = 384, H = 256, scale = 1.28,
    ox = Math.round(W / 2 - x * scale),
    oy = Math.round(H / 2 - y * scale);
  art.world(now, x, y, layer);
  art.town(now,x,y,layer);
  // Existing interpolation and authoritative coordinates are untouched.
  for (const [, p] of peers) {
    if (p.x == null) continue;
    const t = Math.max(0,Math.min(1,(now - p.at) / 100));
    const px=p.oldX+(p.x-p.oldX)*t,py=p.oldY+(p.y-p.oldY)*t;
    let state=peerMotion.get(p);
    if(!state){state={dir:0,distance:0,moving:false};peerMotion.set(p,state);}
    art.actor(ox+px*scale,oy+py*scale,p.flags,false,p.flags>>2?p.name:"",now,0,0,motionAt(state,px,py,now));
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
  art.actor(W/2,H/2,layer|((fight?.members.find((r)=>r[0]===me)?.[1]||0)<<2),
    true,me?"You":"",now,0,0,motionAt(selfMotion,x,y,now),pose);
  if(visualLanding){
    art.landed(now,W/2,H/2,visualLanding.weight,now-visualLanding.at);
    if(now-visualLanding.at>780)visualLanding=null;
  }
  updateTalk();
  const bearing = (tx, ty) => {
    const directions = ["E", "SE", "S", "SW", "W", "NW", "N", "NE"];
    return directions[
      (Math.round((Math.atan2(ty - y, tx - x) * 4) / Math.PI) + 8) % 8
    ];
  };
  $("bearing").textContent =
    Math.round(x) +
    " / " +
    Math.round(y) +
    " · Shoal " +
    bearing(hx, hy) +
    " " +
    Math.round(Math.hypot(x - hx, y - hy)) +
    " u";
  $("place").textContent =
    layer === 2
      ? "The deep lake"
      : mask(Math.floor(x / 25), Math.floor(y / 25)) === 3
        ? "Pier " + (Math.floor(y / 1250) * 8 + Math.floor(x / 1250) + 1)
        : layer
          ? "Open water"
          : "The islands";
  $("boat").textContent =
    layer === 1 ? "Go ashore" : layer === 2 ? "Surface" : "Board skiff";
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
