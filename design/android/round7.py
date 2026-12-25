"""A file from the computer arrives in a speech bubble under the slot, and a setting takes files
without asking. Pictures to approve before the app changes. Writes round7.html.
Run: python3 round7.py"""
import os
from round6 import *  # The parts of the earlier rounds.

def bubble(y, inner):
    """A rounded rectangle with a small tail that points up at the slot: the computer is saying
    this. The darker lilac is the computer's colour, as on the Clipboard cards."""
    return f'''<div class="a" style="left:197px;top:{y-7}px;width:18px;height:18px;background:{PALE};transform:rotate(45deg);border-radius:4px"></div>
<div class="a" style="left:24px;right:24px;top:{y}px;border-radius:24px;background:{PALE};padding:16px 16px 16px 18px">{inner}</div>'''

def said(drawing, name, detail, end): return f'<div style="display:flex;align-items:center;gap:12px">{art(drawing, 34, VIOLET)}<div class="words"><p>{name}</p><span>{detail}</span></div>{end}</div>'
ANSWER = pill("No", WHITE, DEEP, "height:40px;padding:0 16px;font-size:14px") + pill("Take it", VIOLET, WHITE, "height:40px;padding:0 16px;font-size:14px")
def progress(share): return f'<i class="bar" style="background:#ffffff;margin-top:12px"><i style="width:{share}%"></i></i>'
REST = item('file-text', 'Tickets.pdf', 'Arrived on your Mac', 'check') + item('image', 'Beach.jpg', 'Arrived on your Mac', 'check')

seven = []
def screen(caption, body, back=WHITE): seven.append((caption, f'<div class="ph" style="background:{back}">{body}</div>'))

screen('Files, your Mac offers something', f'''{chip()}{small_slot(118, 26)}{bubble(172, said("folder", "Trip", "3 files, 2.5 MB", ANSWER))}
<div class="body" style="top:262px;bottom:280px">{REST}</div>{stack()}{bar("Files")}{status(INK)}''')
screen('Files, it’s arriving', f'''{chip()}{small_slot(118, 26)}{bubble(172, said("folder", "Trip", "1.1 of 2.5 MB", icon("close", 18, INK)) + progress(44))}
<div class="body" style="top:278px;bottom:280px">{REST}</div>{stack()}{bar("Files")}{status(INK)}''')
screen('Files, once it’s here', f'''{chip()}{small_slot(118, 22)}<div class="body" style="top:176px;bottom:280px">{item('folder', 'Trip', '3 files, saved in Download', 'check', up=False)}{REST}</div>{stack()}{bar("Files")}{status(INK)}''')

def switch_row(title, detail, on): return f'<div class="row" style="height:78px"><div class="words"><p style="font-weight:400;white-space:normal">{title}</p><span>{detail}</span></div>{toggle(on)}</div>'
screen('Settings', f'''<div class="chip" style="gap:8px">{icon("caret", 22, INK, 180)}<div style="flex:1;font-size:17px">Settings</div></div>
<div class="body" style="top:118px;bottom:0"><div style="display:flex;align-items:center;gap:16px;padding-bottom:22px;border-bottom:1px solid {LINE}">{laptop(92)}<div><p style="font-size:22px">Manish’s Mac</p><span style="color:{MUTE}">Connected</span></div></div>
<p style="margin-top:20px">Connect by itself</p>{choice(["Every time", "Ask first"], 0)}<p style="margin-top:14px">Look</p>{choice(["System", "Light", "Dark"], 0)}
{switch_row("Take files without asking", "Only from Manish’s Mac", True)}{setting("Received files", "Download, in the SyncBridge folder")}{setting("This phone’s name", "Manish’s Pixel")}{setting("About SyncBridge", "Version 1.0, free and open source")}</div>{status(INK)}''')

def wall(prefix):
    return '<div class="wall">' + ''.join(f'<figure><div class="frame">{body}</div><figcaption>{caption}</figcaption></figure>' for caption, body in seven if caption.startswith(prefix)) + '</div>'

page = f'''<!DOCTYPE html><html lang="en"><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><title>SyncBridge on the phone: the bubble, and taking files without asking</title><style>{CSS}</style><body>
<div class="intro"><h2>Receiving in a bubble, and taking files without asking</h2><p>Pictures only. The app stays as it is until you say yes.</p></div>
<h3>Files</h3><p>What your Mac sends appears in a speech bubble under the slot, with its tail pointing up at it. The bubble holds the question, then the progress. Once the file is here the bubble goes, and the file joins the list.</p>{wall("Files")}
<h3>Settings</h3><p>A switch that takes files from this Mac without asking. It belongs to this Mac only: after disconnecting, or with another computer, it’s off again.</p>{wall("Settings")}
</body></html>'''
open(os.path.join(here, 'round7.html'), 'w').write(page)
print(len(seven), 'screens in round7.html')
