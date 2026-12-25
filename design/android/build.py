"""Mockups of the Android app, 412x915 like a Pixel. Run: python3 build.py <file with QR squares as 0s and 1s>"""
import os, sys
here = os.path.dirname(os.path.abspath(__file__))
squares = os.path.abspath(sys.argv[1])
sys.argv[1] = squares
sys.path.insert(0, os.path.join(here, '../desktop'))
import connect as c  # Shares the icons, artwork and QR code with the desktop mockups.
svg, qr = c.svg, c.qr
def icon(name, size, color): return svg(f'icons/{name}.svg', size, color)
def art(name, size, color): return svg(f'art/{name}.svg', size, color)

INK, VIOLET, PALE, WHITE = '#1D1833', '#6242D6', '#DDD6F3', '#FFFFFF'
CSS = '''*{box-sizing:border-box;margin:0;padding:0}body{width:412px;height:915px;overflow:hidden;position:relative;font:15px/1.45 Roboto,"Google Sans",system-ui;color:#0B0D10;background:#fff}
.a{position:absolute}.status{position:absolute;z-index:9;top:0;left:0;right:0;height:44px;padding:0 24px;display:flex;align-items:center;justify-content:space-between;font-size:14px;font-weight:500}.status span+span{display:flex;gap:6px;align-items:center}
.home{position:absolute;z-index:9;left:142px;bottom:9px;width:128px;height:4px;border-radius:2px}
.mac{position:absolute;z-index:5;left:16px;top:52px;height:44px;padding:0 16px 0 12px;border-radius:22px;display:flex;align-items:center;gap:10px;font-size:15px}
.nav{position:absolute;z-index:5;left:10px;right:10px;bottom:26px;height:62px;display:flex}.nav div{flex:1;display:flex;flex-direction:column;align-items:center;gap:4px;font-size:12px;padding-top:7px}.nav i{width:60px;height:32px;border-radius:16px;display:flex;align-items:center;justify-content:center;margin-top:-4px}
h1{font-size:28px;font-weight:400;letter-spacing:-.02em;line-height:1.2}.sub{font-size:15px;opacity:.72}
.btn{height:48px;padding:0 24px;border-radius:24px;display:inline-flex;align-items:center;justify-content:center;font-size:15px;font-weight:500}
.mid{position:absolute;left:0;right:0;text-align:center}'''

def status(color):
    return f'<div class="status" style="color:{color}"><span>9:41</span><span><svg width="17" height="14" viewBox="0 0 17 14" fill="{color}"><path d="M8.500 13L0 3.500a12.500 12.500 0 0 1 17 0z"/></svg><svg width="22" height="12" viewBox="0 0 22 12"><rect x=".7" y=".7" width="18.600" height="10.600" rx="3" fill="none" stroke="{color}" stroke-width="1.4"/><rect x="2.600" y="2.600" width="12" height="6.800" rx="1.300" fill="{color}"/><path d="M21 4v4" stroke="{color}" stroke-width="1.6"/></svg></span></div><div class="home" style="background:{color}"></div>'

def mac(back, color, text='#0B0D10'):
    return f'<div class="mac" style="background:{back};color:{text}">{art("laptop", 24, color)}Manish’s Mac</div>'

TABS = [('files', 'Files'), ('clipboard', 'Clipboard'), ('notifications', 'Alerts'), ('trackpad', 'Trackpad'), ('slides', 'Slides')]
def nav(on, color, patch, picked):
    return '<div class="nav">' + ''.join(f'<div style="color:{color}"><i style="background:{patch if i == on else "none"}">{icon(i, 22, picked if i == on else color)}</i>{t}</div>' for i, t in TABS) + '</div>'
LIGHT = lambda on: nav(on, '#4B4468', PALE, VIOLET)
DARK = lambda on: nav(on, '#E4DCFF', '#ffffff2e', '#fff')

def slope(left, right, below, stripe):
    """Everything under a slanted edge, with the lighter stripe that runs along it."""
    return f'<svg class="a" style="inset:0" width="412" height="915" viewBox="0 0 412 915"><path d="M0 {left}L412 {right}V915H0Z" fill="{below}"/><path d="M0 {left-14}L412 {right-14}V{right-7}L0 {left-7}Z" fill="{stripe}"/></svg>'

