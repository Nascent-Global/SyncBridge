"""The other states of the Android app, in light and dark. Run: python3 states.py <file with QR squares>"""
from types import SimpleNamespace as Theme
from build import *  # Also draws the first set of screens.

LIGHTS = Theme(name='light', back=PALE, front='#fff', text='#0B0D10', soft='#F0ECFD', soft_text='#3A2494', edge=INK, screen=VIOLET,
               off_edge='#6E678C', off_screen='#C9BFEA', stripe=PALE, ring=VIOLET, circle='#fff', accent=VIOLET, grey='#CBC6DA', grey_text='#2F2A45', pill='#F3F0FC', glow='#6242D61f')
DARKS = Theme(name='dark', back='#2A2350', front=INK, text='#F4F6F8', soft='#ffffff1c', soft_text='#E4DCFF', edge='#DDD6F3', screen=VIOLET,
              off_edge='#8C84B0', off_screen='#3D3568', stripe='#3A2F70', ring='#9B7BFF', circle='#ffffff1c', accent='#B9A4FF', grey='#352E5C', grey_text='#D5CDF0', pill='#ffffff1c', glow='#9B7BFF33')

def computer(t, w, state='on', inside=''):
    """on: lit. off: asleep or gone. outline: not found yet."""
    if state == 'outline':
        return f'<svg width="{w}" height="{w*.62}" viewBox="0 0 320 198" fill="none" stroke="{t.off_edge}" stroke-width="4" stroke-dasharray="9 9" stroke-linecap="round" style="display:block"><rect x="36" y="6" width="248" height="168" rx="15"/><path d="M5 178H315a13 13 0 0 1-13 14H18A13 13 0 0 1 5 178Z"/></svg>'
    edge, screen = (t.edge, t.screen) if state == 'on' else (t.off_edge, t.off_screen)
    mark = inside or (f'<g transform="translate(121 52) scale(.78)">{MARK}</g>' if state == 'on' else '')
    glow = f'filter:drop-shadow(0 0 34px #7C5CE0aa)' if t.name == 'dark' and state == 'on' else f'filter:drop-shadow(0 22px 26px #3A249433)' if state == 'on' else ''
    return f'<svg width="{w}" height="{w*.62}" viewBox="0 0 320 198" style="display:block;overflow:visible;{glow}"><rect x="34" y="4" width="252" height="172" rx="16" fill="{edge}"/><rect x="42" y="12" width="236" height="156" rx="9" fill="{screen}"/>{mark}<path d="M4 176H316V180a14 14 0 0 1-14 14H18A14 14 0 0 1 4 180Z" fill="{edge}"/><path d="M130 176h60v2a5 5 0 0 1-5 5h-50a5 5 0 0 1-5-5Z" fill="#1D1833" fill-opacity=".3"/></svg>'

at = lambda x, y, body, more='': f'<div class="a" style="left:{x}px;top:{y}px;{more}">{body}</div>'
back = lambda color: f'<div class="a" style="inset:0;background:{color}"></div>'
disc = lambda t, y, d=330: f'<div class="a" style="left:{206-d/2}px;top:{y-d/2}px;width:{d}px;height:{d}px;border-radius:50%;background:{t.glow}"></div>'
button = lambda text, bg, fg, more='': f'<span class="btn" style="background:{bg};color:{fg};{more}">{text}</span>'
wide = 'width:100%;height:58px;border-radius:29px;font-size:17px;'
words = lambda t, y, title, detail='', size=30: f'<div class="mid" style="top:{y}px;padding:0 34px;color:{t.text}"><h1 style="font-size:{size}px">{title}</h1>' + (f'<p class="sub" style="margin-top:6px">{detail}</p>' if detail else '') + '</div>'
middle = lambda y, body: f'<div class="mid" style="top:{y}px;display:flex;gap:10px;justify-content:center">{body}</div>'
pill = lambda t, off=False: mac(t.pill, t.off_edge if off else t.accent, t.text)
def both(name, draw):
    for t in (LIGHTS, DARKS):
        end = '#fff' if name in ('files-1-ready', 'files-2-sending', 'files-3-stopped') else t.text  # The bar at the bottom sits on violet there.
        page(f'{name}-{t.name}', draw(t) + status(t.text).replace(f'class="home" style="background:{t.text}"', f'class="home" style="background:{end}"'))

# ---- Home. The computer, and what you can do with it.
def row(t, count, off=False):
    items = ''.join(f'<div style="width:70px;display:flex;flex-direction:column;align-items:center;gap:9px;font-size:13px;color:{t.text}"><i style="width:64px;height:64px;border-radius:32px;background:{t.circle};display:flex;align-items:center;justify-content:center">{icon(i, 27, t.off_edge if off else t.accent)}</i>{n}</div>' for i, n in TABS[:count])
    return f'<div class="a" style="left:0;right:0;bottom:62px;display:flex;justify-content:center;gap:{6 if count == 5 else 26}px">{items}</div>'
