"""Round two of the phone's look, as pictures to approve before the app changes: Files with the
slot and the papers back, Clipboard and Alerts without their titles, and a switch that syncs the
clipboard. Writes round2.html. Run: python3 round2.py"""
import os
from default import *  # The colours, icons and small parts of the first round.

EXTRA['send'] = 'M227.32,28.68a16,16,0,0,0-15.66-4.08l-.15,0L19.57,82.84a16,16,0,0,0-2.49,29.8L102,154l41.3,84.87A15.86,15.86,0,0,0,157.74,248q.69,0,1.38-.06a15.88,15.88,0,0,0,14-11.51l58.2-191.94c0-.05,0-.1,0-.15A16,16,0,0,0,227.32,28.68ZM157.83,231.85l-.05.14,0-.07-40.06-82.3,48-48a8,8,0,0,0-11.31-11.31l-48,48L24.08,98.25l-.07,0,.14,0L216,40Z'
DEEP = '#3A2494'

TABS5 = [('house', 'Home'), ('files', 'Files'), ('clipboard', 'Clipboard'), ('notifications', 'Alerts'), ('trackpad', 'Remote')]
def bar(on, violet=False):
    """The same five tabs as in the app. Under Files it lies on violet."""
    ink, picked, patch, back, line = ('#E6DEFF', WHITE, '#ffffff2e', VIOLET, '#ffffff00') if violet else ('#4B4468', VIOLET, PALE, WHITE, LINE)
    items = ''.join(
        f'<div style="color:{picked if name == on else ink};font-weight:{500 if name == on else 400}"><i style="background:{patch if name == on else "none"}">{icon(glyph, 23, picked if name == on else ink)}</i>{name}</div>'
        for glyph, name in TABS5)
    return f'<div class="tabs" style="background:{back};border-top:1px solid {line}">{items}</div><div class="gesture" style="background:{WHITE if violet else INK}"></div>'

def way(text, up, color, back): return f'<span style="display:inline-flex;align-items:center;gap:8px;height:34px;padding:0 14px 0 10px;border-radius:17px;background:{back};color:{color}">{icon("up" if up else "down", 18, color)}{text}</span>'

def paper(name, w, turn, x, y, back, color):
    h = w * 1.23
    return f'<div class="a" style="left:{x-w/2}px;top:{y-h/2}px;width:{w}px;height:{h}px;transform:rotate({turn}deg);filter:drop-shadow(0 6px 10px #1D183344)"><svg style="position:absolute;inset:0" width="{w}" height="{h}" viewBox="0 0 78 96"><path d="M13 0H54L78 24V83A13 13 0 0 1 65 96H13A13 13 0 0 1 0 83V13A13 13 0 0 1 13 0Z" fill="{back}"/></svg><div class="a" style="inset:0;display:flex;align-items:center;justify-content:center">{art(name, w*.48, color)}</div></div>'

def slot(y, peek, drawing=None):
    """Where files from the computer come out. The paper is further out the more has arrived."""
    inside = f'<div style="position:absolute;left:0;right:0;bottom:{16 if peek > 60 else 6}px;display:flex;justify-content:center">{art(drawing, 54, VIOLET)}</div>' if drawing else ''
    return f'''<div class="a" style="left:142px;top:{y+7}px;width:128px;height:{peek}px;border-radius:0 0 20px 20px;background:#E9E3FB;border:1.5px solid #B9A4FF;border-top:0">{inside}</div>
<div class="a" style="left:122px;top:{y}px;width:168px;height:14px;border-radius:7px;background:{INK}"><i style="position:absolute;right:6px;top:4px;width:6px;height:6px;border-radius:3px;background:#B9A4FF"></i></div>'''

def ground(left, right):
    """The slanted edge, with the violet half under it."""
    return f'''<div class="a" style="inset:0;background:{VIOLET};clip-path:polygon(0 {left}px,100% {right}px,100% 100%,0 100%)"></div>
<div class="a" style="inset:0;background:#EFEBFB;clip-path:polygon(0 {left-14}px,100% {right-14}px,100% {right-7}px,0 {left-7}px)"></div>'''

SEND = f'<div class="a" style="left:172px;bottom:106px;width:68px;height:68px;border-radius:34px;background:#fff;box-shadow:0 10px 24px #1D183355;display:flex;align-items:center;justify-content:center">{icon("send", 30, VIOLET)}</div>'
def fan(y): return paper('file-text', 74, -13, 150, y + 8, '#E6DEFF', VIOLET) + paper('image', 74, 12, 262, y + 8, '#E6DEFF', VIOLET) + paper('film-strip', 84, 0, 206, y, WHITE, VIOLET)
def going(y, drawing, name, detail, done):
    fill = f'<i style="position:absolute;inset:0 {100-done}% 0 0;background:#ffffff33;border-radius:20px"></i>' if done else ''
    return f'<div class="a" style="left:16px;right:16px;top:{y}px;height:66px;border-radius:20px;background:#ffffff24;color:#fff;overflow:hidden">{fill}<div style="position:absolute;inset:0;display:flex;align-items:center;gap:14px;padding:0 18px">{art(drawing, 30, WHITE)}<div style="flex:1;line-height:1.3">{name}<br><span style="font-size:13px;color:#E6DEFF">{detail}</span></div>{icon("check" if not done else "close", 18, WHITE)}</div></div>'
