"""A plainer default for the phone app, to tweak from: one fixed bar at the bottom, Home as the
place to start things, and Files and Clipboard as lists. Writes default.html, with every screen
side by side. Run: python3 default.py"""
import os
here = os.path.dirname(os.path.abspath(__file__))
ASSETS = os.path.join(here, '../../rust/crates/desktop/assets/')

INK, VIOLET, PALE, SOFT, WHITE = '#1D1833', '#6242D6', '#DDD6F3', '#F3F0FC', '#FFFFFF'
MUTE, LINE, RED, GREY = '#1D1833B3', '#1D18331F', '#B3261E', '#CBC6DA'

# Phosphor icons the desktop app doesn't have yet.
EXTRA = {
    'house': 'M219.31,108.68l-80-80a16,16,0,0,0-22.62,0l-80,80A15.87,15.87,0,0,0,32,120v96a8,8,0,0,0,8,8h64a8,8,0,0,0,8-8V160h32v56a8,8,0,0,0,8,8h64a8,8,0,0,0,8-8V120A15.87,15.87,0,0,0,219.31,108.68ZM208,208H160V152a8,8,0,0,0-8-8H104a8,8,0,0,0-8,8v56H48V120l80-80,80,80Z',
    'caret': 'M181.66,133.66l-80,80a8,8,0,0,1-11.32-11.32L164.69,128,90.34,53.66a8,8,0,0,1,11.32-11.32l80,80A8,8,0,0,1,181.66,133.66Z',
}

def svg(path, size, color, turn=0):
    s = open(ASSETS + path).read().strip()
    return sized(s, size, color, turn)

def sized(s, size, color, turn=0):
    s = s.replace('stroke="#000"', f'stroke="{color}"').replace('fill="#000"', f'fill="{color}"').replace('fill="currentColor"', f'fill="{color}"')
    return s.replace('<svg ', f'<svg style="width:{size}px;height:{size}px;flex:none;display:block;transform:rotate({turn}deg)" ', 1)

