"""Round twelve of the phone, as pictures to approve before the app changes. It draws what DESIGN.md
says and nothing else: each screen as the app has it today beside what's specified, 360 dp wide.
"Today" follows the app's code as it stood on 2026-12-26 at 21:10 (ui/theme/Look.kt, ui/Rows.kt and
each screen). Where DESIGN.md leaves something open, both ways are drawn and the caption says so.
Writes round12.html, and only that. Run: python3 round12.py"""
import os
import re
import sys

sys.dont_write_bytecode = True  # Reading round 11's parts must leave no file behind.
from round11 import ICONS, art, contrast, glyph, here, one_line, over, sized, status

NAME, PHONE = 'Manish’s Mac', 'Manish’s Pixel'
FILL, NIGHT, LILAC = '#6242D6', '#1D1833', '#DDD6F3'

# ---- Type: today's four sizes (ui/theme/Type.kt), and the four of DESIGN.md 5.3 ----

TYPE_TODAY = dict(title='32px', title_l='40px', head='27px', head_l='33px', body='15px', body_l='22px', small='13px', small_l='18px',
                  btn='16px', btn_l='22px', tab='13px', tab_l='18px', track='-.02em')
TYPE_NEW = dict(title='32px', title_l='40px', head='24px', head_l='32px', body='16px', body_l='24px', small='14px', small_l='20px',
                btn='16px', btn_l='24px', tab='12px', tab_l='16px', track='0')


# ---- Colour: today's two looks (Look.kt), and the table in DESIGN.md 5.2 ----

def light(new):
    look = dict(surface='#FFFFFF', ground=LILAC, raised='#FFFFFF', text='#0B0D10', accent=FILL, fill=FILL, control='#F0ECFD',
                pc=LILAC, mine='#F0ECFD', grey='#CBC6DA', ongrey='#2F2A45', danger='#B3261E', body=NIGHT, bodyaway='#6E678C',
                screenaway='#C9BFEA', paper='#E6DEFF', slotpaper='#F0ECFD', slotlight='#E6DEFF', bubble=LILAC, knobon='#FFFFFF',
                tabink='#0B0D10B8', tabon=FILL, ind='#6242D624', notch='#FFFFFF40', circle='#FFFFFF', shadow='#3A249438')
    if new:
        look.update(soft='#565E6C', ctext='#0B0D10', link=FILL, off='#6E7686', line='#E4E6EB', shade='#1A103A59', _new=True, _typ=TYPE_NEW)
    else:
        look.update(soft='#0B0D10B3', ctext='#3A2494', link='#3A2494', off='#0B0D1038', line='#0B0D101F', shade='#1D183373', _new=False, _typ=TYPE_TODAY)
    return look


def dark(surface, ground, raised, pc, grey, accent='#CBBBFF'):
    """One of the dark sets of 5.2. The values the table gives for set B hold for C and A too,
    and the phone's card is each set's own ground, as it is today."""
    return dict(surface=surface, ground=ground, raised=raised, text='#F4F6F8', accent=accent, fill=FILL, control='#FFFFFF1C', pc=pc,
                mine=ground, grey=grey, ongrey='#E4DEF5', danger='#FFB4AB', body=LILAC, bodyaway='#8C84B0', screenaway=raised,
                paper=raised, slotpaper=raised, slotlight=accent, bubble=pc, knobon=surface, tabink='#F4F6F8B8', tabon=accent,
                ind=accent + '24', notch='#1D183340', circle='#FFFFFF1C', shadow='#00000000', soft='#CFC9E3', ctext='#F4F6F8', link=accent,
                off='#9D95C0', line='#FFFFFF1F', shade='#0B0D1099', _new=True, _typ=TYPE_NEW)


L_TODAY, L_NEW = light(False), light(True)
SETS = {'C': dark('#251F40', '#312951', '#3E3561', '#493B86', '#3B3748'), 'B': dark('#2E2748', '#3B3259', '#483E69', '#52438C', '#443F52'),
        'A': dark('#37304F', '#443C60', '#514870', '#5D4D94', '#4E495B')}
D_NEW = SETS['B']
D_TODAY = {**dark(NIGHT, '#2A2350', '#332A5C', '#453888', '#352E5C', '#B9A4FF'), 'soft': '#F4F6F8B3', 'ctext': '#E4DCFF', 'link': '#E4DCFF',
           'off': '#F4F6F838', 'line': '#F4F6F81F', 'shade': '#1D183373', 'ongrey': '#D5CDF0', 'screenaway': '#3D3568', 'bubble': '#3A2F70',
           '_new': False, '_typ': TYPE_TODAY}
# Today's Remote is on Night whatever the look, with white for what's chosen (Shell.kt, Bar).
REMOTE_TODAY = {**D_TODAY, 'tabink': '#FFFFFFB8', 'tabon': '#FFFFFF', 'ind': '#FFFFFF2E', 'line': '#FFFFFF1F', 'soft': '#FFFFFFB3'}


def as_today(look):
    """A dark set on the screens the app has today, so that only the colour changes."""
    return {**look, '_new': False, '_typ': TYPE_TODAY}


def variables(look):
    # The sizes are --f-body and so on, so that "body" can also be the laptop's colour.
    sizes = {f'f-{k}': v for k, v in look['_typ'].items()}
    return ';'.join(f'--{k}:{v}' for k, v in {**look, **sizes}.items() if not k.startswith('_'))


def V(name): return f'var(--{name})'
def faint(color, share): return f'color-mix(in srgb,{color} {share}%,transparent)'


# ---- Parts ----

def T(words, role='body', color='text', weight=400, extra='', tag='p'):
    paint = f'color:{V(color) if color in COLOURS else color};' if color else ''
    return f'<{tag} class="t-{role}" style="{paint}font-weight:{weight};{extra}">{words}</{tag}>'


COLOURS = set(L_NEW) | {'onfill'}


def pill(words, back=FILL, color='#FFFFFF', height=56, pad=24, role='btn', weight=500, extra='', front=''):
    """PillButton: its words wrap and it grows, as in the app."""
    return f'<span class="pill t-{role}" style="min-height:{height}px;padding:8px {pad}px;background:{back};color:{color};font-weight:{weight};{extra}">{front}{words}</span>'


def rnd(name, size=48, color=None, icon=None, back='none', extra=''):
    return f'<b class="rnd" style="width:{size}px;height:{size}px;background:{back};{extra}">{glyph(name, icon or round(size * .42), color or V("text"))}</b>'


def toggle(on):
    track, knob, side = (V('accent'), V('knobon'), 'flex-end') if on else (V('off'), '#FFFFFF', 'flex-start')
    return f'<i class="toggle" style="background:{track};justify-content:{side}"><i style="background:{knob}"></i></i>'


def line(title, detail=None, end='', height=72, front='', faded=False, last=False):
    """Line in Rows.kt: something in front, a title with a detail under it, something at the end."""
    under = T(detail, 'small', 'soft') if detail else ''
    return f'''<div class="line" style="min-height:{height}px;{"opacity:.6;" if faded else ""}{"border:0;" if last else ""}">{front}<div style="flex:1;min-width:0">{T(title, weight=500)}{under}</div>{end}</div>'''


def lap(width, body, screen, lit=True, notch='#FFFFFF40', dots=''):
    """Laptop.kt, at any width."""
    mark = '<g transform="translate(121 52) scale(.78)"><path d="M78 26H44L30 40L50 60" fill="none" stroke="#F4F6F8" stroke-width="11"/><path d="M22 74H56L70 60L50 40" fill="none" stroke="#9B7BFF" stroke-width="11"/></g>' if lit else ''
    spots = ''.join(f'<circle cx="{x}" cy="90" r="8" fill="{dots}"/>' for x in (92, 116, 140, 180, 204, 228)) if dots else ''
    return f'''<svg width="{width}" height="{width * 198 / 320:.1f}" viewBox="0 0 320 198" style="display:block;flex:none;position:relative"><rect x="34" y="4" width="252" height="172" rx="16" fill="{body}"/><rect x="42" y="12" width="236" height="156" rx="9" fill="{screen}"/>{mark}{spots}<path d="M4 176H316V180a14 14 0 0 1-14 14H18A14 14 0 0 1 4 180Z" fill="{body}"/><path d="M130 176h60v2a5 5 0 0 1-5 5h-50a5 5 0 0 1-5-5Z" fill="{notch}"/></svg>'''


def outline_lap(width, color):
    return f'<svg width="{width}" height="{width * 198 / 320:.1f}" viewBox="0 0 320 198" style="display:block" fill="none" stroke="{color}" stroke-width="4" stroke-dasharray="9 9" stroke-linecap="round"><rect x="36" y="6" width="248" height="168" rx="15"/><path d="M4 176H316V180a14 14 0 0 1-14 14H18A14 14 0 0 1 4 180Z"/></svg>'


def handset(height, body, screen):
    """The phone as Stage.kt draws it beside the computer: 76 by 156, 5 of rim."""
    width = height * 76 / 156
    return f'<i style="display:block;flex:none;width:{width:.1f}px;height:{height}px;border-radius:{height * .096:.1f}px;background:{body};padding:{height * .032:.1f}px"><i style="display:block;width:100%;height:100%;border-radius:{height * .064:.1f}px;background:{screen}"></i></i>'


def clock(color): return status(color).replace('class="status"', 'class="clock"')


TABS = (('house', 'Home'), ('files', 'Files'), ('clipboard', 'Clipboard'), ('alerts', 'Alerts'), ('trackpad', 'Remote'))


