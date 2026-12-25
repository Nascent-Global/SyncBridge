"""Round three of the phone's look, as pictures to approve before the app changes: Files as one
screen with no split, and Clipboard with icons on the cards instead of buttons. Writes
round3.html. Run: python3 round3.py"""
import math, os
from round2 import *  # The parts of the first two rounds.

EXTRA['copy'] = 'M216,32H88a8,8,0,0,0-8,8V80H40a8,8,0,0,0-8,8V216a8,8,0,0,0,8,8H168a8,8,0,0,0,8-8V176h40a8,8,0,0,0,8-8V40A8,8,0,0,0,216,32ZM160,208H48V96H160Zm48-48H176V88a8,8,0,0,0-8-8H96V48H208Z'
EXTRA['trash'] = 'M216,48H176V40a24,24,0,0,0-24-24H104A24,24,0,0,0,80,40v8H40a8,8,0,0,0,0,16h8V208a16,16,0,0,0,16,16H192a16,16,0,0,0,16-16V64h8a8,8,0,0,0,0-16ZM96,40a8,8,0,0,1,8-8h48a8,8,0,0,1,8,8v8H96Zm96,168H64V64H192ZM112,104v64a8,8,0,0,1-16,0V104a8,8,0,0,1,16,0Zm48,0v64a8,8,0,0,1-16,0V104a8,8,0,0,1,16,0Z'

# The send button, and small papers floating in an arc over it. Flick one up, or tap the button.
BUTTON_Y = 775
SEND3 = f'<div class="a" style="left:172px;top:{BUTTON_Y-34}px;width:68px;height:68px;border-radius:34px;background:{VIOLET};box-shadow:0 10px 24px #3A249455;display:flex;align-items:center;justify-content:center">{icon("send", 30, WHITE)}</div>'
def arc(drawings=('file-text', 'image', 'film-strip', 'music-notes', 'folder'), reach=118):
    papers = ''
    for i, drawing in enumerate(drawings):
        # Spread evenly from the left of the button, over its top, to its right.
        angle = math.radians(-152 + i * (124 / (len(drawings) - 1)))
        x, y = 206 + reach * math.cos(angle), BUTTON_Y + reach * math.sin(angle)
        papers += paper(drawing, 46, math.degrees(angle) + 90, x, y, '#E6DEFF', VIOLET)
    return papers + SEND3

def small_slot(y, peek, drawing=None):
    """Only the slot itself, with no words around it."""
    inside = f'<div style="position:absolute;left:0;right:0;bottom:10px;display:flex;justify-content:center">{art(drawing, 40, VIOLET)}</div>' if drawing else ''
    return f'''<div class="a" style="left:158px;top:{y+6}px;width:96px;height:{peek}px;border-radius:0 0 16px 16px;background:#E9E3FB;border:1.5px solid #B9A4FF;border-top:0">{inside}</div>
<div class="a" style="left:140px;top:{y}px;width:132px;height:12px;border-radius:6px;background:{INK}"><i style="position:absolute;right:5px;top:3px;width:6px;height:6px;border-radius:3px;background:#B9A4FF"></i></div>'''

three = []
def screen(caption, body, back=WHITE): three.append((caption, f'<div class="ph" style="background:{back}">{body}</div>'))

HISTORY = item('image', 'Beach.jpg', '2.4 of 3.8 MB', 'close', bar=63) + item('folder', 'Trip', '3 files, saved in Download', 'check', up=False) + item('file-text', 'Tickets.pdf', 'Arrived on your Mac', 'check') + item('file-text', 'Notes.docx', 'Your Mac went away', 'retry', bad=True)