def paper(name, w, turn, x, y, back, color, shadow=True):
    h = w * 1.23
    return f'<div class="a" style="left:{x-w/2}px;top:{y-h/2}px;width:{w}px;height:{h}px;transform:rotate({turn}deg);filter:{"drop-shadow(0 6px 10px #1D183344)" if shadow else "none"}"><svg style="position:absolute;inset:0" width="{w}" height="{h}" viewBox="0 0 78 96"><path d="M13 0H54L78 24V83A13 13 0 0 1 65 96H13A13 13 0 0 1 0 83V13A13 13 0 0 1 13 0Z" fill="{back}"/></svg><div class="a" style="inset:0;display:flex;align-items:center;justify-content:center">{art(name, w*.48, color)}</div></div>'

def page(name, body): open(os.path.join(here, name + '.html'), 'w').write(f'<!DOCTYPE html><html lang="en"><meta charset="utf-8"><title>SyncBridge</title><style>{CSS}</style><body>{body}</body></html>')

QR_ICON = lambda size, color: f'<svg width="{size}" height="{size}" viewBox="0 0 20 20" fill="none" stroke="{color}" stroke-width="1.7"><path d="M3 3h5.500v5.500H3zM11.500 3H17v5.500h-5.500zM3 11.500h5.500V17H3z"/><path d="M11 12h2.500M17 11.200v2.800M12 14.500v3M14.500 16.700H17.800"/></svg>'
MARK = '<path d="M78 26H44L30 40L50 60" fill="none" stroke="#F4F6F8" stroke-width="11"/><path d="M22 74H56L70 60L50 40" fill="none" stroke="#9B7BFF" stroke-width="11"/>'

def laptop(w, lit=True):
    """The computer, drawn big enough to be the star."""
    edge, screen = (INK, VIOLET) if lit else ('#4B4468', '#C9BFEA')
    mark = f'<g transform="translate(121 52) scale(.78)">{MARK}</g>' if lit else ''
    return f'<svg width="{w}" height="{w*.62}" viewBox="0 0 320 198" style="display:block"><rect x="34" y="4" width="252" height="172" rx="16" fill="{edge}"/><rect x="42" y="12" width="236" height="156" rx="9" fill="{screen}"/>{mark}<path d="M4 176H316V180a14 14 0 0 1-14 14H18A14 14 0 0 1 4 180Z" fill="{edge}"/><path d="M130 176h60v2a5 5 0 0 1-5 5h-50a5 5 0 0 1-5-5Z" fill="#fff" fill-opacity=".25"/></svg>'

def found(w):
    """Near, but not connected yet. The screen lights up once it is."""
    return laptop(w, False).replace('#4B4468', INK)

def signal(y, sizes, color=VIOLET):
    return ''.join(f'<div class="a" style="left:{206-d/2}px;top:{y-d/2}px;width:{d}px;height:{d}px;border-radius:50%;border:2px solid {color};background:{color}0a;opacity:{o}"></div>' for d, o in sizes)

SCAN = f'<div class="a" style="left:164px;bottom:60px;width:84px;height:84px;border-radius:42px;background:{VIOLET};box-shadow:0 0 0 7px #ffffff8c,0 14px 30px #3A249455;display:flex;align-items:center;justify-content:center">{QR_ICON(36, "#fff")}</div>'
LOGO = lambda color: f'<div class="mid" style="top:62px;color:{color};font-size:17px;display:flex;justify-content:center;align-items:center;gap:8px"><svg width="26" height="26" viewBox="0 0 100 100" fill="none" stroke-width="11"><path d="M78 26H44L30 40L50 60" stroke="{color}"/><path d="M22 74H56L70 60L50 40" stroke="{VIOLET if color != "#fff" else "#9B7BFF"}"/></svg>SyncBridge</div>'