def middle(y, inner, color=INK): return f'<div class="a" style="left:0;right:0;top:{y}px;text-align:center;color:{color}">{inner}</div>'

mine = []
def screen(caption, body, back=WHITE): mine.append((caption, f'<div class="ph" style="background:{back}">{body}</div>'))

# Files: no title and no button at the top. The slot is there instead, and the papers are back.
screen('Files', f'''{ground(500, 430)}{chip()}{middle(124, way("From your Mac", False, DEEP, SOFT))}{slot(186, 46)}
{middle(262, f'<p style="font-size:22px">Ready to receive</p><p style="color:{MUTE};margin-top:2px">Send a file from your Mac and it lands here</p>')}
{middle(514, way("Send to your Mac", True, WHITE, "#ffffff24"))}{fan(622)}{middle(694, "Flick a paper up, or tap the button", "#E6DEFF")}{SEND}{bar("Files", True)}{status(INK)}''')

screen('Files, your Mac offers something', f'''{ground(566, 496)}{chip()}{middle(124, way("From your Mac", False, DEEP, SOFT))}{slot(186, 118, "folder")}
{middle(330, f'<p style="font-size:24px">Trip</p><p style="color:{MUTE};margin-top:2px">3 files, 2.5 MB from your Mac</p><div style="display:flex;justify-content:center;gap:10px;margin-top:16px">{pill("No thanks", SOFT, DEEP)}{pill("Take it", VIOLET, WHITE)}</div>')}
{middle(578, way("Send to your Mac", True, WHITE, "#ffffff24"))}{fan(676)}{SEND}{bar("Files", True)}{status(INK)}''')

screen('Files, sending and receiving', f'''{ground(456, 386)}{chip()}{middle(124, way("From your Mac", False, DEEP, SOFT))}{slot(186, 88, "image")}
{middle(292, f'<p style="font-size:20px">Sunset.jpg</p><p style="color:{MUTE};margin-top:2px">1.1 of 2.4 MB</p>')}
{middle(470, way("Send to your Mac", True, WHITE, "#ffffff24"))}{going(522, "image", "Beach.jpg", "2.4 of 3.8 MB", 63)}{going(598, "file-text", "Tickets.pdf", "Arrived on your Mac", 0)}{SEND}{bar("Files", True)}{status(INK)}''')

# Clipboard: no title. One switch on top, and the cards are darker or lighter by device.
def card(mac, text, when, extra=''):
    back, who, drawing = (PALE, 'Your Mac', 'laptop') if mac else (SOFT, 'This phone', 'device-mobile')
    return f'<div style="background:{back};border-radius:24px;padding:16px 18px;margin-bottom:12px"><div style="display:flex;align-items:center;gap:8px;font-size:13px;color:{MUTE}">{art(drawing, 20, VIOLET)}<span style="flex:1">{who}</span>{when}</div><p style="font-size:16px;font-weight:500;margin-top:8px;line-height:1.35">{text}</p>{extra}</div>'
def toggle(on): return f'<i style="width:52px;height:32px;border-radius:16px;background:{VIOLET if on else "#1D183338"};display:flex;justify-content:{"flex-end" if on else "flex-start"};padding:4px;flex:none"><b style="width:24px;height:24px;border-radius:12px;background:#fff"></b></i>'
def sync(on, detail): return f'<div class="row" style="height:76px;border:0;margin-bottom:10px"><div class="words"><p>Sync the clipboard</p><span>{detail}</span></div>{toggle(on)}</div>'
CLEAR = f'<p style="text-align:center;margin-top:6px"><span style="color:{VIOLET};font-weight:500">Clear history</span><br><span style="font-size:13px;color:{MUTE}">Forgotten after 3 hours anyway</span></p>'
screen('Clipboard, sync on', f'''{chip()}<div class="body" style="top:112px">{sync(True, "Copy on one, paste on the other")}
{card(False, "See you at the station at six", "Just now")}{card(True, "Dinner at 7, Rua das Flores 12", "5 min ago")}{card(True, "https://example.com/tickets", "40 min ago")}{card(False, "Gate B12, boarding 18:40", "2 h ago")}{CLEAR}</div>{bar("Clipboard")}{status(INK)}''')
screen('Clipboard, sync off', f'''{chip()}<div class="body" style="top:112px">{sync(False, "Off. You send and copy each one yourself")}
{card(False, "See you at the station at six", "Not sent", '<div style="margin-top:12px">' + pill("Send to your Mac", VIOLET, WHITE, "height:42px;font-size:14px") + '</div>')}{card(True, "Dinner at 7, Rua das Flores 12", "5 min ago", '<div style="margin-top:12px">' + pill("Copy", WHITE, DEEP, "height:42px;font-size:14px") + '</div>')}{card(True, "https://example.com/tickets", "40 min ago", '<div style="margin-top:12px">' + pill("Copy", WHITE, DEEP, "height:42px;font-size:14px") + '</div>')}</div>{bar("Clipboard")}{status(INK)}''')