def solid(name, size, color):
    """A stand-in for Phosphor's filled weight, which isn't in the repository: the regular icon's
    outer line, filled. Only for question 2."""
    outer = re.split(r'(?<=[Zz])', ICONS[name])[0]
    return sized(f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 256 256" fill="currentColor"><path d="{outer}"/></svg>', size, color)


def bar(on, look, is_filled=False, mark=None, z=1):
    """Today: 72 high, a 60 by 32 indicator, a 23 icon, words 13 / 18 (Shell.kt). Specified in 4.0:
    64 high, 56 by 32, 24, words 12 / 16."""
    new = look['_new']
    ind, size, pad = (56, 24, '6px 0') if new else (60, 23, '10px 0 8px')
    # Five words in 360 dp can't reach twice their size. They stop where "Clipboard" still fits.
    grow = min(z, 1.25 if new else 1.1)
    items = ''
    for name, words in TABS:
        is_on = words == on
        draw = solid if is_on and is_filled else glyph
        dot = f'<u style="position:absolute;left:calc(50% + 8px);top:2px;width:6px;height:6px;border-radius:3px;background:{V("accent")}"></u>' if mark == words else ''
        items += f'''<div style="padding:{pad}"><i style="width:{ind}px;background:{V("ind") if is_on else "none"}">{draw(name, size, V("tabon" if is_on else "tabink"))}{dot}</i>{T(words, 'tab', 'tabon' if is_on else 'tabink', 500 if is_on else 400, one_line(f"--z:{grow}"))}</div>'''
    return f'<div class="bar" style="{"" if new else "border-top:1px solid " + V("line")}">{items}</div>'


def chip(look, state='Connected', away=False, more='', z=1):
    """ComputerChip: the computer, small, on top of every tab. Unchanged (P17)."""
    new = look['_new']
    lines = 'display:-webkit-box;-webkit-line-clamp:2;-webkit-box-orient:vertical;overflow:hidden' if z >= 1.6 else one_line()
    return f'''<div class="chip"><b class="rnd" style="width:44px;height:44px;background:{V("control")};margin-right:12px"><span style="{"opacity:.6" if away else ""}">{art("laptop", 26, V("accent"))}</span></b>
<div style="flex:1;min-width:0">{T(NAME, extra=lines)}{T(state, 'small', 'soft', extra="white-space:nowrap;overflow:hidden")}</div>{more}{rnd("settings", icon=24 if new else 20)}</div>'''


def phone(body, look, z=1, top=None, back='surface', height=780):
    """A phone of 360 by 780 dp, with 32 for the clock and 24 for the gesture line."""
    return f'<div class="ph" style="{variables(look)};--z:{z};background:{V(back)};height:{height}px">{clock(top or V("text"))}{body}<div class="gesture"></div></div>'


SPACE = '<div style="height:32px;flex:none"></div>'  # Under the clock.


# ---- 1. Home ----

FACTS = [('System', 'macOS 27.3', None), ('Model', 'MacBook Air, 13-inch', None), ('Chip', 'Apple M3', None),
         ('Memory', '9.2 GB of 16 GB', 58), ('Disk', '212 GB free of 494 GB', 57), ('Battery', '84%, charging', 84),
         ('On for', '3 days, 4 hours', None), ('Speed', '3.4 MB a second last time', None), ('SyncBridge', '0.1.0', None)]


def facts(name_color, value_color='text', fill='accent'):
    rows = ''
    for name, value, share in FACTS:
        thin = f'<i class="thin"><i style="width:{share}%;background:{V(fill)}"></i></i>' if share else ''
        rows += f'<div style="display:flex;gap:8px;min-height:32px">{T(name, color=name_color, weight=500, extra="flex:none;width:calc(92px*var(--z))")}<div style="flex:1;min-width:0">{T(value, color=value_color)}{thin}</div></div>'
    return rows


def colours(dim=False):
    """The row of the app's colours at the end of Home (round 6). Question 9."""
    return f'<div style="display:flex;gap:6px;margin-top:14px;{"opacity:.45" if dim else ""}">' + ''.join(
        f'<i style="width:22px;height:22px;border-radius:7px;background:{c}"></i>' for c in (NIGHT, '#3A2494', FILL, '#9B7BFF', LILAC, V('control'))) + '</div>'


def on_header(away, width=124):
    """On violet the computer has the colours it has in the dark, with its glow. Away, the light ones."""
    if away:
        return lap(width, '#6E678C', '#C9BFEA', lit=False)
    return f'<span style="position:relative;display:block"><i style="position:absolute;inset:-22px -20px -18px;background:radial-gradient(ellipse closest-side,#7C5CE08C,#7C5CE000)"></i>{lap(width, LILAC, FILL, notch="#1D183340")}</span>'


def slab(ground): return f'<div class="slab" style="background:{ground}"></div><div class="stripe"></div>'


def home_today(look, state='here'):
    """HomeTab.kt: the name at 22 / 28, and "Disconnect" a 36 dp pill in the row under the state."""
    away = state == 'away'
    ink = V('ongrey') if away else '#FFFFFF'
    name, words, since = (f'{NAME} is away', 'It’s asleep, or on another network', 'last here 12 min ago') if away else (NAME, 'Connected', 'for 2 h 14 min')
    hold = lambda inner: f'<span style="display:flex;align-items:center;min-height:48px">{inner}</span>'
    pills = (hold(pill('Try again', NIGHT, '#FFFFFF', 36, role='small', weight=400)) if away else '') + hold(pill('Disconnect', faint(ink, 14), ink, 36, role='small', weight=400))
    if state == 'nofacts':
        page = T('Your Mac hasn’t said more about itself yet.', color='soft') + colours()
    elif away:
        page = T('When it was last here', 'small', 'soft', extra='margin-bottom:8px') + facts('soft', 'soft', 'bodyaway') + colours(True)
    else:
        page = facts('accent') + colours()
    return phone(f'''<div class="header" style="padding:62px 20px 62px 28px">{slab(V("grey") if away else FILL)}
<div style="position:absolute;right:12px;top:36px">{rnd("settings", color=ink)}</div>
<div style="position:relative;display:flex;gap:18px"><div style="padding-top:6px;flex:none">{on_header(away)}</div>
<div style="flex:1;min-width:0;padding-right:34px;color:{ink}">{T(name, 'head', None, extra="font-size:22px;line-height:28px")}<i class="rule"></i>
{T(words, color=None, weight=500)}{T(since, 'small', None, extra="opacity:.85")}<div style="display:flex;flex-wrap:wrap;gap:0 8px;margin-top:4px">{pills}</div></div></div></div>
<div class="page" style="padding:24px 24px 0"><div class="rows">{page}</div></div>{bar("Home", look)}''', look, top=ink)


def disconnect(ink):
    """4.2: a shape with an outline 1.5 thick, an icon and the word, 48 high, as wide as its words."""
    return f'<span class="pill t-btn" style="min-height:48px;padding:0 20px 0 16px;gap:8px;border:1.5px solid {ink};color:{ink};font-weight:500">{glyph("close", 20, ink)}Disconnect</span>'


def missing(more=0):
    """The "not allowed yet" card of 4.2: the most important missing thing, its one button, and how many more."""
    rest = f'<div style="display:flex;align-items:center;gap:4px;min-height:48px;margin-top:4px">{T(f"And {more} more", color="link", weight=500)}{glyph("caret", 16, V("link"))}</div>' if more else ''
    return f'''<div style="border-radius:24px;background:{V("control")};padding:16px;margin-bottom:24px">{T(f"Files from {NAME} can’t ask while SyncBridge is closed")}
<div style="margin-top:12px">{pill("Allow", height=48, pad=24)}</div>{rest}</div>'''


def home(look, state='here', has_colours=True, card=None, state_line=True, z=1, sheet='', page_back='surface', fill=FILL):
    """4.2. Away is drawn two ways, because the layout names "the state" and the table of states
    names "(name) is away": as the state under the name, or as today, in the name's place."""
    away = state == 'away'
    ink = V('ongrey') if away else '#FFFFFF'
    since = 'last here 12 min ago' if away else 'for 2 h 14 min'
    if away and state_line:
        words = T(NAME, 'head', None) + '<i class="rule"></i>' + T(f'{NAME} is away', color=None, weight=500)
    elif away:
        words = T(f'{NAME} is away', 'head', None) + '<i class="rule"></i>' + T('It’s asleep, or on another network', color=None, weight=500)
    else:
        words = T(NAME, 'head', None) + '<i class="rule"></i>' + T('Connected', color=None, weight=500)
    last = colours(away) if has_colours else ''
    if state == 'nofacts':
        page = T(f'{NAME} hasn’t said more about itself yet', color='soft') + last
    elif away:
        page = f'''{pill("Try again", extra="width:100%")}{T("Nothing is kept for later", 'small', 'soft', extra="text-align:center;margin:8px 0 20px")}
{T("When it was last here", 'small', 'soft', extra="margin-bottom:8px")}{facts('soft', 'soft', 'bodyaway')}{last}'''
    else:
        page = (missing(card - 1) if card else '') + facts('soft') + last
    return phone(f'''<div class="header" style="padding:62px 20px 56px 28px">{slab(V("grey") if away else fill)}
<div style="position:absolute;right:12px;top:36px">{rnd("settings", color=ink, icon=24)}</div>
<div style="position:relative;display:flex;gap:18px"><div style="padding-top:6px;flex:none">{on_header(away)}</div>
<div style="flex:1;min-width:0;padding-right:34px;color:{ink}">{words}{T(since, 'small', None, extra="opacity:.85")}</div></div>
<div style="position:relative;margin-top:16px">{disconnect(ink)}</div></div>
<div class="page" style="padding:24px 24px 0"><div class="rows">{page}</div></div>{bar("Home", look, z=z)}{sheet}''', look, z, top=ink, back=page_back)


def question(look, title, detail, stay, change, change_color='danger'):
    """SheetQuestion: the answer that changes nothing is the big one. Today's corners are 38, 4.0's sheets 24."""
    radius = 24 if look['_new'] else 38
    return f'''<div style="position:absolute;inset:0;background:{V("shade")};z-index:8"></div><div class="sheet" style="background:{V("raised")};border-radius:{radius}px">
{T(title, 'head', extra="text-align:center")}{T(detail, color='soft', extra="text-align:center;margin-top:12px")}
{pill(stay, extra="width:100%;margin-top:24px")}{pill(change, V("control"), V(change_color), extra="width:100%;margin-top:10px")}</div>'''


LEAVING = (f'Disconnect {NAME}?', f'{NAME} is told if it’s here now. If it’s away, disconnect there too. Files you’ve received stay where they are.', 'Stay connected', 'Disconnect')


# ---- 2. Files ----

LONG = 'Rental agreement, Rua das Flores 12, signed by both.pdf'
SAVED = 'Saved in Download/<wbr>SyncBridge'  # Android may break a line after the slash, so the picture may too.


def slot(busy=False):
    """Slot in FilesList.kt. Its paper comes 10 further out while the computer is saying something."""
    return f'''<div style="position:relative;width:132px;height:44px;margin:6px auto 0;flex:none"><div style="position:absolute;left:18px;top:6px;width:96px;height:{30 if busy else 20}px;border-radius:0 0 16px 16px;background:{V("slotpaper")};border:1.5px solid {faint(V("accent"), 45)}"></div>
<div style="position:absolute;left:0;top:0;width:132px;height:12px;border-radius:6px;background:{V("body")}"><i style="position:absolute;right:5px;top:3px;width:6px;height:6px;border-radius:3px;background:{V("slotlight")}"></i></div></div>'''


def paper(drawing, width, height, x, y, turn=0, pale=False, lift=0):
    """PaperShape in FileParts.kt: a sheet with one corner cut off, and a 44 dp drawing on it."""
    r, cut = width / 6, width * .3
    shape = f'M{r} 0L{width - cut} 0L{width} {cut}L{width} {height - r}Q{width} {height} {width - r} {height}L{r} {height}Q0 {height} 0 {height - r}L0 {r}Q0 0 {r} 0Z'
    return f'''<div style="position:absolute;left:{180 + x - width / 2}px;top:{104 - height + y - lift}px;width:{width}px;height:{height}px;transform:rotate({turn}deg)"><svg viewBox="0 0 {width} {height}" style="position:absolute;inset:0;width:100%;height:100%"><path d="{shape}" fill="{V("paper")}" {"opacity=.75" if pale else ""}/></svg>
<div style="position:absolute;inset:0;display:flex;align-items:center;justify-content:center">{art(drawing, 44, V("accent"))}</div></div>'''


def papers(worded=False, lift=0):
    """Three papers tucked behind the send button, 152 dp of room (Papers in FilesList.kt). Nothing
    cuts them: the only place one disappears is behind the button. `lift` is how far a thumb has
    taken the front one: 90 is as far as it goes, and the two behind follow by .55 of that."""
    stack = paper('file-text', 60, 74, -38, 6, -13, True, lift * .55) + paper('image', 60, 74, 38, 6, 13, True, lift * .55) + paper('film-strip', 68, 84, 0, 0, 0, False, lift)
    if worded:
        send = f'<div style="position:absolute;left:0;right:0;top:104px;transform:translateY(-50%);display:flex;justify-content:center">{pill("Send files", pad=0, extra="padding:8px 26px 8px 22px;gap:10px", front=glyph("send", 20, "#fff"))}</div>'
    else:
        send = f'<b class="rnd" style="position:absolute;left:146px;top:70px;width:68px;height:68px;background:{FILL}">{glyph("send", 30, "#fff")}</b>'
    return f'<div style="position:relative;height:152px;flex:none;z-index:3">{stack}{send}</div>'


def file_row(drawing, name, detail, up, end='check', bar_share=None, hint=''):
    ends = {'check': f'<span style="padding-right:14px">{glyph("check", 20, V("accent"))}</span>', 'open': T('Open', color='link', weight=500, extra='padding:0 2px'),
            'close': rnd('close'), 'retry': rnd('retry')}
    how_far = f'<i class="thin" style="max-width:none;margin:6px 0 0"><i style="width:{bar_share}%;background:{V("accent")}"></i></i>' if bar_share else ''
    return f'''<div class="line" style="min-height:72px">{art(drawing, 32, V("accent"))}<div style="flex:1;min-width:0">{T(name, weight=500, extra=one_line())}
<div style="display:flex;gap:5px"><span style="flex:none;padding-top:calc(2.5px*var(--z))">{glyph("up" if up else "down", 13, V("soft"))}</span>{T(detail, 'small', 'soft', extra="flex:1;min-width:0")}</div>{how_far}</div>{ends[end]}</div>{hint}'''


def offer(look, name=LONG, detail='2.4 MB'):
    """Bubble in FilesList.kt: the whole name on up to three lines, the two answers under it, 48 high."""
    radius = 24
    answers = pill('No thanks', V('surface'), V('ctext'), 48, 8, extra='flex:1 1 118px') + pill('Take it', height=48, pad=8, extra='flex:1 1 118px')
    return f'''<div style="position:relative;padding:6px 0 10px"><i style="position:absolute;left:50%;top:-1px;margin-left:-9px;width:18px;height:18px;border-radius:4px;transform:rotate(45deg);background:{V("bubble")}"></i>
<div style="position:relative;border-radius:{radius}px;background:{V("bubble")};padding:14px 14px 14px 16px"><div style="display:flex;align-items:center;gap:12px;min-height:48px">{art("file-text", 34, V("accent"))}
<div style="flex:1;min-width:0">{T(name, weight=500, extra="display:-webkit-box;-webkit-line-clamp:3;-webkit-box-orient:vertical;overflow:hidden;overflow-wrap:anywhere")}{T(detail, 'small', 'soft')}</div></div>
<div style="display:flex;flex-wrap:wrap;gap:8px;margin-top:12px">{answers}</div></div></div>'''


def away_note(look, extra=''):
    """AwayNote in Rows.kt: grey means sending is off, and the button is the one thing to do about it."""
    return f'''<div style="border-radius:{24 if look["_new"] else 22}px;background:{V("grey")};padding:14px 14px 14px 16px;display:flex;gap:10px 12px;align-items:center;{extra}"><div style="flex:1;min-width:0">{T(f"{NAME} is away", color="ongrey", weight=500)}{T("Nothing is kept for later", 'small', 'ongrey')}</div>{pill("Try again", height=48, pad=18, role="body")}</div>'''


def middle(name, fit):
    """A name that's too long for its line loses its middle, never its ending (6.8). The browser
    can only cut at the end, so the pictures with large text are given how many letters fit."""
    return name if not fit or len(name) <= fit else name[:fit - 7] + '…' + name[-6:]


ROWS = lambda fit=None: [file_row('file-text', middle('Boarding pass.pdf', fit), SAVED, False, 'open'), file_row('image', middle('Harbour at sunset.jpg', fit), 'It arrived', True),
                         file_row('folder', 'Trip', SAVED, False, 'open')]
MORE_ROWS = lambda fit=None: ROWS(fit) + [file_row('music-notes', middle('Voice note 14.m4a', fit), SAVED, False, 'open'), file_row('film-strip', middle('First steps.mp4', fit), 'It arrived', True),
                                          file_row('file-zip', middle('Invoices 2026.zip', fit), 'It arrived', True), file_row('image', 'Receipt.jpg', 'It arrived', True)]


def files(look, inside, bottom=None, z=1, state='Connected', away=False, busy=False, scrolled=0, at_end=False):
    """Today the list ends where the papers' room begins. In 4.3 the papers lie over the whole
    screen and the list runs on under them, with room at its end as tall as they are. `inside` is
    words or a list of rows. `scrolled` is how far the list has moved up, and `at_end` shows it
    scrolled all the way: its last rows, as many as fit whole."""
    new = look['_new']
    bottom = papers() if bottom is None else bottom
    under = 'margin-bottom:-152px;padding-bottom:152px;' if new and not away else ''
    if at_end:
        inner = f'<div class="rows up" style="flex:1 1 0;min-height:0;height:auto">{"".join(reversed(inside))}</div>'
    else:
        inner = f'<div style="margin-top:-{scrolled}px;flex:1;display:flex;flex-direction:column">{inside if isinstance(inside, str) else "".join(inside)}</div>'
    return phone(f'''{SPACE}{chip(look, state, away, z=z)}{slot(busy)}<div class="page" style="padding:0 24px;display:flex;flex-direction:column;{under}">{inner}</div>{bottom}{bar("Files", look, z=z)}''', look, z)


EMPTY_TODAY = T('What moves between this phone and your Mac is listed here', color='soft', extra='text-align:center;padding:96px 16px 0')
EMPTY = f'<div style="flex:1;display:flex;align-items:center;justify-content:center">{T("Nothing has moved yet", color="soft")}</div>'


# ---- Clipboard, for the dark sets ----

def card(mine, when, words, end, open_it=False):
    opens = f'<span style="min-height:48px;display:flex;align-items:center;padding:0 12px">{T("Open", color="link", weight=500)}</span>' if open_it else ''
    return f'''<div style="border-radius:22px;background:{V("mine" if mine else "pc")};padding:12px 6px 12px 16px;margin-bottom:10px;display:flex;align-items:center"><div style="flex:1;min-width:0"><div style="display:flex;gap:6px;align-items:center">{art("device-mobile" if mine else "laptop", 18, V("accent"))}{T(when, 'small', 'soft', extra=one_line())}</div>
{T(words, 'btn', weight=500, extra="margin-top:6px;overflow-wrap:anywhere")}</div>{opens}{rnd(end, color=V("link"), icon=21)}</div>'''


def clipboard(look):
    cards = card(True, 'Just now', 'See you at the station at six', 'send') + card(False, '5 min. ago', 'Dinner at 7, Rua das Flores 12', 'copy')
    cards += card(False, '40 min. ago', 'https://example.com/tickets/2041', 'copy', True) + card(True, '2 hr. ago', 'Gate B12, boarding 18:40', 'send')
    cards += card(False, '2 hr. ago', 'Move the launch to Thursday, and ask Asha about the banner', 'copy')
    sync = f'<b class="rnd" style="width:48px;height:48px"><b class="rnd" style="width:40px;height:40px;background:{V("accent")}">{glyph("sync", 20, V("surface"))}</b></b>'
    return phone(f'{SPACE}{chip(look, more=sync + rnd("trash", icon=21))}<div class="page" style="padding:12px 24px 0">{cards}</div>{bar("Clipboard", look)}', look)


# ---- 3. Alerts ----

# Made-up apps. A real phone shows each app's own icon: here a square with a drawing stands for it.
APPS = [('Calendar', None, None, True), ('Chat', None, None, True), ('Files', 'folder', '#8A5A00', False), ('Gallery', 'image', '#A03A6B', True),
        ('Mail', 'text-aa', '#1F6F8B', True), ('Maps', 'link', '#2E7D4F', False), ('Messages', 'device-mobile', '#3B5BD9', True),
        ('Music', 'music-notes', '#B3401E', True), ('Notes', 'file-text', '#6B5B2E', True), ('Video', 'film-strip', '#5B3FA0', False)]


def app_icon(name, drawing, color, new):
    if drawing:
        return f'<b class="rnd" style="width:40px;height:40px;border-radius:12px;background:{color}">{art(drawing, 24, "#FFFFFF")}</b>'
    # Its icon isn't in yet. Today the square is empty. In 4.5 it holds the first letter in a soft circle.
    return f'<b class="rnd" style="width:40px;height:40px;background:{V("control")}">{T(name[0], color="soft", weight=500)}</b>' if new else '<b style="width:40px;height:40px;flex:none"></b>'


def app_rows(look, apps=APPS, faded=False):
    return ''.join(line(name, None, toggle(rings), 64, app_icon(name, drawing, color, look['_new']), faded) for name, drawing, color, rings in apps)


def stand_ins(count=8):
    """4.5: if the names aren't in yet, eight rows of the real shape stand in."""
    shape = lambda width: f'<div class="line" style="min-height:64px"><b style="width:40px;height:40px;border-radius:20px;background:{V("control")};flex:none"></b><div style="flex:1"><i style="display:block;width:{width}px;height:12px;border-radius:6px;background:{V("control")}"></i></div><i style="width:52px;height:32px;border-radius:16px;background:{V("control")};flex:none"></i></div>'
    return ''.join(shape(width) for width in (96, 132, 74, 110, 88, 140, 66, 104)[:count])


def alerts_today(look, state):
    """AlertsScreen.kt: a title and a question, the two switches, a label, then every app."""
    is_on = state in ('on', 'list', 'wait')
    under = {'off': 'Off. Turning it on opens Android’s page, where you allow it', 'refused': 'Not yet: this phone doesn’t let SyncBridge read notifications. Tap to allow it'}.get(state, 'On. What arrives here shows there too')
    top = f'''{T("Alerts", 'title', extra="padding:10px 0 6px;letter-spacing:-.02em")}{T("Who gets to ring on your Mac?", 'head', extra="padding-bottom:12px")}
{line("Show this phone’s alerts on your Mac", under, toggle(is_on))}{line("Only while this phone is locked", "No doubles when you’re using it", toggle(False), faded=not is_on)}
{T("Apps on this phone", 'small', 'soft', extra="padding:22px 0 2px")}'''
    rows = '' if state == 'wait' else app_rows(look, faded=not is_on)
    if state == 'list':  # Scrolled until the label is on top.
        top = T("Apps on this phone", 'small', 'soft', extra="padding:22px 0 2px")
    return phone(f'{SPACE}{chip(look)}<div class="page" style="padding:0 24px"><div class="rows">{top}{rows}</div></div>{bar("Alerts", look)}', look)


def crossing(look):
    """The off state's drawing: the phone and the laptop, and a notification on its way across."""
    note = f'<span style="display:flex;align-items:center;gap:8px;height:36px;padding:0 14px 0 10px;border-radius:18px;background:{V("control")}">{glyph("alerts", 20, V("accent"))}<i style="display:block;width:38px;height:6px;border-radius:3px;background:{V("accent")};opacity:.45"></i></span>'
    return f'<div style="display:flex;align-items:center;justify-content:center;gap:14px;padding:24px 0 20px">{handset(92, V("body"), FILL)}{note}{lap(132, V("body"), FILL, notch=V("notch"))}</div>'


def search(typed=''):
    """A field at the top of what it searches. The repository has no Phosphor search icon, so the field has only its words."""
    words = T(typed, color='text') if typed else T('Search apps', color='soft')
    caret = f'<i style="width:1.5px;height:22px;background:{V("accent")};margin-left:1px"></i>' if typed else ''
    return f'<div style="display:flex;align-items:center;height:56px;border-radius:28px;background:{V("control")};padding:0 24px;margin:4px 0 8px">{words}{caret}</div>'


def alerts(look, state, typed=''):
    """4.5. The question is the heading, the main switch proves itself, and off it teaches."""
    heading = T(f'Who gets to ring on {NAME}?', 'head', extra='padding:12px 0 8px')
    show = f'Show this phone’s alerts on {NAME}'
    apps_line = f'<div style="display:flex;align-items:baseline;justify-content:space-between;padding:20px 0 8px">{T("Apps", weight=500)}{T("3 are off", "small", "soft")}</div>'
    if state in ('off', 'refused'):
        refused = f'''<div style="display:flex;flex-wrap:wrap;align-items:center;justify-content:space-between;gap:8px 12px;padding:4px 0 12px">{T("Not allowed on this phone yet", 'small', weight=500)}{pill("Allow", height=48, pad=24)}</div>''' if state == 'refused' else ''
        inside = f'''{heading}{crossing(look)}{T(f"Your phone’s alerts show on {NAME}, so you don’t have to pick it up", color='soft', extra="text-align:center;padding:0 8px 16px")}
{line(show, None, toggle(False), last=state == 'refused')}{refused}'''
    else:
        proof = 'Nothing has gone yet' if state == 'first' else 'The last one went at 14:02, from Messages'
        top = f'{heading}{line(show, proof, toggle(True))}{line("Only while this phone is locked", "No doubles when you’re using it", toggle(False))}'
        if state == 'wait':
            rows = stand_ins()
        elif typed:
            rows = app_rows(look, [a for a in APPS if typed.lower() in a[0].lower()])
        else:
            rows = app_rows(look)
        # The list state is scrolled until the line "Apps" is on top.
        inside = f'{"" if state == "list" else top}{apps_line}{search(typed)}{rows}'
    return phone(f'{SPACE}{chip(look)}<div class="page" style="padding:0 24px"><div class="rows">{inside}</div></div>{bar("Alerts", look)}', look)


# ---- 4. Remote ----

DOTS = 'background-image:radial-gradient(circle,{dot} 1.5px,transparent 2px);background-size:32px 32px;background-position:16px 16px'


def modes(on, track, text='#FFFFFF'):
    return f'<div style="display:flex;margin:12px 24px;padding:4px;border-radius:28px;background:{track};flex:none">' + ''.join(
        f'<span class="pill t-body" style="flex:1;min-height:48px;font-weight:500;color:{text};background:{FILL if name == on else "none"}">{name}</span>' for name in ('Trackpad', 'Slides')) + '</div>'


def remote_chip(look, away=False):
    return f'''<div class="chip"><b class="rnd" style="width:44px;height:44px;background:#FFFFFF1F;margin-right:12px"><span style="{"opacity:.6" if away else ""}">{art("laptop", 26, "#FFFFFF")}</span></b>
<div style="flex:1;min-width:0">{T(NAME, color="#FFFFFF", extra=one_line())}{T("Away" if away else "Connected", 'small', '#FFFFFFB3')}</div>{rnd("settings", color="#FFFFFF")}</div>'''


def remote_today(state):
    """RemoteScreen.kt at 21:10 on 2026-12-26: always on Night, with white for words."""
    look = REMOTE_TODAY
    white = lambda words, role='body', extra='', weight=400: T(words, role, '#FFFFFF', weight, extra)
    box = 'flex:1;border-radius:28px;background:#FFFFFF0F;display:flex;flex-direction:column;align-items:center;justify-content:center;padding:20px'
    if state == 'trackpad':
        inside = f'''<div style="flex:1;position:relative;border-radius:28px;background-color:#FFFFFF0F;{DOTS.format(dot="#FFFFFF29")}">{T("Move one finger to move the pointer", 'small', '#FFFFFF99', extra="position:absolute;left:16px;right:16px;bottom:22px;text-align:center")}</div>
<div style="display:flex;gap:10px;height:76px;flex:none">''' + ''.join(f'<span class="pill t-body" style="flex:1;border-radius:24px;background:#FFFFFF1A;color:#fff">{w}</span>' for w in ('Click', 'Right click')) + '</div>'
    elif state == 'slides':
        inside = f'''<p style="text-align:center;color:#fff;font-size:44px;line-height:52px;font-weight:300;font-variant-numeric:tabular-nums;padding:6px 0;flex:none">12:47</p>
<div style="flex:2;border-radius:32px;background:{FILL};display:flex;flex-direction:column;align-items:center;justify-content:center">{glyph("caret", 64, "#fff")}{white("Next", 'head')}{T("The volume keys work too", 'small', '#FFFFFFD9', extra="margin-top:4px")}</div>
<div style="flex:1;border-radius:32px;background:#FFFFFF1A;display:flex;gap:8px;align-items:center;justify-content:center">{glyph("caret", 26, "#fff", 180)}{white("Back", 'btn', weight=500)}</div>'''
    elif state == 'refused':
        inside = f'''<div style="{box}">{white(f"{NAME} hasn’t allowed this yet", 'head', "text-align:center")}{T(f"Switch on “Let this phone control it” in SyncBridge on {NAME}, under Settings.", color='#F4F6F8BD', extra="text-align:center;margin-top:8px")}</div>'''
    else:
        inside = f'<div style="{box}">{away_note(look, "width:100%")}</div>'
    return phone(f'''{SPACE}{remote_chip(look, state == "away")}{modes("Slides" if state == "slides" else "Trackpad", "#FFFFFF1A")}
<div style="flex:1;min-height:0;display:flex;flex-direction:column;gap:10px;padding:0 16px 16px">{inside}</div>{bar("Remote", look)}''', look, top='#FFFFFF')


def remote(state, look=D_NEW):
    """4.6. Always dark, in the one dark the app has (5.2): drawn here in set B."""
    buttons = lambda dim=False: f'<div style="display:flex;gap:10px;height:76px;flex:none;{"opacity:.6" if dim else ""}">' + ''.join(
        f'<span class="pill t-body" style="flex:1;border-radius:24px;background:{V("control")};color:{V("text")}">{w}</span>' for w in ('Click', 'Right click')) + '</div>'
    # The strip along the right edge: one finger scrolls there (WCAG 2.5.1).
    strip = f'<div style="position:absolute;right:0;top:0;bottom:0;width:44px;border-left:1px solid {V("line")};background:#FFFFFF0A;display:flex;flex-direction:column;align-items:center;justify-content:space-between;padding:18px 0">{glyph("up", 20, V("soft"))}{glyph("down", 20, V("soft"))}</div>'
    pad = lambda inner='', dim=False: f'<div style="flex:1;position:relative;overflow:hidden;border-radius:24px;background-color:{"#FFFFFF08" if dim else "#FFFFFF0F"};{DOTS.format(dot="#FFFFFF14" if dim else "#FFFFFF29")}">{strip}{inner}</div>'
    hollow = lambda inner: f'<div style="flex:1;border-radius:24px;border:1.5px solid {V("off")};display:flex;flex-direction:column;align-items:center;justify-content:center;padding:24px">{inner}</div>'
    not_yet = T(f'{NAME} hasn’t said yes to this yet', 'head', extra='text-align:center')
    if state == 'trackpad':
        inside = pad(T('Move one finger to move the pointer', 'small', 'soft', extra='position:absolute;left:16px;right:60px;bottom:22px;text-align:center')) + buttons()
    elif state == 'slides':
        inside = f'''<p style="text-align:center;color:{V("text")};font-size:44px;line-height:52px;font-weight:400;font-variant-numeric:tabular-nums;padding:2px 0;flex:none">12:47</p>
<div style="flex:2;border-radius:24px;background:{FILL};display:flex;flex-direction:column;align-items:center;justify-content:center">{glyph("caret", 64, "#fff")}{T("Next", 'head', '#FFFFFF')}</div>
<div style="flex:1;border-radius:24px;background:{V("control")};display:flex;gap:8px;align-items:center;justify-content:center">{glyph("caret", 24, V("text"), 180)}{T("Back", 'btn', weight=500)}</div>'''
    elif state == 'ask':
        inside = hollow(not_yet + pill(f'Ask {NAME}', extra='margin-top:24px'))
    elif state == 'asked':
        inside = hollow(not_yet + T(f'Asked. Look at {NAME}', weight=500, extra='margin-top:24px;min-height:56px;display:flex;align-items:center;text-align:center'))
    else:
        inside = pad(f'<div style="position:absolute;inset:0 44px 0 0;display:flex;flex-direction:column;align-items:center;justify-content:center;padding:24px">{T(f"{NAME} is away", "head", extra="text-align:center")}{pill("Try again", extra="margin-top:24px")}</div>', True) + buttons(True)
    return phone(f'''{SPACE}{chip(look, "Away" if state == "away" else "Connected", state == "away")}{modes("Slides" if state == "slides" else "Trackpad", V("control"))}
<div style="flex:1;min-height:0;display:flex;flex-direction:column;gap:10px;padding:0 16px 16px">{inside}</div>{bar("Remote", look)}''', look)


# ---- 5. Settings, and Permissions ----

def back_row(look):
    return f'<div style="display:flex;align-items:center;gap:4px;padding:8px 0 0 12px;min-height:60px;flex:none">{rnd("back")}{T("Settings", "btn", weight=500)}</div>'


def choice(options, on):
    return f'<div style="display:flex;margin:10px 0 8px;padding:4px;border-radius:28px;background:{V("control")}">' + ''.join(
        f'<span class="pill t-body" style="flex:1;min-height:48px;padding:8px 10px;border-radius:24px;font-weight:500;background:{FILL if name == on else "none"};color:{"#FFFFFF" if name == on else V("ctext")}">{name}</span>' for name in options) + '</div>'


def settings(look):
    """SettingsPage.kt today, and the list of 4.7. Drawn whole, as if the page were scrolled out."""
    new = look['_new']
    caret = glyph('caret', 18, V('soft'))
    top = f'''<div style="display:flex;align-items:center;gap:16px;padding:10px 0 22px;border-bottom:1px solid {V("line")}"><span style="position:relative"><i style="position:absolute;left:-6%;right:-6%;bottom:-16%;height:34%;background:radial-gradient(ellipse closest-side,{V("shadow")},transparent)"></i>{lap(92, V("body"), FILL, notch=V("notch"))}</span>
<div style="min-width:0">{T(NAME, 'head')}{T("Connected", color='soft')}</div></div>
{T("Connect by itself", extra="margin-top:20px")}{choice(("Every time", "Only while SyncBridge is open"), "Every time")}{T("Look", extra="margin-top:14px")}{choice(("System", "Light", "Dark"), "System")}
{line("Take files without asking", f"Only from {NAME}", toggle(False), 76)}'''
    if new:
        rest = line('Permissions', '3 of 7 allowed', caret) + line('Received files', 'Saved in Download/SyncBridge') + line('This phone’s name', PHONE) + line('What you can do', None, caret, 56) + line('About SyncBridge', 'Version 0.1.0, free and open source', last=True)
    else:
        rest = line('Keep SyncBridge running', 'So things arrive while the app is closed', caret, 70) + line('Received files', 'Saved in Download/SyncBridge', height=70) + line('This phone’s name', PHONE, height=70) + line('About SyncBridge', 'Version 0.1.0, free and open source', height=70)
    return phone(f'{SPACE}{back_row(look)}<div style="padding:0 24px 40px">{top}{rest}</div>', look, height='auto')


def step_today(title, detail, done, button):
    end = f'<span style="padding-right:6px">{glyph("check", 22, V("accent"))}</span>' if done else pill(button, height=40, role='body', weight=400)
    return line(title, detail, end, 88)


def keep_running(look):
    """KeepRunningPage.kt: four lines, and a fifth on phones whose maker has a page for it."""
    steps = step_today('Run in the background', 'Allowed', True, '') + step_today('Show notifications', 'They’re off. A file can’t ask to be taken while the app is closed.', False, 'Turn on')
    steps += step_today('Don’t put it to sleep', 'Android asks once. It costs a little battery.', False, 'Allow') + step_today('Ask over other apps', 'A file’s question pops up with big buttons, instead of waiting in a notification.', False, 'Allow')
    steps += step_today('Let it start by itself', 'On some phones this is called Autostart, in the phone’s own settings.', False, 'Open')
    return phone(f'''{SPACE}{back_row(look)}<div style="padding:0 24px 40px">{T("Keep SyncBridge running", 'head', extra="padding-top:10px")}
{T("So files and copied text from your Mac arrive while the app is closed. Some phones stop apps to save battery, and need telling.", color='soft', extra="padding:8px 0 14px")}{steps}</div>''', look, height='auto')


ALLOWED, NOT_YET = ('ok', 'Allowed'), ('no', 'Not allowed yet')


def permission(name, why, state, button=None, last=False):
    """One line of 4.7: the name, one sentence of why, the state as an icon and a word, then one
    button, under the sentence and never beside it (6.6). Nothing once it's allowed."""
    kind, words = state
    tick = glyph('check', 20, V('accent')) if kind == 'ok' else ''
    ask = pill(button, height=48, pad=20) if button else ''
    return f'''<div style="padding:14px 0;{"" if last else "border-bottom:1px solid " + V("line")}">{T(name, weight=500)}{T(why, 'small', 'soft', extra="margin-top:2px")}
<div style="display:flex;flex-wrap:wrap;align-items:center;justify-content:space-between;gap:8px 12px;margin-top:10px;min-height:24px"><span style="display:flex;align-items:center;gap:6px">{tick}{T(words, 'small', weight=500)}</span>{ask}</div></div>'''


def group(words): return T(words, 'small', 'soft', extra='padding:24px 0 0')


WHILE_CLOSED = lambda last=False: (permission('Connect by itself', 'Stays connected with a small notification', ALLOWED)
    + permission('Notifications', f'When SyncBridge is closed, a file from {NAME} asks to be taken in a notification.', NOT_YET, 'Continue')
    + permission('Not stopped to save battery', f'Some phones stop apps to save battery. This keeps {NAME} connected. It costs a little battery.', NOT_YET, 'Allow', last))


def permissions(look):
    """Every line of 2.2, grouped as in 4.7, with the three states a line can have."""
    lines = group(f'To reach {NAME}') + permission('Local network', 'SyncBridge uses your Wi-Fi to reach your computer. Nothing leaves this network.', ALLOWED, last=True)
    lines += group('While SyncBridge is closed') + WHILE_CLOSED() + permission('Start by itself', 'Xiaomi phones need telling that SyncBridge may start by itself.', ('date', 'Opened on 26 December'), 'Open', True)
    lines += group('For alerts') + permission('Reading notifications', f'To show this phone’s alerts on {NAME}, Android has to let SyncBridge read them. You switch SyncBridge on in the list that opens.', NOT_YET, 'Continue', True)
    lines += group('For scanning a code') + permission('Camera', 'The camera reads the code on your computer’s screen. Nothing is recorded.', ALLOWED, last=True)
    lines += group('Nice to have') + permission('A file’s question over other apps', 'A file’s question can come up with big buttons over what you’re doing, instead of waiting in a notification.', NOT_YET, 'Open settings', True)
    return phone(f'{SPACE}{back_row(look)}<div style="padding:0 24px 40px">{T("Permissions", "head", extra="padding-top:10px")}{lines}</div>', look, height='auto')


def after_pairing(look, height=780):
    """Shown once after "Yes, every time": only the group that answer needs, and "Done" from the first moment."""
    return phone(f'''{SPACE}<div class="page" style="padding:24px 24px 0">{T("Permissions", "head")}{group("While SyncBridge is closed")}{WHILE_CLOSED(True)}
{T("You’ll find this in Settings", 'small', 'soft', extra="padding-top:16px")}</div><div style="padding:12px 24px 40px;flex:none">{pill("Done", extra="width:100%")}</div>''', look, height=height)


# ---- 8. The first-use guide ----

def app_name():
    return f'<div style="position:absolute;left:0;right:0;top:44px;display:flex;gap:8px;justify-content:center;align-items:center"><svg width="26" height="26" viewBox="0 0 100 100" fill="none" stroke-width="11"><path d="M78 26H44L30 40L50 60" stroke="{V("text")}"/><path d="M22 74H56L70 60L50 40" stroke="{V("accent")}"/></svg>{T("SyncBridge", "btn", weight=500)}</div>'


def rings(sizes, y=300, fades=True):
    fade = f'<i style="position:absolute;left:0;right:0;top:429px;bottom:0;background:linear-gradient(transparent,{V("ground")} 34px)"></i>' if fades else ''
    return ''.join(f'<i style="position:absolute;left:{180 - d / 2}px;top:{y - d / 2}px;width:{d}px;height:{d}px;border-radius:50%;border:2px solid {V("accent")};opacity:{o}"></i>' for d, o in sizes) + fade


SCAN = f'<div style="position:absolute;left:0;right:0;bottom:60px;display:flex;justify-content:center"><b class="rnd" style="width:84px;height:84px;background:{FILL};box-shadow:0 0 0 7px #ffffff8c">{glyph("scan", 36, "#fff")}</b></div>'


def under(top, inner): return f'<div style="position:absolute;left:26px;right:26px;top:{top}px;display:flex;flex-direction:column;align-items:center;text-align:center">{inner}</div>'
def at(top, drawing, left=60): return f'<div style="position:absolute;left:{left}px;top:{top}px">{drawing}</div>'


def bottom_sheet(inner):
    return f'<div class="sheet" style="background:{V("surface")};border-radius:24px">{inner}</div>'


def connect(look, step):
    """Connect, as Stage.kt and ConnectScreens.kt lay it out, with the three changes of 4.1 and 2.3."""
    wide = (560, .14), (440, .32), (320, .6)
    if step == 'wifi':
        body = app_name() + at(226, outline_lap(240, V('bodyaway'))) + bottom_sheet(
            T('SyncBridge uses your Wi-Fi to reach your computer. Nothing leaves this network.', extra='text-align:center') + pill('Continue', extra='width:100%;margin-top:28px'))
    elif step == 'looking':
        body = rings(wide) + app_name() + at(226, outline_lap(240, V('bodyaway'))) + under(448, T('Looking for your computer', 'head') + T('Open SyncBridge on it', color='soft', extra='margin-top:6px')) + SCAN
    elif step == 'found':
        body = rings(wide) + app_name() + at(226, lap(240, V('body'), V('screenaway'), lit=False)) + under(448, T(NAME, 'title') + T('Right here, on this Wi‑Fi', color='soft', extra='margin-top:4px') + pill('Connect', V('body'), V('surface'), extra='margin-top:20px;min-width:142px')) + SCAN
    elif step == 'number':
        body = app_name() + at(96, lap(184, V('body'), V('screenaway'), lit=False, dots=V('accent')), 88) + under(300, f'''<p style="font-size:66px;line-height:78px;font-weight:400;font-variant-numeric:tabular-nums;color:{V("text")}">482 913</p>
{T(f"Does {NAME} show 482 913?", 'head', extra="margin-top:20px;max-width:290px")}{T("So nobody else can pretend to be your computer", color='soft', extra="margin:6px 0 36px")}
{pill("Yes, they match", extra="width:100%")}{pill("No", V("circle"), V("text"), extra="width:100%;margin-top:10px")}''')
    elif step == 'paired':
        body = rings(((300, .5), (268, .8)), fades=False) + app_name() + at(226, lap(240, V('body'), FILL)) + under(448, T(NAME, 'title') + T('Connected', color='soft', extra='margin-top:4px'))
    else:
        body = app_name() + at(150, lap(200, V('body'), FILL), 56) + at(128, handset(128, V('body'), FILL), 250) + bottom_sheet(
            T('Connect by itself from now on?', 'head', extra='text-align:center;max-width:260px') + T(f'Come home, sit down, and your phone and your Mac already know each other. A small notification stays while it does.', color='soft', extra='text-align:center;padding:10px 8px 24px')
            + pill('Yes, every time', extra='width:100%') + pill('Only while SyncBridge is open', V('control'), V('ctext'), extra='width:100%;margin-top:10px') + T('You can change this in Settings', 'small', 'soft', extra='margin-top:16px'))
    return phone(body, look, back='ground')


HINT = lambda words: T(words, 'small', 'soft', extra='padding:8px 0 12px 46px')


# ---- The page ----

# .rows shows only the rows that fit whole: one that doesn't fit wraps into a column that's out of sight.
CSS = '''*{box-sizing:border-box;margin:0;padding:0}
body{background:#EFECF7;color:#1D1833;font:15px/1.5 system-ui,sans-serif;padding:40px 36px 96px}
.lead{max-width:72ch;color:#4B4468}.lead+.lead{margin-top:8px}h1{font-size:26px;font-weight:600;letter-spacing:-.01em;margin-bottom:6px}
section{margin-top:64px}h2{font-size:20px;font-weight:600;margin-bottom:4px}section>p{max-width:78ch;color:#4B4468}section>p+p{margin-top:6px}
h3{font-size:16px;font-weight:600;margin:36px 0 2px}
.wall{display:flex;flex-wrap:wrap;gap:32px 24px;margin-top:20px;align-items:flex-start}
.four{display:grid;grid-template-columns:repeat(4,max-content);gap:28px 20px;margin-top:20px;align-items:start;overflow-x:auto;padding:2px 2px 8px}
.strip{display:flex;flex-wrap:wrap;gap:28px 16px;margin-top:20px;align-items:flex-start}
figcaption{font-size:14px;margin-top:12px;color:#3B3558;line-height:1.4}figcaption b{font-weight:600;color:#1D1833}figcaption span{display:block;margin-top:4px;font-size:13px;color:#6B6585}
.fit{overflow:hidden;box-shadow:0 0 0 1px #1D183333,0 10px 28px #1a103a22}
.ph{width:360px;position:relative;overflow:hidden;display:flex;flex-direction:column;font-family:Roboto,"Google Sans",system-ui,sans-serif;color:var(--text)}
.ph *{margin:0}.ph p{overflow-wrap:break-word}
.t-title{font-size:calc(var(--f-title)*var(--z));line-height:calc(var(--f-title_l)*var(--z))}
.t-head{font-size:calc(var(--f-head)*var(--z));line-height:calc(var(--f-head_l)*var(--z));letter-spacing:var(--f-track)}
.t-body{font-size:calc(var(--f-body)*var(--z));line-height:calc(var(--f-body_l)*var(--z))}
.t-small{font-size:calc(var(--f-small)*var(--z));line-height:calc(var(--f-small_l)*var(--z))}
.t-btn{font-size:calc(var(--f-btn)*var(--z));line-height:calc(var(--f-btn_l)*var(--z))}
.t-tab{font-size:calc(var(--f-tab)*var(--z));line-height:calc(var(--f-tab_l)*var(--z))}
.page{flex:1;min-height:0;overflow:hidden}.page>*{flex-shrink:0}
.rows{height:100%;overflow:hidden;display:flex;flex-direction:column;flex-wrap:wrap;align-content:flex-start}.rows>*{width:100%;flex:none}.rows.up{flex-direction:column-reverse}
.clock{position:absolute;z-index:6;left:0;right:0;top:0;height:32px;padding:0 20px;display:flex;align-items:center;justify-content:space-between;font-size:13px;font-weight:500}.clock span+span{display:flex;gap:6px;align-items:center}
.gesture{position:absolute;z-index:9;left:126px;bottom:9px;width:108px;height:4px;border-radius:2px;background:var(--text)}
.pill{display:inline-flex;align-items:center;justify-content:center;text-align:center;border-radius:40px}
.rnd{display:inline-flex;align-items:center;justify-content:center;border-radius:50%;flex:none}
.toggle{display:flex;align-items:center;flex:none;width:52px;height:32px;border-radius:16px;padding:4px}.toggle i{width:24px;height:24px;border-radius:12px}
.line{display:flex;align-items:center;gap:14px;padding:8px 0;border-bottom:1px solid var(--line)}
.thin{display:block;margin:3px 0 5px;max-width:150px;height:3px;border-radius:2px;background:var(--control)}.thin i{display:block;height:3px;border-radius:2px}
.rule{display:block;max-width:150px;height:2px;margin:6px 0 8px;background:currentColor;opacity:.35}
.bar{position:relative;z-index:4;flex:none;display:flex;background:var(--surface);padding:0 8px 24px}.bar>div{flex:1;min-width:0;display:flex;flex-direction:column;align-items:center;gap:4px}.bar p{max-width:100%}.bar i{position:relative;height:32px;border-radius:16px;display:flex;align-items:center;justify-content:center}
.chip{flex:none;margin-top:8px;min-height:52px;padding:0 12px 0 24px;display:flex;align-items:center}
.header{position:relative;z-index:2;flex:none}
.slab{position:absolute;inset:0;clip-path:polygon(0 0,100% 0,100% calc(100% - 61px),0 100%)}
.stripe{position:absolute;left:0;right:0;bottom:-14px;height:68px;background:var(--control);clip-path:polygon(0 61px,100% 0,100% 7px,0 68px)}
.sheet{position:absolute;z-index:9;left:10px;right:10px;bottom:34px;padding:32px 26px 24px;display:flex;flex-direction:column;align-items:center}
table{border-collapse:collapse;font-size:14px;margin-top:18px}td,th{text-align:left;padding:7px 22px 7px 0;border-bottom:1px solid #1D183322;font-weight:400;vertical-align:top}th{font-weight:600}td.bad{color:#B3261E;font-weight:600}
.sw{display:inline-block;width:12px;height:12px;border-radius:3px;margin-right:6px;vertical-align:-1px;box-shadow:0 0 0 1px #1D183333}'''


def shot(label, caption, body, where, zoom=.8, radius=24):
    return f'<figure style="width:{360 * zoom:.0f}px"><div class="fit" style="zoom:{zoom};border-radius:{radius / zoom:.0f}px">{body}</div><figcaption><b>{label}.</b> {caption}<span>DESIGN.md {where}</span></figcaption></figure>'


def section(title, words, *inner): return f'<section><h2>{title}</h2>{words}{"".join(inner)}</section>'
def wall(*shots, kind='wall'): return f'<div class="{kind}">{"".join(shots)}</div>'
def p(words): return f'<p>{words}</p>'
def h3(words, note=''): return f'<h3>{words}</h3>' + (p(note) if note else '')


def table(head, rows):
    cell = lambda c: f'<td class="bad">{c[1:]}</td>' if isinstance(c, str) and c.startswith('!') else f'<td>{c}</td>'
    return '<table><tr>' + ''.join(f'<th>{h}</th>' for h in head) + '</tr>' + ''.join('<tr>' + ''.join(cell(c) for c in row) + '</tr>' for row in rows) + '</table>'


T_, P_ = 'Today', 'Proposed'


def home_section():
    return section('1. Home', p('Home is the computer’s page. It has no send rows. “Disconnect” is a button with an outline, an icon and its word, 48 dp high, on a line of its own under the state, and one tap only asks. The names of the facts lose their violet, because they can’t be pressed.'),
        h3('Connected'),
        wall(shot(T_, '“Disconnect” is a pill 36 dp high, in the row under the state.', home_today(L_TODAY), '4.2'),
             shot(P_, 'The button has a line to itself. Settings is in the far corner, more than 24 dp away. The heading is 24 / 32 where today’s is 22 / 28, and in the 136 dp beside the drawing this name then takes two lines.', home(L_NEW), '4.2, 5.3, 6.6'),
             shot(P_ + ', after a tap', '“Stay connected” is the large one. “Disconnect” is in the danger colour. Answers in the first 0.6 s don’t count.', home(L_NEW, sheet=question(L_NEW, *LEAVING)), '4.2')),
        h3('Question 9: the row of the app’s colours', 'Approved in round 6, taken out in round 11 without your word, back in the app today. The specification keeps it until you say otherwise.'),
        wall(shot('With the row', 'As approved in round 6.', home(L_NEW), '4.2, 7 (question 9)'), shot('Without the row', 'It tells nothing about the computer.', home(L_NEW, has_colours=False), '4.2, 7 (question 9)')),
        h3('Away', 'The header is grey, the laptop dark, and “Try again” moves down to the page, where the thumb is. The specification names the words but not which line holds them, so both readings are drawn.'),
        wall(shot(T_, '“Try again” and “Disconnect” are two small pills under the words, one below the other at this width.', home_today(L_TODAY, 'away'), '4.2'),
             shot(P_ + ', reading A', 'The name stays, and “(name) is away” is the state under it.', home(L_NEW, 'away'), '4.2 (layout)'),
             shot(P_ + ', reading B', 'As today: “(name) is away” takes the name’s place, with the reason under it.', home(L_NEW, 'away', state_line=False), '4.2 (states)')),
        h3('Facts not in yet'),
        wall(shot(T_, 'One sentence. It says “Your Mac”.', home_today(L_TODAY, 'nofacts'), '4.2'), shot(P_, 'The same sentence with the computer’s name. No empty bars.', home(L_NEW, 'nofacts'), '4.2')),
        h3('Something isn’t allowed yet', 'One soft card, only while something is missing. It shows the same state as the Permissions page.'),
        wall(shot(T_, 'Home says nothing about it. The lines are in Settings, under “Keep SyncBridge running”.', home_today(L_TODAY), '4.2'),
             shot(P_ + ', one thing missing', 'The sentence and its one button.', home(L_NEW, card=1), '4.2, 2.2'),
             shot(P_ + ', three missing', '“And 2 more” opens Permissions.', home(L_NEW, card=3), '4.2')))


def files_section():
    note = lambda look: f'<div style="padding:10px 24px 14px;flex:none">{away_note(look)}</div>'
    going = file_row('image', 'IMG_2041.jpg', '2.4 of 3.8 MB', True, 'close', 63)
    return section('2. Files', p('No words at the slot and none at the papers. The papers lie over the whole screen, so nothing cuts them: the only place one disappears is behind the button. The list runs on under them and has room at its end, so its last row comes fully clear.'),
        h3('Empty'),
        wall(shot(T_, 'A sentence near the top of the list.', files(L_TODAY, EMPTY_TODAY), '4.3'),
             shot(P_, '“Nothing has moved yet”, in the middle. It’s about the list, not about the slot or the papers.', files(L_NEW, EMPTY), '4.3')),
        h3('Question 10: the send button', 'The round button with the icon was approved before round 11. The same button with its words tells a newcomer more, and is close to the labels that were ruled out. Only you can say whether a word on the button itself counts as one.'),
        wall(shot('Round', 'As approved.', files(L_NEW, EMPTY), '4.3, 7 (question 10)'), shot('With its words', '“Send files”, 56 dp high.', files(L_NEW, EMPTY, papers(True)), '4.3, 7 (question 10)')),
        h3('A file is offered, with a long name'),
        wall(shot(T_, 'The whole name on up to three lines, and two answers 48 dp high.', files(L_TODAY, [offer(L_TODAY)] + ROWS(), busy=True), '4.3'),
             shot(P_, 'The same. Only the sizes of the text change.', files(L_NEW, [offer(L_NEW)] + ROWS(), busy=True), '4.3, 5.3')),
        h3('It arrived'),
        wall(shot(T_, 'What came in ends in “Open”. What was sent keeps its tick.', files(L_TODAY, ROWS()), '4.3'), shot(P_, 'The same.', files(L_NEW, ROWS()), '4.3')),
        h3('Away'),
        wall(shot(T_, 'The papers make way for the grey card.', files(L_TODAY, ROWS(), note(L_TODAY), state='Away', away=True), '4.3'),
             shot(P_, 'The same.', files(L_NEW, ROWS(), note(L_NEW), state='Away', away=True), '4.3')),
        h3('A paper lifted as far as it goes', 'A thumb can take the front paper up by 90 dp, and the two behind it follow by half. They rise over the list, drawn here at its end. No paper has a straight cut edge. The app’s code doesn’t cut them any more either, since today: read in FilesList.kt, not seen on a phone.'),
        wall(shot('Round button', '360 dp wide.', files(L_NEW, MORE_ROWS(), papers(lift=90), at_end=True), '4.3 (check 5)'),
             shot('Round button, text twice the size', 'The papers don’t grow with the text. The rows do.', files(L_NEW, MORE_ROWS(12), papers(lift=90), z=2, at_end=True), '4.3 (check 5), 6.3'),
             shot('Worded button', '360 dp wide.', files(L_NEW, MORE_ROWS(), papers(True, 90), at_end=True), '4.3 (check 5)'),
             shot('Worded button, text twice the size', 'The button grows with its words.', files(L_NEW, MORE_ROWS(12), papers(True, 90), z=2, at_end=True), '4.3 (check 5), 6.3')),
        h3('A long list, halfway through a scroll', 'Today the list stops at an edge above the papers, and a row is cut there. Specified: rows pass behind the papers and the button, down to the bar.'),
        wall(shot(T_, 'The row under “Invoices 2026.zip” is cut straight across, above the papers.', files(L_TODAY, MORE_ROWS(), scrolled=73), '4.3'),
             shot(P_, 'Rows run on under the papers. At the end of the list the last one is clear of them.', files(L_NEW, MORE_ROWS(), scrolled=81), '4.3 (points 1, 2 and 4)')),
        h3('The first-use nudge', 'Each time Files opens until a file was sent from here, three times at most. With “Remove animations” on, nothing moves and the button carries it.'),
        wall(shot('1', 'Files opens. Nothing moves for 400 ms.', files(L_NEW, EMPTY), '4.3, 5.5', .55), shot('2', 'The front paper lifts 24 dp and settles, once, in 600 ms.', files(L_NEW, EMPTY, papers(lift=24)), '4.3, 5.5', .55),
             shot('3', 'Then a paper peeks 10 dp out of the slot and goes back. The first time only.', files(L_NEW, EMPTY, busy=True), '4.3', .55))), going


def alerts_section():
    return section('3. Alerts', p('The question is the heading, with no “Alerts” above it. Switched off, the tab teaches and shows no apps. Switched on, a line under the switch proves that it works. The apps are there at once, with a field to search them.'),
        h3('Off'),
        wall(shot(T_, 'A title and a question that say the same. Every app, faded, under switches that can’t be used.', alerts_today(L_TODAY, 'off'), '4.5'),
             shot(P_, 'The phone, the laptop and a notification that goes across once. Then the one switch.', alerts(L_NEW, 'off'), '4.5, 4.17')),
        h3('Not allowed by the phone'),
        wall(shot(T_, 'The words under the switch ask for a tap on the switch.', alerts_today(L_TODAY, 'refused'), '4.5'),
             shot(P_, 'The switch stays off. “Allow” opens Android’s page for this one app. Back from there, the switch turns on by itself.', alerts(L_NEW, 'refused'), '4.5, 2.2')),
        h3('On'),
        wall(shot(T_, '“On. What arrives here shows there too.”', alerts_today(L_TODAY, 'on'), '4.5'),
             shot(P_, 'When the last one went, and from which app. Until the first: “Nothing has gone yet”.', alerts(L_NEW, 'on'), '4.5')),
        h3('The list'),
        wall(shot(T_, 'By name, under a label. A square is empty until its icon is in.', alerts_today(L_TODAY, 'list'), '4.5'),
             shot(P_, 'One plain line with how many are off, the search field, then rows 64 dp high. Until an icon is in, its place holds the first letter.', alerts(L_NEW, 'list'), '4.5'),
             shot(P_ + ', while typing', 'It filters as you type. With nothing found: “No app called (text)”.', alerts(L_NEW, 'list', 'm'), '4.5')),
        h3('The names aren’t in yet', 'Only on a slow phone, for less than a second. No spinner and no “loading”.'),
        wall(shot(T_, 'Nothing under the label. Then all rows at once.', alerts_today(L_TODAY, 'wait'), '4.5'),
             shot(P_, 'Rows of the real shape stand in, eight of them, of which three fit here. The switches above work meanwhile.', alerts(L_NEW, 'wait'), '4.5')))


def remote_section():
    return section('4. Remote', p('Always dark, in the one dark the app has: drawn here in set B, and it follows whichever set you choose in section 6. “Today” is the code as it stood at 21:10, while it was being worked on.'),
        h3('Trackpad'),
        wall(shot(T_, 'The pad and two buttons. Scrolling needs two fingers.', remote_today('trackpad'), '4.6'),
             shot(P_, 'A strip 44 dp wide along the right edge scrolls with one finger. The hint goes after the first touch.', remote('trackpad'), '4.6')),
        h3('Slides'),
        wall(shot(T_, 'The time is in a light weight.', remote_today('slides'), '4.6'), shot(P_, '“Next” two thirds, “Back” one third. The time in regular weight. A tap on it starts it over.', remote('slides'), '4.6')),
        h3('The computer hasn’t said yes'),
        wall(shot(T_, 'It tells the person to find a switch on the computer.', remote_today('refused'), '4.6'),
             shot(P_, 'The pad is an outline that takes no touches. The button asks the computer.', remote('ask'), '4.6, 2.4'),
             shot(P_ + ', asked', 'Until the answer comes.', remote('asked'), '4.6')),
        h3('Away'),
        wall(shot(T_, 'The grey card where the pad was.', remote_today('away'), '4.6'), shot(P_, 'The pad dims.', remote('away'), '4.6')))


def settings_section():
    return section('5. Settings, and Permissions', p('“Permissions” takes the place of “Keep SyncBridge running” and holds every permission the phone has, grouped by what it’s for. A line has its name, one sentence of why, how it stands, and one button. Each page is drawn whole here, as if scrolled out.'),
        h3('Settings'),
        wall(shot(T_, 'Settings.', settings(L_TODAY), '4.7'), shot(P_, 'Settings. “Permissions” says how many are allowed, and “What you can do” is new.', settings(L_NEW), '4.7'),
),
        h3('Permissions'),
        wall(shot(T_, '“Keep SyncBridge running”: five lines.', keep_running(L_TODAY), '4.7'),
             shot(P_, 'Permissions: every line, with the three states. A tick and “Allowed”. “Not allowed yet” with its button. “Opened on (date)” for the one that can’t be checked, which keeps its button.', permissions(L_NEW), '4.7, 2.2')),
        h3('Once, after pairing', 'Today nothing is shown after “Connect by itself from now on?”. Specified: this page once, with only what that answer needs.'),
        wall(shot(P_, 'After “Yes, every time”. “Done” is there from the first moment.', after_pairing(L_NEW), '4.7, 2.3 (step 7)')))


SPEC = {  # The numbers under each set, from the table in 5.2.
    'Today': dict(text='15.8, 13.3, 11.9', soft='10.7, 9.0, 8.1, 6.0', accent='8.0, 6.0, 4.5', fill='2.7, 2.3', step='1.00'),
    'C': dict(text='14.4, 12.4, 10.3', soft='9.7, 8.4, 7.0, 5.8', accent='9.0, 6.4, 5.4', fill='2.4, 2.1', step='1.10'),
    'B': dict(text='12.9, 10.9, 8.9', soft='8.7, 7.3, 6.1, 5.2', accent='8.1, 5.6, 4.8', fill='2.2, 1.8', step='1.22'),
    'A': dict(text='11.4, 9.4, 7.7', soft='7.7, 6.4, 5.2, <b style="color:#B3261E">4.4</b>', accent='7.1, 4.8, <b style="color:#B3261E">4.1</b>', fill='1.9, 1.6', step='1.38')}


def dark_section():
    looks = [('Today', D_TODAY, 'surface #1D1833')] + [(name, as_today(SETS[name]), f'surface {SETS[name]["surface"]}') for name in 'CBA']
    def row(make, which):
        out = []
        for name, look, tone in looks:
            n = SPEC[name]
            numbers = {'home': f'Text on surface {n["text"].split(", ")[0]}. The header against surface, ground: {n["fill"]}.',
                       'files': f'Text {n["text"].split(", ")[0]} and soft text {n["soft"].split(", ")[0]} on surface. Accent on surface, raised, card: {n["accent"]}.',
                       'clip': f'Soft text on surface, ground, raised, card: {n["soft"]}.'}[which]
            label = 'Today’s dark' if name == 'Today' else f'Set {name}' + (', recommended' if name == 'B' else '')
            out.append(shot(label, f'{tone}, {n["step"]} against today’s. {numbers}', make(look), '5.2', .7))
        return wall(*out, kind='four')
    full = table(('', 'Today', 'C, darkest', 'B, recommended', 'A, lightest'), [
        ('surface', *(f'<i class="sw" style="background:{c}"></i>{c}' for c in ('#1D1833', '#251F40', '#2E2748', '#37304F'))),
        ('ground', *(f'<i class="sw" style="background:{c}"></i>{c}' for c in ('#2A2350', '#312951', '#3B3259', '#443C60'))),
        ('raised', *(f'<i class="sw" style="background:{c}"></i>{c}' for c in ('#332A5C', '#3E3561', '#483E69', '#514870'))),
        ('the computer’s card', *(f'<i class="sw" style="background:{c}"></i>{c}' for c in ('#453888', '#493B86', '#52438C', '#5D4D94'))),
        ('Surface against today’s surface', '1.00', '1.10', '1.22', '1.38'),
        ('Steps: surface to ground, ground to raised', '1.18, 1.12', '1.16, 1.20', '1.19, 1.21', '1.21, 1.22'),
        ('Text #F4F6F8 on surface, ground, raised', '15.8, 13.3, 11.9', '14.4, 12.4, 10.3', '12.9, 10.9, 8.9', '11.4, 9.4, 7.7'),
        ('Soft text #CFC9E3 on surface, ground, raised, card', '10.7, 9.0, 8.1, 6.0', '9.7, 8.4, 7.0, 5.8', '8.7, 7.3, 6.1, 5.2', '!7.7, 6.4, 5.2, 4.4 fails'),
        ('Accent #B9A4FF on surface, raised, card', '8.0, 6.0, 4.5', '!7.3, 5.2, 4.4 fails', '!6.5, 4.5, 3.9 fails', '!5.8, 3.9, 3.3 fails'),
        ('Accent #CBBBFF on surface, raised, card', '9.8, 7.4, 5.6', '9.0, 6.4, 5.4', '8.1, 5.6, 4.8', '!7.1, 4.8, 4.1 fails'),
        ('Danger #FFB4AB on surface, raised', '10.1, 7.6', '9.2, 6.6', '8.3, 5.7', '7.3, 4.9'),
        ('Off track #9D95C0 on surface, ground', '6.1, 5.2', '5.6, 4.8', '5.0, 4.2', '4.4, 3.6'),
        ('Fill #6242D6 against surface, ground', '2.7, 2.3', '2.4, 2.1', '2.2, 1.8', '1.9, 1.6')])
    b = SETS['B']
    return section('6. Dark: question 1', p('You said today’s dark is too dark. Three sets, from darker to lighter, beside today’s. To compare only the colour, all four columns are the screens the app has today. Today’s column has today’s accent #B9A4FF. C, B and A have #CBBBFF, which set B needs.') + p('The numbers are contrast ratios from the specification. Words need 4.5 to 1.'),
        h3('Home'), row(home_today, 'home'), h3('Files'), row(lambda look: files(look, [offer(look)] + ROWS(), busy=True), 'files'), h3('Clipboard'), row(clipboard, 'clip'),
        h3('The numbers, in full', 'Copied from 5.2. This page worked them out again and found the same, to one decimal.'), full,
        h3('Home’s page in set B', 'The specification’s table puts Home’s page on the tinted ground, and its numbers for the header (2.3 today, 1.8 in B) assume that. The app draws Home’s page on the surface. It also names a lighter violet for large shapes in the dark, #7254E6, if the header sinks into its page. That would end “the violet half looks the same in both looks”, so it’s yours to decide. These three are the specified Home.'),
        wall(shot('On the surface', f'As the app has it. Header against page {contrast(FILL, b["surface"]):.1f}.', home(b), '5.2, 4.2'),
             shot('On the ground', f'As the table in 5.2 has it. Header against page {contrast(FILL, b["ground"]):.1f}.', home(b, page_back='ground'), '5.2'),
             shot('On the ground, lighter violet', f'#7254E6. Header against page {contrast("#7254E6", b["ground"]):.1f}, white words on it {contrast("#FFFFFF", "#7254E6"):.1f}.', home(b, page_back='ground', fill='#7254E6'), '5.2')))


def bar_section():
    only = lambda look, **more: f'<div class="ph" style="{variables(look)};--z:1;background:{V("surface")}">{bar("Home", look, **more)}<div class="gesture"></div></div>'
    return section('7. The bar: questions 2 and 3', p('Five places, each an icon and a word. Specified: 64 dp high, an indicator 56 by 32 behind the chosen icon, words at 12 / 16. The chosen one is violet with a heavier word and the indicator.'),
        wall(shot(T_, '72 dp high, the indicator 60 by 32, words at 13 / 18.', only(L_TODAY), '4.0', 1, 12)),
        h3('Question 2: the chosen tab’s icon', 'Regular like the rest, as your rule about icons says. Or filled for the chosen tab only, which Material asks for. The repository holds no filled Phosphor icons, so the filled house here is the regular one’s outline filled in, to show the weight. The real one would be Phosphor’s.'),
        wall(shot('Regular, recommended', 'The indicator, the violet and the heavier word carry it.', only(L_NEW), '4.0, 7 (question 2)', 1, 12),
             shot('Filled', 'The chosen tab is more obvious.', only(L_NEW, is_filled=True), '4.0, 7 (question 2)', 1, 12)),
        h3('Question 3: a small mark on a tab that was never opened', '6 dp across, no glow, no number. It goes for good on the first visit and never comes back. It’s close to the dot you ruled out, so it’s drawn for you to see before anything is built. The specification doesn’t give its colour: it’s violet here, the app’s colour for “yours to press”.'),
        wall(shot('With the mark', 'On Remote, until it’s first opened.', only(L_NEW, mark='Remote'), '4.6, 7 (question 3)', 1, 12),
             shot('Without', 'Only the tab’s word, and “What you can do” in Settings.', only(L_NEW), '4.6, 7 (question 3)', 1, 12)))


def guide_section(going):
    small = lambda label, caption, body, where: shot(label, caption, body, where, .46, 20)
    arrived = file_row('image', 'IMG_2041.jpg', 'It arrived', True, hint=HINT('From any app: Share, then Send to my computer'))
    return section('8. The first-use guide', p('No tour and no pages to swipe through. Each thing is taught where it is, once. This is what someone new sees on the phone, from first opening to a file having moved. The computer shows its code and the same number meanwhile. Eleven pictures, in order.'),
        wall(small('1', 'On Android 17: why, before Android asks. New words.', connect(L_NEW, 'wifi'), '2.2, 2.3 (step 2)'),
             small('2', 'Looking. As today.', connect(L_NEW, 'looking'), '4.1'),
             small('3', 'Found, by its real name. As today.', connect(L_NEW, 'found'), '2.3 (step 3)'),
             small('4', 'The number, with one new sentence under it.', connect(L_NEW, 'number'), '2.3 (step 4), 4.1'),
             small('5', 'The rings close, the laptop lights, a double tap in the hand. 0.9 s.', connect(L_NEW, 'paired'), '2.3 (step 5), 4.17'),
             small('6', 'As today.', connect(L_NEW, 'sheet'), '2.3 (step 6)'),
             small('7', 'Permissions, once. New.', after_pairing(L_NEW), '2.3 (step 7), 4.17'),
             small('8', 'Home. The laptop is lit.', home(L_NEW), '2.3 (step 8)'),
             small('9', 'Files, the first time: the front paper lifts and settles, then the slot’s paper peeks. New.', files(L_NEW, EMPTY, papers(lift=24)), '2.3 (step 9), 4.17'),
             small('10', 'A flick or the button, then Android’s picker. The row shows the file going.', files(L_NEW, going), '2.3 (step 10)'),
             small('11', '“It arrived”, one firm tap, and one line under that row, once. New.', files(L_NEW, arrived), '2.3 (step 10), 4.17'), kind='strip'))


def picked():
    """Contrast of every colour this page had to pick, because DESIGN.md doesn't give it."""
    b, pad = SETS['B'], over('#FFFFFF', SETS['B']['surface'], .06)
    rows = [('“Disconnect” on the violet header: word, icon and outline', '#FFFFFF', FILL, 4.5), ('“Disconnect” on the grey header', '#2F2A45', '#CBC6DA', 4.5),
            ('The sentence in the “not allowed yet” card', '#0B0D10', '#F0ECFD', 4.5), ('“And 2 more” in that card', FILL, '#F0ECFD', 4.5),
            ('“Search apps” in the search field', '#565E6C', '#F0ECFD', 4.5), ('A first letter in its soft circle', '#565E6C', '#F0ECFD', 4.5),
            ('“Not allowed yet”, “Allowed”, “Opened on …”', '#0B0D10', '#FFFFFF', 4.5), ('The tick beside “Allowed”', FILL, '#FFFFFF', 3),
            ('The mark on a tab, light', FILL, '#FFFFFF', 3), ('The mark on a tab, set B', '#CBBBFF', b['surface'], 3),
            ('Remote: the hint on the pad', '#CFC9E3', pad, 4.5), ('Remote: the arrows in the scroll strip', '#CFC9E3', over('#FFFFFF', pad, .04), 3),
            ('Remote: the outline of a pad that takes no touches', '#9D95C0', b['surface'], 3), ('Remote: words on that pad', '#F4F6F8', b['surface'], 4.5),
            ('Remote: “Click” on its button', '#F4F6F8', over('#FFFFFF', b['surface'], .11), 4.5),
            ('Remote: the chosen tab on its indicator, set B', '#CBBBFF', over('#CBBBFF', b['surface'], .14), 4.5),
            ('Home in set B: fact names in soft text on surface', '#CFC9E3', b['surface'], 4.5), ('White words on the lighter violet #7254E6', '#FFFFFF', '#7254E6', 4.5)]
    return [(what, front, back, contrast(front, back), needs) for what, front, back, needs in rows]


def check_spec():
    """Works the table of 5.2 out again. Returns what differs from the specification by more than .06."""
    wrong = []
    looks = {'Today': D_TODAY, **SETS}
    for name, look in looks.items():
        got = dict(text=[contrast('#F4F6F8', look[k]) for k in ('surface', 'ground', 'raised')], soft=[contrast('#CFC9E3', look[k]) for k in ('surface', 'ground', 'raised', 'pc')],
                   accent=[contrast('#B9A4FF' if name == 'Today' else '#CBBBFF', look[k]) for k in ('surface', 'raised', 'pc')], fill=[contrast(FILL, look[k]) for k in ('surface', 'ground')],
                   step=[contrast(look['surface'], NIGHT)])
        for key, values in got.items():
            said = [float(v) for v in re.findall(r'\d+\.\d+', SPEC[name][key])]
            wrong += [f'{name} {key}: 5.2 says {s}, worked out {v:.2f}' for s, v in zip(said, values) if abs(s - v) > .06]
    return wrong


def page():
    files_part, going = files_section()
    colours = picked()
    last = section('What this page had to pick', p('Where the specification names a thing and not its colour, the page took the nearest role from the table in 5.2. These are their contrasts. Words need 4.5 to 1, the parts of controls 3 to 1.'),
        table(('What', 'Front', 'Behind', 'Contrast', 'Needs'), [(what, f'<i class="sw" style="background:{front}"></i>{front}', f'<i class="sw" style="background:{back}"></i>{back}', ('' if ratio >= needs else '!') + f'{ratio:.1f}', needs) for what, front, back, ratio, needs in colours]))
    lead = '''<h1>Round twelve, the phone</h1><p class="lead">Pictures only. The app stays as it is until you say yes. Every phone here is 360 dp wide, the narrow kind, and in light unless it says dark. The names, files, apps and messages are made up. The text is in this Mac’s own font, which runs a little narrower than the phone’s. A page that’s longer than the screen scrolls, and its picture shows the rows that fit whole.</p>
<p class="lead">Each picture draws what DESIGN.md says, and names the section under it. Where the specification leaves a choice to you, both ways are side by side: the row of colours on Home (question 9, in section 1), the send button (question 10, in 2), which dark (question 1, in 6), and the chosen tab’s icon and the mark on a tab (questions 2 and 3, in 7).</p>'''
    return f'''<!DOCTYPE html><html lang="en"><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><title>SyncBridge on the phone: round twelve, for approval</title><style>{CSS}</style><body>
{lead}{home_section()}{files_part}{alerts_section()}{remote_section()}{settings_section()}{dark_section()}{bar_section()}{guide_section(going)}{last}</body></html>'''


if __name__ == '__main__':
    open(os.path.join(here, 'round12.html'), 'w').write(page())
    for what, front, back, ratio, needs in picked():
        print(f'{ratio:5.1f}  needs {needs}  {what}')
    for line_ in check_spec() or ['The table of 5.2, worked out again: the same.']:
        print(line_)