# 1. The computer that's closest is the star. Others wait at the sides, a swipe away.
page('1-connect', f'''<div class="a" style="inset:0;background:{PALE}"></div>{signal(332, ((640,.14),(500,.32),(360,.6)))}<div class="a" style="left:0;right:0;top:500px;bottom:0;background:linear-gradient({PALE}00,{PALE} 34px)"></div>
<div class="a" style="left:-74px;top:296px;opacity:.75">{laptop(128, False)}</div><div class="a" style="right:-74px;top:296px;opacity:.75">{laptop(128, False)}</div>
<div class="a" style="left:71px;top:249px;filter:drop-shadow(0 22px 26px #3A249440)">{found(270)}</div>{LOGO(INK)}
<div class="mid" style="top:530px"><h1 style="font-size:32px">Manish’s Mac</h1><p class="sub" style="margin-top:4px">Right here, on this Wi-Fi</p><span class="btn" style="margin-top:22px;height:54px;padding:0 38px;border-radius:27px;font-size:17px;background:{INK};color:#fff">Connect</span></div>
{SCAN}{status(INK)}''')

# 2. Asked once, right after the first time.
def phone(w):
    return f'<svg width="{w}" height="{w*2.05}" viewBox="0 0 98 201" style="display:block"><rect x="1.500" y="1.500" width="95" height="198" rx="19" fill="#fff" stroke="{INK}" stroke-width="3"/><rect x="7" y="7" width="84" height="187" rx="13" fill="{VIOLET}"/><circle cx="49" cy="16" r="3" fill="#fff"/></svg>'
page('2-auto-connect', f'''<div class="a" style="inset:0;background:{PALE}"></div>{signal(250, ((560,.14),(420,.32),(280,.6)))}
<div class="a" style="left:52px;top:176px;filter:drop-shadow(0 16px 20px #3A249433)">{laptop(232)}</div><div class="a" style="left:268px;top:172px;filter:drop-shadow(0 16px 20px #3A249455)">{phone(76)}</div>{LOGO(INK)}
<div class="a" style="left:10px;right:10px;bottom:10px;height:430px;border-radius:38px;background:#fff;box-shadow:0 -10px 50px #3A249422;padding:34px 26px 0"><h1 style="text-align:center">Connect by itself<br>from now on?</h1><p class="sub" style="text-align:center;margin:10px 16px 0">Come home, sit down, and your Mac and phone already know each other.</p>
<span class="btn" style="margin-top:28px;width:100%;height:58px;border-radius:29px;font-size:17px;background:{VIOLET};color:#fff">Yes, every time</span><span class="btn" style="margin-top:10px;width:100%;height:58px;border-radius:29px;font-size:17px;background:#F0ECFD;color:#3A2494">Ask me first</span><p style="text-align:center;font-size:13px;opacity:.6;margin-top:18px">You can change this in Settings</p></div>{status(INK)}''')

# 3. The round button grows into the camera.
ring = lambda d, o: f'<div class="a" style="left:{206-d/2}px;top:{352-d/2}px;width:{d}px;height:{d}px;border-radius:50%;border:2px solid #9B7BFF;background:#9B7BFF0d;opacity:{o}"></div>'
corner = lambda x, y, r: f'<path d="M{x} {y+34}V{y+22}a22 22 0 0 1 22-22h12" transform="rotate({r} 206 352)"/>'
page('3-scan', f'''<div class="a" style="inset:0;background:radial-gradient(120% 60% at 50% 38%,#4a3f7c,#1D1833 70%)"></div>
<div class="a" style="left:-60px;top:206px;width:532px;height:330px;border-radius:18px;background:#DDD6F3;opacity:.16;transform:rotate(-4deg)"></div>{ring(560,.16)}{ring(450,.34)}{ring(340,.62)}
<div class="a" style="left:116px;top:262px;padding:14px;border-radius:24px;background:#fff;transform:rotate(-4deg)">{qr(152)}</div>
<svg class="a" style="inset:0" width="412" height="915" fill="none" stroke="#fff" stroke-width="4" stroke-linecap="round">{"".join(corner(91,237,r) for r in (0,90,180,270))}</svg>
{LOGO("#fff")}
<div class="mid" style="top:640px;color:#fff"><h1>Point at the code</h1><p class="sub" style="margin-top:6px">It’s on your computer, in SyncBridge</p></div>
<div class="a" style="left:170px;bottom:66px;width:72px;height:72px;border-radius:36px;background:#ffffff2b;display:flex;align-items:center;justify-content:center"><svg width="26" height="26" viewBox="0 0 20 20" stroke="#fff" stroke-width="1.8"><path d="M4 4l12 12M16 4L4 16"/></svg></div>{status("#fff")}''')

