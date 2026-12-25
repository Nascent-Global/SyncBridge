"""Home as a page about the connected computer, in the manner of fastfetch: its drawing on one
side, what it is and how it's doing on the other, and a row of the app's colours at the end.
Pictures to choose from before the app changes. Writes round6.html. Run: python3 round6.py"""
import os
from round5 import *  # The parts of the earlier rounds.

# What the computer says about itself. Made up here. In the app only what it really reports.
FACTS = [
    ('OS', 'macOS 27.3', None), ('Model', 'MacBook Air, 13-inch', None), ('Chip', 'Apple M3', None),
    ('Memory', '9.2 of 16 GB', 58), ('Disk', '212 GB free of 494', 57), ('Battery', '84%, charging', 84),
    ('Uptime', '3 days, 4 hours', None), ('Wi‑Fi', 'Home, 5 GHz', None), ('Address', '192.168.1.9', None),
    ('Link', 'Fast. 3.4 MB a second last time', None), ('SyncBridge', '1.0', None),
]
PALETTE = [INK, DEEP, VIOLET, '#9B7BFF', PALE, SOFT]

def facts(key, value, track, size=15, gap=30, key_width=96, dim=False):
    """Two columns: the names in violet, the values beside them. A few have a thin bar."""
    rows = ''
    for name, text, share in FACTS:
        bar = f'<i style="display:block;height:3px;border-radius:2px;background:{track};margin-top:4px;width:150px"><i style="display:block;height:3px;border-radius:2px;background:{key};width:{share}%"></i></i>' if share else ''
        rows += f'<div style="display:flex;min-height:{gap}px;font-size:{size}px;opacity:{.45 if dim else 1}"><span style="width:{key_width}px;flex:none;color:{key};font-weight:500">{name}</span><span style="color:{value};flex:1">{text}{bar}</span></div>'
    return rows
def swatches(size=22): return '<div style="display:flex;gap:6px">' + ''.join(f'<i style="width:{size}px;height:{size}px;border-radius:7px;background:{color};border:1px solid #1D183322"></i>' for color in PALETTE) + '</div>'

six = []
def screen(caption, body, back=WHITE): six.append((caption, f'<div class="ph" style="background:{back}">{body}</div>'))

# 1. In the app's own clothes: the violet header holds the drawing and the name, the facts follow.
def top(lit=True):
    ground, text = (VIOLET, WHITE) if lit else (GREY, INK)
    drawing = laptop(124, '#E6DEFF', '#8A6BF0', WHITE) if lit else laptop(124, '#6E678C', '#DAD3EF', lit=False)
    state = ('Connected', 'for 2 hours, 14 minutes') if lit else ('Away', 'last here 12 minutes ago')
    buttons = pill('Disconnect', '#ffffff24' if lit else '#1D18331F', text, 'height:34px;padding:0 14px;font-size:13px')
    if not lit: buttons = pill('Try again', INK, WHITE, 'height:34px;padding:0 14px;font-size:13px') + buttons
    return f'''<div class="a" style="inset:0 0 auto 0;height:300px;background:{ground};clip-path:polygon(0 0,100% 0,100% 206px,0 276px)"></div>
<div class="a" style="inset:0 0 auto 0;height:300px;background:{'#EFEBFB' if lit else '#E9E6F1'};clip-path:polygon(0 283px,100% 213px,100% 220px,0 290px)"></div>
<div class="a" style="right:24px;top:56px">{icon("settings", 24, text)}</div>
<div class="a" style="left:28px;top:78px">{drawing}</div>
<div class="a" style="left:172px;top:70px;color:{text}"><p style="font-size:22px;letter-spacing:-.01em">Manish’s Mac</p><i style="display:block;width:150px;height:2px;background:{text};opacity:.35;margin:6px 0 8px"></i><p style="font-weight:500">{state[0]}</p><p style="font-size:13px;opacity:.78">{state[1]}</p><div style="display:flex;gap:6px;margin-top:10px">{buttons}</div></div>{status(text)}'''
screen('1. In the app’s own style', f'''{top()}<div class="body" style="top:306px">{facts(VIOLET, INK, SOFT)}<div style="margin-top:14px">{swatches()}</div></div>{bar("Home")}''')
screen('1. When the Mac is away', f'''{top(False)}<div class="body" style="top:306px">{facts("#6E678C", INK, "#E9E6F1", dim=True)}<div style="margin-top:14px;opacity:.45">{swatches()}</div></div>{bar("Home")}''')

# 2. Closer to the terminal it comes from: one dark panel, the drawing at the left, the facts at the right.
PANEL = f'''<div class="a" style="left:14px;right:14px;top:56px;height:590px;border-radius:30px;background:{INK};color:#E6DEFF;padding:22px 18px">
<div style="display:flex;gap:14px"><div style="flex:none;width:96px">{laptop(96, '#E6DEFF', VIOLET, '#B9A4FF')}<div style="margin-top:14px;display:grid;grid-template-columns:repeat(3,22px);gap:6px">{''.join(f'<i style="width:22px;height:22px;border-radius:7px;background:{color};border:1px solid #ffffff33"></i>' for color in PALETTE)}</div></div>
<div style="flex:1;min-width:0"><p style="font-size:19px;color:#fff">Manish’s Mac</p><p style="letter-spacing:.2em;color:#9B7BFF;line-height:1;margin:2px 0 10px">············</p>{facts('#B9A4FF', '#fff', '#ffffff24', size=13.5, gap=42, key_width=88)}</div></div></div>'''
screen('2. Closer to the terminal', f'''{PANEL}<div class="a" style="left:24px;right:24px;top:664px;display:flex;align-items:center;gap:10px"><div style="flex:1;line-height:1.3"><b style="font-weight:500">Connected</b><br><span style="font-size:13px;color:{MUTE}">for 2 hours, 14 minutes</span></div>{pill("Disconnect", SOFT, RED, "height:42px;padding:0 16px;font-size:14px")}<b class="dot" style="width:42px;height:42px;background:{SOFT}">{icon("settings", 21, DEEP)}</b></div>{bar("Home")}{status(INK)}''')

def wall(prefix):
    return '<div class="wall">' + ''.join(f'<figure><div class="frame">{body}</div><figcaption>{caption}</figcaption></figure>' for caption, body in six if caption.startswith(prefix)) + '</div>'

page = f'''<!DOCTYPE html><html lang="en"><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><title>SyncBridge on the phone: Home as a fetch screen</title><style>{CSS}</style><body>
<div class="intro"><h2>Home as a page about your Mac</h2><p>Like fastfetch: the computer’s drawing on one side, what it is and how it’s doing on the other, and the app’s colours in a row at the end. Pictures only. The facts are made up here.</p></div>
<h3>1. In the app’s own style</h3><p>The violet header carries the drawing, the name and Disconnect. The facts follow in two columns, with thin bars for memory, disk and battery.</p>{wall("1.")}
<h3>2. Closer to the terminal</h3><p>One dark panel with the drawing and the colours at the left and the facts at the right, as fastfetch lays it out. How things stand, Disconnect and Settings sit under it.</p>{wall("2.")}
</body></html>'''
open(os.path.join(here, 'round6.html'), 'w').write(page)
print(len(six), 'screens in round6.html')
