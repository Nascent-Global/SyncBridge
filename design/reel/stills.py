"""The screens the teaser shows, as pictures in output/reel. Run: python3 stills.py <file with QR squares>
They come from the design drawings, with a neutral name instead of a real one."""
import os, re, sys
here = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(here, '../desktop'))
import connect as c
out = os.path.join(here, '../../output/reel')
android = os.path.join(here, '../android')
PALE, VIOLET, INK = '#DDD6F3', '#6242D6', '#1D1833'

def phone(name, source, change=lambda s: s):
    s = open(os.path.join(android, source + '.html')).read().replace('Manish’s Mac', 'My Mac')
    open(os.path.join(out, name + '.html'), 'w').write(change(s))

def home(s):
    # As built: plain words under the name, no status chip.
    s = re.sub(r'<span style="display:inline-flex;align-items:center;gap:10px;height:36px.*?Connected</span>', '', s, flags=re.S)
    return s.replace('<h1 style="font-size:30px">My Mac</h1>', '<h1 style="font-size:30px">My Mac</h1><p class="sub" style="margin-top:2px">Connected</p>').replace('top:462px;display:flex', 'top:484px;display:flex')

phone('scan', '3-scan')
phone('home', 'home2-2-empty-light', home)
phone('files', 'clearer-files-light')
for n in ('6-clipboard', '7-alerts', '8-trackpad', '9-slides'):
    phone(n[2:], n)

rings = ''.join(f'<div style="position:absolute;left:{450-d/2}px;top:{262-d/2}px;width:{d}px;height:{d}px;border-radius:50%;border:2px solid {VIOLET};opacity:{o}"></div>' for d, o in ((520, .2), (410, .4), (300, .7)))
dots = ''.join(f'<i style="width:12px;height:12px;border-radius:6px;background:{k}"></i>' for k in ('#FF5F57', '#FEBC2E', '#28C840'))
open(os.path.join(out, 'desktop-code.html'), 'w').write(f'''<!DOCTYPE html><html lang="en"><meta charset="utf-8"><title>SyncBridge</title><body style="margin:0;width:900px;height:600px;overflow:hidden;position:relative;background:{PALE};font:15px system-ui;color:#0B0D10">
{rings}<div style="position:absolute;left:18px;top:18px;display:flex;gap:8px">{dots}</div>
<div style="position:absolute;left:356px;top:168px;padding:16px;border-radius:26px;background:#fff;box-shadow:0 18px 40px #3A249433">{c.qr(156)}</div>
<div style="position:absolute;left:0;right:0;top:468px;text-align:center"><div style="font-size:24px;letter-spacing:-.01em">Scan to connect your phone</div><div style="opacity:.7;margin-top:6px">Open SyncBridge on your phone, on the same Wi-Fi</div></div></body></html>''')
s = open(os.path.join(here, '../desktop/clearer-files.html')).read()
open(os.path.join(out, 'desktop-files.html'), 'w').write(s)
