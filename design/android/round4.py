"""Round four of the phone's look, as pictures to approve before the app changes: three compact
papers tucked behind the send button, and a Clipboard whose controls sit in the top row. Writes
round4.html. Run: python3 round4.py"""
import os
from round3 import *  # The parts of the earlier rounds.

EXTRA['sync'] = 'M224,48V96a8,8,0,0,1-8,8H168a8,8,0,0,1,0-16h28.69L182.06,73.37a79.56,79.56,0,0,0-56.13-23.43h-.45A79.52,79.52,0,0,0,69.59,72.71,8,8,0,0,1,58.41,61.27a96,96,0,0,1,135,.79L208,76.69V48a8,8,0,0,1,16,0ZM186.41,183.29a80,80,0,0,1-112.47-.66L59.31,168H88a8,8,0,0,0,0-16H40a8,8,0,0,0-8,8v48a8,8,0,0,0,16,0V179.31l14.63,14.63A95.43,95.43,0,0,0,130,222.06h.53a95.36,95.36,0,0,0,67.07-27.33,8,8,0,0,0-11.18-11.44Z'

def stack():
    """Three papers close together, standing behind the send button. Their lower part is hidden
    by it. Flick one up, or tap the button."""
    sides = paper('file-text', 60, -13, 206 - 38, 730, '#D9CFF5', VIOLET) + paper('image', 60, 13, 206 + 38, 730, '#D9CFF5', VIOLET)
    front = paper('film-strip', 68, 0, 206, 716, '#EBE5FB', VIOLET)
    # Nothing shows below the middle of the button.
    return f'<div class="a" style="left:0;right:0;top:0;height:{BUTTON_Y}px;overflow:hidden">{sides}{front}</div>{SEND3}'

four = []
def screen(caption, body, back=WHITE): four.append((caption, f'<div class="ph" style="background:{back}">{body}</div>'))

# Files: as in round three, with the three papers instead of the arc.
screen('Files', f'''{chip()}{small_slot(118, 22)}<div class="body" style="top:176px;bottom:280px">{HISTORY}</div>{stack()}{bar("Files")}{status(INK)}''')
screen('Files, a file is coming out', f'''{chip()}{small_slot(118, 70, "image")}<div class="body" style="top:220px;bottom:280px">{item('image', 'Sunset.jpg', '1.1 of 2.4 MB', 'close', up=False, bar=46)}{item('folder', 'Trip', '3 files, saved in Download', 'check', up=False)}{item('file-text', 'Tickets.pdf', 'Arrived on your Mac', 'check')}</div>{stack()}{bar("Files")}{status(INK)}''')
screen('Files, your Mac offers something', f'''{chip()}{small_slot(118, 70, "folder")}
<div class="body" style="top:220px;bottom:280px"><div class="row" style="height:84px">{art("folder", 32, VIOLET)}<div class="words"><p>Trip</p><span>3 files, 2.5 MB</span></div>{pill("No", SOFT, DEEP, "height:40px;padding:0 16px;font-size:14px")}{pill("Take it", VIOLET, WHITE, "height:40px;padding:0 16px;font-size:14px")}</div>{item('file-text', 'Tickets.pdf', 'Arrived on your Mac', 'check')}{item('image', 'Beach.jpg', 'Arrived on your Mac', 'check')}</div>{stack()}{bar("Files")}{status(INK)}''')

# Clipboard: each card has one icon. Send for what this phone copied, copy for what the Mac did.
def card4(mac, text, when):
    back, drawing, glyph = (PALE, 'laptop', 'copy') if mac else (SOFT, 'device-mobile', 'send')
    return f'<div style="background:{back};border-radius:22px;padding:14px 8px 14px 16px;margin-bottom:10px;display:flex;align-items:center;gap:10px"><div style="flex:1;min-width:0"><div style="display:flex;align-items:center;gap:6px;font-size:12px;color:{MUTE}">{art(drawing, 18, VIOLET)}{when}</div><p style="font-size:16px;font-weight:500;margin-top:6px;line-height:1.35">{text}</p></div><b class="dot">{icon(glyph, 21, DEEP)}</b></div>'
CARDS4 = card4(False, "See you at the station at six", "Just now") + card4(True, "Dinner at 7, Rua das Flores 12", "5 min ago") + card4(True, "https://example.com/tickets", "40 min ago") + card4(False, "Gate B12, boarding 18:40", "2 h ago") + card4(True, "Meeting notes: move the launch to Thursday, and ask Asha about the banner", "2 h ago")

def header(sync_on):
    """Sync and Clear live in the top row, next to Settings. No row of their own."""
    sync = f'<b class="dot" style="width:40px;height:40px;background:{VIOLET if sync_on else "none"};border:{"0" if sync_on else "1.5px solid #1D183340"}">{icon("sync", 20, WHITE if sync_on else MUTE)}</b>'
    return f'<div class="chip" style="gap:10px"><b style="background:{SOFT}">{laptop(30, INK, VIOLET, lit=False)}</b><div style="flex:1">Manish’s Mac<br><span>Connected</span></div>{sync}<b class="dot" style="width:40px;height:40px;border-radius:20px">{icon("trash", 21, INK)}</b>{icon("settings", 24, INK)}</div>'
screen('Clipboard, sync on', f'''{header(True)}<div class="body" style="top:116px">{CARDS4}</div>{bar("Clipboard")}{status(INK)}''')
screen('Clipboard, sync off', f'''{header(False)}<div class="body" style="top:116px">{CARDS4}</div>{bar("Clipboard")}{status(INK)}''')

# Another way to place them: one small capsule floating over the bar, like the send button in Files.
CAPSULE = f'<div class="a" style="left:116px;bottom:108px;width:180px;height:52px;border-radius:26px;background:{INK};color:#fff;box-shadow:0 10px 24px #1D183355;display:flex;align-items:center;padding:0 8px 0 10px;gap:8px">{toggle(True)}<span style="flex:1;font-size:14px;font-weight:500">Sync</span><i style="width:1px;height:22px;background:#ffffff33"></i><b class="dot" style="width:40px;height:40px">{icon("trash", 20, WHITE)}</b></div>'
screen('Clipboard, another way', f'''{chip()}<div class="body" style="top:116px">{CARDS4}</div>{CAPSULE}{bar("Clipboard")}{status(INK)}''')

def wall(names):
    return '<div class="wall">' + ''.join(f'<figure><div class="frame">{body}</div><figcaption>{caption}</figcaption></figure>' for caption, body in four if caption.split(',')[0] in names) + '</div>'

page = f'''<!DOCTYPE html><html lang="en"><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><title>SyncBridge on the phone: round four, for approval</title><style>{CSS}</style><body>
<div class="intro"><h2>Round four, for your approval</h2><p>Pictures only. The app stays as it is until you say yes.</p></div>
<h3>Files</h3><p>Three compact papers, close together, tucked behind the send button so their lower part is hidden. The slot on top works like a printer: when your Mac sends a file, the paper comes down out of it as the file arrives.</p>{wall(["Files"])}
<h3>Clipboard</h3><p>Sync and Clear are two icons in the top row next to Settings, so they take no row of their own. The sync icon is filled while sync is on. Each card has one icon: send on what this phone copied, copy on what your Mac copied. The third picture is another place for the two controls, if icons alone say too little.</p>{wall(["Clipboard"])}
</body></html>'''
open(os.path.join(here, 'round4.html'), 'w').write(page)
print(len(four), 'screens in round4.html')
