"""The desktop changes I'd make next, for approval before the app changes. Run: python3 next.py

It draws three screens with the pieces of build.py, and next.html, which shows them together with
what's different from the app today.
"""
import os
import re
import build
from build import shell, BAR, SW, I, O, TH

os.chdir(os.path.dirname(os.path.abspath(__file__)))

# Trackpad and Slides do nothing yet, so they leave the sidebar until they do.
build.NAV = [('file', 'Files', ''), ('clipboard', 'Clipboard', ''), ('bell', 'Notifications', '3')]

ICO = lambda d: f'<svg class="ico" viewBox="0 0 24 24" style="width:17px;height:17px">{d}</svg>'
COPY = ICO('<rect x="8" y="8" width="12" height="12" rx="2"/><path d="M16 8V5a1 1 0 0 0-1-1H5a1 1 0 0 0-1 1v10a1 1 0 0 0 1 1h3"/>')
SEND = ICO('<path d="M20.5 3.5 3 9.6l7 3.4 3.4 7z"/><path d="M10 13l4.5-4.5"/>')
TRASH = ICO('<path d="M4 6h16M9 6V4h6v2M6.5 6l.8 13.5h9.4L17.5 6M10 10v6M14 10v6"/>')

STYLE = '''<style>
.cards{flex:1;overflow:hidden;padding:14px 20px;display:flex;flex-direction:column;gap:8px}
.card{border-radius:10px;padding:11px 12px 11px 14px;display:flex;align-items:center;gap:12px}
.card.far{background:#F1EDFC}.card.here{background:#E2DAF8}
.card b{display:block;font-weight:500;font-size:14px;line-height:1.35}
.card small{display:block;font-size:12px;color:var(--t2);margin-top:2px}
.card .do{width:32px;height:32px;border-radius:16px;background:#FFFFFFB0;display:flex;align-items:center;justify-content:center;color:var(--acc);flex:none}
.note{padding:0 20px 14px;font-size:12px;color:var(--t2)}
.tool{width:28px;height:28px;border-radius:7px;background:var(--ctl);display:flex;align-items:center;justify-content:center;color:var(--t2)}
.sets{flex:1;padding:6px 24px;max-width:600px}
.sets h3{font-size:12px;font-weight:600;color:var(--t2);margin:16px 0 2px}
.sets .o{height:52px}
.sets .b.out{background:none;border:1px solid var(--line);color:#B3261E}
</style>'''


def card(text, who, when, here=False):
    return (f'<div class="card {"here" if here else "far"}"><div class="grow"><b class="el">{text}</b>'
            f'<small>{who}, {when}</small></div><div class="do">{SEND if here else COPY}</div></div>')


clip = STYLE + BAR('Clipboard', f'<div class="lab" style="margin-left:auto;margin-right:10px">Sync the clipboard{SW(1)}</div>',
                   f'<div class="tool">{TRASH}</div>') + f'''<div class="cards">
{card('Rua da Bica 14, 2nd floor, 1200-054 Lisboa', 'From your phone', '15:58')}
{card('museu.example/visit', 'From this computer', '11:46', True)}
{card('Table for eight, Friday at 20:30', 'From your phone', '10:20')}
{card('Flight lands 15:55, terminal 1', 'From this computer', '09:12', True)}
</div><div class="note">Copied text is forgotten after 3 hours, as on the phone.</div>'''


def alert(letter, head, text, when):
    return (f'<div class="li">{TH(letter)}<div class="grow"><b class="el">{head}</b>'
            f'<small class="el">{text}</small></div><span>{when}</span></div>')


noti = STYLE + BAR('Notifications', f'<div class="lab" style="margin-left:auto;margin-right:10px">Show on this computer{SW(1)}</div>',
                   f'<div class="tool">{TRASH}</div>') + f'''<div class="grow" style="padding:6px">
{alert('M', 'Messages: Ines', 'Landed! Can you send the photos?', '16:12')}
{alert('M', 'Messages: Jonas', 'Table’s booked for eight', '15:40')}
{alert('C', 'Calendar', 'Pick up the car at 17:30', '15:30')}
{alert('B', 'Bank', 'Card payment of €24.60', '13:08')}
{alert('W', 'Weather', 'Rain expected after 21:00', '08:00')}
</div><div class="note">What arrived on your phone since SyncBridge opened. Forgotten when you quit.</div>'''

