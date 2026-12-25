"""The teaser as one page, 540 by 960. render(seconds) draws any moment of it, so a recorder can
take it frame by frame. Run after stills.py: python3 reel.py"""
import os
here = os.path.dirname(os.path.abspath(__file__))
out = os.path.join(here, '../../output/reel')
INK, DUSK, VIOLET, LIGHT, PALE = '#1D1833', '#2A2350', '#6242D6', '#9B7BFF', '#DDD6F3'

MARK = '<path d="M78 26H44L30 40L50 60" fill="none" stroke="#F4F6F8" stroke-width="11" pathLength="1" class="draw"/><path d="M22 74H56L70 60L50 40" fill="none" stroke="#9B7BFF" stroke-width="11" pathLength="1" class="draw"/>'
SHEET = lambda art: f'<svg width="64" height="79" viewBox="0 0 78 96" style="display:block;filter:drop-shadow(0 8px 14px #0008)"><path d="M13 0H54L78 24V83A13 13 0 0 1 65 96H13A13 13 0 0 1 0 83V13A13 13 0 0 1 13 0Z" fill="#fff"/>{art}</svg>'
PHOTO = '<g fill="none" stroke="#6242D6" stroke-width="4" stroke-linejoin="round"><rect x="20" y="34" width="38" height="30" rx="4"/><path d="M20 58l11-11 9 9 6-6 12 12"/><circle cx="46" cy="44" r="2.500" fill="#6242D6"/></g>'
FILM = '<g fill="none" stroke="#6242D6" stroke-width="4" stroke-linejoin="round"><rect x="20" y="34" width="38" height="30" rx="4"/><path d="M39 34v30M20 49h38"/></g>'
screens = ''.join(f'<img id="p-{n}" src="{n}.png">' for n in ('scan', 'home', 'files', 'clipboard', 'alerts', 'trackpad', 'slides'))

