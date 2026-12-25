"""The main movement: Connect, Home, Files, and back. Run: python3 motion.py <file with QR squares>
Writes motion.html, where render(seconds) draws one moment. Every movement is a spring."""
from states import *

t = LIGHTS
both_icons = lambda i, a, b, size: f'<i class="x">{icon(i, size, a)}</i><i class="x y">{icon(i, size, b)}</i>'
features = ''.join(f'<div class="f" id="f{n}"><b></b>{both_icons(i, VIOLET, "#E4DCFF" if n else "#fff", 27)}<span>{name}</span></div>' for n, (i, name) in enumerate(TABS))
dark = laptop(300, False).replace('#4B4468', INK)
body = f'''<style>.g{{position:absolute;left:0;top:0;will-change:transform,opacity}}.f{{position:absolute;left:0;top:0;width:0;height:0}}.f b{{position:absolute;border-radius:32px}}
.x{{position:absolute;left:-14px;top:-14px;width:27px;height:27px}}.f span{{position:absolute;width:90px;left:-45px;text-align:center;font-size:13px;line-height:18px}}#name{{transform-origin:0 50%;white-space:nowrap;font-size:32px;letter-spacing:-.02em;line-height:40px}}
.t{{position:absolute;left:0;right:0;text-align:center}}</style>{back(PALE)}<svg class="a" style="inset:0" width="412" height="915"><g id="rings" fill="none" stroke="{VIOLET}" stroke-width="2"></g><circle id="disc" cx="206" cy="322" fill="{VIOLET}" fill-opacity=".12"/></svg>
<div id="fade" class="a" style="left:0;right:0;top:500px;bottom:0;background:linear-gradient({PALE}00,{PALE} 34px)"></div><div id="files" class="a" style="inset:0"><div id="white" class="a" style="inset:0;background:#fff"></div><div id="slope" class="a" style="inset:0">{slope(470, 400, VIOLET, PALE)}</div><div id="slot" class="a" style="inset:0">{slot(t, 158, .22)}{words(t, 252, 'Listening', 'Files from your Mac land here', 28)}</div>
<div id="fan" class="a" style="inset:0"><div class="g" id="p0">{paper('music-notes', 92, 0, 0, 0, PALE, VIOLET)}</div><div class="g" id="p1">{paper('film-strip', 92, 0, 0, 0, PALE, VIOLET)}</div><div class="g" id="p3">{paper('image', 92, 0, 0, 0, WHITE, VIOLET)}</div><div class="g" id="p2">{paper('image', 92, 0, 0, 0, WHITE, VIOLET)}</div><div id="flick" class="t" style="top:664px;color:#fff"><h1>Flick one up</h1><p class="sub" style="margin-top:4px">or tap to pick from your phone</p></div><div id="sent" class="t" style="top:664px;color:#fff"><h1>On its way</h1><p class="sub" style="margin-top:4px">Beach.jpg, 3.8 MB</p></div></div></div>
<div id="pill" class="a" style="left:16px;top:52px;width:150px;height:44px;border-radius:22px;background:#F3F0FC"></div>
<div class="g" id="lap" style="transform-origin:0 0"><div id="l0" class="g">{computer(t, 300, 'outline')}</div><div id="l1" class="g">{dark}</div><div id="l2" class="g">{computer(t, 300)}</div></div>
<div class="g" id="name">Manish’s Mac</div><div id="look" class="t" style="top:530px"><h1 style="font-size:30px">Looking for your computer</h1><p class="sub" style="margin-top:6px">Open SyncBridge on it</p></div>
<div id="near" class="t sub" style="top:580px">Right here, on this Wi-Fi</div><div id="on" class="t sub" style="top:566px">Connected</div>
<div id="go" class="t" style="top:620px">{button('Connect', INK, '#fff', 'height:54px;padding:0 38px;border-radius:27px;font-size:17px')}</div><div id="logo" class="a" style="inset:0">{LOGO(INK)}</div><div id="qr" class="a" style="inset:0">{SCAN}</div>{features}
<div id="finger" class="g" style="width:52px;height:52px;border-radius:26px;background:#1D183333;border:2px solid #ffffffb0"></div>{status('#0B0D10')}
<script>
const $ = id => document.getElementById(id), mix = (a, b, k) => a + (b - a) * k, cut = k => Math.max(0, Math.min(1, k));
// How far a spring has come, `s` seconds after it was let go. Bouncy ones overshoot a little.
const spring = (s, speed, calm = 1) => {{ if (s <= 0) return 0; if (calm >= 1) return 1 - (1 + speed * s) * Math.exp(-speed * s);
  const w = speed * Math.sqrt(1 - calm * calm); return 1 - Math.exp(-calm * speed * s) * (Math.cos(w * s) + calm * speed / w * Math.sin(w * s)); }};
const show = (id, o) => $(id).style.opacity = cut(o), move = (id, x, y, s = 1, r = 0) => $(id).style.transform = `translate(${{x}}px,${{y}}px) rotate(${{r}}deg) scale(${{s}})`;
const FOUND = 1.7, TAP = 3.1, OPEN = 5, GRAB = 6.5, LET = 6.95, BACK = 8.6;
window.END = 10;
window.render = s => {{
  const found = spring(s - FOUND, 9), lit = spring(s - TAP - .25, 8), join = spring(s - TAP, 6.5), pop = spring(s - TAP - .3, 9, .62);
  const file = spring(s - OPEN, 13, .88) - spring(s - BACK, 13, .88), calm = cut(spring(s - OPEN, 13) - spring(s - BACK, 13));
  let rings = ''; for (let i = 0; i < 4; i++) {{ const k = (s / 3.4 + i / 4) % 1, r = mix(130 + k * 230, 96, join), o = Math.min(1, k * 6) * (1 - k) * .75 * (1 - join) * (r > 0); rings += `<circle cx="206" cy="332" r="${{r}}" opacity="${{o}}"/>`; }}
  $('rings').innerHTML = rings; $('disc').setAttribute('r', Math.max(0, 165 * pop)); show('disc', join * (1 - calm));
  // The laptop. On Connect it's a little smaller, in the pill it's tiny. It's the same drawing all along.
  const size = mix(mix(.9, 1, join) * (1 + .03 * Math.sin(Math.PI * cut((s - TAP) / .5)) * -1), .094, file), cx = mix(206, 42, file), cy = mix(mix(333, 325, join), 74, file);
  move('lap', cx - 150 * size, cy - 93 * size, size); show('l0', 1 - found * 1.4); show('l1', found * 1.4 * (lit < .98)); show('l2', lit);
  $('l2').style.filter = calm > .5 ? 'saturate(1)' : ''; const n = mix(1, .47, file), w = $('name').offsetWidth;
  move('name', mix(206 - w / 2, 62, file), mix(mix(536, 510, join), 54, file), n); show('name', found);
  show('look', 1 - found * 2); show('near', found * (1 - join * 2)); show('go', found * (1 - join * 2.5)); $('go').style.transform = `translateY(${{mix(16, 0, found)}}px) scale(${{1 - .05 * cut((s - TAP + .12) / .12)}})`;
  show('on', (join - .5) * 2 * (1 - calm * 3)); $('on').style.transform = `translateY(${{-12}}px)`; show('logo', 1 - join * 1.6); show('pill', calm);
  // The round scan button gives way to the features, which later flatten into tabs.
  show('qr', 1 - join * 2); $('qr').style.transform = `translateY(${{join * 40}}px)`;
  for (let i = 0; i < 5; i++) {{
    const rise = spring(s - TAP - .35 - Math.abs(i - 2) * .05, 10, .75), f = $('f' + i), [b, a, c, l] = f.children;
    f.style.transform = `translate(${{mix(mix(206, 54 + 76 * i, rise), 49.2 + 78.4 * i, file)}}px,${{mix(mix(840, 793, rise), 846, file)}}px)`; f.style.opacity = cut(rise * 1.3);
    const bw = mix(64, 60, file), bh = mix(64, 32, file); b.style.cssText = `width:${{bw}}px;height:${{bh}}px;left:${{-bw / 2}}px;top:${{-bh / 2}}px;background:rgba(255,255,255,${{mix(1, i ? 0 : .18, calm)}})`;
    const z = mix(1, .82, file); a.style.transform = c.style.transform = `scale(${{z}})`; a.style.opacity = 1 - calm; c.style.opacity = calm;
    l.style.top = mix(41, 20, file) + 'px'; l.style.color = `rgb(${{[11, 13, 16].map((v, k) => mix(v, [228, 220, 255][k], calm)).join()}})`;
  }}
  // Files: violet rises from below, the slot drops from above.
  show('files', calm > .001 ? 1 : 0); show('white', calm * 1.5); $('slope').style.transform = `translateY(${{mix(540, 0, file)}}px)`; $('slot').style.transform = `translateY(${{mix(-60, 0, file)}}px)`; show('slot', calm * 2 - 1);
  $('fan').style.transform = `translateY(${{mix(640, 0, spring(s - OPEN - .05, 11, .78) - spring(s - BACK, 13))}}px)`;
  const open = spring(s - OPEN - .15, 10, .6), held = cut((s - GRAB) / (LET - GRAB)), pull = held * held * 120, fly = Math.max(0, s - LET), gone = fly > 0;
  move('p0', 206 - 62 * open, 562 + 12 * open, 1, -15 * open); move('p1', 206 + 62 * open, 562 + 12 * open, 1, 15 * open);
  // It leaves at the speed of the thumb, and shrinks as it reaches the computer.
  const away = cut(fly / .42), y = 562 - pull - (gone ? 533 * fly * (1 + fly * .9) : 0) * .95, near = cut((away - .35) / .65);
  move('p2', mix(206, 42, near * near), Math.max(74, mix(y, 74, near)), mix(1 + held * .06, .1, near)); show('p2', away < 1 ? 1 : 0);
  const next = spring(s - LET - .25, 10, .65); move('p3', 206, 562, next); show('p3', next > 0 ? 1 : 0);
  const send = spring(s - LET - .1, 12); show('flick', 1 - send * 2); show('sent', send * 2 - 1);
  const hit = s - LET - .42; $('pill').style.transform = `scale(${{1 + (hit > 0 ? .14 * Math.exp(-9 * hit) * Math.cos(14 * hit) : 0)}})`; $('pill').style.background = hit > 0 ? `rgb(${{[243, 240, 252].map((v, k) => mix(v, [185, 164, 255][k], Math.exp(-4 * hit))).join()}})` : '#F3F0FC';
  document.querySelector('.home').style.background = calm > .5 ? '#fff' : '#0B0D10';
  // Where the thumb is.
  const taps = [[TAP, 206, 647], [OPEN, 54, 793], [BACK, 70, 74]]; let fx = 206, fy = 0, fo = 0, fs = 1;
  for (const [at, x, yy] of taps) {{ const d = s - at; if (d > -.35 && d < .3) {{ fx = x; fy = yy; fo = d < 0 ? cut((d + .35) / .2) : 1 - d / .3; fs = d < 0 ? mix(1.25, .9, cut((d + .2) / .2)) : .9 + d; }} }}
  if (s > GRAB - .3 && s < LET + .25) {{ fx = 206; fy = 580 - pull - fly * 380; fo = s < GRAB ? (s - GRAB + .3) / .3 : 1 - fly / .25; }}
  move('finger', fx - 28, fy - 28, fs); show('finger', fo);
}};
render(0);
</script>'''
page('motion', body)
