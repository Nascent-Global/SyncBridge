"""Choosing between several computers nearby, without a carousel. Run: python3 choose.py <file with QR squares>"""
from states import *

CARET = lambda color: f'<svg width="18" height="18" viewBox="0 0 20 20" fill="none" stroke="{color}" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M7.500 4l6 6-6 6"/></svg>'
def found(t, w):
    """Near, but not connected: unlit, with a dark body."""
    return computer(t, w, 'off').replace(t.off_edge, t.edge)
fade = lambda t, y: f'<div class="a" style="left:0;right:0;top:{y}px;bottom:0;background:linear-gradient({t.back}00,{t.back} 34px)"></div>'
scan = lambda t: SCAN if t.name == 'light' else SCAN.replace('#ffffff8c', '#ffffff24')
logo = lambda t: LOGO(INK if t.name == 'light' else '#fff')
THREE = (('Manish’s Mac', 'Mac'), ('Studio Linux', 'Linux computer'), ('Office Mac', 'Mac'))

# A. They all stand on the signal, where they were found. Tap yours.
def on_signal(t):
    spots = ((206, 250, 132), (96, 404, 104), (318, 420, 104))
    items = ''.join(at(x - w / 2, y - w * .31, found(t, w)) + f'<div class="a" style="left:{x-80}px;width:160px;top:{y + w * .31 + 8}px;text-align:center;color:{t.text};font-size:{16 if w > 110 else 14}px">{n}</div>' for (x, y, w), (n, _) in zip(spots, THREE))
    return back(t.back) + signal(332, ((640, .14), (500, .32), (360, .6), (220, .8)), t.ring) + fade(t, 520) + logo(t) + items + words(t, 548, 'Which one is yours?', 'Tap your computer', 28) + scan(t)

# A, after tapping: it comes to the middle, and the others step aside.
def chosen(t):
    small = ''.join(at(x - 32, 150, found(t, 64), 'opacity:.75') + f'<div class="a" style="left:{x-50}px;width:100px;top:198px;text-align:center;color:{t.text};font-size:12px;opacity:.75">{n}</div>' for x, (n, _) in ((66, THREE[1]), (346, THREE[2])))
    return back(t.back) + signal(350, ((640, .14), (500, .32), (360, .6)), t.ring) + fade(t, 520) + logo(t) + small + at(86, 276, found(t, 240)) + \
        f'<div class="mid" style="top:536px;color:{t.text}"><h1 style="font-size:32px">Manish’s Mac</h1><p class="sub" style="margin-top:4px">Right here, on this Wi-Fi</p><span class="btn" style="margin-top:20px;height:54px;padding:0 38px;border-radius:27px;font-size:17px;background:{t.edge};color:{t.front}">Connect</span></div>' + scan(t)

# B. A plain list under a small signal.
def listed(t):
    rows = ''.join(f'<div style="height:92px;display:flex;align-items:center;gap:18px;border-top:{"0" if i == 0 else f"1.5px solid {t.text}1f"}">{found(t, 84)}<div style="flex:1;line-height:1.35;color:{t.text}"><span style="font-size:18px">{n}</span><br><span style="font-size:13px;opacity:.7">{kind}</span></div>{CARET(t.text)}</div>' for i, (n, kind) in enumerate(THREE))
    return back(t.back) + signal(170, ((420, .14), (300, .32), (180, .6)), t.ring) + fade(t, 250) + logo(t) + \
        f'<div class="a" style="left:176px;top:140px;width:60px;height:60px;border-radius:30px;background:{t.ring};display:flex;align-items:center;justify-content:center">{art("laptop", 30, "#fff")}</div>' + \
        words(t, 262, 'Which one is yours?', '3 computers on this Wi-Fi', 28) + at(28, 352, rows, 'right:28px') + scan(t)

for name, draw in (('choose-a1-on-the-signal', on_signal), ('choose-a2-chosen', chosen), ('choose-b-list', listed)):
    page(name, draw(LIGHTS) + status(LIGHTS.text))
page('choose-a1-on-the-signal-dark', on_signal(DARKS) + status(DARKS.text))
