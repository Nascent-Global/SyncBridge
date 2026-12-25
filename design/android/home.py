"""A livelier Home, with a plain way to disconnect. Run: python3 home.py <file with QR squares>"""
from states import *

ARROW = lambda size, color, up: f'<svg width="{size}" height="{size}" viewBox="0 0 20 20" fill="none" stroke="{color}" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" style="transform:rotate({0 if up else 180}deg)"><path d="M10 16V4M5 9l5-5 5 5"/></svg>'
GEAR = lambda color: f'<svg width="22" height="22" viewBox="0 0 20 20" fill="none" stroke="{color}" stroke-width="1.7" stroke-linecap="round"><path d="M3 6h7M14 6h3M3 14h3M10 14h7"/><circle cx="12" cy="6" r="2"/><circle cx="8" cy="14" r="2"/></svg>'

def small_phone(t, w):
    """This phone, in front of the computer it belongs to."""
    return f'<svg width="{w}" height="{w*2.05}" viewBox="0 0 98 201" style="display:block;filter:drop-shadow(0 10px 16px #1D183344)"><rect x="1.500" y="1.500" width="95" height="198" rx="19" fill="{t.edge}"/><rect x="8" y="8" width="82" height="185" rx="12" fill="{VIOLET}"/><circle cx="49" cy="17" r="3" fill="#fff" fill-opacity=".8"/></svg>'

def home(t, files, away=False):
    # Dots travel along the link between the two. In the app they move, and stop when it's away.
    link = '' if away else ''.join(f'<i class="a" style="left:{x}px;top:{y}px;width:{d}px;height:{d}px;border-radius:50%;background:{t.accent};opacity:{o}"></i>' for x, y, d, o in ((252, 352, 5, .3), (262, 340, 6, .5), (274, 330, 7, .75), (288, 322, 8, 1)))
    dot = f'<i style="width:9px;height:9px;border-radius:5px;background:{"#8A8FA0" if away else "#2FBF71"};box-shadow:0 0 0 4px {"#8A8FA033" if away else "#2FBF7133"}"></i>'
    state = f'<span style="display:inline-flex;align-items:center;gap:10px;height:36px;padding:0 16px 0 14px;border-radius:18px;background:{t.circle};color:{t.text};font-size:14px">{dot}{"Away" if away else "Connected"}</span>'
    leave = f'<span style="display:inline-flex;align-items:center;height:36px;padding:0 16px;border-radius:18px;background:{t.circle};color:{t.danger if hasattr(t, "danger") else "#B3261E"};font-size:14px">Disconnect</span>'
    top = f'<div class="a" style="right:16px;top:54px;width:48px;height:48px;border-radius:24px;background:{t.circle};display:flex;align-items:center;justify-content:center">{GEAR(t.text)}</div>'
    if away:
        card = f'<div style="font-size:15px">It’s asleep, or on another network</div><div style="margin-top:12px"><span class="btn" style="height:44px;background:{VIOLET};color:#fff">Try again</span></div>'
    elif files:
        line = lambda up, name, when: f'<div style="display:flex;align-items:center;gap:12px;height:44px"><i style="width:32px;height:32px;border-radius:16px;background:{t.soft};display:flex;align-items:center;justify-content:center;flex:none">{ARROW(16, t.accent, up)}</i><span style="flex:1;text-align:left">{name}</span><span style="font-size:13px;opacity:.6">{when}</span></div>'
        card = f'<div style="text-align:left;font-size:13px;opacity:.65;margin-bottom:4px">Today</div>' + line(True, 'Beach.jpg', '2 min ago') + line(False, 'Concert.mov', '1 hour ago')
    else:
        card = f'<div style="font-size:15px">Nothing shared yet today</div><div style="font-size:13px;opacity:.65;margin-top:4px">What you send and receive shows up here</div>'
    box = f'<div class="a" style="left:20px;right:20px;top:560px;border-radius:26px;background:{t.front if t.name == "light" else "#ffffff12"};color:{t.text};padding:16px 18px;text-align:center">{card}</div>'
    red = '#B3261E' if t.name == 'light' else '#FFB4AB'
    return back(t.back) + ('' if away else disc(t, 252, 300)) + at(76, 168, computer(t, 260, 'off' if away else 'on')) + at(282, 268, small_phone(t, 58)) + link + top + \
        f'<div class="mid" style="top:410px;color:{t.text}"><h1 style="font-size:30px">Manish’s Mac</h1></div>' + \
        f'<div class="mid" style="top:462px;display:flex;gap:8px;justify-content:center">{state}{leave.replace(t.danger if hasattr(t, "danger") else "#B3261E", red)}</div>' + box + row(t, 1, away)

page('home2-1-today-light', home(LIGHTS, True) + status(LIGHTS.text))
page('home2-2-empty-light', home(LIGHTS, False) + status(LIGHTS.text))
page('home2-3-today-dark', home(DARKS, True) + status(DARKS.text))
page('home2-4-away-light', home(LIGHTS, False, True) + status(LIGHTS.text))
