"""Sending from outside the app without opening the app: a small sheet over whatever you were in,
"Send to Mac" in the text selection menu, and the page that keeps SyncBridge running in the
background. Pictures to approve before anything is built. Writes round9.html.
Run: python3 round9.py"""
import os
from round8 import *  # The parts of the earlier rounds.

def behind(inner=''):
    """Some other app, dimmed, so it's clear that SyncBridge didn't take over the screen."""
    return f'<div class="a" style="inset:0;background:linear-gradient(#F4F2FA,#E4DEF3)"></div>{inner}<div class="a" style="inset:0;background:#1D183359"></div>'
PHOTOS = ''.join(f'<div class="a" style="left:{16 + (i % 3) * 128}px;top:{96 + (i // 3) * 128}px;width:120px;height:120px;border-radius:14px;background:{c}"></div>' for i, c in enumerate(['#CFC6EC', '#B9A4FF', '#DDD6F3', '#9B7BFF', '#E6DEFF', '#C9BFEA', '#DDD6F3', '#B9A4FF', '#CFC6EC']))
ARTICLE = f'<div class="a" style="left:28px;right:28px;top:96px;color:{INK};line-height:1.7"><p style="font-size:22px;line-height:1.3">Trains to the coast this summer</p><p style="margin-top:14px;opacity:.75">The early service leaves at 7:12 and reaches the harbour before nine. <span style="background:#B9A4FF88;border-radius:4px;padding:2px 0">Platform 4, coach C, seats 41 and 42.</span> Bring the booking code, since the gates don’t open without it.</p></div>'

def sheet(inner):
    return f'<div class="a" style="left:10px;right:10px;bottom:10px;border-radius:38px;background:#fff;padding:22px 22px 20px;box-shadow:0 -10px 40px #1D183333">{inner}</div>'
TO = f'<div style="display:flex;align-items:center;gap:10px;margin-bottom:16px"><b class="dot" style="width:40px;height:40px;background:{SOFT}">{laptop(26, INK, VIOLET, lit=False)}</b><div style="line-height:1.25">Manish’s Mac<br><span style="font-size:13px;color:{MUTE}">{{state}}</span></div></div>'
def going(drawing, name, detail, share=None, done=False):
    line = f'<i class="bar"><i style="width:{share}%"></i></i>' if share else ''
    return f'<div style="display:flex;align-items:center;gap:14px;min-height:60px">{art(drawing, 32, VIOLET)}<div class="words"><p>{name}</p><span>{detail}</span>{line}</div>{icon("check", 20, VIOLET) if done else ""}</div>'

nine = []
def screen(caption, body, back='#F4F2FA'): nine.append((caption, f'<div class="ph" style="background:{back}">{body}</div>'))

screen('Sharing two photos', f'''{behind(PHOTOS)}{sheet(TO.format(state="Sending 2 files") + going("image", "Beach.jpg", "2.4 of 3.8 MB", 63) + going("image", "Harbour.jpg", "Next") + '<div style="margin-top:14px">' + pill("Stop", SOFT, DEEP, "width:100%") + '</div>')}{status(INK)}''')
screen('Once they’re there', f'''{behind(PHOTOS)}{sheet(TO.format(state="Both arrived") + going("image", "Beach.jpg", "On your Mac", done=True) + going("image", "Harbour.jpg", "On your Mac", done=True))}{status(INK)}''')
screen('When your Mac is away', f'''{behind(PHOTOS)}{sheet(TO.format(state="Away") + f'<p style="font-size:20px">Nothing was sent</p><p style="color:{MUTE};margin-top:4px">It’s asleep, or on another network. Nothing is kept for later.</p>' + '<div style="display:flex;gap:10px;margin-top:18px">' + pill("Close", SOFT, DEEP, "flex:1") + pill("Try again", VIOLET, WHITE, "flex:1") + '</div>')}{status(INK)}''')

# Selected text: one more entry in Android's own little menu, next to Copy.
MENU = f'<div class="a" style="left:54px;top:214px;height:48px;border-radius:24px;background:#fff;box-shadow:0 8px 24px #1D183340;display:flex;align-items:center;padding:0 6px;font-size:14px;font-weight:500;color:{INK}"><span style="padding:0 14px">Copy</span><span style="padding:0 14px">Share</span><span style="padding:0 14px;color:{VIOLET}">Send to Mac</span></div>'
screen('Selecting text in any app', f'''<div class="a" style="inset:0;background:#F4F2FA"></div>{ARTICLE}{MENU}{status(INK)}''')
screen('After “Send to Mac”', f'''{behind(ARTICLE)}{sheet(TO.format(state="Ready to paste there") + f'<p style="font-size:18px;line-height:1.4">Platform 4, coach C, seats 41 and 42.</p>')}{status(INK)}''')

# The page that keeps the helper alive. Each line says whether it's done.
def step(done, title, detail, button):
    end = icon('check', 22, VIOLET) if done else pill(button, VIOLET, WHITE, 'height:40px;padding:0 16px;font-size:14px')
    return f'<div class="row" style="min-height:92px;padding:10px 0"><div class="words"><p style="white-space:normal">{title}</p><span>{detail}</span></div>{end}</div>'
screen('Keeping it running', f'''<div class="chip" style="gap:8px">{icon("caret", 22, INK, 180)}<div style="flex:1;font-size:17px">Settings</div></div>
<div class="body" style="top:118px;bottom:0"><h1 style="font-size:27px">Keep SyncBridge running</h1><p style="color:{MUTE};margin:8px 0 14px">So files and copied text from your Mac arrive while the app is closed. Some phones stop apps to save battery, and this one needs telling.</p>
{step(True, "Run in the background", "Allowed", "")}{step(False, "Don’t put it to sleep", "Android asks once. It costs a little battery.", "Allow")}{step(False, "Let it start by itself", "On this phone it’s under Autostart, in the phone’s own settings.", "Open")}</div>{status(INK)}''', WHITE)

def wall(first, last):
    return '<div class="wall">' + ''.join(f'<figure><div class="frame">{body}</div><figcaption>{caption}</figcaption></figure>' for caption, body in nine[first:last]) + '</div>'

page = f'''<!DOCTYPE html><html lang="en"><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><title>SyncBridge on the phone: sending from outside the app</title><style>{CSS}</style><body>
<div class="intro"><h2>Sending from outside the app</h2><p>Pictures only, to approve before anything is built.</p></div>
<h3>Sharing a file</h3><p>The app doesn’t open. A small sheet comes up over the app you’re sharing from, shows the files on their way, and goes away by itself once they’ve arrived.</p>{wall(0, 3)}
<h3>“Send to Mac” on selected text</h3><p>Select text anywhere and it’s in Android’s own little menu, next to Copy. It goes straight to your Mac, ready to paste, without touching this phone’s clipboard. The same small sheet confirms it.</p>{wall(3, 5)}
<h3>Keeping it running</h3><p>A page in Settings with what this phone needs so the helper isn’t stopped. Each line shows whether it’s done.</p>{wall(5, 6)}
</body></html>'''
open(os.path.join(here, 'round9.html'), 'w').write(page)
print(len(nine), 'screens in round9.html')
