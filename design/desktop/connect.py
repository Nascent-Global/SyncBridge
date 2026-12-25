"""Mockups of pairing on the Connect screen. Run: python3 connect.py <file with QR squares as 0s and 1s>"""
import os, re, sys
rows = open(sys.argv[1]).read().split()
os.chdir(os.path.dirname(os.path.abspath(__file__)))
ASSETS = '../../rust/crates/desktop/assets/'

def svg(path, size, color):
    s = open(ASSETS + path).read().strip().replace('stroke="#000"', f'stroke="{color}"').replace('fill="#000"', f'fill="{color}"').replace('fill="currentColor"', f'fill="{color}"')
    return s.replace('<svg ', f'<svg style="width:{size}px;height:{size}px;flex:none;display:block" ', 1)

def qr(size):
    """Round dots, violet corners, and the logo in a hole in the middle. The code repairs what's missing."""
    grid = [r[1:-1] for r in rows[1:-1]]
    n = len(grid)
    hole = 11
    edge = (n - hole) / 2
    corner = lambda x, y: (x < 7 or x >= n - 7) and y < 7 or x < 7 and y >= n - 7
    middle = lambda x, y: edge <= x < n - edge and edge <= y < n - edge
    on = lambda x, y: 0 <= x < n and 0 <= y < n and grid[y][x] == '1' and not corner(x, y) and not middle(x, y)
    dots = ''
    for y in range(n):
        for x in range(n):
            if on(x, y):
                dots += f'<circle cx="{x+.5}" cy="{y+.5}" r=".46"/>'
                # Join neighbours in a row, so lines read as pills.
                if on(x + 1, y): dots += f'<rect x="{x+.5}" y="{y+.04}" width="1" height=".92"/>'
    eyes = ''.join(f'<rect x="{x+.5}" y="{y+.5}" width="6" height="6" rx="2" fill="none" stroke="#6242D6"/><rect x="{x+2}" y="{y+2}" width="3" height="3" rx="1" fill="#0B0D10"/>' for x, y in ((0, 0), (n - 7, 0), (0, n - 7)))
    logo = f'<g transform="translate({edge+.75} {edge+.75}) scale({(hole-1.5)/100})"><rect width="100" height="100" rx="24" fill="#0B0D10"/><g fill="none" stroke-width="11"><path d="M78 26H44L30 40L50 60" stroke="#F4F6F8"/><path d="M22 74H56L70 60L50 40" stroke="#9B7BFF"/></g></g>'
    return f'<svg width="{size}" height="{size}" viewBox="0 0 {n} {n}" style="display:block"><g fill="#0B0D10">{dots}</g>{eyes}{logo}</svg>'

CSS = '''*{box-sizing:border-box;margin:0;padding:0}body{width:900px;height:680px;overflow:hidden;background:#DDD6F3;color:#0B0D10;font:13px/1.6 system-ui;position:relative}
.lights{position:absolute;left:10px;top:12px;display:flex;gap:9px}.lights i{width:14px;height:14px;border-radius:7px;background:#FF5F57}.lights i+i{background:#FEBC2E}.lights i+i+i{background:#28C840}
.dev{position:absolute;left:73px;top:38px;width:98px;height:204px;border-radius:15px;border:2px dashed #4B446866}.dev.on{border:0;background:#6242D6}
.name{position:absolute;left:0;top:250px;width:244px;text-align:center;font-size:15px}.name small{display:block;font-size:12px;color:#4B4468;margin-top:-2px}
.row{position:absolute;left:8px;width:228px;height:40px;border-radius:9px;display:flex;align-items:center;gap:12px;padding-left:20px}.row.sel{background:#FFFFFFB8}
.pane{position:absolute;left:244px;top:8px;right:8px;bottom:8px;border-radius:11px;background:#fff;overflow:hidden}.head{height:48px;border-bottom:1px solid #E4E6EB;padding:0 16px;display:flex;align-items:center;font-size:14px;position:relative;background:#fff;z-index:2}
.body{position:absolute;inset:48px 0 0;display:flex;flex-direction:column;align-items:center;justify-content:center}
.ring{position:absolute;border:2px solid #6242D6;border-radius:50%;background:#6242D608}
.card{position:relative;background:#fff;border:1px solid #E4E6EB;border-radius:20px;padding:16px;box-shadow:0 6px 20px #2a1a7324}
h1{font-size:20px;font-weight:400;letter-spacing:-.01em;line-height:1.4;position:relative}.sub{color:#565E6C;position:relative}
.b{height:28px;padding:0 12px;border-radius:7px;background:#ECEEF2;display:inline-flex;align-items:center;font-size:12px;position:relative}.pill{height:28px;padding:0 13px 0 11px;border-radius:14px;border:1px solid #CFC6EE;color:#3A2494;display:flex;align-items:center;gap:7px;font-size:12px;background:#F6F3FF}.pill.open{background:#6242D6;border-color:#6242D6;color:#fff}
.pop{position:absolute;right:16px;top:46px;width:246px;background:#fff;border:1px solid #E4E6EB;border-radius:16px;padding:16px;box-shadow:0 12px 36px #2a1a7338;line-height:1.5}
.devices{width:440px;margin-top:20px;border:1px solid #E4E6EB;border-radius:12px;position:relative;background:#fff}.device{min-height:58px;padding:0 14px;display:flex;align-items:center;gap:12px}.device+.device{border-top:1px solid #E4E6EB}.device small{font-size:12px;color:#565E6C}.device.on{background:#F9F7FF;border-radius:12px 12px 0 0}
.tile{width:38px;height:38px;border-radius:10px;background:#F0ECFD;display:flex;align-items:center;justify-content:center;flex:none}.b.go{background:#6242D6;color:#fff}'''
NAV = [('connect', 'Connect'), ('files', 'Files'), ('clipboard', 'Clipboard'), ('notifications', 'Notifications'), ('trackpad', 'Trackpad'), ('slides', 'Slides')]