# Files: one screen. The slot on top, what moved in the middle, the papers and the button below.
screen('Files', f'''{chip()}{small_slot(118, 22)}<div class="body" style="top:176px;bottom:300px">{HISTORY}</div>{arc()}{bar("Files")}{status(INK)}''')
screen('Files, something is arriving', f'''{chip()}{small_slot(118, 64, "image")}<div class="body" style="top:214px;bottom:300px">{item('image', 'Sunset.jpg', '1.1 of 2.4 MB', 'close', up=False, bar=46)}{item('folder', 'Trip', '3 files, saved in Download', 'check', up=False)}{item('file-text', 'Tickets.pdf', 'Arrived on your Mac', 'check')}</div>{arc()}{bar("Files")}{status(INK)}''')
screen('Files, your Mac offers something', f'''{chip()}{small_slot(118, 64, "folder")}
<div class="body" style="top:214px;bottom:300px"><div class="row" style="height:84px">{art("folder", 32, VIOLET)}<div class="words"><p>Trip</p><span>3 files, 2.5 MB</span></div>{pill("No", SOFT, DEEP, "height:40px;padding:0 16px;font-size:14px")}{pill("Take it", VIOLET, WHITE, "height:40px;padding:0 16px;font-size:14px")}</div>{item('file-text', 'Tickets.pdf', 'Arrived on your Mac', 'check')}{item('image', 'Beach.jpg', 'Arrived on your Mac', 'check')}</div>{arc()}{bar("Files")}{status(INK)}''')
screen('Files, nothing yet', f'''{chip()}{small_slot(118, 22)}<div class="a" style="left:40px;right:40px;top:330px;text-align:center;color:{MUTE}">What you send and receive is listed here</div>{arc()}{bar("Files")}{status(INK)}''')

# Clipboard: sync and clear stay at the top. Cards have two icons at the side and no buttons.
def card3(mac, text, when):
    back, drawing = (PALE, 'laptop') if mac else (SOFT, 'device-mobile')
    icons = f'<div style="display:flex;gap:4px;flex:none"><b class="dot" style="width:40px;height:40px">{icon("copy", 20, DEEP)}</b><b class="dot" style="width:40px;height:40px">{icon("send", 20, DEEP)}</b></div>'
    return f'<div style="background:{back};border-radius:22px;padding:14px 10px 14px 16px;margin-bottom:10px;display:flex;align-items:center;gap:10px"><div style="flex:1;min-width:0"><div style="display:flex;align-items:center;gap:6px;font-size:12px;color:{MUTE}">{art(drawing, 18, VIOLET)}{when}</div><p style="font-size:16px;font-weight:500;margin-top:6px;line-height:1.35">{text}</p></div>{icons}</div>'
def top(on):
    """Always there, also when the list is scrolled."""
    return f'<div class="a" style="left:24px;right:24px;top:108px;height:60px;display:flex;align-items:center;gap:12px;border-bottom:1px solid {LINE}">{toggle(on)}<span style="flex:1;font-weight:500">Sync</span><span class="btn" style="height:38px;padding:0 14px;gap:6px;font-size:14px;background:{SOFT};color:{DEEP}">{icon("trash", 17, DEEP)}Clear</span></div>'
CARDS = card3(False, "See you at the station at six", "Just now") + card3(True, "Dinner at 7, Rua das Flores 12", "5 min ago") + card3(True, "https://example.com/tickets", "40 min ago") + card3(False, "Gate B12, boarding 18:40", "2 h ago") + card3(True, "Meeting notes: move the launch to Thursday, and ask Asha about the banner", "2 h ago")
screen('Clipboard, sync on', f'''{chip()}{top(True)}<div class="body" style="top:182px">{CARDS}</div>{bar("Clipboard")}{status(INK)}''')
screen('Clipboard, sync off', f'''{chip()}{top(False)}<div class="body" style="top:182px">{CARDS}</div>{bar("Clipboard")}{status(INK)}''')

def wall(names):
    return '<div class="wall">' + ''.join(f'<figure><div class="frame">{body}</div><figcaption>{caption}</figcaption></figure>' for caption, body in three if caption.split(',')[0] in names) + '</div>'

page = f'''<!DOCTYPE html><html lang="en"><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><title>SyncBridge on the phone: round three, for approval</title><style>{CSS}</style><body>
<div class="intro"><h2>Round three, for your approval</h2><p>Pictures only. The app stays as it is until you say yes. Alerts is left for later, and Home and Settings are as in round two.</p></div>
<h3>Files</h3><p>One screen, no split and no labels. The slot alone on top, what moved in the middle, and small papers in an arc over the send button. Flick a paper up, or tap the button.</p>{wall(["Files"])}
<h3>Clipboard</h3><p>Sync and Clear stay at the top while the list scrolls. Cards have no buttons: a copy icon and a send icon sit at the side of every card, whether sync is on or off. Darker cards are from your Mac, lighter ones from this phone.</p>{wall(["Clipboard"])}
</body></html>'''
open(os.path.join(here, 'round3.html'), 'w').write(page)
print(len(three), 'screens in round3.html')
