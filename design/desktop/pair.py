"""Mockups of the one-phone version. Run: python3 pair.py <file with QR squares as 0s and 1s>"""
import connect as c  # Also redraws the older Connect mockups, which share the pieces.

svg, qr = c.svg, c.qr

CSS = c.CSS + '''
.full{position:absolute;inset:0;display:flex;flex-direction:column;align-items:center}
.wave{position:absolute;border-radius:50%;border:2px solid #6242D6;background:#ffffff26}
.near{display:flex;gap:10px;margin-top:20px;position:relative}
.near span{height:44px;padding:0 8px 0 10px;border-radius:14px;background:#fff;display:flex;align-items:center;gap:9px;box-shadow:0 2px 8px #2a1a731f}
.quiet{position:absolute;right:18px;bottom:14px;font-size:12px;color:#4B4468}
.phone{position:absolute;left:73px;top:38px;width:98px;height:204px;border-radius:19px;border:2px solid #4B4468;background:#fff;padding:4px}
.phone div{height:100%;border-radius:13px;background:#6242D6;display:flex;justify-content:center;padding-top:7px}.phone i{width:6px;height:6px;border-radius:3px;background:#fff}
.off{position:absolute;left:0;top:287px;width:244px;display:flex;justify-content:center}.off span{height:24px;padding:0 11px;border-radius:12px;font-size:12px;display:flex;align-items:center;background:#ffffff80;color:#4B4468}
.float{position:absolute;width:60px;height:60px;border-radius:14px;background:#fff;border:1px solid #E4E6EB;box-shadow:0 4px 12px #2a1a7318;display:flex;align-items:center;justify-content:center}
.veil{position:absolute;inset:0;background:#1a103a59;display:flex;align-items:center;justify-content:center;z-index:5}.ask{width:360px;background:#fff;border-radius:16px;padding:22px;box-shadow:0 20px 60px #1a103a55}'''

LIGHTS = '<div class="lights"><i></i><i></i><i></i></div>'

def write(name, body):
    open(name + '.html', 'w').write(f'<!DOCTYPE html><html lang="en"><meta charset="utf-8"><title>SyncBridge</title><style>{CSS}</style><body>{body}{LIGHTS}</body></html>')

def waiting(below):
    middle = 258
    waves = ''.join(f'<div class="wave" style="width:{d}px;height:{d}px;left:calc(50% - {d/2}px);top:{middle-d/2}px;opacity:{o}"></div>' for d, o in ((486, .16), (408, .36), (330, .66)))
    return f'''<div class="full">{waves}<div class="card" style="position:absolute;top:{middle-112}px;border:0;border-radius:26px;padding:16px">{qr(192)}</div>
<div style="height:516px;flex:none"></div><h1>Scan to connect your phone, Manish</h1><p class="sub" style="color:#4B4468">Open SyncBridge on your phone, on the same Wi-Fi</p>{below}</div><span class="quiet">Copy link</span>'''

near = lambda name: f'<span>{svg("art/device-mobile.svg", 24, "#6242D6")}{name}<b class="b" style="font-weight:400;margin-left:4px">Connect</b></span>'

write('pair-1-waiting', waiting(''))
write('pair-2-nearby', waiting(f'<div class="near">{near("Manish’s phone")}{near("Living room tablet")}</div>'))

def connected(over=''):
    row = lambda i, t, y, on=False: f'<div class="row {"sel" if on else ""}" style="top:{y}px">{svg(f"icons/{i}.svg", 20, "#6242D6" if on else "#4B4468")}{t}</div>'
    nav = ''.join(row(i, t, 332 + 40 * k, k == 0) for k, (i, t) in enumerate(c.NAV[1:])) + row('settings', 'Settings', 632)
    cards = ''.join(f'<div class="float" style="left:{200+x-30}px;top:{115+y-30}px">{svg(f"art/{a}.svg", 32, "#565E6C")}</div>' for a, x, y in (('image', -104, -62), ('music-notes', -146, 22), ('file-text', -88, 80), ('film-strip', 106, -48), ('file-zip', 124, 48)))
    big = '<div style="position:absolute;left:151px;top:13px;width:98px;height:204px;border-radius:19px;border:2px solid #4B4468;padding:4px;background:#fff"><div style="height:100%;border-radius:13px;background:#DDD6F3;display:flex;justify-content:center;padding-top:7px"><i style="width:6px;height:6px;border-radius:3px;background:#4B4468"></i></div></div>'
    return f'''<div class="phone"><div><i></i></div></div><div class="name">Manish’s phone</div><div class="off" style="top:282px"><span>Disconnect</span></div>{nav}
<main class="pane"><div class="head">Files</div><div class="body"><div style="position:relative;width:400px;height:230px">{cards}{big}</div><h1 style="margin-top:20px">Hi Manish, drop something in</h1><p class="sub">It goes straight to your phone</p><span class="b go" style="margin-top:18px">Choose files…</span></div></main>{over}'''

write('pair-3-connected', connected())
write('pair-4-disconnect', connected('''<div class="veil"><div class="ask"><h1 style="font-size:17px">Disconnect Manish’s phone?</h1><p class="sub" style="margin-top:4px">To connect it again, or connect another one, you’ll scan a new code.</p>
<div style="display:flex;justify-content:flex-end;gap:8px;margin-top:20px"><span class="b">Cancel</span><span class="b go">Disconnect</span></div></div></div>'''))