# 2. Files. Things come down from the computer and go up to it.
def files(slot, extra='', left=470, right=400, send=None, seen=1):
    return f'''{slope(left, right, VIOLET, PALE)}{mac("#F3F0FC", VIOLET)}{slot}{send}{DARK("files")}{extra}{status("#0B0D10").replace('class="home" style="background:#0B0D10"','class="home" style="background:#fff"')}'''
def bar(y, peek, name=None):
    h = 128
    return f'''<div class="a" style="left:150px;top:{y+7}px;width:112px;height:{h*peek}px;overflow:hidden;border-radius:0 0 18px 18px"><div class="a" style="left:0;bottom:0;width:112px;height:{h}px;border-radius:0 0 18px 18px;background:#EAE4FB;border:1.5px solid #B9A4FF;border-top:0;display:flex;align-items:center;justify-content:center">{art(name or "file-text",50,VIOLET)}</div></div>
<div class="a" style="left:122px;top:{y}px;width:168px;height:14px;border-radius:7px;background:{INK}"><i class="a" style="right:6px;top:4px;width:6px;height:6px;border-radius:3px;background:#B9A4FF"></i></div>'''
fan = lambda y, s=1: paper('music-notes', 92*s, -15, 206-62*s, y+12*s, PALE, VIOLET) + paper('film-strip', 92*s, 15, 206+62*s, y+12*s, PALE, VIOLET) + paper('image', 92*s, 0, 206, y, WHITE, VIOLET)
page('4-files', files(bar(158, .22) + '<div class="mid" style="top:252px"><h1>Listening</h1><p class="sub" style="margin-top:4px">Files from your Mac land here</p></div>',
  send=fan(562) + '<div class="mid" style="top:664px;color:#fff"><h1>Flick one up</h1><p class="sub" style="margin-top:4px">or tap to pick from your phone</p></div>'))

# 3. Both at once: one arriving, one on its way up.
item = lambda y, a, t, d, p, c, base, full: f'<div class="a" style="left:16px;right:16px;top:{y}px;height:66px;border-radius:20px;background:{base};color:{c};overflow:hidden"><div class="a" style="left:0;top:0;bottom:0;width:{p}%;border-radius:20px;background:{full}"></div><div class="a" style="inset:0;padding:0 18px;display:flex;align-items:center;gap:14px">{art(a,30,c)}<div style="line-height:1.35">{t}<br><span style="font-size:13px;opacity:.72">{d}</span></div></div></div>'
page('5-files-offer', files(bar(124, 1, 'film-strip') + f'''<div class="mid" style="top:276px"><h1>Concert.mov</h1><p class="sub" style="margin-top:4px">430 MB from your Mac</p><div style="margin-top:20px;display:flex;gap:10px;justify-content:center"><span class="btn" style="background:#ECEEF2">No thanks</span><span class="btn" style="background:{VIOLET};color:#fff">Take it</span></div></div>''',
  left=580, right=510, send=item(620,'image','Beach.jpg','2.4 of 3.8 MB',63,'#fff','#ffffff24','#ffffff33') + item(696,'file-text','Tickets.pdf','On your Mac, just now',0,'#fff','#ffffff24','none')))

# 4. Clipboard: the computer's note above, the phone's below.
page('6-clipboard', f'''{slope(476, 406, PALE, "#EFEBFB")}{mac("#F3F0FC", VIOLET)}
<div class="a" style="left:28px;right:28px;top:128px"><p class="sub">Copied on your Mac</p><h1 style="margin-top:10px;font-size:26px">Dinner at 7, Rua das Flores 12</h1><span class="btn" style="margin-top:22px;background:{VIOLET};color:#fff">Copy here</span></div>
<div class="a" style="left:28px;right:28px;top:520px"><p class="sub">On this phone</p><h1 style="margin-top:10px;font-size:26px">See you at the station at six</h1><span class="btn" style="margin-top:22px;background:#fff;color:{VIOLET}">Send up to your Mac</span></div>
{nav("clipboard", "#4B4468", "#ffffffb8", VIOLET)}{status("#0B0D10")}''')

