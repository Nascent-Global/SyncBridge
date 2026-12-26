"""Round eleven of the phone, as pictures to approve before the app changes: each screen as it is
today beside what's proposed, at 360 dp wide, because that is where today's screens break. The
colours, sizes and words come from the app's code (ui/theme/Look.kt, ui/Rows.kt and each screen).
Writes round11.html, and only that. Run: python3 round11.py

design/desktop/round11.py uses the parts in here too."""
import os
import re

here = os.path.dirname(os.path.abspath(__file__))


def parts(name, end):
    """The drawing parts of an earlier round, up to `end`, without writing its page again."""
    source = open(os.path.join(here, name)).read()
    return source[:source.index(end)]


# svg, icon, art, laptop and the rest of the parts every round shares.
exec(parts('default.py', '\nTABS = '))

# The small icons exactly as the app draws them, all Phosphor.
ICONS = {name.lower(): path for name, path in re.findall(
    r'val (\w+) by icon\("([^"]+)"\)',
    open(os.path.join(here, '../../android/app/src/main/java/com/nascent/syncbridge/ui/Icons.kt')).read())}


def glyph(name, size, color, turn=0):
    return sized(f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 256 256" fill="currentColor"><path d="{ICONS[name]}"/></svg>', size, color, turn)


# ---- Contrast ----

def rgb(color):
    return [int(color.lstrip('#')[i:i + 2], 16) for i in (0, 2, 4)]


def over(front, back, alpha):
    """What `front` looks like at `alpha` on `back`."""
    return '#' + ''.join('%02X' % round(f * alpha + b * (1 - alpha)) for f, b in zip(rgb(front), rgb(back)))


def contrast(one, other):
    def light(color):
        r, g, b = (c / 12.92 if c <= .03928 else ((c + .055) / 1.055) ** 2.4 for c in (v / 255 for v in rgb(color)))
        return .2126 * r + .7152 * g + .0722 * b
    low, high = sorted((light(one), light(other)))
    return (high + .05) / (low + .05)


# ---- The two looks, from Look.kt. "computer" and "phone" are the Clipboard cards ----

NIGHT, DUSK, LILAC, PAPER, INK_TEXT = '#1D1833', '#2A2350', '#DDD6F3', '#F4F6F8', '#0B0D10'
LIGHT = dict(back=LILAC, front='#FFFFFF', raised='#FFFFFF', text=INK_TEXT, soft='#F0ECFD', softtext='#3A2494', circle='#FFFFFF',
             accent='#6242D6', body=NIGHT, bodyaway='#6E678C', screenaway='#C9BFEA', grey='#CBC6DA', greytext='#2F2A45',
             danger='#B3261E', stripe=LILAC, paper='#E6DEFF', computer=LILAC, phone='#F0ECFD')
DARK = dict(back=DUSK, front=NIGHT, raised='#332A5C', text=PAPER, soft='#FFFFFF1C', softtext='#E4DCFF', circle='#FFFFFF1C',
            accent='#B9A4FF', body=LILAC, bodyaway='#8C84B0', screenaway='#3D3568', grey='#352E5C', greytext='#D5CDF0',
            danger='#FFB4AB', stripe='#3A2F70', paper='#332A5C', computer='#453888', phone=DUSK)
for look in (LIGHT, DARK):
    look['mute'] = f'{look["text"]}B3'                        # The .7 that every small line has.
    look['line'] = f'{look["text"]}1F'
# Today's dark cards, 1.12:1 apart.
DARK_TODAY = {**DARK, 'computer': '#3A2F70', 'phone': '#332A5C'}


def variables(look):
    return ';'.join(f'--{name}:{color}' for name, color in look.items())


V = lambda name: f'var(--{name})'


def text(words, size=15, line=22, color='text', weight=400, extra='', tag='p'):
    """Every size goes through --z, so a screen can be drawn with bigger text."""
    return f'<{tag} style="font-size:calc({size}px*var(--z));line-height:calc({line}px*var(--z));font-weight:{weight};color:{V(color) if color else "inherit"};{extra}">{words}</{tag}>'


def small(words, color='mute', extra=''): return text(words, 13, 18, color, extra=extra)
def one_line(extra=''): return 'white-space:nowrap;overflow:hidden;text-overflow:ellipsis;' + extra


def button(words, back='#6242D6', color='#FFFFFF', height=54, size=16, pad=24, extra='', front=''):
    """PillButton. Its text wraps and the button grows, as in the app."""
    return f'<span class="btn11" style="min-height:{height}px;padding:8px {pad}px;background:{back};color:{color};font-size:calc({size}px*var(--z));line-height:calc({size * 1.375}px*var(--z));{extra}">{front}{words}</span>'


def round_button(name, size=48, color='text', icon_size=None, extra=''):
    return f'<b class="rnd" style="width:{size}px;height:{size}px;{extra}">{glyph(name, icon_size or round(size * .42), V(color))}</b>'


# ---- Parts of the app ----

def clock(color):
    return status(color).replace('class="status"', 'class="clock"')


def bar(on):
    items = ''
    for name, words in (('house', 'Home'), ('files', 'Files'), ('clipboard', 'Clipboard'), ('alerts', 'Alerts')):
        is_on = words == on
        color = 'accent' if is_on else 'tabink'
        items += f'<div><i style="background:{"color-mix(in srgb,var(--accent) 14%,transparent)" if is_on else "none"}">{glyph(name, 23, V(color))}</i>{text(words, 13, 18, color, 500 if is_on else 400, one_line())}</div>'
    return f'<div class="bar11">{items}</div>'


def chip(state='Connected', away=False, more=''):
    return f'''<div class="chip11"><b class="rnd" style="width:44px;height:44px;background:{V("soft")};margin-right:12px;{"opacity:.6" if away else ""}">{art("laptop", 26, V("accent"))}</b>
<div style="flex:1;min-width:0">{text("Manish’s Mac", extra=one_line())}{small(state, extra="white-space:nowrap;overflow:hidden")}</div>{more}{round_button("settings")}</div>'''


def phone(body, look=LIGHT, z=1, top=None, back='front', height=780):
    """A phone of 360 by 780 dp, with 32 for the clock and 24 for the gesture line."""
    tabink = f'{look["text"]}B8'
    return f'<div class="ph11" style="{variables(look)};--tabink:{tabink};--z:{z};background:{V(back)};height:{height}px">{clock(top or V("text"))}{body}<div class="line11"></div></div>'


# ---- 1. Home ----

FACTS = [('OS', 'macOS 27.3', None), ('Model', 'MacBook Air, 13-inch', None), ('Chip', 'Apple M3', None),
         ('Memory', '9.2 GB of 16 GB', 58), ('Disk', '212 GB free of 494 GB', 57), ('Battery', '84%, charging', 84),
         ('Uptime', '3 days, 4 hours', None), ('Link', '3.4 MB a second last time', None), ('SyncBridge', '0.1.0', None)]


def facts(name_color='accent', value_color='text', fill='accent'):
    rows = ''
    for name, value, share in FACTS:
        line = f'<i style="display:block;margin:3px 0 5px;width:150px;height:3px;border-radius:2px;background:{V("soft")}"><i style="display:block;height:3px;border-radius:2px;width:{share}%;background:{V(fill)}"></i></i>' if share else ''
        rows += f'<div style="display:flex;gap:8px;min-height:32px">{text(name, color=name_color, weight=500, extra="flex:none;width:calc(92px*var(--z))")}<div style="flex:1;min-width:0">{text(value, color=value_color)}{line}</div></div>'
    return rows


def mac(lit, width=124):
    """Laptop.kt. On violet it's drawn in the colours it has in the dark."""
    if lit:
        return laptop(width, LILAC, '#6242D6', '#9B7BFF')
    return laptop(width, '#6E678C', '#C9BFEA', lit=False)


def edge(ground):
    """The slanted edge under Home's header, and the stripe along it."""
    return f'<div class="slab" style="background:{ground}"></div><div class="stripe11"></div>'


def home_today(away, look=LIGHT):
    ink = look['greytext'] if away else '#FFFFFF'
    state = 'It’s asleep, or on another network' if away else 'Connected'
    since = 'last here 12 min ago' if away else 'for 2 h 14 min'
    # What the sizes in HomeTab.kt come to: 136 dp for the column, 101 for "Try again", 6 between,
    # and 29 left for a button that has 48 of padding. Its word gets no width at all, so it
    # breaks after every letter.
    if away:
        buttons = button('Try again', NIGHT, '#fff', 36, 13, extra='flex:none;width:101px;padding:8px 0') + f'<span style="flex:none;width:29px;height:196px;border-radius:15px;background:{ink}24"></span>'
    else:
        buttons = button('Disconnect', '#FFFFFF24', '#fff', 36, 13)
    squares = ''.join(f'<i style="width:22px;height:22px;border-radius:7px;background:{c}"></i>' for c in (NIGHT, '#3A2494', '#6242D6', '#9B7BFF', LILAC, look['soft']))
    return phone(f'''<div style="position:relative;height:278px;flex:none">{edge(look["grey"] if away else "#6242D6")}
<div style="position:absolute;right:12px;top:36px;color:{ink}">{round_button("settings").replace("var(--text)", ink)}</div>
<div style="position:absolute;left:28px;right:20px;top:62px;display:flex;gap:18px"><div style="padding-top:6px;flex:none">{mac(not away)}</div>
<div style="width:136px;color:{ink}">{text("Manish’s Mac", 22, 33, None, extra=one_line("letter-spacing:-.02em"))}<i style="display:block;width:136px;height:2px;margin:6px 0 8px;background:{ink};opacity:.35"></i>
{text(state, 15, 22, None, 500)}{text(since, 13, 18, None, extra="opacity:.78")}<div style="display:flex;gap:6px;align-items:flex-start;margin-top:10px">{buttons}</div></div></div></div>
<div class="body11" style="padding:24px 24px 0;{"opacity:.45" if away else ""}">{facts()}<div style="display:flex;gap:6px;margin-top:14px">{squares}</div></div>{bar("Home")}''', look, top=ink)


def home_header(away, look, big=False):
    """The header is as tall as what's in it, so it can hold a second line or bigger text."""
    ink = look['greytext'] if away else '#FFFFFF'
    name = 'Manish’s Mac is away' if away else 'Manish’s Mac'
    state = text('It’s asleep, or on another network', 15, 22, None, 500) + text('last here 12 min ago', 13, 18, None, extra='opacity:.85;margin-top:2px') if away else text('Connected', 15, 22, None, 500) + text('for 2 h 14 min', 13, 18, None, extra='opacity:.85')
    words = f'<div style="flex:1;min-width:0;padding-right:{0 if big else 34}px;color:{ink}">{text(name, 22, 28, None, extra="letter-spacing:-.02em")}<i style="display:block;max-width:150px;height:2px;margin:6px 0 8px;background:{ink};opacity:.35"></i>{state}</div>'
    return f'''<div style="position:relative;flex:none;min-height:222px;padding:62px 20px {72 if not big else 84}px 28px">{edge(look["grey"] if away else "#6242D6")}
<div style="position:absolute;right:12px;top:36px">{round_button("settings").replace("var(--text)", ink)}</div>
<div style="position:relative;display:flex;gap:{12 if big else 18}px;flex-direction:{"column" if big else "row"}"><div style="padding-top:6px;flex:none">{mac(not away)}</div>{words}</div></div>'''


def do_row(front, title, detail, end='send', last=False):
    return f'''<div style="display:flex;align-items:center;gap:14px;min-height:64px;padding:8px 0;border-bottom:1px solid {V("line")}"><b class="rnd" style="width:44px;height:44px;background:{V("soft")}">{glyph(front, 22, V("accent"))}</b>
<div style="flex:1;min-width:0">{text(title, weight=500)}{small(detail, extra=one_line())}</div>{glyph(end, 21, V("softtext"))}</div>'''


QUIET = f'<div style="border-top:1px solid {V("line")};margin-top:14px;min-height:56px;display:flex;align-items:center">{text("Disconnect", color="mute", weight=500)}</div>'


def home(away, look=LIGHT, z=1, sheet=''):
    if away:
        body = f'''{button("Try again", extra="width:100%")}{small("You can send again when it’s back. Nothing is kept for later.", extra="text-align:center;margin:10px 0 18px")}
{small("When it was last here", extra=f"border-top:1px solid {V('line')};padding-top:14px;margin-bottom:8px")}{facts("mute", "mute", "bodyaway")}'''
    else:
        body = do_row('files', 'Send files', 'Photos, documents, anything') + do_row('clipboard', 'Send what’s copied', '“See you at the station at six”') + f'<div style="height:16px"></div>{facts()}'
    ink = look['greytext'] if away else '#FFFFFF'
    return phone(f'{home_header(away, look, z > 1.2)}<div class="body11" style="padding:{22 if away else 8}px 24px 0">{body}{QUIET}</div>{bar("Home")}{sheet}', look, z, top=ink)


def home_end(look=LIGHT):
    """The end of the page, scrolled down."""
    return f'<div class="ph11" style="{variables(look)};--z:1;background:{V("front")};height:auto;padding:14px 24px 0;border-radius:18px">{facts()}{QUIET}</div>'


# ---- 2 to 4. Files ----

LONG = 'Rental agreement, Rua das Flores 12, signed by both.pdf'


def slot(busy=False):
    return f'''<div style="position:relative;width:132px;height:44px;margin:6px auto 0;flex:none"><div style="position:absolute;left:18px;top:6px;width:96px;height:{30 if busy else 20}px;border-radius:0 0 16px 16px;background:{V("slotpaper")};border:1.5px solid color-mix(in srgb,var(--accent) 45%,transparent)"></div>
<div style="position:absolute;left:0;top:0;width:132px;height:12px;border-radius:6px;background:{V("body")}"><i style="position:absolute;right:5px;top:3px;width:6px;height:6px;border-radius:3px;background:{V("slotlight")}"></i></div></div>'''


def sheet_of_paper(drawing, width, height, x, y, turn, faint=False):
    return f'<div style="position:absolute;left:{110 + x - width / 2}px;top:{104 - height + y}px;width:{width}px;height:{height}px;transform:rotate({turn}deg);{"opacity:.8" if faint else ""}"><svg viewBox="0 0 78 96" preserveAspectRatio="none" style="position:absolute;inset:0;width:100%;height:100%"><path d="M13 0H54L78 24V83A13 13 0 0 1 65 96H13A13 13 0 0 1 0 83V13A13 13 0 0 1 13 0Z" fill="{V("paper")}"/></svg><div style="position:absolute;left:0;right:0;top:{height * .3}px;display:flex;justify-content:center">{art(drawing, 28, V("accent"))}</div></div>'


def papers(today=False, off=False):
    """Three papers tucked behind the send button. Nothing shows below its middle."""
    stack = sheet_of_paper('file-text', 60, 74, -38, 6, -13, True) + sheet_of_paper('image', 60, 74, 38, 6, 13, True) + sheet_of_paper('film-strip', 68, 84, 0, 0, 0)
    if today:
        send = f'<b class="rnd" style="position:absolute;left:146px;top:70px;width:68px;height:68px;background:{V("grey") if off else "#6242D6"}">{glyph("send", 30, "#fff")}</b>'
    else:
        send = f'<div style="position:absolute;left:0;right:0;top:76px;display:flex;justify-content:center">{button("Send files", height=56, pad=0, extra="padding:8px 26px 8px 22px;gap:10px", front=glyph("send", 22, "#fff"))}</div>'
    return f'<div style="position:relative;height:152px;flex:none;{"opacity:.4" if off else ""}"><div style="position:absolute;left:70px;top:0;width:220px;height:104px;overflow:hidden">{stack}</div>{send}</div>'


def file_row(drawing, name, detail, up, end='check', bad=False):
    color = 'danger' if bad else 'mute'
    ends = {'check': f'<span style="padding-right:14px">{glyph("check", 20, V("accent"))}</span>',
            'open': text('Open', color='softtext', weight=500, extra='padding:0 2px 0 4px'),
            'close': round_button('close'), 'retry': round_button('retry')}
    return f'''<div style="display:flex;align-items:center;gap:14px;min-height:72px;padding:8px 0;border-bottom:1px solid {V("line")}">{art(drawing, 32, V("accent"))}<div style="flex:1;min-width:0">{text(name, weight=500, extra=one_line())}
<div style="display:flex;gap:5px"><span style="flex:none;padding-top:calc(2.5px*var(--z))">{glyph("up" if up else "down", 13, V(color))}</span>{small(detail, color, "flex:1;min-width:0")}</div></div>{ends[end]}</div>'''


def offer(today, name=LONG, detail='2.4 MB'):
    if today:
        answers = button('No', V('front'), V('softtext'), 40, extra='flex:none') + button('Take it', height=40, extra='flex:none;margin-right:6px')
        inside = f'<div style="display:flex;align-items:center;gap:12px;min-height:48px">{art("file-text", 34, V("accent"))}<div style="flex:1;min-width:0">{text(name, weight=500, extra=one_line("text-overflow:clip"))}{small(detail)}</div>{answers}</div>'
        pad = '12px 10px 12px 18px'
    else:
        answers = button('No thanks', V('front'), V('softtext'), 48, pad=8, extra='flex:1 1 118px') + button('Take it', height=48, pad=8, extra='flex:1 1 118px')
        inside = f'''<div style="display:flex;align-items:center;gap:12px;min-height:48px">{art("file-text", 34, V("accent"))}<div style="flex:1;min-width:0">{text(name, weight=500, extra="display:-webkit-box;-webkit-line-clamp:3;-webkit-box-orient:vertical;overflow:hidden;overflow-wrap:anywhere")}{small(detail)}</div></div>
<div style="display:flex;flex-wrap:wrap;gap:8px;margin-top:12px">{answers}</div>'''
        pad = '14px 14px 14px 16px'
    return f'''<div style="position:relative;padding:6px 0 10px"><i style="position:absolute;left:50%;top:-1px;margin-left:-9px;width:18px;height:18px;border-radius:4px;transform:rotate(45deg);background:{V("bubble")}"></i>
<div style="position:relative;border-radius:24px;background:{V("bubble")};padding:{pad}">{inside}</div></div>'''


def away_note(extra=''):
    """The one way both Files and Clipboard say why sending is off. Grey is the app's colour for
    "sending is off" (Look.grey), and the button is the one thing that can be done about it."""
    return f'''<div style="border-radius:22px;background:{V("grey")};padding:14px 14px 14px 16px;display:flex;flex-wrap:wrap;gap:10px 12px;align-items:center;justify-content:space-between;{extra}"><div style="flex:1 1 150px;min-width:0">{text("Manish’s Mac is away", color="greytext", weight=500)}{small("Nothing is kept for later", "greytext")}</div>{button("Try again", height=48, size=15, pad=18)}</div>'''


TODAY_ROWS = file_row('file-text', 'Boarding pass.pdf', 'Saved in Download', False) + file_row('image', 'Harbour at sunset.jpg', 'Arrived on your Mac', True) + file_row('folder', 'Trip', 'Saved in Download', False)
ROWS = file_row('file-text', 'Boarding pass.pdf', 'Saved in Download/SyncBridge', False, 'open') + file_row('image', 'Harbour at sunset.jpg', 'It arrived', True) + file_row('folder', 'Trip', 'Saved in Download/SyncBridge', False, 'open')


def files(inside, bottom, look=LIGHT, z=1, state='Connected', away=False, busy=False):
    look = {**look, 'bubble': look['stripe'] if look['front'] == NIGHT else look['back'], 'slotpaper': look['raised'] if look['front'] == NIGHT else look['soft'],
            'slotlight': look['accent'] if look['front'] == NIGHT else '#E6DEFF'}
    return phone(f'<div style="height:32px;flex:none"></div>{chip(state, away)}{slot(busy)}<div class="body11" style="padding:0 24px;display:flex;flex-direction:column">{inside}</div>{bottom}{bar("Files")}', look, z)


def pointing(name, words, extra=''):
    return f'<div style="display:flex;gap:6px;justify-content:center;align-items:flex-start;{extra}"><span style="padding-top:calc(4px*var(--z));flex:none">{glyph(name, 14, V("accent"))}</span>{text(words, color="mute", extra="text-align:center")}</div>'


EMPTY_TODAY = text('What moves between this phone and your Mac is listed here', color='mute', extra='text-align:center;padding:96px 16px 0')
EMPTY = pointing('down', 'What your Mac sends comes out here', 'margin-top:4px') + '<div style="flex:1"></div>' + pointing('up', 'What you send goes up from here', 'margin-bottom:14px')


# ---- 4 and 5. Clipboard ----

def card(mine, when, words, look, end, open_it=False):
    """One thing that was copied. `end` is "copy", "send", or "off" for a send that can't go."""
    names = {'copy': 'copy', 'send': 'send', 'off': 'send'}
    act = f'<span style="{"opacity:.4" if end == "off" else ""}">{round_button(names[end], 48, "softtext", 21)}</span>'
    opens = f'<span style="min-height:48px;display:flex;align-items:center;padding:0 4px 0 12px">{text("Open", color="softtext", weight=500)}</span>' if open_it else ''
    return f'''<div style="border-radius:22px;background:{V("phone" if mine else "computer")};padding:12px 6px 12px 16px;margin-bottom:10px;display:flex;align-items:center;gap:4px"><div style="flex:1;min-width:0"><div style="display:flex;gap:6px;align-items:center">{art("device-mobile" if mine else "laptop", 18, V("accent"))}{small(when, extra=one_line())}</div>
{text(words, 16, 22, weight=500, extra="margin-top:6px;overflow-wrap:anywhere")}</div>{opens}{act}</div>'''


def clipboard(look=LIGHT, z=1, away=False, note='', today=False, link=False):
    off = 'off' if away else 'send'
    cards = card(True, 'Just now', 'See you at the station at six', look, off) + card(False, '5 min. ago', 'Dinner at 7, Rua das Flores 12', look, 'copy')
    cards += card(False, '40 min. ago', 'https://example.com/tickets/2041', look, 'copy', link) + card(True, '2 hr. ago', 'Gate B12, boarding 18:40', look, off)
    cards += card(False, '2 hr. ago', 'Move the launch to Thursday, and ask Asha about the banner', look, 'copy')
    sync = f'<b class="rnd" style="width:40px;height:40px;margin-right:4px;background:{V("accent")}">{glyph("sync", 20, V("front"))}</b>'
    state = ('It’s asleep, or on another network' if today else 'Away') if away else 'Connected'
    return phone(f'<div style="height:32px;flex:none"></div>{chip(state, away, sync + round_button("trash", 48, "text", 21))}<div class="body11" style="padding:12px 24px 0">{note}{cards}</div>{bar("Clipboard")}', look, z)


# ---- 6. The question for a pairing link ----

def link_question(look=LIGHT, z=1):
    inside = f'''{text("Connect to a computer?", 27, 33, extra="letter-spacing:-.02em;text-align:center")}
<div style="align-self:stretch;margin:18px 0 0;border-radius:22px;background:{V("soft")};padding:12px 16px;display:flex;gap:14px;align-items:center">{art("laptop", 32, V("accent"))}<div style="min-width:0">{text("192.168.1.23", 16, 22, weight=500)}{small("The address in the link")}</div></div>
{text("It takes the place of Manish’s Mac. Files you’ve received stay where they are.", color="mute", extra="text-align:center;margin-top:16px")}
{text("Only go on if you just scanned the code on your own computer.", color="mute", extra="text-align:center;margin:8px 0 24px")}
{button("Stay connected", extra="width:100%")}{button("Connect", V("soft"), V("softtext"), extra="width:100%;margin-top:10px")}'''
    return f'<div style="position:absolute;inset:0;background:#1D183373;z-index:8"></div><div class="sheet11" style="background:{V("raised")}">{inside}</div>'


# ---- 7. The engine can't load ----

def app_name():
    return f'<div style="position:absolute;left:0;right:0;top:44px;display:flex;gap:8px;justify-content:center;align-items:center"><svg width="26" height="26" viewBox="0 0 100 100" fill="none" stroke-width="11"><path d="M78 26H44L30 40L50 60" stroke="{V("text")}"/><path d="M22 74H56L70 60L50 40" stroke="{V("accent")}"/></svg>{text("SyncBridge", 16, 22, weight=500)}</div>'


def looking():
    rings = ''.join(f'<i style="position:absolute;left:{180 - d / 2}px;top:{300 - d / 2}px;width:{d}px;height:{d}px;border-radius:50%;border:2px solid {V("accent")};opacity:{o}"></i>' for d, o in ((560, .14), (440, .32), (320, .6)))
    return phone(f'''{rings}{app_name()}<div style="position:absolute;left:60px;top:226px">{laptop(240, "#6E678C", dashed=True)}</div>
<div style="position:absolute;left:24px;right:24px;top:470px;padding-top:20px;text-align:center;background:{V("back")}">{text("Looking for your computer", 27, 33, extra="letter-spacing:-.02em")}{text("Open SyncBridge on it", color="mute", extra="margin-top:4px")}</div>
<div style="position:absolute;left:0;right:0;top:560px;height:170px;background:{V("back")};display:flex;align-items:center;justify-content:center"><b class="rnd" style="width:84px;height:84px;background:#6242D6;box-shadow:0 0 0 7px #ffffff8c">{glyph("scan", 36, "#fff")}</b></div>''', back='back')


def no_start(look=LIGHT, z=1):
    return phone(f'''{app_name()}<div style="flex:1;display:flex;flex-direction:column;align-items:center;justify-content:center;text-align:center;padding:90px 28px 40px">
<b class="rnd" style="width:96px;height:96px;background:{V("circle")}">{art("device-mobile", 52, V("accent"))}</b>
{text("SyncBridge couldn’t start", 27, 33, extra="letter-spacing:-.02em;margin-top:24px")}
{text("A part it needs didn’t load on this phone. If trying again doesn’t help, install SyncBridge once more.", color="mute", extra="margin-top:8px")}
{text("Files you’ve received stay where they are.", color="mute", extra="margin:8px 0 28px")}
{button("Try again", extra="min-width:200px")}</div>''', look, z, back='back')


# ---- The page ----

CSS11 = '''*{box-sizing:border-box;margin:0;padding:0}
body{background:#EFECF7;color:#1D1833;font:15px/1.5 system-ui,sans-serif;padding:40px 36px 80px}
.lead{max-width:70ch;color:#4B4468}h1{font-size:26px;font-weight:600;letter-spacing:-.01em;margin-bottom:6px}
section{margin-top:56px}h2{font-size:20px;font-weight:600;margin-bottom:4px}section>p{max-width:75ch;color:#4B4468}
.wall{display:flex;flex-wrap:wrap;gap:32px 24px;margin-top:20px;align-items:flex-start}
figcaption{font-size:14px;margin-top:12px;color:#3B3558;line-height:1.4}figcaption b{font-weight:600;color:#1D1833}
.shot{width:288px}.shot .fit{width:288px;border-radius:24px;overflow:hidden;box-shadow:0 0 0 1px #1D183333,0 10px 28px #1a103a22}
.ph11{width:360px;zoom:.8;position:relative;overflow:hidden;display:flex;flex-direction:column;font-family:Roboto,"Google Sans",system-ui,sans-serif;color:var(--text)}
.ph11 *{margin:0}.body11{flex:1;min-height:0;overflow:hidden}.body11>*{flex-shrink:0}
.clock{position:absolute;z-index:4;left:0;right:0;top:0;height:32px;padding:0 20px;display:flex;align-items:center;justify-content:space-between;font-size:13px;font-weight:500}.clock span+span{display:flex;gap:6px;align-items:center}
.line11{position:absolute;z-index:9;left:126px;bottom:9px;width:108px;height:4px;border-radius:2px;background:var(--text)}
.btn11{display:inline-flex;align-items:center;justify-content:center;text-align:center;border-radius:40px;font-weight:500}
.rnd{display:inline-flex;align-items:center;justify-content:center;border-radius:50%;flex:none}
.bar11{flex:none;display:flex;border-top:1px solid var(--line);background:var(--front);padding:0 8px 24px;min-height:93px}.bar11 div{flex:1;min-width:0;padding-top:10px;display:flex;flex-direction:column;align-items:center;gap:4px}.bar11 p{max-width:100%}.bar11 i{width:60px;height:32px;border-radius:16px;display:flex;align-items:center;justify-content:center}
.chip11{flex:none;margin-top:8px;min-height:52px;padding:0 12px 0 24px;display:flex;align-items:center}
.slab{position:absolute;inset:0;clip-path:polygon(0 0,100% 0,100% calc(100% - 61px),0 100%)}
.stripe11{position:absolute;left:0;right:0;bottom:-14px;height:68px;background:var(--soft);clip-path:polygon(0 61px,100% 0,100% 7px,0 68px)}
.sheet11{position:absolute;z-index:9;left:10px;right:10px;bottom:34px;border-radius:38px;padding:32px 26px 24px;display:flex;flex-direction:column;align-items:center}
.words{border-collapse:collapse;font-size:14px;margin-top:18px}.words td,.words th{text-align:left;padding:7px 22px 7px 0;border-bottom:1px solid #1D183322;font-weight:400;vertical-align:top}.words th{font-weight:600}'''


def shot(caption, body, label=''):
    label = f'<b>{label}.</b> ' if label else ''
    return f'<figure class="shot"><div class="fit">{body}</div><figcaption>{label}{caption}</figcaption></figure>'


def section(title, words, *shots):
    return f'<section><h2>{title}</h2><p>{words}</p><div class="wall">{"".join(shots)}</div></section>'


def table(head, rows):
    return '<table class="words"><tr>' + ''.join(f'<th>{h}</th>' for h in head) + '</tr>' + ''.join('<tr>' + ''.join(f'<td>{c}</td>' for c in row) + '</tr>' for row in rows) + '</table>'


T, P, D = 'Today', 'Proposed', 'Proposed, dark'


def pairs():
    """Every new pair of colours, worked out."""
    out = []
    for name, look in (('light', LIGHT), ('dark', DARK)):
        for what, front, back in (
            ('White on the violet pill', '#FFFFFF', '#6242D6'),
            ('Text on the grey “is away” card', look['greytext'], look['grey']),
            ('Text on the computer’s card', look['text'], look['computer']),
            ('Small text on the computer’s card', over(look['text'], look['computer'], .7), look['computer']),
            ('Device drawing on the computer’s card', look['accent'], look['computer']),
            ('“Open” and copy on the computer’s card', look['softtext'], look['computer']),
            ('Small text on the phone’s card', over(look['text'], look['phone'], .7), look['phone']),
            ('Send icon on the phone’s card', look['softtext'], look['phone']),
            ('“Open” in the list of files', look['softtext'], look['front']),
            ('Facts while away, and “Disconnect”', over(look['text'], look['front'], .7), look['front']),
            ('“No thanks” in the bubble', look['softtext'], look['front']),
        ):
            out.append((what, name, front, back, f'{contrast(front, back):.1f}:1'))
        out.append(('The two cards against each other', name, look['computer'], look['phone'], f'{contrast(look["computer"], look["phone"]):.2f}:1'))
    out.append(('The two dark cards today', 'dark', DARK_TODAY['computer'], DARK_TODAY['phone'], f'{contrast(DARK_TODAY["computer"], DARK_TODAY["phone"]):.2f}:1'))
    return out


def page():
    today_away = files(TODAY_ROWS, papers(True, True), state='It’s asleep, or on another network', away=True)
    note = f'<div style="padding:10px 24px 14px;flex:none">{away_note()}</div>'
    big_files = lambda inside, **more: files(inside, papers(), z=1.5, **more)
    home_wall = [
        shot('“Try again” takes 101 of the 136 dp beside the drawing. “Disconnect” gets 29, no room for its word, and stretches down. Worked out from the sizes in the code.', home_today(True), T),
        shot('One button, full width, where the thumb is. The name says it’s away. The facts are readable, without violet.', home(True), P),
        shot('The same.', home(True, DARK), D)]
    home_wall2 = [
        shot('Facts, and a row of the app’s own colours. Nothing to do but disconnect.', home_today(False), T),
        shot('The two things people come for, then the facts. “Disconnect” waits at the end of the page.', home(False), P),
        shot('The same.', home(False, DARK), D),
        shot('The end of the page, scrolled. No colour squares. “Disconnect” still asks first.', home_end(), P)]
    parts_ = [
        section('1. Home, with the computer away', 'The header is now as tall as what’s in it, so a long name or bigger text can’t run out of the grey.', *home_wall),
        section('Home, connected', 'The rows are the ones the app has in Settings and Alerts. The small plane is the one from the Clipboard cards: it means “this goes up”.', *home_wall2),
        '<section><h2>What “Send what’s copied” says under it</h2><p>With sync on, copied text goes up by itself when the app opens, so the row has to be honest about that.</p>' + table(('When', 'The small line', 'A tap')
            , (('There is text that hasn’t gone', '“See you at the station at six”', 'Sends it'), ('It has gone, by itself or by a tap', 'Ready to paste on your Mac', 'Sends it once more'),
               ('A password manager marked it', 'Something private', 'Sends it'), ('Nothing is copied', 'Nothing copied yet', 'Nothing. The plane is gone and the words are quiet'))) + '</section>',
        section('2. A file is offered', 'The name has the whole width, and up to three lines. The answers sit under it, equally wide, 48 dp tall.',
                shot('About 47 dp are left for the name.', files(offer(True) + TODAY_ROWS, papers(True), busy=True), T),
                shot('“No thanks”, as on the computer.', files(offer(False) + ROWS, papers(), busy=True), P),
                shot('The same.', files(offer(False) + ROWS, papers(), DARK, busy=True), D)),
        section('3. Files, at rest and empty', 'The round button becomes a pill with its word. The papers stay as they are, and can still be flicked.',
                shot('A plane, and nothing that says what it does.', files(TODAY_ROWS, papers(True)), T),
                shot('What came from the computer ends in “Open”, and the whole row opens it. What was sent keeps its tick.', files(ROWS, papers()), P),
                shot('One sentence in the middle, about the list.', files(EMPTY_TODAY, papers(True)), T),
                shot('One line at each end, with the arrows the list uses later.', files(EMPTY, papers()), P)),
        section('4. While the computer is away', 'Files and Clipboard say it with the same card. Grey is already the app’s colour for “sending is off”.',
                shot('The papers fade. Nothing says why, or what to do.', today_away, T),
                shot('The papers slide down out of the way, and the reason stands where the button was.', files(ROWS, note, state='Away', away=True), P),
                shot('The send icons fade. The line at the top is cut off.', clipboard(away=True, today=True), T),
                shot('The same card on top of the list, and “Away” in the top row, which fits.', clipboard(away=True, note=away_note('margin-bottom:10px'), link=True), P),
                shot('Files.', files(ROWS, note, DARK, state='Away', away=True), D),
                shot('Clipboard.', clipboard(DARK, away=True, note=away_note('margin-bottom:10px'), link=True), D)),
        section('5. Clipboard in the dark, and a card that is a link', 'The phone’s card gets the app’s own dusk, the computer’s a clear violet. When the whole text is one web address, “Open” stands beside copy.',
                shot('The two shades are 1.12:1 apart.', clipboard(DARK_TODAY, today=True), T),
                shot('1.49:1 apart, more than the 1.21:1 in light.', clipboard(DARK, link=True), D),
                shot('In light the shades stay. Only “Open” is new.', clipboard(link=True), 'Proposed, light')),
        section('6. A pairing link was opened', 'Any page or app can open such a link, so nothing happens without a yes. The answer that changes nothing is the violet one, as in “Disconnect?”. After “Connect” it goes on as today.',
                shot('Nothing asks. The link is used at once.', home_today(False), T),
                shot('It names the address, and what it replaces.', home(False, sheet=link_question()), P),
                shot('The same.', home(False, DARK, sheet=link_question(DARK)), D)),
        section('7. SyncBridge couldn’t start', 'For a phone where the engine can’t load. Today the app then looks for a computer that it can never find.',
                shot('Looks forever.', looking(), T), shot('Says so, and what to do.', no_start(), P), shot('The same.', no_start(DARK), D)),
        section('With text at 1.5 times the size', 'The narrow phone again. Pages scroll, so what is cut off at the bottom is reached by scrolling. On Home the words go under the drawing from 1.3 times on.',
                shot('Home, away', home(True, z=1.5)), shot('Home', home(False, z=1.5)), shot('A file is offered', big_files(offer(False) + ROWS, busy=True)),
                shot('Files, empty', big_files(EMPTY)), shot('Files, away', files(ROWS, note, z=1.5, state='Away', away=True)),
                shot('Clipboard, away', clipboard(z=1.5, away=True, note=away_note('margin-bottom:10px'), link=True)),
                shot('The link’s question', home(False, z=1.5, sheet=link_question())), shot('Couldn’t start', no_start(z=1.5))),
        '<section><h2>Contrast</h2><p>Text needs 4.5:1, icons and the parts of controls 3:1.</p>' + table(('What', 'Look', 'Front', 'Behind', 'Contrast'), pairs()) + '</section>',
    ]
    return f'''<!DOCTYPE html><html lang="en"><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><title>SyncBridge on the phone: round eleven, for approval</title><style>{CSS11}</style><body>
<h1>Round eleven, the phone</h1><p class="lead">Pictures only. The app stays as it is until you say yes. Every phone here is 360 dp wide, the narrow kind. The names, files and messages are made up.</p>{"".join(parts_)}</body></html>'''


if __name__ == '__main__':
    open(os.path.join(here, 'round11.html'), 'w').write(page())
    for row in pairs():
        print(*row, sep='  ')
