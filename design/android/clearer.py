"""A Send and Receive that beginners understand at a glance. Run: python3 clearer.py <file with QR squares>
Draws the phone's Files screen, and the desktop's next to it in ../desktop."""
from states import *

ARROW = lambda size, color, up: f'<svg width="{size}" height="{size}" viewBox="0 0 20 20" fill="none" stroke="{color}" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" style="transform:rotate({0 if up else 180}deg)"><path d="M10 16V4M5 9l5-5 5 5"/></svg>'
def label(text, color, back, up):
    """Says which way things go here, with an arrow."""
    return f'<span style="display:inline-flex;align-items:center;gap:8px;height:34px;padding:0 14px 0 10px;border-radius:17px;background:{back};color:{color};font-size:14px;font-weight:500">{ARROW(18, color, up)}{text}</span>'
def trail(x, y, color, up=True):
    """Arrowheads that drift towards the other device. In the app they move."""
    turn = 0 if up else 180
    return ''.join(f'<svg class="a" style="left:{x-13}px;top:{y + (i*17 if up else -i*17)}px;opacity:{o};transform:rotate({turn}deg)" width="26" height="14" viewBox="0 0 26 14" fill="none" stroke="{color}" stroke-width="3" stroke-linecap="round" stroke-linejoin="round"><path d="M3 11l10-8 10 8"/></svg>' for i, o in enumerate((.25, .55, .95)))
PLUS = lambda color: f'<svg width="20" height="20" viewBox="0 0 20 20" fill="none" stroke="{color}" stroke-width="2.2" stroke-linecap="round"><path d="M10 4v12M4 10h12"/></svg>'

def phone_files(t, away=False):
    edge = 430
    top = slot(t, 172, .22, None, away) + trail(206, 212, t.accent if not away else t.off_edge, False) + \
        f'<div class="mid" style="top:112px">{label("From your Mac", t.soft_text, t.soft, False)}</div>' + \
        words(t, 256, 'Your Mac is away' if away else 'Ready to receive', 'It’s asleep, or on another network' if away else 'Send a file from your Mac and it lands here', 24)
    ground = t.grey if away else VIOLET
    ink = t.grey_text if away else '#ffffff'
    papers = f'<div style="opacity:{.45 if away else 1}">{fan(edge+150, .82)}</div>'
    send = f'<div class="mid" style="top:{edge+12}px">{label("Send to your Mac", ink, ink + "24", True)}</div>' + papers + \
        (f'<div class="mid" style="top:{edge+246}px;color:{ink}"><span class="sub">This opens up when your Mac is back</span></div>' if away else
         f'<div class="mid" style="top:{edge+232}px"><span class="btn" style="height:56px;padding:0 28px 0 22px;border-radius:28px;font-size:17px;gap:10px;background:#fff;color:#3A2494;box-shadow:0 10px 24px #1D183340">{PLUS("#3A2494")}Choose files</span></div><div class="mid" style="top:{edge+304}px;color:#fff"><span class="sub">or flick a paper up</span></div>' + trail(206, edge+66, '#fff'))
    return back(t.front) + slope(edge+40, edge-30, ground, t.stripe) + pill(t, away) + top + send
for t in (LIGHTS, DARKS):
    page(f'clearer-files-{t.name}', phone_files(t) + status(t.text).replace(f'class="home" style="background:{t.text}"', 'class="home" style="background:#fff"'))
page('clearer-files-away', phone_files(LIGHTS, True) + status('#0B0D10'))