# 5. Alerts: which apps may speak up on the computer.
def app(y, t, d, on, color):
    k = f'<i style="width:52px;height:32px;border-radius:16px;background:{VIOLET if on else "#D3D8E0"};display:flex;align-items:center;justify-content:{"flex-end" if on else "flex-start"};padding:4px"><b style="width:24px;height:24px;border-radius:12px;background:#fff"></b></i>'
    return f'<div class="a" style="left:24px;right:24px;top:{y}px;height:60px;display:flex;align-items:center;gap:16px;opacity:{1 if on else .62}"><b style="width:44px;height:44px;border-radius:14px;background:{color};color:#fff;display:flex;align-items:center;justify-content:center;font-weight:500;font-size:19px">{t[0]}</b><div style="flex:1;line-height:1.35">{t}<br><span style="font-size:13px;opacity:.7">{d}</span></div>{k}</div>'
page('7-alerts', f'''{mac("#F3F0FC", VIOLET)}<div class="a" style="left:28px;right:28px;top:124px"><h1>Who gets to ring<br>on your Mac?</h1></div>
<div class="a" style="left:16px;right:16px;top:216px;height:86px;border-radius:26px;background:{VIOLET};color:#fff;display:flex;align-items:center;padding:0 20px;gap:16px">{icon("notifications",28,"#fff")}<div style="flex:1;line-height:1.4">Only while the phone is locked<br><span style="font-size:13px;opacity:.75">No doubles when you’re using it</span></div><i style="width:52px;height:32px;border-radius:16px;background:#fff;display:flex;justify-content:flex-end;padding:4px"><b style="width:24px;height:24px;border-radius:12px;background:{VIOLET}"></b></i></div>
{app(326,"Messages","3 today",True,"#3A2494")}{app(396,"Calendar","1 today",True,"#7C5CE0")}{app(466,"Mail","12 today",True,"#A2386B")}{app(536,"Bank","None today",True,"#1F6F5C")}{app(606,"Games","9 today, kept quiet",False,"#8A8FA0")}{app(676,"Shopping","4 today, kept quiet",False,"#8A8FA0")}{LIGHT("notifications")}{status("#0B0D10")}''')

# 6. Trackpad: all surface. The two buttons share the slanted edge.
dots = ''.join(f'<circle cx="{x}" cy="{y}" r="1.500"/>' for x in range(30, 400, 32) for y in range(130, 580, 32))
touch = ''.join(f'<circle cx="236" cy="372" r="{r}" fill="#9B7BFF" fill-opacity=".07" stroke="#9B7BFF" stroke-width="2" opacity="{o}"/>' for r, o in ((104, .25), (72, .5), (42, .95)))
page('8-trackpad', f'''<div class="a" style="inset:0;background:{INK}"></div><svg class="a" style="inset:0" width="412" height="915"><g fill="#ffffff" opacity=".13">{dots}</g><path d="M96 520C130 470 150 500 180 446S214 398 236 372" fill="none" stroke="#9B7BFF" stroke-width="3" stroke-linecap="round" opacity=".55"/>{touch}<circle cx="236" cy="372" r="13" fill="#fff"/>
<path d="M36 672H238L214 806H36a20 20 0 0 1-20-20V692a20 20 0 0 1 20-20Z" fill="{VIOLET}"/><path d="M250 672H376a20 20 0 0 1 20 20V786a20 20 0 0 1-20 20H226Z" fill="#3A2F70"/></svg>
{mac("#ffffff1f", "#fff", "#fff")}<div class="a" style="left:16px;width:210px;top:726px;text-align:center;color:#fff">Click</div><div class="a" style="left:236px;right:16px;top:726px;text-align:center;color:#E4DCFF">Right click</div>
<div class="mid" style="top:606px;color:#fff;font-size:14px;opacity:.6">Two fingers to scroll</div>{DARK("trackpad")}{status("#fff")}''')