def icon(name, size, color, turn=0):
    if name in EXTRA:
        return sized(f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 256 256" fill="currentColor"><path d="{EXTRA[name]}"/></svg>', size, color, turn)
    return svg(f'icons/{name}.svg', size, color, turn)

def art(name, size, color): return svg(f'art/{name}.svg', size, color)

MARK = '<path d="M78 26H44L30 40L50 60" fill="none" stroke="#F4F6F8" stroke-width="11"/><path d="M22 74H56L70 60L50 40" fill="none" stroke="{low}" stroke-width="11"/>'

def laptop(w, edge=INK, screen=VIOLET, low='#9B7BFF', lit=True, dashed=False):
    mark = f'<g transform="translate(121 52) scale(.78)">{MARK.format(low=low)}</g>' if lit else ''
    if dashed:
        return f'<svg width="{w}" height="{w*.62}" viewBox="0 0 320 198" style="display:block" fill="none" stroke="{edge}" stroke-width="5" stroke-dasharray="14 12" stroke-linecap="round"><rect x="38" y="8" width="244" height="164" rx="14"/><path d="M8 178H312a12 12 0 0 1-12 12H20A12 12 0 0 1 8 178Z"/></svg>'
    return f'<svg width="{w}" height="{w*.62}" viewBox="0 0 320 198" style="display:block"><rect x="34" y="4" width="252" height="172" rx="16" fill="{edge}"/><rect x="42" y="12" width="236" height="156" rx="9" fill="{screen}"/>{mark}<path d="M4 176H316V180a14 14 0 0 1-14 14H18A14 14 0 0 1 4 180Z" fill="{edge}"/></svg>'

def status(color):
    return f'<div class="status" style="color:{color}"><span>9:41</span><span><svg width="17" height="14" viewBox="0 0 17 14" fill="{color}"><path d="M8.5 13L0 3.5a12.5 12.5 0 0 1 17 0z"/></svg><svg width="22" height="12" viewBox="0 0 22 12"><rect x=".7" y=".7" width="18.6" height="10.6" rx="3" fill="none" stroke="{color}" stroke-width="1.4"/><rect x="2.6" y="2.6" width="12" height="6.8" rx="1.3" fill="{color}"/><path d="M21 4v4" stroke="{color}" stroke-width="1.6"/></svg></span></div>'

TABS = [('house', 'Home'), ('files', 'Files'), ('clipboard', 'Clipboard')]
def tabs(on):
    """Always there, always the same. Nothing turns into it."""
    items = ''.join(
        f'<div style="color:{VIOLET if name == on else MUTE};font-weight:{500 if name == on else 400}"><i style="background:{PALE if name == on else "none"}">{icon(glyph, 23, VIOLET if name == on else "#4B4468")}</i>{name}</div>'
        for glyph, name in TABS)
    return f'<div class="tabs">{items}</div><div class="gesture" style="background:{INK}"></div>'

def chip(state='Connected', lit=True):
    """The computer, small, at the top of every feature. Its state is in words."""
    edge, screen = (INK, VIOLET) if lit else ('#6E678C', '#C9BFEA')
    return f'<div class="chip"><b style="background:{SOFT}">{laptop(30, edge, screen, lit=False)}</b><div style="flex:1">Manish’s Mac<br><span>{state}</span></div>{icon("settings", 24, INK)}</div>'

def pill(text, back, color, extra='', glyph=''):
    return f'<span class="btn" style="background:{back};color:{color};{extra}">{glyph}{text}</span>'

def action(glyph, title, detail, off=False):
    return f'<div class="row" style="height:74px;opacity:{.4 if off else 1}"><b class="dot" style="background:{SOFT}">{icon(glyph, 22, VIOLET)}</b><div class="words"><p>{title}</p><span>{detail}</span></div>{icon("caret", 18, MUTE)}</div>'

def latest(up, name, when):
    return f'<div class="row" style="height:52px;border:0"><b class="dot" style="width:32px;height:32px;background:{SOFT}">{icon("up" if up else "down", 15, VIOLET)}</b><div class="words"><p style="font-weight:400">{name}</p></div><span style="font-size:13px;color:{MUTE}">{when}</span></div>'

def item(drawing, name, detail, done, up=True, bar=None, bad=False):
    arrow = icon('up' if up else 'down', 13, RED if bad else MUTE)
    line = f'<i class="bar"><i style="width:{bar}%"></i></i>' if bar else ''
    return f'<div class="row" style="height:72px">{art(drawing, 32, VIOLET)}<div class="words"><p>{name}</p><span style="display:flex;align-items:center;gap:5px;color:{RED if bad else MUTE}">{arrow}{detail}</span>{line}</div>{icon(done, 18, INK if done != "check" else VIOLET)}</div>'

def header(state, sub, lit=True, button=''):
    """The one loud thing: its colour says whether the computer is there."""
    ground, text = (VIOLET, WHITE) if lit else (GREY, INK)
    drawing = laptop(176, '#E6DEFF', '#8A6BF0', WHITE) if lit else laptop(176, '#6E678C', '#DAD3EF', lit=False)
    return f'''<div class="a" style="inset:0 0 auto 0;height:420px;background:{ground};clip-path:polygon(0 0,100% 0,100% 336px,0 406px)"></div>
<div class="a" style="inset:0 0 auto 0;height:430px;background:{'#EFEBFB' if lit else '#E9E6F1'};clip-path:polygon(0 413px,100% 343px,100% 350px,0 420px)"></div>
<div class="a" style="right:24px;top:58px">{icon("settings", 24, text)}</div>
<div class="a" style="left:28px;top:96px">{drawing}</div>
<div class="a" style="left:28px;top:226px;color:{text}"><h1>{state}</h1><p style="margin-top:2px;opacity:.78">{sub}</p>{button}</div>{status(text)}'''

ACTIONS = lambda clip, off=False: action('plus', 'Send files', 'Photos, documents, anything', off) + action('clipboard', 'Send what you copied', clip, off)
OFFER = lambda back, text, quiet, loud, loud_text: f'''<div style="display:flex;align-items:center;gap:14px"><b class="dot" style="width:52px;height:52px;border-radius:16px;background:{back}">{art("folder", 30, text)}</b><div style="line-height:1.3"><p style="font-size:22px">Trip</p><span style="opacity:.75">3 files, 2.5 MB from your Mac</span></div></div>
<div style="display:flex;gap:10px;margin-top:18px">{pill("No thanks", quiet, text, "flex:1")}{pill("Take it", loud, loud_text, "flex:1")}</div>'''

screens = []
def screen(caption, body, back=WHITE): screens.append((caption, f'<div class="ph" style="background:{back}">{body}</div>'))

# Home: where you start things. The header is the only big shape in the app.
screen('Home', f'''{header("Manish’s Mac", "Connected")}
<div class="body" style="top:432px">{ACTIONS("“See you at the station at six”")}
<p class="label">Latest</p>{latest(True, "Beach.jpg", "Just now")}{latest(False, "Tickets.pdf", "2 min ago")}{latest(False, "Dinner at 7, Rua das Flores 12", "5 min ago")}</div>{tabs("Home")}''')

screen('Home, your Mac offers something', f'''{header("Manish’s Mac", "Connected")}
<div class="body" style="top:436px"><div style="padding-bottom:20px;border-bottom:1px solid {LINE}">{OFFER(SOFT, VIOLET, SOFT, VIOLET, WHITE)}</div>{ACTIONS("Nothing copied yet")}</div>{tabs("Home")}''')

screen('Home, your Mac is away', f'''{header("Manish’s Mac is away", "It’s asleep, or on another network", lit=False, button=pill("Try again", INK, WHITE, "height:40px;margin-top:14px;font-size:14px"))}
<div class="body" style="top:432px">{ACTIONS("“See you at the station at six”", off=True)}
<p style="margin-top:18px;color:{MUTE}">Sending opens up when your Mac is back. Nothing is kept for later.</p></div>{tabs("Home")}''')

# Files: one list, newest first. An arrow says which way each one went.
LIST = item('image', 'Beach.jpg', '2.4 of 3.8 MB', 'close', bar=63) + item('folder', 'Trip', '3 files, saved in Download', 'check', up=False) + item('file-text', 'Tickets.pdf', 'Arrived on your Mac', 'check') + item('file-text', 'Notes.docx', 'Your Mac went away', 'retry', bad=True)
CHOOSE = pill('Choose files', VIOLET, WHITE, 'width:100%;height:54px;font-size:16px;gap:8px', icon('plus', 18, WHITE)) + f'<p style="text-align:center;font-size:13px;color:{MUTE};margin:10px 0 14px">Or use Share in any other app</p>'
screen('Files', f'''{chip()}<div class="body" style="top:118px"><h1 style="margin-bottom:18px">Files</h1>{CHOOSE}{LIST}</div>{tabs("Files")}{status(INK)}''')

screen('Files, your Mac offers something', f'''{chip()}<div class="body" style="top:118px"><h1 style="margin-bottom:18px">Files</h1>
<div style="background:{VIOLET};color:#fff;border-radius:28px;padding:20px;margin-bottom:18px">{OFFER("#ffffff24", WHITE, "#ffffff24", WHITE, VIOLET)}</div>{CHOOSE}{item('image', 'Beach.jpg', 'Arrived on your Mac', 'check')}</div>{tabs("Files")}{status(INK)}''')

screen('Files, nothing yet', f'''{chip()}<div class="body" style="top:118px"><h1 style="margin-bottom:18px">Files</h1>{CHOOSE}
<div style="margin-top:86px;text-align:center"><div style="display:inline-block">{art("file-text", 76, PALE)}</div><p style="font-size:20px;margin-top:10px">Nothing sent or received yet</p><p style="color:{MUTE};margin-top:4px">What moves between this phone and your Mac is listed here</p></div></div>{tabs("Files")}{status(INK)}''')

# Clipboard: the computer's text, then the phone's. The same two blocks as before, without the slope.
def clip(label, text, button): return f'<p class="label" style="margin:0 0 8px">{label}</p><p style="font-size:23px;line-height:1.3;letter-spacing:-.01em">{text}</p><div style="margin-top:18px">{button}</div>'
screen('Clipboard', f'''{chip()}<div class="body" style="top:118px"><h1 style="margin-bottom:26px">Clipboard</h1>
{clip("Copied on your Mac", "Dinner at 7, Rua das Flores 12", pill("Copy here", VIOLET, WHITE))}
<div style="height:1px;background:{LINE};margin:30px 0"></div>
{clip("On this phone", "See you at the station at six", pill("Send up to your Mac", SOFT, VIOLET))}</div>{tabs("Clipboard")}{status(INK)}''')

def nothing(title, detail): return f'<p style="font-size:20px">{title}</p><p style="color:{MUTE};margin-top:4px">{detail}</p>'
screen('Clipboard, nothing yet', f'''{chip()}<div class="body" style="top:118px"><h1 style="margin-bottom:26px">Clipboard</h1>
{nothing("Nothing from your Mac yet", "Turn on “Send what I copy” in SyncBridge on your Mac, and what you copy there shows up here.")}
<div style="height:1px;background:{LINE};margin:30px 0"></div>
{nothing("Nothing copied on this phone", "Copy some text, and it waits here to go up.")}</div>{tabs("Clipboard")}{status(INK)}''')

# Settings: reached from the settings icon on any screen.
def setting(title, detail, color=INK): return f'<div class="row" style="height:70px"><div class="words"><p style="font-weight:400;color:{color}">{title}</p><span>{detail}</span></div></div>'
SWITCH = f'<div style="display:flex;background:{SOFT};border-radius:26px;padding:4px;margin:10px 0 8px"><span class="btn" style="flex:1;background:{VIOLET};color:#fff">Every time</span><span class="btn" style="flex:1;color:{VIOLET}">Ask first</span></div>'
screen('Settings', f'''<div class="chip" style="gap:8px">{icon("caret", 22, INK, 180)}<div style="flex:1;font-size:17px">Settings</div></div>
<div class="body" style="top:118px;bottom:0"><div style="display:flex;align-items:center;gap:16px;padding-bottom:22px;border-bottom:1px solid {LINE}">{laptop(92)}<div><p style="font-size:22px">Manish’s Mac</p><span style="color:{MUTE}">Connected</span></div></div>
<p style="margin-top:20px">Connect by itself</p>{SWITCH}{setting("Received files", "Download, in the SyncBridge folder")}{setting("This phone’s name", "Manish’s Pixel")}{setting("About SyncBridge", "Version 1.0, free and open source")}
<div class="row" style="height:64px;border:0;color:{RED};font-weight:500">Disconnect from Manish’s Mac</div></div>{status(INK)}''')

# Connect: as it is today. Only here for the whole picture.
def rings(y, sizes): return ''.join(f'<div class="a" style="left:{206-d/2}px;top:{y-d/2}px;width:{d}px;height:{d}px;border-radius:50%;border:2px solid {VIOLET};opacity:{o}"></div>' for d, o in sizes)
LOGO = f'<div class="a" style="left:0;right:0;top:62px;font-size:17px;display:flex;justify-content:center;align-items:center;gap:8px"><svg width="26" height="26" viewBox="0 0 100 100" fill="none" stroke-width="11"><path d="M78 26H44L30 40L50 60" stroke="{INK}"/><path d="M22 74H56L70 60L50 40" stroke="{VIOLET}"/></svg>SyncBridge</div>'
SCAN = f'<div class="a" style="left:164px;bottom:60px;width:84px;height:84px;border-radius:42px;background:{VIOLET};box-shadow:0 0 0 7px #ffffff8c;display:flex;align-items:center;justify-content:center"><svg width="36" height="36" viewBox="0 0 20 20" fill="none" stroke="#fff" stroke-width="1.7"><path d="M3 3h5.5v5.5H3zM11.5 3H17v5.5h-5.5zM3 11.5h5.5V17H3z"/><path d="M11 12h2.5M17 11.2v2.8M12 14.5v3M14.5 16.7H17.8"/></svg></div>'
FADE = f'<div class="a" style="left:0;right:0;top:500px;bottom:0;background:linear-gradient({PALE}00,{PALE} 34px)"></div>'
def middle(y, inner): return f'<div class="a" style="left:0;right:0;top:{y}px;text-align:center">{inner}</div>'
screen('Connect, looking', f'''{rings(332, ((640, .14), (500, .32), (360, .6)))}{FADE}<div class="a" style="left:71px;top:249px">{laptop(270, "#6E678C", dashed=True)}</div>{LOGO}
{middle(530, f'<h1>Looking for your computer</h1><p style="color:{MUTE};margin-top:4px">Open SyncBridge on it</p>')}{SCAN}{status(INK)}''', PALE)
screen('Connect, found', f'''{rings(332, ((640, .14), (500, .32), (360, .6)))}{FADE}<div class="a" style="left:71px;top:249px">{laptop(270, INK, "#C9BFEA", lit=False)}</div>{LOGO}
{middle(530, f'<h1>Manish’s Mac</h1><p style="color:{MUTE};margin-top:4px">Right here, on this Wi‑Fi</p>' + pill("Connect", INK, WHITE, "margin-top:20px;height:54px;padding:0 38px;font-size:17px"))}{SCAN}{status(INK)}''', PALE)
screen('Connect, compare the number', f'''<div class="a" style="left:96px;top:140px">{laptop(220)}</div>{LOGO}
{middle(340, f'<p style="font-size:66px;font-weight:300;letter-spacing:.02em">482 913</p><h1 style="font-size:24px;margin:14px 60px 0">Does your Mac show the same number?</h1><p style="color:{MUTE};margin-top:6px">A match means nobody is in between.</p>')}
<div class="a" style="left:26px;right:26px;bottom:44px;display:flex;flex-direction:column;gap:10px">{pill("Yes, they match", VIOLET, WHITE, "height:54px")}{pill("No", WHITE, INK, "height:54px")}</div>{status(INK)}''', PALE)

CSS = f'''*{{box-sizing:border-box;margin:0;padding:0}}
body{{background:#2A2350;color:#E6DEFF;font:15px/1.45 Roboto,"Google Sans",system-ui,sans-serif;padding:40px 44px 60px}}
.intro{{max-width:760px;margin-bottom:8px}}.intro h2{{font-size:26px;font-weight:400;color:#fff}}.intro p{{margin-top:8px;opacity:.8}}
h3{{font-size:17px;font-weight:500;color:#fff;margin:44px 0 6px}}h3+p{{opacity:.75;max-width:760px}}
.wall{{display:flex;flex-wrap:wrap;gap:34px 30px;margin-top:22px}}.wall figure{{width:264px}}.wall figcaption{{margin-top:12px;font-size:14px;opacity:.85}}
.frame{{width:264px;height:586px;border-radius:30px;box-shadow:0 0 0 6px #0B0D10,0 0 0 7.5px #4B4468;overflow:hidden}}
.ph{{width:412px;height:915px;position:relative;overflow:hidden;color:{INK};zoom:.6408;font-size:15px}}
.a{{position:absolute}}.status{{position:absolute;z-index:9;top:0;left:0;right:0;height:44px;padding:0 24px;display:flex;align-items:center;justify-content:space-between;font-size:14px;font-weight:500}}.status span+span{{display:flex;gap:6px;align-items:center}}
h1{{font-size:30px;font-weight:400;letter-spacing:-.02em;line-height:1.2}}
.body{{position:absolute;left:24px;right:24px;bottom:92px;overflow:hidden}}
.chip{{position:absolute;left:24px;right:24px;top:52px;height:48px;display:flex;align-items:center;gap:12px;line-height:1.25}}.chip b{{width:44px;height:44px;border-radius:22px;display:flex;align-items:center;justify-content:center}}.chip span{{font-size:13px;color:{MUTE}}}
.row{{display:flex;align-items:center;gap:14px;border-bottom:1px solid {LINE}}}.words{{flex:1;min-width:0;line-height:1.3}}.words p{{font-size:16px;font-weight:500;white-space:nowrap;overflow:hidden;text-overflow:ellipsis}}.words span{{font-size:13px;color:{MUTE}}}
.dot{{width:44px;height:44px;border-radius:50%;display:flex;align-items:center;justify-content:center;flex:none}}
.label{{font-size:13px;color:{MUTE};margin:22px 0 4px}}
.btn{{height:48px;padding:0 24px;border-radius:27px;display:inline-flex;align-items:center;justify-content:center;font-size:15px;font-weight:500}}
.bar{{display:block;height:3px;border-radius:2px;background:{SOFT};margin-top:6px}}.bar i{{display:block;height:3px;border-radius:2px;background:{VIOLET}}}
.tabs{{position:absolute;z-index:5;left:0;right:0;bottom:0;height:92px;background:#fff;border-top:1px solid {LINE};display:flex;padding:10px 14px 0}}.tabs div{{flex:1;display:flex;flex-direction:column;align-items:center;gap:4px;font-size:12px}}.tabs i{{width:64px;height:32px;border-radius:16px;display:flex;align-items:center;justify-content:center}}
.gesture{{position:absolute;z-index:9;left:142px;bottom:9px;width:128px;height:4px;border-radius:2px}}'''

def wall(names):
    return '<div class="wall">' + ''.join(f'<figure><div class="frame">{body}</div><figcaption>{caption}</figcaption></figure>' for caption, body in screens if caption.split(',')[0] in names) + '</div>'

page = f'''<!DOCTYPE html><html lang="en"><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><title>SyncBridge on the phone: a default to tweak</title><style>{CSS}</style><body>
<div class="intro"><h2>SyncBridge on the phone: a default to tweak</h2><p>One fixed bar at the bottom. Home is where you start things, and its header is the only big shape: violet while your Mac is there, grey when it’s away. Files and Clipboard are plain lists.</p></div>
<h3>Home and moving around</h3><p>The buttons that turned into tabs are gone, and so is the pill that led back. The laptop is smaller and shares Home with the two things you do most.</p>{wall(["Home"])}
<h3>Files</h3><p>One list, newest first, with an arrow for the direction. No papers, no slot. An offer is the one thing that’s allowed to be loud.</p>{wall(["Files"])}
<h3>Clipboard and Settings</h3><p>The same two blocks as now, stacked without the slanted edge.</p>{wall(["Clipboard", "Settings"])}
<h3>Connect, as it is today</h3><p>Not changed. Here so you can see the whole app together.</p>{wall(["Connect"])}
</body></html>'''
open(os.path.join(here, 'default.html'), 'w').write(page)
print(len(screens), 'screens in default.html')
