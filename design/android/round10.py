"""Four things to agree on before they're built: a bubble under the menu bar icon when the phone
sends a file, sending from the Finder with a small window, a big-button question on the phone, and
keeping the Mac app out of the Dock. Writes round10.html. Run: python3 round10.py"""
import os
from round9 import *  # The parts of the earlier rounds.

DESK = 'linear-gradient(160deg,#CFC6EC,#8E7FD6)'
MARK_SMALL = lambda color: f'<svg width="18" height="18" viewBox="0 0 100 100" fill="none" stroke-width="13"><path d="M78 26H44L30 40L50 60" stroke="{color}"/><path d="M22 74H56L70 60L50 40" stroke="{color}"/></svg>'
def menubar(lit=True):
    return f'<div class="a" style="left:0;right:0;top:0;height:28px;background:#ffffffcc;display:flex;align-items:center;justify-content:flex-end;gap:16px;padding:0 14px;font-size:13px;color:{INK}"><span style="margin-right:auto;font-weight:600">Finder</span><b style="display:flex;align-items:center;justify-content:center;width:28px;height:22px;border-radius:6px;background:{"#1D183322" if lit else "none"}">{MARK_SMALL(INK)}</b><span>Fri 25 Dec  9:41</span></div>'
def under_icon(inner, width=300):
    """A small bubble that hangs under the menu bar icon, with its tail pointing up at it."""
    return f'<div class="a" style="right:136px;top:30px;width:16px;height:16px;background:#fff;transform:rotate(45deg);border-radius:3px"></div><div class="a" style="right:12px;top:36px;width:{width}px;border-radius:18px;background:#fff;box-shadow:0 14px 40px #1D183355;padding:14px 14px 14px 16px;color:{INK}">{inner}</div>'
def row(drawing, name, detail, end='', bar=None):
    line = f'<i class="bar" style="margin-top:8px"><i style="width:{bar}%"></i></i>' if bar else ''
    return f'<div style="display:flex;align-items:center;gap:12px">{art(drawing, 30, VIOLET)}<div class="words"><p style="font-size:14px">{name}</p><span style="font-size:12px">{detail}</span>{line}</div>{end}</div>'
SMALL = 'height:32px;padding:0 13px;font-size:13px'

ten = []
def mac(caption, body): ten.append((caption, f'<div class="mac" style="background:{DESK}">{body}</div>', True))
def phone_screen(caption, body, back='#F4F2FA'): ten.append((caption, f'<div class="ph" style="background:{back}">{body}</div>', False))

# 1. The phone sends a file: a bubble under the menu bar icon, instead of the whole window.
mac('The phone offers a file', menubar() + under_icon(row('image', 'Beach.jpg', '3.8 MB from Manish’s Pixel') + f'<div style="display:flex;gap:8px;margin-top:12px">{pill("No thanks", SOFT, DEEP, "flex:1;" + SMALL)}{pill("Take it", VIOLET, WHITE, "flex:1;" + SMALL)}</div>'))
mac('While it arrives', menubar() + under_icon(row('image', 'Beach.jpg', '2.4 of 3.8 MB', icon('close', 16, INK), bar=63)))
mac('Once it’s here', menubar() + under_icon(row('image', 'Beach.jpg', 'Saved in Downloads', pill('Show', SOFT, DEEP, SMALL))))

# 2. From the Finder: right-click a file, and a small window sends it.
FILES = ''.join(f'<div class="a" style="left:{40 + i * 96}px;top:92px;width:72px;text-align:center;font-size:11px;color:{INK}"><div style="margin:0 auto 4px;width:54px;height:66px;border-radius:8px;background:{"#fff" if i != 1 else "#E6DEFF"};box-shadow:0 2px 6px #1D183333;outline:{"3px solid #6242D6" if i == 1 else "none"}"></div>{n}</div>' for i, n in enumerate(['Notes.docx', 'Beach.jpg', 'Trip']))
MENU = f'<div class="a" style="left:200px;top:120px;width:210px;border-radius:10px;background:#fffffff2;box-shadow:0 10px 30px #1D183355;padding:6px;font-size:13px;color:{INK};line-height:26px"><div style="padding:0 10px">Open</div><div style="padding:0 10px;display:flex;justify-content:space-between">Open With<span>›</span></div><div style="height:1px;background:{LINE};margin:4px 0"></div><div style="padding:0 10px">Get Info</div><div style="padding:0 10px">Rename</div><div style="height:1px;background:{LINE};margin:4px 0"></div><div style="padding:0 10px;border-radius:6px;background:{VIOLET};color:#fff;display:flex;align-items:center;gap:8px">{MARK_SMALL(WHITE)}Send to phone</div></div>'
mac('Right-clicking a file in the Finder', menubar(False) + FILES + MENU)
WINDOW = lambda inner: f'<div class="a" style="left:190px;top:110px;width:340px;border-radius:16px;background:#fff;box-shadow:0 24px 60px #1D183366;padding:16px 18px 18px;color:{INK}"><div style="display:flex;align-items:center;gap:10px;margin-bottom:14px"><b class="dot" style="width:36px;height:36px;background:{SOFT}">{art("device-mobile", 22, VIOLET)}</b><div style="line-height:1.25;font-size:14px">Manish’s Pixel<br><span style="font-size:12px;color:{MUTE}">{{state}}</span></div></div>{inner}</div>'
mac('The small window that sends it', menubar() + FILES + WINDOW(row('image', 'Beach.jpg', '2.4 of 3.8 MB', bar=63) + f'<div style="margin-top:14px">{pill("Stop", SOFT, DEEP, "width:100%;" + SMALL)}</div>').format(state='Say yes on your phone, then it goes'))