page = f'''<!DOCTYPE html><html lang="en"><meta charset="utf-8"><title>SyncBridge</title><style>
*{{box-sizing:border-box;margin:0;padding:0}}body{{width:540px;height:960px;overflow:hidden;position:relative;background:{INK};color:#fff;font:20px/1.3 -apple-system,"SF Pro Display",system-ui;-webkit-font-smoothing:antialiased}}
.a{{position:absolute;will-change:transform,opacity}}.c{{position:absolute;left:0;right:0;text-align:center}}.big{{font-size:46px;font-weight:600;letter-spacing:-.03em;line-height:1.08}}.small{{font-size:21px;color:#D5CDF0}}
#desk{{left:30px;top:196px;width:480px;height:320px;border-radius:14px;overflow:hidden;box-shadow:0 30px 60px #0009}}#desk img{{position:absolute;inset:0;width:100%;height:100%}}
#phone{{left:152px;top:420px;width:236px;height:524px;border-radius:36px;background:#0B0D10;padding:7px;box-shadow:0 30px 60px #000a;transform-origin:50% 0}}#phone div{{position:relative;width:100%;height:100%;border-radius:30px;overflow:hidden;background:{PALE}}}#phone img{{position:absolute;inset:0;width:100%;height:100%}}
.draw{{stroke-dasharray:1;stroke-dashoffset:1}}.tag{{display:inline-block;margin:0 5px;padding:9px 18px;border-radius:22px;background:#ffffff1a;font-size:19px}}
</style><body>
<svg class="a" style="inset:0" width="540" height="960"><path id="band" d="M0 700L540 560V960H0Z" fill="{DUSK}"/></svg>
<div class="a" id="glow" style="left:70px;top:150px;width:400px;height:400px;border-radius:50%;background:radial-gradient({VIOLET}66,{VIOLET}00 70%)"></div>

<svg class="a" id="mark" style="left:215px;top:210px" width="110" height="110" viewBox="0 0 100 100">{MARK}</svg>
<div class="c big" id="h1" style="top:372px">Your phone.</div><div class="c big" id="h2" style="top:428px">Your computer.</div><div class="c big" id="h3" style="top:500px;color:{LIGHT}">Finally together.</div>

<div class="c big" id="cap" style="top:64px"></div><div class="c small" id="sub" style="top:124px"></div>
<div class="a" id="desk"><img id="d-code" src="desktop-code.png"><img id="d-files" src="desktop-files.png"></div>
<div class="a" id="phone"><div>{screens}</div></div>
<div class="a" id="ring" style="left:190px;top:602px;width:160px;height:160px;border-radius:50%;border:3px solid {LIGHT}"></div>
<div class="a" id="up" style="left:-32px;top:-40px">{SHEET(PHOTO)}</div><div class="a" id="down" style="left:-32px;top:-40px">{SHEET(FILM)}</div>
<div class="a" id="pop" style="left:-40px;top:-40px;width:80px;height:80px;border-radius:50%;border:3px solid #fff"></div>
<div class="c small" id="next" style="top:66px">Coming next</div><div class="c big" id="word" style="top:98px;font-size:58px"></div>

<svg class="a" id="endmark" style="left:200px;top:236px" width="140" height="140" viewBox="0 0 100 100"><path d="M78 26H44L30 40L50 60" fill="none" stroke="#F4F6F8" stroke-width="11"/><path d="M22 74H56L70 60L50 40" fill="none" stroke="#9B7BFF" stroke-width="11"/></svg>
<div class="c big" id="e1" style="top:404px;font-size:60px">SyncBridge</div><div class="c small" id="e2" style="top:486px;font-size:23px">Your phone and computer, as one.</div>
<div class="c" id="e3" style="top:566px"><span class="tag">Android</span><span class="tag">Mac</span><span class="tag">Linux</span></div>
<div class="c small" id="e4" style="top:632px;font-size:19px">No account. No cloud. Free and open source.</div>
<div class="c" id="e5" style="top:716px"><span style="display:inline-block;padding:15px 34px;border-radius:32px;background:{VIOLET};font-size:25px;font-weight:600">Coming soon</span></div>
<script>
const $ = id => document.getElementById(id), mix = (a, b, k) => a + (b - a) * k, cut = k => Math.max(0, Math.min(1, k));
// How far a spring has come, `s` seconds after it was let go. `calm` below 1 overshoots a little.
const spring = (s, speed, calm = 1) => {{ if (s <= 0) return 0; if (calm >= 1) return 1 - (1 + speed * s) * Math.exp(-speed * s);
  const w = speed * Math.sqrt(1 - calm * calm); return 1 - Math.exp(-calm * speed * s) * (Math.cos(w * s) + calm * speed / w * Math.sin(w * s)); }};
const show = (id, o) => $(id).style.opacity = cut(o), move = (id, x, y, z = 1, r = 0) => $(id).style.transform = `translate(${{x}}px,${{y}}px) rotate(${{r}}deg) scale(${{z}})`;
// Something that comes in at `a` and leaves at `b`: 0, then 1, then 0 again.
const during = (s, a, b, quick = 14) => spring(s - a, quick) - spring(s - b, quick);
// When each scene starts. They fall on the beat of the music, which is 0.65 seconds long.
const BEAT = .65, SCAN = 6 * BEAT, LINKED = 10 * BEAT, FILES = 14 * BEAT, UP = 16 * BEAT, THERE = 17 * BEAT, DOWN = 19.5 * BEAT, BACK = 20.5 * BEAT, NEXT = 23 * BEAT, END = 31 * BEAT;
// Each thing that comes next stays for two beats.
const EACH = 2 * BEAT;
window.END = 40 * BEAT;
const CAPTIONS = [[SCAN, LINKED, 'Scan once.', ''], [LINKED, FILES, 'Connected.', 'No account. No cloud.'], [FILES, THERE, 'Flick a file up.', ''], [THERE, BACK, 'It’s on your computer.', ''], [BACK, NEXT, 'And back again.', 'Nothing arrives without your yes.']];
const WORDS = ['Clipboard', 'Alerts', 'Trackpad', 'Slides'], SCREENS = ['clipboard', 'alerts', 'trackpad', 'slides'];
window.render = s => {{
  // 1. The hook.
  const gone = spring(s - SCAN + .35, 16);
  document.querySelectorAll('#mark .draw').forEach((p, i) => p.style.strokeDashoffset = 1 - cut((s - .05 - i * .18) / .5));
  show('mark', 1 - gone); move('mark', 0, -30 * gone);
  [['h1', BEAT], ['h2', 2 * BEAT], ['h3', 3.5 * BEAT]].forEach(([id, at]) => {{ const k = spring(s - at, 13, .7); show(id, k * 1.4 - gone * 1.4); move(id, 0, mix(26, 0, k) - 40 * gone, mix(.92, 1, k)); }});
  show('glow', .9 * (1 - spring(s - SCAN, 8)) + .8 * spring(s - END, 6)); move('glow', 0, 0, 1 + .04 * Math.sin(s * 2));
  $('band').setAttribute('d', `M0 ${{700 - 60 * spring(s - SCAN, 5) + 120 * spring(s - END, 5)}}L540 ${{560 - 160 * spring(s - SCAN, 5) + 60 * spring(s - END, 5)}}V960H0Z`);

  // 2 and 3. The computer above, the phone below.
  const here = spring(s - SCAN, 9, .82), leaves = spring(s - NEXT + .15, 11), over = spring(s - END + .1, 12);
  move('desk', 0, mix(-560, 0, here) - 620 * leaves, mix(.9, 1, here)); show('desk', here * 3);
  show('d-files', (s - LINKED - .1) / .3);
  const up = spring(s - SCAN - .2, 9, .8), big = spring(s - NEXT, 9, .82), beat = Math.exp(-9 * Math.max(0, s - LINKED)) * (s >= LINKED);
  // In the last scenes the phone stands alone, larger.
  move('phone', 0, mix(640, 0, up) - 196 * big + 900 * over, mix(1, 1.2, big) * (1 + .035 * beat)); show('phone', up * 3);
  show('p-scan', 1); show('p-home', (s - LINKED) / .25); show('p-files', (s - FILES) / .3);
  SCREENS.forEach((n, i) => {{ const k = spring(s - NEXT - i * EACH, 16); show('p-' + n, k * 2); $('p-' + n).style.transform = `translateX(${{mix(40, 0, k)}}px)`; }});
  // The camera finds the code.
  const found = cut((s - LINKED) / .6); show('ring', (s >= LINKED) * (1 - found) * .9); move('ring', 0, 0, mix(.5, 2.4, found));
  // Captions.
  let text = '', small = '', k = 0;
  for (const [a, b, t, u] of CAPTIONS) if (s >= a - .02 && s < b) {{ text = t; small = u; k = during(s, a, b - .16); }}
  $('cap').textContent = text; $('sub').textContent = small; show('cap', k * 1.3); show('sub', k * 1.3 - .3); move('cap', 0, mix(18, 0, cut(k))); move('sub', 0, mix(26, 0, cut(k)));
  // A photo flies up to the computer, and a film comes down to the phone.
  const fly = (id, at, from, to, lift) => {{ const k = cut((s - at) / BEAT), e = k * k * (3 - 2 * k); move(id, mix(from[0], to[0], e), mix(from[1], to[1], e) - lift * Math.sin(Math.PI * e), mix(.95, .5, e), mix(-8, 6, e)); show(id, (s >= at && k < 1) ? 1 : 0); }};
  fly('up', UP, [270, 752], [438, 262], 60); fly('down', DOWN, [252, 286], [270, 528], -30);
  const land = (at, x, y) => {{ const k = cut((s - at) / .45); return [k > 0 && k < 1, x, y, k]; }};
  const hit = [land(THERE, 438, 262), land(BACK, 270, 528)].find(h => h[0]);
  show('pop', hit ? (1 - hit[3]) * .9 : 0); if (hit) move('pop', hit[1], hit[2], mix(.2, 1.3, hit[3]));

  // 4. What comes next, one a second.
  const i = Math.min(3, Math.max(0, Math.floor((s - NEXT) / EACH))), w = spring(s - NEXT - i * EACH, 15, .7), inNext = s >= NEXT - .02 && s < END;
  $('word').textContent = WORDS[i]; show('word', inNext ? w * 1.4 - over * 3 : 0); move('word', 0, mix(22, 0, w), mix(.9, 1, w)); show('next', inNext ? spring(s - NEXT, 12) - over * 3 : 0);

  // 5. The name.
  const mark = spring(s - END - .05, 10, .6); show('endmark', mark * 2); move('endmark', 0, 0, mix(.5, 1, mark), mix(-30, 0, mark));
  [['e1', .4], ['e2', .9], ['e3', 1.6], ['e4', 2.3], ['e5', 5 * BEAT]].forEach(([id, at]) => {{ const k = spring(s - END - at, 12, .72); show(id, k * 1.4); move(id, 0, mix(24, 0, k), mix(.94, 1, k)); }});
  const breath = s > END + 3.7 ? 1 + .025 * Math.sin((s - END - 3.7) * 4) : 1; $('e5').firstChild.style.transform = `scale(${{breath}})`;
}};
render(0);
</script></body></html>'''
open(os.path.join(out, 'reel.html'), 'w').write(page)
