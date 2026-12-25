"""The quick settings tile, as pictures to agree on before anything is built: one tile that sends
what this phone has copied, in its three states, and what you see after tapping it. Writes
round8.html. Run: python3 round8.py"""
import os
from round7 import *  # The parts of the earlier rounds.

PANEL = '#15131F'
def quick(title, detail, glyph, back, text=WHITE, dim=1):
    return f'<div style="height:72px;border-radius:26px;background:{back};color:{text};display:flex;align-items:center;gap:12px;padding:0 16px;line-height:1.25;opacity:{dim}">{glyph}<div style="min-width:0"><p style="font-size:14px;font-weight:500;white-space:nowrap;overflow:hidden;text-overflow:ellipsis">{title}</p><span style="font-size:12px;opacity:.75">{detail}</span></div></div>'
def glyph(path, color): return f'<svg width="22" height="22" viewBox="0 0 24 24" fill="none" stroke="{color}" stroke-width="2" stroke-linecap="round" style="flex:none">{path}</svg>'
WIFI = glyph('<path d="M3 9a14 14 0 0 1 18 0M6.500 12.500a9 9 0 0 1 11 0M10 16a4 4 0 0 1 4 0"/>', WHITE)
BLUE = glyph('<path d="M7 7l10 10-5 4V3l5 4L7 17"/>', WHITE)
TORCH = glyph('<path d="M8 3h8v4l-2 3v10h-4V10L8 7z"/>', WHITE)
QUIET = glyph('<circle cx="12" cy="12" r="9"/><path d="M8 12h8"/>', WHITE)
TURN = glyph('<rect x="7" y="4" width="10" height="16" rx="2"/>', WHITE)
OFF = '#ffffff1f'

def panel(ours):
    """Android's quick settings, pulled down. Ours is the fourth tile."""
    tiles = [quick('Internet', 'Home', WIFI, '#4A5A9A'), quick('Bluetooth', 'Off', BLUE, OFF), quick('Flashlight', 'Off', TORCH, OFF), ours, quick('Do Not Disturb', 'Off', QUIET, OFF), quick('Auto-rotate', 'Off', TURN, OFF)]
    return f'''<div class="a" style="left:16px;right:16px;top:64px;height:8px;border-radius:4px;background:#ffffff2e"><i style="display:block;width:62%;height:8px;border-radius:4px;background:#fff"></i></div>
<div class="a" style="left:16px;right:16px;top:96px;display:grid;grid-template-columns:1fr 1fr;gap:10px">{''.join(tiles)}</div>{status(WHITE)}'''

eight = []
def screen(caption, body, back=PANEL): eight.append((caption, f'<div class="ph" style="background:{back}">{body}</div>'))

screen('The tile, with your Mac there', panel(quick('Send what I copied', 'To Manish’s Mac', icon('send', 22, WHITE), VIOLET)))
screen('The tile, with your Mac away', panel(quick('Send what I copied', 'Manish’s Mac is away', icon('send', 22, WHITE), OFF)))
screen('The tile, before pairing', panel(quick('Send what I copied', 'No computer yet', icon('send', 22, WHITE), OFF, dim=.5)))

# After a tap, the panel closes and a small note comes up over whatever was open.
BEHIND = f'<div class="a" style="inset:0;background:linear-gradient(#EDEAF6,#DAD3EF)"></div><div class="a" style="left:24px;right:24px;top:90px;color:#1D183380;font-size:15px;line-height:2.2">The app you were in stays where it was.<br>Nothing opens.</div>'
def note(title, detail, extra=''):
    return f'<div class="a" style="left:12px;right:12px;bottom:28px;border-radius:30px;background:{INK};color:#fff;padding:18px 20px;box-shadow:0 14px 34px #1D183366"><div style="display:flex;align-items:center;gap:12px"><b class="dot" style="background:{VIOLET}">{icon("send", 21, WHITE)}</b><div style="flex:1;min-width:0;line-height:1.3"><p style="font-weight:500">{title}</p><span style="font-size:13px;color:#E6DEFF">{detail}</span></div></div>{extra}</div>'
screen('After a tap', f'''{BEHIND}{note("Sent to your Mac", "“See you at the station at six”")}{status(INK)}''', '#EDEAF6')
screen('When it looks private', f'''{BEHIND}{note("This was marked private", "A password manager copied it. Send it anyway?", '<div style="display:flex;gap:10px;margin-top:14px">' + pill("Don’t send", "#ffffff24", WHITE, "flex:1;height:44px") + pill("Send", VIOLET, WHITE, "flex:1;height:44px") + '</div>')}{status(INK)}''', '#EDEAF6')
screen('When your Mac is away', f'''{BEHIND}{note("Manish’s Mac is away", "Nothing was sent, and nothing is kept for later")}{status(INK)}''', '#EDEAF6')

def wall(first, last):
    return '<div class="wall">' + ''.join(f'<figure><div class="frame">{body}</div><figcaption>{caption}</figcaption></figure>' for caption, body in eight[first:last]) + '</div>'

page = f'''<!DOCTYPE html><html lang="en"><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><title>SyncBridge on the phone: the quick settings tile</title><style>{CSS}</style><body>
<div class="intro"><h2>The quick settings tile</h2><p>One tile that sends what this phone has copied to your Mac, without opening SyncBridge. Pictures only, to agree on before anything is built.</p></div>
<h3>The tile in Android’s quick settings</h3><p>It’s lit while your Mac is there, and says in its second line where the text will go, or why it can’t.</p>{wall(0, 3)}
<h3>After tapping it</h3><p>The panel closes and a small note comes up for a moment over whatever you were doing. It says what happened, in the same words the app uses.</p>{wall(3, 6)}
</body></html>'''
open(os.path.join(here, 'round8.html'), 'w').write(page)
print(len(eight), 'screens in round8.html')