def home(count):
    return lambda t: back(t.back) + disc(t, 322) + at(56, 232, computer(t, 300)) + words(t, 508, 'Manish’s Mac', 'Connected', 32) + row(t, count)
both('home-1-first-version', home(1))
both('home-2-all-features', home(5))
both('home-3-reconnecting', lambda t: back(t.back) + signal(322, ((360, .7),), t.ring) + at(56, 232, computer(t, 300, 'off')) + words(t, 508, 'Manish’s Mac', 'Reconnecting', 32) + row(t, 5))
both('home-4-away', lambda t: back(t.back) + at(56, 232, computer(t, 300, 'off')) + words(t, 508, 'Manish’s Mac is away', 'It’s asleep, or on another network', 30) + middle(606, button('Try again', t.circle, t.accent)) + row(t, 5, True))
def offered(t):
    sheet = f'<div class="a" style="left:142px;top:306px;width:128px;height:148px;border-radius:0 0 20px 20px;background:{"#fff" if t.name == "light" else "#E6DEFF"};box-shadow:0 14px 26px #1D183333;display:flex;align-items:center;justify-content:center;padding-top:14px">{art("film-strip", 58, VIOLET)}</div>'
    return back(t.back) + disc(t, 246) + sheet + at(56, 128, computer(t, 300)) + words(t, 484, 'Concert.mov', '430 MB from your Mac') + middle(578, button('No thanks', t.circle, t.text, 'height:54px;border-radius:27px') + button('Take it', VIOLET, '#fff', 'height:54px;padding:0 34px;border-radius:27px')) + row(t, 5)
both('home-5-file-offered', offered)

# ---- Connect.
def scan_button(t): return SCAN if t.name == 'light' else SCAN.replace('#ffffff8c', '#ffffff24')
def looking(t):
    fade = f'<div class="a" style="left:0;right:0;top:500px;bottom:0;background:linear-gradient({t.back}00,{t.back} 34px)"></div>'
    return back(t.back) + signal(332, ((640, .14), (500, .32), (360, .6)), t.ring) + fade + LOGO(INK if t.name == 'light' else '#fff') + at(71, 249, computer(t, 270, 'outline')) + words(t, 530, 'Looking for your computer', 'Open SyncBridge on it') + scan_button(t)
both('connect-1-looking', looking)
def nothing(t):
    tip = lambda n, a: f'<div style="display:flex;align-items:center;gap:16px;height:64px"><i style="width:44px;height:44px;border-radius:22px;background:{t.circle};display:flex;align-items:center;justify-content:center;flex:none">{n}</i><span style="line-height:1.35">{a}</span></div>'
    wave = f'<svg width="20" height="17" viewBox="0 0 17 14" fill="{t.accent}"><path d="M8.500 13L0 3.500a12.500 12.500 0 0 1 17 0z"/></svg>'
    return back(t.back) + LOGO(INK if t.name == 'light' else '#fff') + at(116, 150, computer(t, 180, 'outline')) + words(t, 298, 'Nothing here yet', 'Still looking. It helps to check these:') + \
        at(44, 408, tip(art('laptop', 24, t.accent), 'SyncBridge is open on your computer') + tip(wave, 'Both are on the same Wi-Fi,<br>not a guest network'), f'right:44px;color:{t.text}') + words(t, 640, '', '').replace('<h1 style="font-size:30px"></h1>', '<span class="sub">Or scan the code on its screen</span>') + scan_button(t)
both('connect-2-nothing-found', nothing)
def explain(t):
    sheet = f'<div class="a" style="left:10px;right:10px;bottom:10px;height:310px;border-radius:38px;background:{t.front};color:{t.text};padding:34px 26px 0"><h1 style="text-align:center">May SyncBridge look<br>for your computer?</h1><p class="sub" style="text-align:center;margin:12px 10px 0">Android will ask about nearby devices. SyncBridge only uses this to reach your computer on the same network.</p><div style="margin-top:30px">{button("Continue", VIOLET, "#fff", wide)}</div></div>'
    return back(t.back) + signal(332, ((640, .14), (500, .32), (360, .6)), t.ring) + LOGO(INK if t.name == 'light' else '#fff') + at(71, 249, computer(t, 270, 'outline')) + sheet