# 3. On the phone: the question with big buttons, over whatever was open.
phone_screen('The phone asks with big buttons', f'''{behind(PHOTOS)}{sheet(TO.format(state="Wants to send you something") + going("folder", "Trip", "3 files, 2.5 MB") + '<div style="display:flex;gap:10px;margin-top:16px">' + pill("No thanks", SOFT, DEEP, "flex:1;height:60px;font-size:17px") + pill("Take it", VIOLET, WHITE, "flex:1;height:60px;font-size:17px") + '</div>')}{status(INK)}''')

# 4. The Mac app's settings: one switch for the Dock.
SETTINGS = f'<div class="a" style="left:120px;top:70px;width:480px;height:330px;border-radius:14px;background:#fff;box-shadow:0 24px 60px #1D183366;color:{INK};overflow:hidden"><div style="position:absolute;left:0;top:0;bottom:0;width:150px;background:#F3F0FC;padding:46px 12px;font-size:13px;line-height:30px"><div style="padding:0 10px">Files</div><div style="padding:0 10px">Clipboard</div><div style="padding:0 10px;border-radius:8px;background:#fff;font-weight:500">Settings</div></div><div style="position:absolute;left:174px;right:22px;top:44px"><p style="font-size:20px;margin-bottom:10px">Settings</p><div class="row" style="height:64px"><div class="words"><p style="font-size:14px">Show in the Dock</p><span style="font-size:12px">Off: only the icon in the menu bar</span></div>{toggle(False)}</div><div class="row" style="height:64px"><div class="words"><p style="font-size:14px">Open when the Mac starts</p><span style="font-size:12px">So your phone finds it without you</span></div>{toggle(True)}</div></div></div>'
mac('Settings on the Mac', menubar() + SETTINGS)

CSS10 = CSS + '.mac{width:720px;height:450px;position:relative;overflow:hidden;font:14px/1.4 -apple-system,system-ui,sans-serif}.wall figure.wide{width:461px}.wide .macframe{width:461px;height:288px;border-radius:12px;overflow:hidden;box-shadow:0 0 0 1.5px #4B4468}.wide .mac{zoom:.6408}'
def wall(first, last):
    out = '<div class="wall">'
    for caption, body, is_mac in ten[first:last]:
        out += f'<figure class="wide"><div class="macframe">{body}</div><figcaption>{caption}</figcaption></figure>' if is_mac else f'<figure><div class="frame">{body}</div><figcaption>{caption}</figcaption></figure>'
    return out + '</div>'

page = f'''<!DOCTYPE html><html lang="en"><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><title>SyncBridge: bubbles, sending from the Finder, and the Dock</title><style>{CSS10}</style><body>
<div class="intro"><h2>Four things to agree on</h2><p>Pictures only. Nothing here is built.</p></div>
<h3>1. On the Mac, a bubble under the menu bar icon</h3><p>When your phone sends a file, the question appears in a small bubble under the icon, not in the big window. It then shows the progress, and where the file went.</p>{wall(0, 3)}
<h3>2. Sending from the Finder</h3><p>Right-click a file and choose “Send to phone”. A small window shows it on its way and closes by itself. The big window doesn’t open.</p>{wall(3, 5)}
<h3>3. On the phone, a question with big buttons</h3><p>The same small sheet as for sending, over whatever you were doing, with two buttons that are easy to hit.</p>{wall(5, 6)}
<h3>4. Out of the Dock</h3><p>A switch in the Mac app’s settings. Off means SyncBridge only lives in the menu bar.</p>{wall(6, 7)}
</body></html>'''
open(os.path.join(here, 'round10.html'), 'w').write(page)
print(len(ten), 'screens in round10.html')