# ---- The desktop's Files screen, 900 by 600 like the real window.
def desktop(name, dropping=False):
    side = f'''<div class="a" style="left:0;top:0;width:230px;bottom:0;background:{PALE}"></div>
<div class="a" style="left:18px;top:18px;display:flex;gap:8px">{"".join(f'<i style="width:12px;height:12px;border-radius:6px;background:{c}"></i>' for c in ("#FF5F57","#FEBC2E","#28C840"))}</div>
<div class="a" style="left:79px;top:48px">{phone(72)}</div><div class="a" style="left:0;width:230px;top:206px;text-align:center;font-size:14px">My phone<br><span style="display:inline-block;margin-top:8px;font-size:11px;padding:3px 12px;border-radius:10px;background:#ffffff80;color:#4B4468">Disconnect</span></div>
<div class="a" style="left:10px;width:210px;top:278px;font-size:13px;color:#2F2A45">{"".join(f'<div style="height:36px;border-radius:9px;padding:0 14px;display:flex;align-items:center;gap:12px;background:{"#ffffffb0" if i == "files" else "none"}">{icon(i, 17, "#4B4468")}{n}</div>' for i, n in (("files","Files"),("clipboard","Clipboard"),("notifications","Notifications"),("trackpad","Trackpad"),("slides","Slides")))}</div>'''
    send = f'''<svg class="a" style="left:230px;top:0" width="670" height="600"><path d="M0 0H412L352 600H0Z" fill="{VIOLET}"/><path d="M412 0h9L361 600h-9Z" fill="{PALE}"/></svg>
<div class="a" style="left:252px;top:22px">{label("Send to your phone", "#fff", "#ffffff24", True)}</div>
<div class="a" style="left:262px;top:84px;width:310px;height:{250 if dropping else 320}px;border-radius:26px;border:2.5px dashed #ffffff{"" if dropping else "66"};background:#ffffff{"2e" if dropping else "0f"}"></div>
{paper('music-notes', 70, -15, 417-48, 170+9, PALE, VIOLET)}{paper('film-strip', 70, 15, 417+48, 170+9, PALE, VIOLET)}{paper('image', 70, 0, 417, 170 - (8 if dropping else 0), WHITE, VIOLET)}
<div class="a" style="left:262px;width:310px;top:254px;text-align:center;color:#fff"><div style="font-size:21px;letter-spacing:-.01em">{"Let go to send" if dropping else "Drop files here"}</div>''' + ('' if dropping else f'''<div style="font-size:13px;opacity:.75;margin:3px 0 16px">or</div><span class="btn" style="height:44px;padding:0 22px 0 16px;border-radius:22px;font-size:15px;gap:8px;background:#fff;color:#3A2494;box-shadow:0 8px 20px #1D183340">{PLUS("#3A2494")}Choose files</span>''') + '</div>'
    if dropping:
        send += f'<div class="a" style="left:300px;top:366px;width:236px;height:54px;border-radius:14px;background:#fff;box-shadow:0 14px 30px #1D183355;display:flex;align-items:center;gap:12px;padding:0 16px;font-size:14px;transform:rotate(-3deg)">{art("film-strip", 26, VIOLET)}Road trip.mov</div><svg class="a" style="left:500px;top:396px" width="22" height="26" viewBox="0 0 22 26"><path d="M2 2v19l5-4.500 3.500 8 3-1.300-3.500-7.800H17Z" fill="#0B0D10" stroke="#fff" stroke-width="1.500"/></svg>'
    receive = f'''<div class="a" style="left:630px;right:0;top:22px;text-align:center">{label("From your phone", "#3A2494", "#F0ECFD", False)}</div>
<div class="a" style="left:559px;top:-28px">{bar(158, .22)}</div><div class="a" style="left:559px;top:-28px">{trail(206, 198, VIOLET, False)}</div>
<div class="a" style="left:610px;right:20px;top:226px;text-align:center"><div style="font-size:21px;letter-spacing:-.01em">Ready to receive</div><div style="font-size:13px;opacity:.72;margin-top:4px">Send a file from your phone<br>and it lands here</div>
<div style="margin-top:20px;font-size:13px;color:{VIOLET}">Open the folder</div></div>'''
    css = 'body{width:900px!important;height:600px!important}'
    open(os.path.join(here, '../desktop', name + '.html'), 'w').write(f'<!DOCTYPE html><html lang="en"><meta charset="utf-8"><title>SyncBridge</title><style>{CSS}{css}</style><body style="background:#fff">{side}{send}{receive}</body></html>')
desktop('clearer-files')
desktop('clearer-files-dropping', True)