both('connect-3-nearby-permission', explain)
def number(t):
    # Dots, not the number: the real screen is the one to check.
    dots = ''.join(f'<circle cx="{x}" cy="90" r="8" fill="#fff"/>' for x in (92, 116, 140, 180, 204, 228))
    return back(t.back) + LOGO(INK if t.name == 'light' else '#fff') + disc(t, 226, 236) + at(96, 158, computer(t, 220, 'on', dots)) + \
        f'<div class="mid" style="top:368px;color:{t.text};font-size:72px;font-weight:300;letter-spacing:-.02em;line-height:1;font-variant-numeric:tabular-nums">482 915</div>' + words(t, 470, 'Does your Mac show<br>the same number?', 'A match means nobody is in between.', 26) + \
        at(26, 686, button('Yes, they match', VIOLET, '#fff', wide) + button('No', t.circle, t.text, wide + 'margin-top:10px'), 'right:26px')
both('connect-4-compare-number', number)
page('connect-5-camera-refused', back('#1D1833') + LOGO('#fff') + f'<svg class="a" style="inset:0" width="412" height="915" fill="none" stroke="#fff" stroke-opacity=".45" stroke-width="4" stroke-linecap="round">{"".join(corner(91, 237, r) for r in (0, 90, 180, 270))}</svg>' + at(176, 322, '<svg width="60" height="60" viewBox="0 0 20 20" fill="none" stroke="#B9A4FF" stroke-width="1.3"><path d="M2.500 6.500h3l1.500-2h6l1.500 2h3v9.500h-15z"/><circle cx="10" cy="11" r="2.800"/><path d="M2.500 2.500l15 15"/></svg>') + words(DARKS, 520, 'SyncBridge can’t see', 'The camera is off for this app. You can turn it on in Android’s settings.') + at(26, 686, button('Open settings', VIOLET, '#fff', wide) + button('Look nearby instead', '#ffffff1c', '#fff', wide + 'margin-top:10px'), 'right:26px') + status('#fff'))

# ---- Files.
CROSS = '<svg width="20" height="20" viewBox="0 0 20 20" stroke="#fff" stroke-width="1.7"><path d="M5 5l10 10M15 5L5 15"/></svg>'
end = lambda y, body: f'<div class="a" style="right:28px;top:{y}px;height:66px;display:flex;align-items:center;color:#fff">{body}</div>'
def slot(t, y, peek, name=None, off=False):
    made = bar(y, peek, name)
    if t.name == 'dark': made = made.replace(f'background:{INK}', 'background:#DDD6F3').replace('#EAE4FB', '#3A2F70').replace(f'fill="{VIOLET}"', 'fill="#B9A4FF"').replace(f'stroke="{VIOLET}"', 'stroke="#B9A4FF"').replace('border:1.5px solid #B9A4FF', 'border:1.5px solid #6B5BB0').replace('background:#B9A4FF', f'background:{VIOLET}')
    return f'<div style="opacity:.4">{made}</div>' if off else made
def screen(t, left, right, below, top, bottom, off=False):
    return back(t.front) + slope(left, right, below, t.stripe) + pill(t, off) + top + bottom
def listening(t): return slot(t, 140, .22) + words(t, 222, 'Listening', 'Files from your Mac land here', 28)
rest = lambda t: screen(t, 470, 400, VIOLET, slot(t, 158, .22) + words(t, 252, 'Listening', 'Files from your Mac land here', 28), fan(562) + '<div class="mid" style="top:664px;color:#fff"><h1>Flick one up</h1><p class="sub" style="margin-top:4px">or tap to pick from your phone</p></div>' + DARK('files'))
more = lambda y: f'<div class="mid" style="top:{y}px">{button("Send another", "#ffffff24", "#fff")}</div>'
both('files-1-ready', rest)
both('files-2-sending', lambda t: screen(t, 420, 350, VIOLET, listening(t), item(462, 'image', 'Beach.jpg', '2.4 of 3.8 MB, a few seconds left', 63, '#fff', '#ffffff24', '#ffffff33') + end(462, CROSS) + item(538, 'file-text', 'Tickets.pdf', 'Next', 0, '#fff', '#ffffff24', 'none') + end(538, CROSS) + more(634) + DARK('files')))
both('files-3-stopped', lambda t: screen(t, 420, 350, VIOLET, listening(t), item(462, 'image', 'Beach.jpg', 'Stopped. The Wi-Fi dropped out', 0, '#fff', '#ffffff24', 'none') + end(462, button('Try again', '#fff', '#3A2494', 'height:40px;padding:0 16px;font-size:14px;margin-right:-10px')) + item(538, 'file-text', 'Tickets.pdf', 'On your Mac, just now', 0, '#fff', '#ffffff24', 'none') + more(634) + DARK('files')))
def away(t):
    quiet = f'<div style="opacity:.5">{paper("music-notes", 92, -15, 144, 574, t.off_screen, t.off_edge, False)}{paper("film-strip", 92, 15, 268, 574, t.off_screen, t.off_edge, False)}{paper("image", 92, 0, 206, 562, "#EFEBFB" if t.name == "light" else "#5A5189", t.off_edge if t.name == "light" else "#B7AFD6", False)}</div>'
    dim = Theme(**{**vars(t), 'text': t.grey_text})
    return screen(t, 470, 400, t.grey, slot(t, 146, .1, None, True) + words(t, 218, 'Your Mac is away', 'It’s asleep, or on another network', 28) + middle(312, button('Try again', t.soft, t.soft_text)), quiet + words(dim, 664, 'Nothing to send to', 'This opens up when your Mac is back', 28) + nav('files', t.grey_text, '#ffffff66' if t.name == 'light' else '#ffffff24', t.grey_text), True)