# 7. Slides: one huge Next, for a thumb that isn't looking.
page('9-slides', f'''<div class="a" style="inset:0;background:{INK}"></div>{slope(330, 260, VIOLET, "#3A2F70")}{mac("#ffffff1f", "#fff", "#fff")}
<div class="a" style="left:28px;top:126px;color:#fff"><div style="font-size:64px;font-weight:300;letter-spacing:-.04em;line-height:1;font-variant-numeric:tabular-nums">12:40</div><p class="sub" style="margin-top:8px">Since you started</p></div>
<div class="a" style="right:20px;top:134px;width:92px;height:92px;border-radius:46px;border:2px solid #9B7BFF;color:#fff;display:flex;flex-direction:column;align-items:center;justify-content:center;font-size:13px;gap:5px"><i style="width:16px;height:16px;border-radius:8px;background:#FF6A5E;box-shadow:0 0 18px #FF6A5E"></i><span style="text-align:center;line-height:1.2">Hold to<br>point</span></div>
<svg class="a" style="left:146px;top:408px" width="120" height="120" viewBox="0 0 100 100" fill="none" stroke="#fff" stroke-width="9"><path d="M36 20L66 50L36 80"/></svg><div class="mid" style="top:536px;color:#fff"><h1 style="font-size:36px">Next</h1><p class="sub" style="margin-top:6px">Tap anywhere, no need to look</p></div>
<div class="a" style="left:16px;top:716px;height:72px;width:160px;border-radius:26px;background:#ffffff26;color:#fff;display:flex;align-items:center;justify-content:center;gap:10px"><svg width="22" height="22" viewBox="0 0 100 100" fill="none" stroke="#fff" stroke-width="11"><path d="M64 20L34 50L64 80"/></svg>Back</div>
<div class="a" style="right:16px;top:716px;height:72px;width:160px;border-radius:26px;background:#ffffff26;color:#fff;display:flex;align-items:center;justify-content:center">Black screen</div>{DARK("slides")}{status("#fff")}''')

# 10. The app is closed. Everything important still happens, in Android's own notifications.
WALL = '<div class="a" style="inset:0;background:linear-gradient(160deg,#5B6FA8,#2E3560 55%,#1B1F3D)"></div>'
LITTLE = f'<span style="width:24px;height:24px;border-radius:12px;background:{INK};display:inline-flex;align-items:center;justify-content:center"><svg width="17" height="17" viewBox="0 0 100 100">{MARK}</svg></span>'
def note(y, h, when, body): return f'<div class="a" style="left:12px;right:12px;top:{y}px;height:{h}px;border-radius:28px;background:#F7F5FD;padding:16px 18px"><div style="display:flex;align-items:center;gap:9px;font-size:13px;opacity:.85">{LITTLE}SyncBridge<span style="opacity:.6">{when}</span></div>{body}</div>'
def tile(x, y, title, detail, on, glyph): return f'<div class="a" style="left:{x}px;top:{y}px;width:189px;height:66px;border-radius:24px;background:{VIOLET if on else "#ffffff26"};color:#fff;display:flex;align-items:center;gap:12px;padding:0 16px;line-height:1.25">{glyph}<div style="font-size:14px">{title}<br><span style="font-size:12px;opacity:.75">{detail}</span></div></div>'
quick = ''.join(f'<span style="color:{VIOLET};font-weight:500;font-size:14px">{t}</span>' for t in ('Send copied text', 'Trackpad', 'Slides'))
wifi = '<svg width="22" height="18" viewBox="0 0 17 14" fill="#fff"><path d="M8.500 13L0 3.500a12.500 12.500 0 0 1 17 0z"/></svg>'
page('10-background', f'''{WALL}<div class="a" style="inset:0;background:#14173099"></div>{tile(12,64,"Wi-Fi","Home",True,wifi).replace(VIOLET,"#7F8FD0")}{tile(211,64,"SyncBridge","Manish’s Mac",True,art("laptop",26,"#fff"))}
{note(156,124,"now",'<div style="margin-top:12px;font-size:17px">Connected to Manish’s Mac</div>' + f'<div style="display:flex;gap:26px;margin-top:18px">{quick}</div>')}
{note(290,170,"now",'<div style="display:flex;align-items:center;gap:14px;margin-top:10px"><div style="flex:1;line-height:1.35"><span style="font-size:17px">Concert.mov</span><br><span style="font-size:14px;opacity:.7">430 MB from your Mac</span></div>' + art("film-strip",40,VIOLET) + f'</div><div style="display:flex;gap:10px;margin-top:14px"><span class="btn" style="height:42px;background:{VIOLET};color:#fff">Take it</span><span class="btn" style="height:42px;background:#E7E2F6;color:#3A2494">No thanks</span></div>')}
{note(470,92,"2 min",'<div style="margin-top:9px;font-size:16px">Beach.jpg is on your Mac</div>')}{status("#fff")}''')

