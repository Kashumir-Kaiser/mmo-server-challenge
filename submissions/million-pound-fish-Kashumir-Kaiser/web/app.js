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
$("cast").onclick = () => act(fight ? "leave" : "cast");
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
    if (k === " " && event === "keydown" && !e.repeat) {
      e.preventDefault();
      if (fight?.kind === 0) input(0);
      else if (!fight) act("cast");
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
const rect = (x, y, w, h, color) => {
  ctx.fillStyle = color;
  ctx.fillRect(Math.round(x), Math.round(y), w, h);
};
const pixelArt = (art, palette, x, y) => {
  for (let row = 0; row < art.length; row++) {
    for (let col = 0; col < art[row].length; col++) {
      const c = palette[art[row][col]];
      if (c) rect(x + col, y + row, 1, 1, c);
    }
  }
};
const angler = [
  "....2222....",
  "...222222...",
  "..22222222..",
  "....1113....",
  "....1111....",
  "...55554....",
  "..5555551...",
  "..1555551...",
  "...33333....",
  "...33.33....",
  "...44.44....",
];
const pine = [
  ".....a.....",
  "....aba....",
  "...abbba...",
  "....aba....",
  "..abbcbba..",
  "...abbba...",
  ".abbcbbbba.",
  "..abbbbba..",
  "aaaaabbbbaa",
  ".....d.....",
  ".....d.....",
];
const boat = [
  "2222222222222222",
  ".23333333333332.",
  "..211121112112..",
  "...2222222222...",
];
function drawAngler(px, py, flags, self, name) {
  const vessel = flags & 3,
    role = flags >> 2;
  if (vessel)
    pixelArt(
      boat,
      { 1: "#b47a4b", 2: "#523e39", 3: "#e1b575" },
      px - 8,
      py - 1,
    );
  pixelArt(
    angler,
    {
      1: "#edb58a",
      2: self ? "#ffcb70" : "#ce8564",
      3: "#405052",
      4: "#283c40",
      5: role === 3 ? "#be5e51" : self ? "#d58548" : "#82b6a6",
    },
    px - 6,
    py - 11,
  );
  if (role) {
    ctx.strokeStyle = role === 3 ? "#ee8b75" : "#dbd7ac";
    ctx.beginPath();
    ctx.moveTo(px + 4, py - 4);
    ctx.lineTo(px + 9, py - 17);
    ctx.lineTo(px + 21, py + 7);
    ctx.stroke();
    rect(px + 19, py + 7, 4, 2, "#ee9862");
  }
  if (name) {
    ctx.font = "8px monospace";
    ctx.textAlign = "center";
    ctx.fillStyle = "#102d31";
    ctx.fillText(name, px + 1, py - 15);
    ctx.fillStyle = "#fbebc7";
    ctx.fillText(name, px, py - 16);
  }
}
const catchSprite = [
  "...................dd......",
  ".....dd............ddd.....",
  "..d..dd.......dddddccdd....",
  "..dd.dd.....ddcccccbbccd...",
  "...ddd....ddcccbbaabbbccd..",
  "....ddddddcccbbbaaabbbbecd.",
  "....dccccccccbbbbbbbbbbccd.",
  "...dd..dddcccccbbbbbbbbccd.",
  "..dd......ddccccccbbbccdd..",
  "..d.........dddccccccdd....",
  "...............ddccddd.....",
  ".................ddd.......",
];
const workshop = [
  ".......ss.........",
  ".......ss.........",
  "....rrrrrrrrrr....",
  "...raaaaaaaaaar...",
  "..raaaaraaaaaaar..",
  ".rrrrrrrrrrrrrrrr.",
  "...wwllwwwwllww...",
  "...wwllwddwllww...",
  "...wwwwwddwwwww...",
  "...wwwwwddwwwww...",
  "..ffffffffffffff..",
];
function drawCatch(now, anchorX, anchorY) {
  const boss = fight.weight === 1000000;
  const magnify = boss ? 4 : 1.5;
  const px = anchorX + 54 + Math.round(Math.sin(now * 0.002) * 10);
  const py = anchorY + 13 + Math.round(Math.cos(now * 0.003) * 8);
  ctx.save();
  ctx.translate(px, py);
  ctx.scale(magnify, magnify);
  pixelArt(
    catchSprite,
    boss
      ? { a: "#95aa9a", b: "#698f8d", c: "#46747d", d: "#305865", e: "#e3b05d" }
      : {
          a: "#d9c27c",
          b: "#8fae8f",
          c: "#6a9490",
          d: "#35656e",
          e: "#1f3c43",
        },
    -14,
    -7,
  );
  ctx.restore();
  ctx.strokeStyle = "#d5d5ab";
  ctx.beginPath();
  ctx.moveTo(anchorX + 9, anchorY - 17);
  ctx.lineTo(px + 10 * magnify, py);
  ctx.stroke();
  rect(px + 10 * magnify - 1, py - 2, 3, 4, "#e6a879");
}
function scene(now) {
  const W = 384,
    H = 256,
    scale = 1.28,
    T = 32,
    ox = W / 2 - x * scale,
    oy = H / 2 - y * scale;
  ctx.clearRect(0, 0, W, H);
  ctx.imageSmoothingEnabled = false;
  const coast = "#e5c386",
    water = "#387c81",
    deep = "#2c626d";
  const tx = Math.floor(-ox / T),
    ty = Math.floor(-oy / T);
  for (let cy = ty - 1; cy <= ty + 9; cy++)
    for (let cx = tx - 1; cx <= tx + 13; cx++) {
      const sx = Math.round(cx * T + ox),
        sy = Math.round(cy * T + oy),
        m = mask(cx, cy),
        hash = Math.abs(Math.imul(cx + 1, 1973) ^ Math.imul(cy + 7, 9277));
      if (!m || cx < 0 || cy < 0 || cx > 399 || cy > 399) {
        rect(sx, sy, T, T, "#203c46");
        continue;
      }
      if (m === 1) {
        rect(sx, sy, T, T, "#9aaa70");
        for (let j = 0; j < 3; j++)
          rect(
            sx + ((hash >> (j * 3)) & 23),
            sy + ((hash >> (j * 4)) & 27),
            3,
            1,
            "#adbd7d",
          );
        for (const [dx, dy] of [
          [-1, 0],
          [1, 0],
          [0, 1],
          [0, -1],
        ])
          if (mask(cx + dx, cy + dy) !== 1) {
            rect(
              sx + (dx === 1 ? 27 : 0),
              sy + (dy === 1 ? 27 : 0),
              dx ? 5 : 32,
              dy ? 5 : 32,
              coast,
            );
          }
        if (hash % 4 === 1)
          pixelArt(
            pine,
            { a: "#3c6250", b: "#52795e", c: "#80a070", d: "#806a4a" },
            sx + 9,
            sy + 7,
          );
        if (cx % 50 === 26 && cy % 50 === 23) {
          ctx.save();
          ctx.translate(sx, sy - 1);
          ctx.scale(2, 2);
          pixelArt(
            workshop,
            {
              s: "#605d50",
              r: "#764d41",
              a: "#bc7556",
              w: "#dab78a",
              l: "#85aaa0",
              d: "#675d4a",
              f: "#8c7758",
            },
            0,
            0,
          );
          ctx.restore();
        }
      } else {
        rect(sx, sy, T, T, m === 6 ? deep : water);
        for (let j = 0; j < 3; j++) {
          const px = sx + ((hash >> (3 * j)) & 23),
            py = sy + ((hash >> (4 * j + 1)) & 23);
          const off = Math.round(Math.sin(now * 0.001 + j + hash) * 2);
          rect(px + off, py, 5, 1, j === 1 ? "#55928d" : "#47898a");
          rect(px + off + 5, py - 1, 2, 1, "#64a19a");
        }
        if (m !== 3 && hash % 19 === 0) {
          const drift = Math.round(Math.sin(now * 0.0008 + hash) * 4);
          rect(sx + 8 + drift, sy + 13, 7, 2, "#316f77");
          rect(sx + 5 + drift, sy + 12, 3, 4, "#316f77");
          rect(sx + 18 + drift, sy + 19, 5, 2, "#35717b");
          rect(sx + 16 + drift, sy + 18, 2, 3, "#35717b");
        }
        if (m === 3) {
          rect(sx, sy + 4, T, 25, "#344f4e");
          rect(sx, sy + 3, T, 22, "#9d7355");
          for (let j = 0; j < 4; j++) {
            rect(sx + 8 * j, sy + 3, 7, 21, j % 2 ? "#c39165" : "#d5a477");
            rect(sx + 8 * j + 1, sy + 5, 1, 1, "#694f40");
            rect(sx + 8 * j + 2, sy + 17, 3, 1, "#b48260");
          }
          if ((cx % 50) % 3 === 0) {
            rect(sx + 1, sy, 4, 6, "#725945");
            rect(sx + 1, sy + 22, 4, 7, "#725945");
          }
          if (cx % 50 === 31) {
            rect(sx + 9, sy - 6, 3, 16, "#695842");
            rect(sx + 3, sy - 9, 15, 8, "#f0ca86");
            rect(sx + 7, sy - 6, 6, 2, "#506f66");
          }
        }
      }
    }
  for (const [id, p] of peers) {
    if (p.x == null) continue;
    const t = Math.min(1, (now - p.at) / 100);
    drawAngler(
      ox + (p.oldX + (p.x - p.oldX) * t) * scale,
      oy + (p.oldY + (p.y - p.oldY) * t) * scale,
      p.flags,
      false,
      p.flags >> 2 ? p.name : "",
    );
  }
  drawAngler(
    W / 2,
    H / 2,
    layer | ((fight?.members.find((r) => r[0] === me)?.[1] || 0) << 2),
    true,
    me ? "You" : "",
  );
  if (fight) drawCatch(now, W / 2, H / 2);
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