both('files-4-away', away)

# ---- Sharing, once you've picked your computer in Android's own menu.
def share(t, title, detail, lit, progress):
    top = back('#0E0F14') + at(0, 52, photo) + back('#1D183366')
    line = f'<div style="margin:26px 8px 0;height:8px;border-radius:4px;background:{t.soft}"><div style="width:{progress}%;height:8px;border-radius:4px;background:{VIOLET if t.name == "light" else "#9B7BFF"}"></div></div>' if lit else ''
    act = button('Keep going in the background', t.soft, t.soft_text, wide + 'margin-top:26px') if lit else button('Try again', VIOLET, '#fff', wide + 'margin-top:26px') + button('Close', t.soft, t.soft_text, wide + 'margin-top:10px')
    return top + f'<div class="a" style="left:10px;right:10px;bottom:10px;height:{430 if lit else 440}px;border-radius:38px;background:{t.front};color:{t.text};padding:206px 26px 0;text-align:center"><h1>{title}</h1><p class="sub" style="margin-top:6px">{detail}</p>{line}{act}</div>' + \
        (paper('image', 74, -8, 116, 594, '#EAE4FB', VIOLET) if lit else '') + at(150 if lit else 116, 545 if lit else 536, computer(t, 190 if lit else 180, 'on' if lit else 'off'))
def shares(name, *args):
    for t in (LIGHTS, DARKS): page(f'{name}-{t.name}', share(t, *args) + status('#fff').replace('class="home" style="background:#fff"', f'class="home" style="background:{t.text}"'))
shares('share-1-sending', 'On its way', 'Beach.jpg to Manish’s Mac', True, 63)
shares('share-2-away', 'Your Mac is away', 'Beach.jpg wasn’t sent', False, 0)

# ---- Settings, behind the computer on Home.
def settings(t):
    head = f'<div class="a" style="left:18px;top:56px;width:44px;height:44px;border-radius:22px;background:{t.circle};display:flex;align-items:center;justify-content:center"><svg width="20" height="20" viewBox="0 0 100 100" fill="none" stroke="{t.text}" stroke-width="9"><path d="M64 20L34 50L64 80"/></svg></div>'
    choose = f'<div style="display:flex;height:50px;border-radius:25px;background:{t.soft};padding:4px;margin-top:14px;text-align:center;line-height:42px"><span style="flex:1;border-radius:21px;background:{VIOLET};color:#fff">Every time</span><span style="flex:1;color:{t.soft_text}">Ask me first</span></div>'
    line = lambda a, b: f'<div style="height:72px;display:flex;flex-direction:column;justify-content:center;line-height:1.4">{a}<span style="font-size:13px;opacity:.7">{b}</span></div>'
    sheet = f'<div class="a" style="left:0;right:0;top:342px;bottom:0;border-radius:36px 36px 0 0;background:{t.front};color:{t.text};padding:28px 28px 0">Connect by itself{choose}<div style="margin-top:14px">{line("Received files", "Download, in the SyncBridge folder")}{line("Run in the background", "Allowed")}{line("This phone’s name", "Pixel 9")}{line("About SyncBridge", "Version 1.0, free and open source")}</div></div>'
    red = '#B3261E' if t.name == 'light' else '#FFB4AB'
    return back(t.back) + head + at(121, 96, computer(t, 170)) + words(t, 226, 'Manish’s Mac', 'Connected', 26) + sheet + at(28, 800, button('Disconnect', t.soft, red, wide), 'right:28px')
both('settings', settings)
def leave(t):
    sheet = f'<div class="a" style="left:10px;right:10px;bottom:10px;height:350px;border-radius:38px;background:{t.front};color:{t.text};padding:34px 26px 0;text-align:center"><h1>Disconnect from<br>Manish’s Mac?</h1><p class="sub" style="margin:12px 10px 0">They’ll forget each other. Files you’ve received stay where they are.</p>{button("Stay connected", VIOLET, "#fff", wide + "margin-top:28px")}{button("Disconnect", t.soft, "#B3261E" if t.name == "light" else "#FFB4AB", wide + "margin-top:10px")}</div>'
    return back(t.back) + disc(t, 290) + at(56, 200, computer(t, 300)) + back('#1D183355') + sheet
both('disconnect', leave)
