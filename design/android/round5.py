"""What to do with Home, as pictures to choose from before the app changes. Files and Clipboard
took over sending, so Home needs a job of its own or it goes. Writes round5.html.
Run: python3 round5.py"""
import os
from round4 import *  # The parts of the earlier rounds.

def bar_with(tabs, on):
    items = ''.join(
        f'<div style="color:{VIOLET if name == on else "#4B4468"};font-weight:{500 if name == on else 400}"><i style="background:{PALE if name == on else "none"}">{glyph(23, VIOLET if name == on else "#4B4468")}</i>{name}</div>'
        for glyph, name in tabs)
    return f'<div class="tabs">{items}</div><div class="gesture" style="background:{INK}"></div>'
def tab(name): return lambda size, color: icon(name, size, color)
REST = [(tab('files'), 'Files'), (tab('clipboard'), 'Clipboard'), (tab('notifications'), 'Alerts'), (tab('trackpad'), 'Remote')]
# The first tab is the computer itself, so it carries the computer's drawing and is called by what it is.
WITH_MAC = [(lambda size, color: art('laptop', size, color), 'Mac')] + REST

def plain_chip(state='Connected'):
    """Without the settings icon: settings moved in with the computer."""
    return f'<div class="chip"><b style="background:{SOFT}">{laptop(30, INK, VIOLET, lit=False)}</b><div style="flex:1">Manish’s Mac<br><span>{state}</span></div></div>'

def mac_header(lit=True):
    ground, text = (VIOLET, WHITE) if lit else (GREY, INK)
    drawing = laptop(150, '#E6DEFF', '#8A6BF0', WHITE) if lit else laptop(150, '#6E678C', '#DAD3EF', lit=False)
    buttons = pill('Disconnect', '#ffffff24' if lit else '#1D18331F', text, 'height:40px;font-size:14px')
    if not lit: buttons = pill('Try again', INK, WHITE, 'height:40px;font-size:14px') + buttons
    return f'''<div class="a" style="inset:0 0 auto 0;height:330px;background:{ground};clip-path:polygon(0 0,100% 0,100% 232px,0 302px)"></div>
<div class="a" style="inset:0 0 auto 0;height:330px;background:{'#EFEBFB' if lit else '#E9E6F1'};clip-path:polygon(0 309px,100% 239px,100% 246px,0 316px)"></div>
<div class="a" style="left:28px;top:70px">{drawing}</div>
<div class="a" style="right:24px;top:84px;display:flex;flex-direction:column;align-items:flex-end;gap:8px">{buttons}</div>
<div class="a" style="left:28px;top:178px;color:{text}"><h1>{"Manish’s Mac" if lit else "Manish’s Mac is away"}</h1><p style="margin-top:2px;opacity:.78">{"Connected on the same Wi‑Fi" if lit else "It’s asleep, or on another network"}</p></div>{status(text)}'''

SETTINGS = f'''<p>Connect by itself</p>{choice(["Every time", "Ask first"], 0)}<p style="margin-top:14px">Look</p>{choice(["System", "Light", "Dark"], 0)}
{setting("Received files", "Download, in the SyncBridge folder")}{setting("This phone’s name", "Manish’s Pixel")}{setting("About SyncBridge", "Version 1.0, free and open source")}'''

five = []
def screen(caption, body, back=WHITE): five.append((caption, f'<div class="ph" style="background:{back}">{body}</div>'))

# A: Home becomes the computer's own page, with the settings in it.
screen('A. The Mac tab', f'''{mac_header()}<div class="body" style="top:336px">{SETTINGS}</div>{bar_with(WITH_MAC, "Mac")}''')
screen('A. The Mac tab, away', f'''{mac_header(False)}<div class="body" style="top:336px">{SETTINGS}</div>{bar_with(WITH_MAC, "Mac")}''')
screen('A. Files, without the settings icon', f'''{plain_chip()}{small_slot(118, 22)}<div class="body" style="top:176px;bottom:280px">{HISTORY}</div>{stack()}{bar_with(WITH_MAC, "Files")}{status(INK)}''')

# B: no Home at all. The app opens on Files, and the computer is one tap on its name away.
SHEET = f'''<div class="a" style="inset:0;background:#1D183373;z-index:6"></div>
<div class="a" style="left:10px;right:10px;bottom:10px;z-index:7;border-radius:38px;background:#fff;padding:30px 26px 22px;text-align:center"><div style="display:inline-block">{laptop(150)}</div>
<p style="font-size:26px;margin-top:14px">Manish’s Mac</p><p style="color:{MUTE}">Connected on the same Wi‑Fi</p>
<div style="display:flex;gap:10px;margin-top:22px">{pill("Settings", SOFT, DEEP, "flex:1;height:52px")}{pill("Disconnect", SOFT, RED, "flex:1;height:52px")}</div></div>'''
screen('B. No Home: the app opens on Files', f'''{plain_chip()}{small_slot(118, 22)}<div class="body" style="top:176px;bottom:280px">{HISTORY}</div>{stack()}{bar_with(REST, "Files")}{status(INK)}''')
screen('B. Tapping the Mac at the top', f'''{plain_chip()}{small_slot(118, 22)}<div class="body" style="top:176px;bottom:280px">{HISTORY}</div>{stack()}{bar_with(REST, "Files")}{status(INK)}{SHEET}''')

def wall(prefix):
    return '<div class="wall">' + ''.join(f'<figure><div class="frame">{body}</div><figcaption>{caption}</figcaption></figure>' for caption, body in five if caption.startswith(prefix)) + '</div>'

page = f'''<!DOCTYPE html><html lang="en"><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><title>SyncBridge on the phone: what to do with Home</title><style>{CSS}</style><body>
<div class="intro"><h2>What to do with Home</h2><p>Files and Clipboard now start everything themselves, so Home only repeats them. It needs a job nobody else has, or it should go. Two ways, as pictures only.</p></div>
<h3>A. Home becomes the Mac’s own page</h3><p>The first tab is the computer: how things stand, Disconnect, and every setting. The separate Settings page goes, and so does the settings icon on every other screen.</p>{wall("A.")}
<h3>B. No Home at all</h3><p>Four tabs, and the app opens on Files. The Mac’s name at the top of every screen is the way to it: a tap brings up a small sheet with Settings and Disconnect.</p>{wall("B.")}
</body></html>'''
open(os.path.join(here, 'round5.html'), 'w').write(page)
print(len(five), 'screens in round5.html')