sets = STYLE + BAR('Settings') + f'''<div class="sets">
<h3>This computer</h3>
{O('Open when the Mac starts', 'So your phone finds it without you', SW(1))}
<h3>With Maya’s phone</h3>
{O('Sync the clipboard', 'What you copy here goes to the phone, and back', SW(1))}
{O('Show the phone’s notifications', 'As notifications of this computer', SW(1))}
{O('Take files without asking', 'Only from Maya’s phone', SW(0))}
<h3>Files</h3>
{O('Saved in Downloads/SyncBridge', '', '<span class="b">Show</span>')}
<h3>About</h3>
{O('SyncBridge 0.1.0', 'This computer shows as Maya’s MacBook Air', '<span class="b out">Disconnect</span>')}
</div>'''

CHANGES = [
    ('Clipboard', 'next-clipboard', [
        'One list of cards in place of the list and the large text beside it, as on the phone.',
        'Lighter cards came from the phone, darker ones from this computer.',
        'One round button on each: copy for the phone’s, send again for this computer’s.',
        'The sync switch and a bin for the whole list sit in the top row.',
        'Text is forgotten after 3 hours, not only when you quit.',
    ]),
    ('Notifications', 'next-notifications', [
        'The screen is empty today. It would list what arrived on the phone, newest first.',
        'A switch turns showing them on this computer on or off; the bin clears the list.',
        'Choosing which apps may pass stays for later, with the phone’s Alerts tab.',
    ]),
    ('Settings', 'next-settings', [
        'Today there is one switch. The others move here from where they are scattered, in groups.',
        '"Take files without asking" is new on the computer; the phone already has it.',
        'Where files are saved, with a button that shows the folder.',
        'Disconnect also lives here, besides under the phone in the sidebar.',
    ]),
    ('Sidebar, on every screen', None, [
        'Trackpad and Slides leave the list until they do something.',
        'Under the phone’s name: its real battery, which the phone would start telling the computer.',
    ]),
]

PHONE = """<div class="screen"><svg viewBox="0 0 100 214" preserveAspectRatio="xMidYMid slice" fill="none" stroke-width="30">
<rect width="100" height="214" fill="#2A1A73"/><path d="M130 88H62L12 138L70 196" stroke="#6242D6"/><path d="M-20 222H52L104 170L46 112" stroke="#B79FFF"/></svg>
<div class="cam"></div><div class="clock">16<br>20</div><div class="date">Friday 12 June</div></div>"""


def window(page):
    """One written screen as a piece of a bigger page, with what shared.js would draw already drawn."""
    icons = dict(re.findall(r"(\w+):'([^']*)'", open('shared.js').read()))
    html = open(page + '.html').read()
    html = html[html.index('>', html.index('<body')) + 1:html.index('<script')]
    html = re.sub(r'<i data-i="(\w+)"></i>',
                  lambda found: f'<svg class="ico" viewBox="0 0 20 20">{icons.get(found.group(1), "")}</svg>', html)
    html = html.replace('<div class="phone"></div>', f'<div class="phone">{PHONE}</div>')
    return f'<div class="win light wide">{html}<div class="lights"><i></i><i></i><i></i></div></div>'


if __name__ == '__main__':
    shell('next-clipboard', 'Clipboard', clip)
    shell('next-notifications', 'Notifications', noti)
    shell('next-settings', 'Settings', sets)
    # One page that needs nothing else: the styles are written into it, for the window instead of the page.
    styles = ''.join(open(sheet).read() for sheet in ('shared.css', 'shell.css')).replace('body{', '.win{')
    parts = ''
    for title, page, points in CHANGES:
        frame = window(page) if page else ''
        items = ''.join(f'<li>{point}</li>' for point in points)
        parts += f'<section><div class="say"><h2>{title}</h2><ul>{items}</ul></div>{frame}</section>'
    open('next.html', 'w').write(f"""<!DOCTYPE html><html lang="en"><meta charset="utf-8"><title>Desktop: what I'd change next</title>
<style>{styles}
html body{{margin:0;padding:36px 40px 60px;background:#EFECF7;color:#1D1833;font:15px/1.5 system-ui}}
h1{{font-size:26px;font-weight:650;letter-spacing:-.01em;margin:0 0 6px}}
p.lead{{margin:0 0 30px;color:#4B4468;max-width:70ch}}
section{{display:flex;gap:32px;align-items:flex-start;margin-bottom:40px}}
.say{{width:300px;flex:none;padding-top:8px}}
.say h2{{font-size:18px;font-weight:650;margin:0 0 8px}}
.say ul{{margin:0;padding-left:18px;color:#3B3558}}.say li{{margin-bottom:7px}}
.win{{border-radius:12px;box-shadow:0 10px 30px #1a103a26;flex:none}}
</style>
<h1>Desktop: what I'd change next</h1>
<p class="lead">Nothing here is in the app yet. The names and messages are made up. Files stays as it is.</p>
{parts}</html>""")