# 11. Sending without opening the app: the computer sits with the people in the share menu.
photo = '<svg width="412" height="576" viewBox="0 0 412 430" preserveAspectRatio="xMidYMid slice"><defs><linearGradient id="sky" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#F7B267"/><stop offset="1" stop-color="#F4845F"/></linearGradient></defs><rect width="412" height="430" fill="url(#sky)"/><circle cx="286" cy="196" r="44" fill="#FFE8B8"/><path d="M0 286Q110 250 214 280T412 262V430H0Z" fill="#355070"/><path d="M0 338Q140 306 250 336T412 322V430H0Z" fill="#22334F"/></svg>'
other = lambda l, t, col: f'<div style="width:76px;text-align:center;font-size:12px"><b style="width:56px;height:56px;border-radius:28px;background:{col};color:#fff;display:inline-flex;align-items:center;justify-content:center;font-size:22px;font-weight:400">{l}</b><br>{t}</div>'
target = f'<div style="width:76px;text-align:center;font-size:12px;line-height:1.3"><b style="width:56px;height:56px;border-radius:28px;background:{VIOLET};display:inline-flex;align-items:center;justify-content:center;position:relative;margin-bottom:4px">{art("laptop",32,"#fff")}<span style="position:absolute;right:-5px;bottom:-5px;transform:scale(.92);border-radius:14px;box-shadow:0 0 0 2px #F7F5FD;display:flex">{LITTLE}</span></b><br>Manish’s Mac</div>'
page('11-share', f'''<div class="a" style="inset:0;background:#0E0F14"></div><div class="a" style="top:52px">{photo}</div>
<div class="a" style="left:0;right:0;bottom:0;height:330px;border-radius:32px 32px 0 0;background:#F7F5FD"><div class="a" style="left:190px;top:12px;width:32px;height:4px;border-radius:2px;background:#00000033"></div><div class="a" style="left:24px;top:32px;font-size:20px">Share photo</div>
<div class="a" style="left:12px;right:12px;top:88px;display:flex;justify-content:space-between">{target}{other("A","Ana","#A2386B")}{other("J","João","#1F6F5C")}{other("F","Family","#7C5CE0")}{other("W","Work","#355070")}</div>
<div class="a" style="left:12px;right:12px;top:206px;display:flex;justify-content:space-between">{other("M","Messages","#3A2494")}{other("E","Email","#A2386B")}{other("P","Print","#8A8FA0")}{other("N","Notes","#C2903D")}{other("D","Drive","#1F6F5C")}</div></div>{status("#fff").replace('class="home" style="background:#fff"','class="home" style="background:#1D1833"')}''')

# Everything next to each other, on the same backdrop as the demo video.
names = ['1-connect', '2-auto-connect', '3-scan', '4-files', '5-files-offer', '6-clipboard', '7-alerts', '8-trackpad', '9-slides', '10-background', '11-share']
W, H, GAP, X = 412, 915, 56, 90
width = X * 2 + W * len(names) + GAP * (len(names) - 1)
phones = ''
for i, name in enumerate(names):
    x, y = X + i * (W + GAP), 90 + (i % 2) * 56
    phones += f'<rect x="{x-10}" y="{y-10}" width="{W+20}" height="{H+20}" rx="54" fill="#0B0D10" stroke="#4B4468" stroke-width="2"/><clipPath id="p{i}"><rect x="{x}" y="{y}" width="{W}" height="{H}" rx="45"/></clipPath><image href="{name}.png" x="{x}" y="{y}" width="{W}" height="{H}" clip-path="url(#p{i})"/>'
open(os.path.join(here, 'images/overview.svg'), 'w').write(f'<svg xmlns="http://www.w3.org/2000/svg" width="{width}" height="1151" viewBox="0 0 {width} 1151"><rect width="{width}" height="1151" fill="#2A2350"/><path d="M0 760L{width} 420V1151H0Z" fill="#1D1833"/>{phones}</svg>')