# Alerts: no title either. The question is the heading.
def app(letter, color, name, on=True): return f'<div class="row" style="height:64px;opacity:{1 if on else .55}"><b style="width:40px;height:40px;border-radius:12px;background:{color};color:#fff;display:flex;align-items:center;justify-content:center;font-weight:500;flex:none">{letter}</b><div class="words"><p style="font-weight:400">{name}</p></div>{toggle(on)}</div>'
screen('Alerts', f'''{chip()}<div class="body" style="top:112px"><h1 style="font-size:27px;margin:6px 0 10px">Who gets to ring on your Mac?</h1>
<div class="row" style="height:72px"><div class="words"><p>Show this phone’s alerts on your Mac</p><span>Android will ask for access to notifications</span></div>{toggle(True)}</div>
<div class="row" style="height:72px"><div class="words"><p>Only while this phone is locked</p><span>No doubles when you’re using it</span></div>{toggle(True)}</div>
<p class="label">Apps on this phone</p>{app("M", "#3A2494", "Messages")}{app("C", "#7C5CE0", "Calendar")}{app("M", "#A2386B", "Mail")}{app("B", "#1F6F5C", "Bank")}{app("G", "#8A8FA0", "Games", False)}</div>{bar("Alerts")}{status(INK)}''')

# Settings: only the name of the first choice changes.
def choice(names, on): return f'<div style="display:flex;background:{SOFT};border-radius:26px;padding:4px;margin:10px 0 8px">' + ''.join(f'<span class="btn" style="flex:1;padding:0 8px;{"background:" + VIOLET + ";color:#fff" if i == on else "color:" + DEEP}">{name}</span>' for i, name in enumerate(names)) + '</div>'
def setting(title, detail): return f'<div class="row" style="height:70px"><div class="words"><p style="font-weight:400">{title}</p><span>{detail}</span></div></div>'
screen('Settings', f'''<div class="chip" style="gap:8px">{icon("caret", 22, INK, 180)}<div style="flex:1;font-size:17px">Settings</div></div>
<div class="body" style="top:118px;bottom:0"><div style="display:flex;align-items:center;gap:16px;padding-bottom:22px;border-bottom:1px solid {LINE}">{laptop(92)}<div><p style="font-size:22px">Manish’s Mac</p><span style="color:{MUTE}">Connected</span></div></div>
<p style="margin-top:20px">Connect by itself</p>{choice(["Every time", "Ask first"], 0)}<p style="margin-top:14px">Look</p>{choice(["System", "Light", "Dark"], 0)}
{setting("Received files", "Download, in the SyncBridge folder")}{setting("This phone’s name", "Manish’s Pixel")}{setting("About SyncBridge", "Version 1.0, free and open source")}</div>{status(INK)}''')

def wall(names):
    return '<div class="wall">' + ''.join(f'<figure><div class="frame">{body}</div><figcaption>{caption}</figcaption></figure>' for caption, body in mine if caption.split(',')[0] in names) + '</div>'

page = f'''<!DOCTYPE html><html lang="en"><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><title>SyncBridge on the phone: round two, for approval</title><style>{CSS}</style><body>
<div class="intro"><h2>Round two, for your approval</h2><p>Pictures only. The app stays as it is until you say yes. Home isn’t shown because it doesn’t change.</p></div>
<h3>Files</h3><p>No “Files” title and no “Choose files” button. The slot where files come out is back at the top, and the papers you flick up are back at the bottom, with a send button in the middle for tapping instead.</p>{wall(["Files"])}
<h3>Clipboard</h3><p>No title. One switch on top, on by default. Cards from your Mac are the darker shade, cards from this phone the lighter one. With sync on there are no “Send” or “Copy” buttons: tapping a card copies it again.</p>{wall(["Clipboard"])}
<h3>Alerts and Settings</h3><p>Alerts loses its title too, so the question is the heading. In Settings the first look is called “System”.</p>{wall(["Alerts", "Settings"])}
</body></html>'''
open(os.path.join(here, 'round2.html'), 'w').write(page)
print(len(mine), 'screens in round2.html')