def page(name, body, phone=None, extra=''):
    row = lambda i, t, y, on=False: f'<div class="row {"sel" if on else ""}" style="top:{y}px">{svg(f"icons/{i}.svg", 20, "#6242D6" if on else "#4B4468")}{t}</div>'
    nav = ''.join(row(i, t, 310 + 40 * k, k == 0) for k, (i, t) in enumerate(NAV)) + row('settings', 'Settings', 632)
    label = f'{phone[0]}<small>{phone[1]}</small>' if phone else 'No phone yet'
    open(name + '.html', 'w').write(f'<!DOCTYPE html><html lang="en"><meta charset="utf-8"><title>Connect</title><style>{CSS}</style><body><div class="lights"><i></i><i></i><i></i></div><div class="dev {"on" if phone else ""}"></div><div class="name">{label}</div>{nav}<main class="pane"><div class="head"><span style="flex:1">Connect</span>{extra}</div><div class="body">{body}</div></main></body></html>')

QR_ICON = '<svg style="width:15px;height:15px;flex:none" viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.6"><path d="M1.500 1.500h5v5h-5zM9.500 1.500h5v5h-5zM1.500 9.500h5v5h-5zM9.500 9.500h2v2M14.500 9.500v2M9.500 14.500h2M14.500 14.500v-.5"/></svg>'
pill = lambda open_: f'<span class="pill {"open" if open_ else ""}">{QR_ICON}Show QR code</span>'

def signal():
    ring = lambda d, o: f'<div class="ring" style="width:{d}px;height:{d}px;left:calc(50% - {d/2}px);top:calc(50% - {d/2}px);opacity:{o}"></div>'
    return f'''<div style="position:relative;width:480px;height:270px;flex:none;margin-top:30px">{ring(266, .14)}{ring(198, .36)}{ring(130, .62)}
<div style="position:absolute;left:calc(50% - 39px);top:calc(50% - 39px);width:78px;height:78px;border-radius:39px;background:#6242D6;display:flex;align-items:center;justify-content:center">{svg("art/laptop.svg", 40, "#fff")}</div></div>'''

def device(name, model, action, on=False):
    return f'''<div class="device {"on" if on else ""}"><span class="tile">{svg("art/device-mobile.svg", 24, "#6242D6")}</span><div style="flex:1;line-height:1.4">{name}<br><small>{model}</small></div>{action}</div>'''

found = [('Manish’s phone', 'Google Pixel 9'), ('Living room tablet', 'Samsung Galaxy Tab S10')]
connect = '<span class="b">Connect</span>'

def looking(devices, title='Looking for your phone, Manish', sub='Open SyncBridge on your phone, on the same Wi-Fi'):
    return f'{signal()}<h1 style="margin-top:6px">{title}</h1><p class="sub">{sub}</p><div class="devices" style="margin-bottom:auto">{devices}</div>'

both = ''.join(device(n, m, connect) for n, m in found)

# 1. Still searching, with what it found so far.
page('connect-1-devices', looking(both), extra=pill(False))

# 2. The pill opens the QR code. Scanning it connects right away.
page('connect-2-qr', looking(both), extra=pill(True) + f'''<div class="pop">{qr(212)}<div style="margin-top:12px;text-align:center">Scan it with your phone</div>
<div style="text-align:center;color:#565E6C;font-size:12px">No number to compare</div><div style="display:flex;justify-content:space-between;align-items:center;margin-top:12px"><span class="b">Copy link</span><span style="color:#565E6C;font-size:12px">New code in 4:32</span></div></div>''')

# 3. Connecting from the list. Both screens show the same number, so nobody else can slip in.
ask = f'''<div class="device on" style="height:auto;padding:14px 16px;flex-wrap:wrap"><span class="tile">{svg("art/device-mobile.svg", 24, "#6242D6")}</span><div style="flex:1;line-height:1.4">Manish’s phone<br><small>Does your phone show this number?</small></div>
<span style="font-size:24px;letter-spacing:.06em;font-variant-numeric:tabular-nums">482 913</span><div style="width:100%;display:flex;gap:8px;justify-content:flex-end"><span class="b">No, cancel</span><span class="b go">Yes, connect</span></div></div>'''
page('connect-3-number', looking(ask + device(*found[1], connect)), extra=pill(False))

# What happens once the phone has scanned it.
phone = '<div style="width:86px;height:179px;border-radius:16px;border:2px solid #6242D6;padding:4px;background:#fff;position:relative"><div style="height:100%;border-radius:11px;background:#D8D0F5;display:flex;justify-content:center;padding-top:6px"><i style="width:6px;height:6px;border-radius:3px;background:#6242D6"></i></div></div>'
laptop = '<div style="width:210px;position:relative"><div style="width:172px;height:114px;margin:0 auto;border:2px solid #6242D6;border-radius:12px 12px 0 0;padding:4px;background:#fff"><div style="height:100%;border-radius:6px;background:#D8D0F5"></div></div><div style="height:9px;background:#6242D6;border-radius:0 0 9px 9px"></div></div>'
page('connect-4-paired', f'''<div style="display:flex;align-items:center;gap:0">{laptop}<div style="width:74px;height:2px;background:repeating-linear-gradient(90deg,#6242D6 0 6px,transparent 6px 12px)"></div>{phone}</div>
<h1 style="margin-top:30px">Connected to Manish’s phone</h1><p class="sub">You only need to do this once</p><div style="display:flex;gap:8px;margin-top:18px"><span class="b go">Send a file</span><span class="b">Forget this phone</span></div>''', ('Manish’s phone', 'Google Pixel 9'))
