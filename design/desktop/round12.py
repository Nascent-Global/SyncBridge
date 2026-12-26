"""Round twelve of the desktop app, as pictures to approve before the app changes. Every proposed
picture is what DESIGN.md says, with its section named under it, beside the app as its code stands
today (rust/crates/desktop/src, colours from theme.rs). Where DESIGN.md leaves something open, the
options are drawn and the caption says so. Writes round12.html, and only that.
Run: python3 round12.py"""
import importlib.util
import os
import random
import sys

here = os.path.dirname(os.path.abspath(__file__))

# The phone's round eleven has the Phosphor icons of both apps, the contrast sums and the page's style.
sys.dont_write_bytecode = True
spec = importlib.util.spec_from_file_location('phone11', os.path.join(here, '../android/round11.py'))
phone11 = importlib.util.module_from_spec(spec)
spec.loader.exec_module(phone11)
over, contrast = phone11.over, phone11.contrast

ME, PHONE = 'Maya’s MacBook Air', 'Maya’s phone'
SHORT = 'text-overflow:ellipsis;overflow:hidden;white-space:nowrap'
VIOLET, LIGHTER = '#6242D6', '#7254E6'
# The size the window opens at, and the smallest it can be.
BIG, SMALL = (900, 680), (760, 640)

# ---- The colours. "Today" is theme.rs, line for line. The rest is the table in DESIGN.md 5.2 ----

LIGHT_TODAY = dict(frame='#DDD6F3', frame_text='#4B4468', selected='#FFFFFFB8', text='#0B0D10', muted='#565E6C', pane='#FFFFFF', raised='#FFFFFF',
                   line='#E4E6EB', control='#ECEEF2', accent=VIOLET, fill=VIOLET, device=VIOLET, ink='#1D1833', slotlight='#B9A4FF', paper='#DDD6F3',
                   shade='#1A103A59', from_phone='#F1EDFC', from_here='#E2DAF8', grey='#CBC6DA', grey_text='#2F2A45', danger='#B3261E', off='#868E9C',
                   knob_on='#FFFFFF', round='#FFFFFFB3', row_hover='#F5F6F8', row_done='#6242D624', stripe='#6242D638', wall='#B9AEE0', bar='#FFFFFFD9', bar_ink='#1D1833')
# Light changes in three places: the two cards become the phone app's two, and the off switch gets darker.
LIGHT = {**LIGHT_TODAY, 'from_here': '#DDD6F3', 'from_phone': '#F0ECFD', 'off': '#6E7686'}
LILAC = {**LIGHT, 'control': '#F0ECFD'}
DARK_TODAY = dict(frame='#2A2350', frame_text='#D5CDF0', selected='#FFFFFF1C', text='#F4F6F8', muted='#F4F6F8B3', pane='#1D1833', raised='#1D1833',
                  line='#F4F6F81F', control='#FFFFFF1C', accent='#B9A4FF', fill=VIOLET, device=VIOLET, ink='#DDD6F3', slotlight=VIOLET, paper='#332A5C',
                  shade='#0B0D1099', from_phone='#2A2350', from_here='#453888', grey='#352E5C', grey_text='#D5CDF0', danger='#FFB4AB', off='#7D75A0',
                  knob_on='#1D1833', round='#FFFFFF1C', row_hover='#FFFFFF0F', row_done='#B9A4FF24', stripe='#6242D652', wall='#3B3263', bar='#1D1833D9', bar_ink='#F4F6F8')


def dark(surface, ground, raised, card, grey, accent='#CBBBFF', fill=VIOLET):
    """One of the three dark sets. What the sets' table doesn't list is the same in all three."""
    return {**DARK_TODAY, 'pane': surface, 'frame': ground, 'raised': raised, 'from_here': card, 'from_phone': ground, 'grey': grey, 'accent': accent,
            'fill': fill, 'muted': '#CFC9E3', 'grey_text': '#E4DEF5', 'off': '#9D95C0', 'line': '#FFFFFF1F', 'knob_on': surface, 'paper': raised,
            'row_done': accent + '24', 'bar': surface + 'D9'}


SETS = (('Today', '#1D1833', '#2A2350', '#332A5C', '#453888', '#352E5C'), ('C, darkest', '#251F40', '#312951', '#3E3561', '#493B86', '#3B3748'),
        ('B, recommended', '#2E2748', '#3B3259', '#483E69', '#52438C', '#443F52'), ('A, lightest', '#37304F', '#443C60', '#514870', '#5D4D94', '#4E495B'))
DARK_C, DARK_B, DARK_A = (dark(*colors[1:]) for colors in SETS[1:])
LOOKS = (DARK_TODAY, DARK_C, DARK_B, DARK_A)

V = lambda name: f'var(--{name.replace("_", "-")})'
variables = lambda theme: ';'.join(f'--{name.replace("_", "-")}:{color}' for name, color in theme.items())
mix = lambda name, share: f'color-mix(in srgb,{V(name)} {share}%,transparent)'


def ic(name, size, color, turn=0, folder='icons'):
    """A Phosphor icon the app already has. The phone has two that the desktop doesn't: back and caret."""
    if name in ('back', 'caret'):
        drawn = phone11.glyph(name, size, 'currentColor', turn)
    else:
        drawn = phone11.svg(f'{folder}/{name}.svg', size, 'currentColor', turn)
    return drawn.replace('style="', f'style="color:{color};', 1)


art = lambda name, size, color: ic(name, size, color, folder='art')
# The sizes of DESIGN.md 5.3. Anything else is today's, and says its own line height.
LINES = {22: 26, 17: 22, 15: 20, 13: 16, 12: 15}


def t(words, size=13, line=None, color='text', extra=''):
    line = line or LINES.get(size) or round(size * 1.45)
    return f'<div style="font-size:{size}px;line-height:{line}px;color:{V(color) if color else "inherit"};{extra}">{words}</div>'


# ---- Controls. A window says whether it's today's or the proposed one, and they follow ----

def button(words, kind='', glyph='', ring=False, wide=False, extra=''):
    back, color = {'main': (V('fill'), '#fff'), 'danger': (V('control'), V('danger'))}.get(kind, (V('control'), V('text')))
    return f'<span class="b {"ring" if ring else ""} {"wide" if wide else ""}" style="background:{back};color:{color};{extra}">{ic(glyph, 16, color) if glyph else ""}{words}</span>'


def icon_button(name):
    return f'<span class="ib" style="background:{V("control")}">{ic(name, 16, V("muted"))}</span>'


def toggle(on, faint=False):
    return f'<span class="s" style="background:{V("accent" if on else "off")};justify-content:{"flex-end" if on else "flex-start"};{"opacity:.45" if faint else ""}"><i style="background:{V("knob_on") if on else "#fff"}"></i></span>'


def nav_row(name, words, selected=False, count=''):
    number = t(count, 12, color='frame_text', extra='margin-right:12px') if count else ''
    return f'<div class="n" style="background:{V("selected") if selected else "none"}">{ic(name, 20, V("accent" if selected else "frame_text"))}{t(words, extra="flex:1")}{number}</div>'


def link(words, color='accent', extra=''):
    return f'<span style="font-size:12px;line-height:17px;padding:3px 9px;border-radius:12px;color:{V(color) if color in LIGHT else color};{extra}">{words}</span>'


# ---- The window ----

def drawn_phone(width, edge, screen, extra='', camera=None):
    """`phone_drawing` and `card_to_phone` in ui/drawings.rs."""
    return f'<div style="flex:none;width:{width}px;height:{width * 2.08:.0f}px;padding:4px;border:2px solid {edge};border-radius:{width * .19:.0f}px;background:{V("pane")};{extra}"><div style="height:100%;border-radius:{width * .13:.0f}px;background:{screen};padding-top:7px"><i style="display:block;margin:0 auto;width:6px;height:6px;border-radius:3px;background:{camera or edge}"></i></div></div>'


def drawn_laptop(width, lit=False, inside='', extra=''):
    """`laptop_drawing` in ui/drawings.rs."""
    edge, screen = (V('accent'), mix('accent', 25)) if lit else (V('frame_text'), V('frame'))
    lid = width * .82
    return f'<div style="flex:none;width:{width}px;display:flex;flex-direction:column;align-items:center;{extra}"><div style="width:{lid:.0f}px;height:{lid * .66:.0f}px;padding:4px;border:2px solid {edge};border-radius:12px 12px 0 0;background:{V("pane")}"><div style="position:relative;height:100%;border-radius:6px;background:{screen}">{inside}</div></div><i style="width:{width}px;height:9px;border-radius:0 0 9px 9px;background:{edge}"></i></div>'


BATTERY = f'<span style="width:18px;height:10px;padding:1px;border:1px solid {V("frame_text")};border-radius:3px;display:inline-block"><i style="display:block;height:100%;width:11px;border-radius:1px;background:{V("frame_text")}"></i></span>'
PILL = f'<span style="display:inline-flex;align-items:center;height:24px;padding:0 11px;border-radius:12px;font-size:12px;background:{V("selected")};color:{V("frame_text")}">Disconnect</span>'


def device(new, away=False, white=False):
    """The phone in the sidebar: 298 high, so that nothing under it moves (sidebar/device.rs)."""
    name = f'{PHONE} is away' if away else PHONE
    state = '' if away else f'{BATTERY}82%, charging'
    out = button('Disconnect', 'danger', 'close', extra=f'background:{V("selected")}' if white else '') if new else PILL
    return f'''<div style="height:298px;flex:none;display:flex;flex-direction:column;align-items:center">{drawn_phone(98, V("frame_text"), V("device"), "opacity:.4" if away else "", V("pane"))}
{t(name, 15, 20 if new else 22, "frame_text" if away else "text", "margin-top:8px;max-width:212px;" + SHORT)}<div style="height:16px;margin-top:4px;display:flex;align-items:center;gap:6px;font-size:12px;line-height:16px;color:{V("frame_text")}">{state}</div>
<div style="margin-top:8px">{out}</div></div>'''


LIGHTS = '<div class="lights">' + ''.join(f'<i style="background:{c}"></i>' for c in ('#FF5F57', '#FEBC2E', '#28C840')) + '</div>'


def window(on, body, theme=LIGHT, size=BIG, new=True, away=False, count='3', on_top='', linux=False):
    """The big window with a phone connected. Today's sidebar has three rows, the proposed one four."""
    rows = [('files', 'Files', ''), ('clipboard', 'Clipboard', ''), ('notifications', 'Alerts', '' if on == 'Alerts' else count)]
    if new:
        rows.append(('trackpad', 'Remote', ''))
    rows = ''.join(nav_row(name, title, title == on, number) for name, title, number in rows)
    return f'''<div class="w {"new" if new else "old"}" style="width:{size[0]}px;height:{size[1]}px;{variables(theme)};background:{V("frame")};color:{V("text")}">{"" if linux else LIGHTS}
<div style="width:244px;flex:none;padding:38px 0 8px;display:flex;flex-direction:column">{device(new, away)}<div style="margin-top:10px;padding:0 8px;flex:1">{rows}</div><div style="padding:0 8px">{nav_row("settings", "Settings", on == "Settings")}</div></div>
<div class="pane">{body}</div>{on_top}</div>'''


def sidebar(theme=LIGHT, new=True, away=False, on='Files', white=False):
    """Only the top of the sidebar, to look at the phone and its button."""
    rows = [('files', 'Files'), ('clipboard', 'Clipboard'), ('notifications', 'Alerts')] + ([('trackpad', 'Remote')] if new else [])
    rows = ''.join(nav_row(name, title, title == on) for name, title in rows)
    return f'<div class="w {"new" if new else "old"}" style="width:244px;height:{516 if new else 476}px;{variables(theme)};background:{V("frame")};color:{V("text")};flex-direction:column;padding-top:38px">{LIGHTS}{device(new, away, white)}<div style="margin-top:10px;padding:0 8px">{rows}</div></div>'


def header(title, more='', new=True, back=False):
    """`pane_header` in screens/mod.rs. The proposed one has the pane's padding of 24, and its title is body text."""
    before = icon_button('back') if back else ''
    return f'<div style="flex:none;min-height:48px;padding:0 {24 if new else 16}px;display:flex;align-items:center;gap:12px;border-bottom:1px solid {V("line")}">{before}{t(title, 13 if new else 14, extra="flex:1")}{more}</div>'


def switch(words, on, new=True):
    return f'<span style="display:flex;align-items:center;gap:8px">{t(words, 13 if new else 12, color="muted")}{toggle(on)}</span>'


def question(title, detail, buttons, new=True, width=360):
    """A question over the window, as `disconnect_question` in app.rs draws it."""
    words = t(detail, 13, 16 if new else 19, 'muted', 'margin-top:4px') if detail else ''
    card = f'<div style="width:{width}px;padding:{24 if new else 22}px;border-radius:16px;background:{V("raised")};box-shadow:0 20px 40px #0000002e">{t(title, 17, 22 if new else 25)}{words}<div style="margin-top:20px;display:flex;justify-content:flex-end;gap:8px">{buttons}</div></div>'
    return f'<div style="position:absolute;inset:0;z-index:5;display:flex;align-items:center;justify-content:center;background:{V("shade")}">{card}</div>'


# ---- 1. Remote ----

CONTROL = f'Let {PHONE} control this computer'
CONTROL_MEANS = f'It can move the pointer, click, scroll and press the arrow keys. Only {PHONE}, and only while it’s connected'
TRUST = 'To move the pointer and press keys for you, macOS has to trust SyncBridge. You switch it on in the list that opens.'
ASKS = f'Let {PHONE} move the pointer and press keys here?'
ALLOWED, NOT_YET = ('check', 'Allowed'), ('close', 'Not allowed yet')
UNKNOWN = ('', 'macOS doesn’t tell SyncBridge. Open settings to see')


def state_line(state, extra=''):
    """How a permission stands: an icon and a word. The check is violet, because it's live."""
    name, words = state
    drawn = ic(name, 16, V('accent' if name == 'check' else 'muted')) if name else ''
    return f'<div style="display:flex;align-items:center;gap:8px;{extra}">{drawn}{t(words)}</div>'


def row(title, detail='', end='', new=True, more=''):
    """One line of Settings (`line` in screens/settings). Today's cuts its second line off, the proposed one lets a sentence wrap."""
    if new:
        second = t(detail, color='muted', extra='margin-top:2px') if detail else ''
        return f'<div style="min-height:52px;padding:10px 0;display:flex;align-items:center;gap:16px;border-bottom:1px solid {V("line")}"><div style="flex:1;min-width:0">{t(title)}{second}{more}</div>{end}</div>'
    second = t(detail, 12, 18, 'muted', SHORT) if detail else ''
    return f'<div style="height:52px;display:flex;align-items:center;gap:16px;border-bottom:1px solid {V("line")}"><div style="flex:1;min-width:0">{t(title, 13, 18, extra=SHORT)}{second}</div>{end}</div>'


def pointer_drawing(lit=False, at=(50, 50), faint=False):
    """This computer's screen with the pointer in it. It moves when the phone moves it."""
    pointer = f'<div style="position:absolute;left:{at[0]}%;top:{at[1]}%;transform:translate(-50%,-50%)">{ic("trackpad", 26, V("accent" if lit else "frame_text"))}</div>'
    return f'<div style="flex:1;min-height:0;display:flex;align-items:center;justify-content:center;{"opacity:.4" if faint else ""}">{drawn_laptop(280, lit, pointer)}</div>'


def remote_page(on=False, state=None, sentence='', does='', in_use=False, away=False, linux=False):
    if linux:
        inside = row(CONTROL, 'The remote doesn’t work on Linux yet') + pointer_drawing(faint=True)
        return header('Remote') + f'<div class="list">{inside}</div>'
    use = f'<div style="display:flex;align-items:center;gap:8px">{ic("trackpad", 16, V("accent"))}{t("In use", color="accent")}</div>' if in_use else ''
    allowed = ''
    if state:
        words = t(sentence, color='muted', extra='margin-top:2px') if sentence else ''
        allowed = f'<div style="min-height:52px;padding:10px 0;display:flex;align-items:center;gap:16px;border-bottom:1px solid {V("line")}"><div style="flex:1;min-width:0">{state_line(state)}{words}</div>{use}{button(does) if does else ""}</div>'
    gone = f'<div style="padding:12px 0;border-bottom:1px solid {V("line")}">{t(PHONE + " is away")}</div>' if away else ''
    inside = gone + row(CONTROL, CONTROL_MEANS, toggle(on, away)) + allowed + pointer_drawing(in_use, (68, 30) if in_use else (50, 50), away)
    return header('Remote') + f'<div class="list">{inside}</div>'


REMOTE_ASKS = question(ASKS, '', button('No thanks') + button('Allow', 'main'))


# ---- 2. Settings and Permissions ----

def group(words, new=True):
    return t(words, 12, 15 if new else 17, 'muted', 'margin:16px 0 2px')


def settings_today(lacks=False):
    """screens/settings/mod.rs as it stands, with the remote's switch that's being built now."""
    lacking = f'<div style="min-height:52px;padding:8px 0;display:flex;align-items:center;gap:16px;border-bottom:1px solid {V("line")}">{t("macOS has to allow this, under Privacy &amp; Security, Accessibility", 12, 18, "muted", "flex:1")}{button("Open settings")}</div>' if lacks else ''
    out = f'<span class="b" style="background:{V("pane")};border:1px solid {V("line")};color:{V("danger")}">Disconnect</span>'
    r = lambda *parts: row(*parts, new=False)
    return header('Settings', new=False) + f'''<div style="max-width:600px;padding:0 24px 16px;overflow:hidden">{group("This computer", False)}{r("Open when the Mac starts", "So your phone finds it without you", toggle(True))}
{group(f"With {PHONE}", False)}{r("Sync the clipboard", "What you copy here goes to the phone, and back", toggle(True))}{r("Show alerts on this computer", "The phone’s notifications, as if they were this computer’s", toggle(True))}
{r("Take files without asking", f"Only from {PHONE}", toggle(False))}{r("Let this phone control it", "It moves the pointer, clicks, scrolls, and turns slides. It can’t type", toggle(lacks))}{lacking}
{group("Files", False)}{r("Saved in Downloads/SyncBridge", "", button("Show"))}{group("About", False)}{r("SyncBridge 0.1.0", f"This computer shows as {ME}", out)}</div>'''


def settings_page(at_end=False):
    """The four groups of DESIGN.md 4.14. Each line keeps today's second line where it has one."""
    caret = ic('caret', 16, V('muted'))
    inside = f'''{group("This computer")}{row("Open when the Mac starts", "So your phone finds it without you", toggle(True))}{row("Permissions", "3 of 4 allowed", caret)}
{group(f"With {PHONE}")}{row("Sync the clipboard", "What you copy here goes to the phone, and back", toggle(True))}{row("Show alerts on this computer", "The phone’s notifications, as if they were this computer’s", toggle(True))}
{row(CONTROL, CONTROL_MEANS, toggle(False))}{row("Take files without asking", f"Only from {PHONE}", toggle(False))}
{group("Files")}{row("Saved in Downloads/SyncBridge", "", button("Show"))}{group("About")}{row("SyncBridge 0.1.0", f"This computer shows as {ME}")}{row("What you can do", "", caret)}
<div style="margin-top:16px">{button("Disconnect", "danger", "close")}</div>'''
    thumb = f'<i style="position:absolute;right:3px;{"bottom" if at_end else "top"}:3px;width:6px;height:72%;border-radius:3px;background:{mix("text", 28)}"></i>'
    return header('Settings') + f'<div class="list" style="justify-content:{"flex-end" if at_end else "flex-start"}"><div style="flex:none;padding-bottom:16px">{inside}</div>{thumb}</div>'


NETWORK = 'SyncBridge finds your phone on this network and moves files, copied text and alerts between them.'
BANNERS = f'Alerts from {PHONE} show like this Mac’s own. macOS will ask once.'
SHARE = 'Send from the Share menu in the Finder and other apps.'
LOGIN = 'SyncBridge starts with this Mac, without a window, so files can arrive.'


def permission(name, sentence, state=None, end=''):
    """One line of Permissions: the name, one sentence, how it stands, one button."""
    stands = state_line(state, 'margin-top:6px') if state else ''
    return row(name, sentence, end, more=stands)


def permission_lines(first=False):
    """As they stand right after the first pairing, or some time later."""
    if first:
        return (permission('Local network', NETWORK, ALLOWED) + permission('Notifications and banners', BANNERS, None, button('Show me one'))
                + permission('Accessibility, for the remote', TRUST, NOT_YET, button('Continue')) + permission('“SyncBridge” in the Share menu', SHARE, UNKNOWN, button('Open settings'))
                + permission('Open when the Mac starts', LOGIN, None, toggle(False)))
    return (permission('Local network', NETWORK, ALLOWED) + permission('Notifications and banners', BANNERS, ALLOWED)
            + permission('Accessibility, for the remote', TRUST, NOT_YET, button('Open settings')) + permission('“SyncBridge” in the Share menu', SHARE, UNKNOWN, button('Open settings'))
            + permission('Open when the Mac starts', LOGIN, None, toggle(True)))


def permissions_page():
    return header('Permissions', back=True) + f'<div class="list">{permission_lines()}</div>'


def first_permissions():
    """Once, over Files, after the first pairing."""
    foot = f'<div style="margin-top:16px;display:flex;align-items:center;gap:16px">{t("You’ll find this in Settings", color="muted", extra="flex:1")}{button("Done", "main")}</div>'
    card = f'<div style="width:520px;padding:24px 24px 20px;border-radius:16px;background:{V("raised")};box-shadow:0 20px 40px #0000002e">{t("Permissions", 17)}<div style="margin-top:4px">{permission_lines(True)}</div>{foot}</div>'
    return f'<div style="position:absolute;inset:0;z-index:5;display:flex;align-items:center;justify-content:center;background:{V("shade")}">{card}</div>'


def states_sheet():
    """Every line of Permissions in every state it can be in."""
    cell = lambda state=None, does='', note='': f'<td>{state_line(state) if state else ""}{"<div style=margin-top:8px>" + does + "</div>" if does else ""}{t(note, 12, color="muted", extra="margin-top:6px") if note else ""}</td>'
    none = '<td></td>'
    lines = (
        ('Local network', cell(ALLOWED, note='Once a phone was heard'), cell(NOT_YET, button('Open settings'), 'When the network says no'), cell(UNKNOWN, button('Open settings'), 'Until then: macOS has no answer for an app')),
        ('Notifications and banners', cell(ALLOWED), cell(NOT_YET, button('Open settings'), 'Refused') + cell(('close', 'Banners are off'), button('Open settings'), 'Allowed, but they don’t show'),
         cell(None, button('Show me one'), 'Not asked yet. macOS asks when it’s pressed')),
        ('Accessibility, for the remote', cell(ALLOWED), cell(NOT_YET, button('Continue'), 'The first time: macOS’s own question') + cell(NOT_YET, button('Open settings'), 'After that: its page'), none),
        ('“SyncBridge” in the Share menu', cell(ALLOWED, note='Once something came through it'), none + none, cell(UNKNOWN, button('Open settings'), 'Until then')),
        ('Open when the Mac starts', cell(None, toggle(True), 'The switch is the state'), cell(NOT_YET, button('Open settings'), 'Switched off in System Settings') + cell(None, toggle(False), 'Off here'), none),
    )
    body = ''
    for name, allowed, refused, unknown in lines:
        refused = refused if refused.count('<td>') == 2 else refused.replace('<td>', '<td colspan="2">', 1)
        body += f'<tr><th>{name}</th>{allowed}{refused}{unknown}</tr>'
    return f'<table class="sheet new" style="{variables(LIGHT)};background:{V("pane")};color:{V("text")}"><tr><th></th><th>Allowed</th><th colspan="2">Not allowed yet</th><th>Can’t be known, or not asked</th></tr>{body}</table>'


# ---- 3. Alerts ----

def letter(app, new=True):
    shape = 'border-radius:15px' if new else 'border-radius:6px'
    return f'<span style="width:30px;height:30px;flex:none;{shape};background:{V("control")};color:{V("muted")};display:flex;align-items:center;justify-content:center">{app[0]}</span>'


def alert(app, head, words, when, new=True):
    if new:
        clamp = 'display:-webkit-box;-webkit-line-clamp:2;-webkit-box-orient:vertical;overflow:hidden'
        return f'<div style="min-height:52px;padding:8px;border-radius:8px;display:flex;align-items:center;gap:12px">{letter(app)}<div style="flex:1;min-width:0">{t(head, extra=SHORT)}{t(words, color="muted", extra=clamp)}</div>{t(when, 12, color="muted", extra="flex:none")}</div>'
    return f'<div style="height:52px;border-radius:7px;display:flex;align-items:center;gap:10px;padding:0 9px">{letter(app, False)}<div style="flex:1;min-width:0">{t(head, 13, 18, extra=SHORT)}{t(words, 12, 18, "muted", SHORT)}</div>{t(when, 12, color="muted")}</div>'


ARRIVED = (('Messages', 'Messages: Zoë', 'See you at six? I’ll bring the charger you left here, and the book you asked about last week', 'just now'), ('Messages', 'Messages: Jonas', 'Table’s booked for eight', '30 min ago'),
           ('Calendar', 'Calendar', 'Pick up the car at 17:30', '45 min ago'), ('Weather', 'Weather', 'Rain expected after 21:00', '2 hr ago'))
FORGOTTEN = 'What arrived on your phone since SyncBridge opened. Forgotten when you quit.'


def alerts_today(listed=False, shows=True):
    """screens/notifications/mod.rs."""
    top = header('Alerts', switch('Show alerts on this computer', shows, False) + (icon_button('trash') if listed else ''), new=False)
    banners = f'<div style="flex:none;border-top:1px solid {V("line")};padding:10px 16px 10px 20px;display:flex;gap:12px;align-items:center">{t("No banners? macOS may hold them back until they’re allowed.", 12, 18, "muted", "flex:1")}{button("Open notification settings")}</div>' if shows else ''
    if listed:
        return top + f'<div style="flex:1;padding:6px;overflow:hidden">{"".join(alert(*one, new=False) for one in ARRIVED)}</div>{t(FORGOTTEN, 12, color="muted", extra="flex:none;padding:6px 20px 12px")}{banners}'
    how = f'On {PHONE}, open SyncBridge and go to Alerts. Switch on “Show this phone’s alerts on your Mac”, and say yes when Android asks.' if shows else 'Alerts are switched off on this computer. The switch is at the top.'
    return top + f'<div style="flex:1;display:flex;flex-direction:column;align-items:center;justify-content:center;gap:10px;text-align:center">{ic("notifications", 34, V("accent"))}{t("Nothing from your phone yet, Maya", 17, 25)}{t(how, 13, 19, "muted", "max-width:380px")}</div>{banners}'


def across():
    """The phone and the laptop with a notification between them, as on the empty Clipboard screen."""
    note = f'<div style="position:absolute;left:198px;top:83px;width:64px;height:64px;border-radius:15px;border:1px solid {V("accent")};background:{V("pane")};box-shadow:0 4px 10px #0002;display:flex;align-items:center;justify-content:center">{ic("notifications", 34, V("accent"))}</div>'
    return f'<div style="position:relative;width:460px;height:230px;flex:none"><div style="position:absolute;left:15px;top:58px">{drawn_laptop(210)}</div><div style="position:absolute;left:337px;top:26px">{drawn_phone(86, V("frame_text"), V("frame"))}</div>{note}</div>'


def about_alerts(glyph, words, does):
    """One line above the list about what macOS allows: an icon, what's the case, and the button to the page."""
    return f'<div style="flex:none;min-height:52px;padding:10px 24px;display:flex;align-items:center;gap:12px;border-bottom:1px solid {V("line")}">{ic(glyph, 20, V("muted"))}{t(words, extra="flex:1")}{button(does)}</div>'


NOT_ALLOWED = lambda: about_alerts('close', 'Not allowed: alerts only show in this list', 'Open settings')
NO_BANNERS = lambda: about_alerts('close', 'Banners are off: alerts land in Notification Centre without showing', 'Open settings')
NOT_ASKED = lambda: about_alerts('notifications', BANNERS, 'Show me one')


def alerts_page(state='list', above='', away=False):
    top = header('Alerts', switch('Show alerts on this computer', state != 'off here') + (icon_button('trash') if state == 'list' else ''))
    middle = lambda *inside: f'<div style="flex:1;display:flex;flex-direction:column;align-items:center;justify-content:center;text-align:center;padding:0 24px">{"".join(inside)}</div>'
    if state == 'phone off':
        return top + middle(across(), t(f'{PHONE} isn’t showing its alerts here yet', 17, extra='margin-top:16px'), f'<div style="margin-top:16px">{button("Ask " + PHONE, "main")}</div>')
    if state == 'asked':
        return top + middle(across(), t(f'{PHONE} isn’t showing its alerts here yet', 17, extra='margin-top:16px'), t(f'Asked. Look at {PHONE}', color='muted', extra='margin-top:16px;min-height:28px;display:flex;align-items:center'))
    if state == 'nothing':
        return top + above + middle(ic('notifications', 34, V('accent')), t('Nothing has come yet', 17, extra='margin-top:12px'), t(f'What arrives on {PHONE} will show here and as a notification', color='muted', extra='margin-top:4px;max-width:440px'))
    if state == 'off here':
        return top + middle(f'<div style="display:flex;align-items:center;gap:12px">{t("Alerts are switched off on this computer")}{toggle(False)}</div>')
    gone = f'<div style="flex:none;padding:12px 24px;border-bottom:1px solid {V("line")}">{t(PHONE + " is away. Nothing new arrives")}</div>' if away else ''
    return top + above + gone + f'<div style="flex:1;min-height:0;padding:8px 16px;overflow:hidden">{"".join(alert(*one) for one in ARRIVED)}</div>{t(FORGOTTEN, color="muted", extra="flex:none;padding:8px 24px 16px")}'


# ---- 5. The bubble, the menu, and what's outside the window ----

MARK = lambda color, size=18: f'<svg width="{size}" height="{size}" viewBox="0 0 100 100" fill="none" stroke-width="13" style="display:block"><path d="M78 26H44L30 40L50 60M22 74H56L70 60L50 40" stroke="{color}"/></svg>'


def desk(theme, inside, height=170, width=360):
    """A piece of the desktop under the menu bar, with SyncBridge's icon in it."""
    return f'''<div class="w {"old" if theme in (LIGHT_TODAY, DARK_TODAY) else "new"}" style="display:block;width:{width}px;height:{height}px;{variables(theme)};background:{V("wall")};color:{V("text")}"><div style="height:26px;background:{V("bar")};display:flex;align-items:center;justify-content:flex-end;gap:14px;padding:0 14px;color:{V("bar_ink")};font-size:12px"><span style="margin-right:{width - 291}px">{MARK(V("bar_ink"), 16)}</span><span>Sat 26 Dec&ensp;16:20</span></div>{inside}</div>'''


def file_row(drawing, name, detail, end=''):
    return f'<div style="display:flex;align-items:center;gap:10px">{art(drawing, 30, V("accent"))}<div style="flex:1;min-width:0">{t(name, 14, 18, extra=SHORT)}{t(detail, 12, 18, "muted", SHORT)}</div>{end}</div>'


def bubble(theme, inside, new=True, height=170):
    """small/bubble.rs: 320 wide, its tail under the icon. Today it's the pane's colour with a line around it."""
    back = V('raised')
    card = f'<div style="position:absolute;left:20px;top:36px;width:320px;border-radius:{16 if new else 18}px;border:1px solid {V("line")};background:{back};padding:14px">{inside}</div><svg style="position:absolute;left:171px;top:29px;color:{back}" width="18" height="8.5" viewBox="0 0 18 8"><path d="M0 8L7.2 1.1Q9-.6 10.8 1.1L18 8Z" fill="currentColor"/></svg>'
    return desk(theme, card, height)


FILE_ASKS = file_row('image', 'Harbour at sunset.jpg', f'3.8 MB from {PHONE}') + f'<div style="margin-top:12px;display:flex;gap:8px">{button("No thanks", wide=True)}{button("Take it", "main", wide=True)}</div>'
REMOTE_BUBBLE = f'<div style="display:flex;align-items:center;gap:10px">{art("device-mobile", 30, V("accent"))}{t(ASKS, extra="flex:1")}</div><div style="margin-top:12px;display:flex;gap:8px">{button("No thanks", wide=True)}{button("Allow", "main", wide=True)}</div>'


def menu(*lines):
    """The menu under the icon, which macOS draws. A line that starts with a space can't be clicked."""
    drawn = ''
    for words in lines:
        if words == '-':
            drawn += '<i style="display:block;height:1px;margin:5px 10px;background:#0000001f"></i>'
        else:
            drawn += f'<div style="height:22px;padding:0 10px;display:flex;align-items:center;white-space:nowrap;color:{"#00000059" if words.startswith(" ") else "#000000d9"}">{words.strip()}</div>'
    panel = f'<div style="position:absolute;left:52px;top:30px;min-width:200px;padding:5px;border-radius:7px;background:#F6F4FBF2;box-shadow:0 0 0 1px #00000024,0 10px 24px #00000033;font-size:13px">{drawn}</div>'
    return desk(LIGHT, panel, 190)


def notice():
    """What "Show me one" posts: the app speaking for itself, the way macOS shows a notification."""
    app = f'<span style="width:36px;height:36px;flex:none;border-radius:9px;background:{VIOLET};display:flex;align-items:center;justify-content:center">{MARK("#fff", 22)}</span>'
    banner = f'<div style="position:absolute;right:12px;top:36px;width:376px;padding:12px;border-radius:16px;background:#F6F4FBE6;box-shadow:0 0 0 1px #0000001a,0 10px 24px #00000026;display:flex;align-items:center;gap:10px">{app}<div style="flex:1;min-width:0"><div style="display:flex">{t("SyncBridge", extra="flex:1;font-weight:600")}{t("now", 12, color="muted")}</div>{t(f"This is how alerts from {PHONE} look")}</div></div>'
    return desk(LIGHT, banner, 116, 400)


# ---- 6 and 8. Files, Clipboard and Connect, as they are ----

LEAN = 34
SHEET = '<svg viewBox="-3 -3 84 102" style="position:absolute;inset:0;width:100%;height:100%"><path d="M13 0H54L78 24V83A13 13 0 0 1 65 96H13A13 13 0 0 1 0 83V13A13 13 0 0 1 13 0Z" fill="{}"/></svg>'


def papers(spread, scale=1., faint=False):
    """`papers` in screens/files/send.rs: three held like cards, on the violet half in the light's own colours."""
    def paper(drawing, side, back):
        turn, x, y = side * spread * 14.9, side * spread * 50 * scale, abs(side) * spread * 11 * scale
        place = lambda dy, inside: f'<div style="position:absolute;left:73px;top:{(176 * scale - 102) / 2 + dy:.0f}px;width:84px;height:102px;transform:translate({x:.1f}px,{y:.1f}px) rotate({turn:.1f}deg) scale({scale})">{inside}</div>'
        return place(5, SHEET.format('#1D183338')) + place(0, SHEET.format(back) + f'<div style="position:absolute;inset:0;display:flex;align-items:center;justify-content:center">{art(drawing, 38, VIOLET)}</div>')
    return f'<div style="position:relative;flex:none;width:230px;height:{176 * scale:.0f}px;{"opacity:.5" if faint else ""}">{paper("music-notes", -1, "#DDD6F3")}{paper("film-strip", 1, "#DDD6F3")}{paper("image", 0, "#fff")}</div>'


def trail(up, color):
    heads = '<path d="M3 9l7-6 7 6"/><path d="M3 20l7-6 7 6" opacity=".55"/><path d="M3 31l7-6 7 6" opacity=".25"/>' if up else '<path d="M3 25l7 6 7-6"/><path d="M3 14l7 6 7-6" opacity=".55"/><path d="M3 3l7 6 7-6" opacity=".25"/>'
    return f'<svg width="20" height="34" viewBox="0 0 20 34" fill="none" stroke="{color}" stroke-width="2.4" stroke-linecap="round" stroke-linejoin="round" style="display:block;flex:none;color:{color}">{heads}</svg>'


def slot(peek, drawing='file-text', lit=True, trails=False, scale=1.):
    """`slot` in screens/files/receive.rs: a paper `peek` of the way out."""
    width, height = 92 * scale, 112 * scale
    paper = f'<div style="position:absolute;left:{(152 - width) / 2:.0f}px;top:{height * (peek - 1):.0f}px;width:{width:.0f}px;height:{height:.0f}px;border-radius:0 0 {13 * scale:.0f}px {13 * scale:.0f}px;border:1px solid {mix("accent", 35)};background:{V("paper")};display:flex;align-items:center;justify-content:center">{art(drawing, 40 * scale, V("accent"))}</div>'
    light = f'<i style="width:5px;height:5px;border-radius:3px;background:{V("slotlight")}"></i>' if lit else ''
    arrows = f'<div style="position:absolute;left:0;right:0;top:{26 * scale + 18:.0f}px;display:flex;justify-content:center">{trail(False, V("accent"))}</div>' if trails else ''
    return f'<div style="position:relative;flex:none;width:152px;height:{176 * scale:.0f}px"><div style="position:absolute;left:0;top:{26 * scale + 5:.0f}px;width:100%;height:{height + 12:.0f}px;overflow:hidden">{paper}</div><div style="position:absolute;left:10px;top:{26 * scale:.0f}px;width:132px;height:11px;border-radius:6px;background:{V("ink")};display:flex;align-items:center;justify-content:flex-end;padding-right:5px">{light}</div>{arrows}</div>'


def side_title(words, arrow, color):
    return f'<div style="height:52px;flex:none;padding:6px 20px 0;display:flex;align-items:center"><span style="height:30px;padding:0 13px 0 9px;border-radius:15px;display:flex;align-items:center;gap:7px;background:color-mix(in srgb,{color} 10%,transparent);color:{color};white-space:nowrap">{ic(arrow, 16, color)}{words}</span></div>'


def item(drawing, name, detail, white, share=None, end='check'):
    ink = '#fff' if white else V('text')
    full = f'<i style="position:absolute;left:0;top:0;bottom:0;width:{share}%;border-radius:12px;background:{"#FFFFFF1C" if white else V("row_done")}"></i>' if share else ''
    return f'<div style="position:relative;flex:none;height:54px;border-radius:12px;overflow:hidden;background:{"#FFFFFF0F" if white else V("row_hover")};color:{ink}">{full}<div style="position:absolute;inset:0;padding:0 12px;display:flex;align-items:center;gap:10px">{art(drawing, 26, ink)}<div style="flex:1;min-width:0">{t(name, 13, 18, None, SHORT)}{t(detail, 12, 18, None, "opacity:.78;" + SHORT)}</div>{ic(end, 16 if end == "check" else 14, ink)}</div></div>'


CHOOSE = f'<span style="margin-top:10px;height:36px;padding:0 16px 0 12px;border-radius:18px;background:#fff;color:{VIOLET};display:flex;align-items:center;gap:7px;flex:none">{ic("plus", 16, VIOLET)}Choose files</span>'
FINDER = 'Or right-click a file in the Finder, then Send to phone'


def files_page(size=BIG, state='empty', finder=False, as_spec=False):
    """screens/files: `state` is empty, away or busy. `finder` adds the one new line, and `as_spec` uses the
    words of DESIGN.md 4.10 for "away" where they differ from the code's."""
    width, height = size[0] - 252, size[1] - 16
    edge = width * (.58 if state == 'busy' else .5)
    left, right = edge - LEAN - 10, width - edge - LEAN - 10
    half = f'<svg style="position:absolute;inset:0" width="{width}" height="{height}"><path d="M0 0H{edge + LEAN}L{edge - LEAN} {height}H0Z" fill="{V("fill")}"/><path d="M{edge + LEAN + 5} 0H{edge + LEAN + 11}L{edge - LEAN + 11} {height}H{edge - LEAN + 5}Z" fill="{V("stripe")}"/></svg>'
    busy, away = state == 'busy', state == 'away'
    scale, top = (.62, 0) if busy else (1., max((height - 330) / 2 - 30, 0))
    title, hint = ('On its way', 'Drop more any time') if busy else ('Drop files here', 'or')
    if away:
        title, hint = (f'{PHONE} is away', 'Nothing is kept for later') if as_spec else ('Can’t send right now', f'{PHONE} is away')
    more = t(FINDER, 13, 19, None, 'margin-top:10px;padding:0 14px;opacity:.85;text-align:center') if finder else ''
    drop = f'''<div style="margin:{top:.0f}px 14px 0;padding:{10 if busy else 18}px 0;border:2px dashed {"#FFFFFF33" if away else "#FFFFFF73"};border-radius:22px;background:#FFFFFF0F;display:flex;flex-direction:column;align-items:center">{"" if busy or away else trail(True, "#fff")}{papers(.3 if away else .6, scale, away)}
{t(title, 20, 28, None, "max-width:100%;padding:0 8px;text-align:center")}{t(hint, 13, 19, None, "opacity:.85;max-width:100%;padding:0 18px;" + SHORT)}{"" if away else CHOOSE}{more}</div>'''
    sent = f'<div style="margin-top:18px;padding:0 16px;display:flex;flex-direction:column;gap:8px">{item("image", "Harbour at sunset.jpg", "2.4 MB of 3.8 MB", True, 63, "close")}{item("folder", "Trip", "3 files, 2.5 MB, 4 min ago", True)}</div>' if busy else ''
    words = lambda title, hint: t(title, 20, 28, extra='max-width:100%;padding:0 18px;' + SHORT) + t(hint, 13, 19, 'muted', 'max-width:100%;padding:0 18px;' + SHORT)
    if away:
        below = words(f'{PHONE} is away', 'Nothing is kept for later' if as_spec else 'It connects by itself when it’s back') + link('Open the folder', extra='margin-top:8px')
    else:
        below = words('Ready to receive', 'Files from your phone land here') + link('Open the folder', extra='margin-top:8px')
    received = f'<div style="margin-top:18px;padding:0 16px;display:flex;flex-direction:column;gap:8px">{item("file-text", "Boarding pass.pdf", "212 KB, 2 min ago", False)}</div>' if busy else ''
    drawn = slot(.2, 'file-text', not away, state == 'empty', scale)
    return f'''{half}<div style="position:absolute;left:0;top:0;width:{left:.0f}px;height:100%;color:#fff;display:flex;flex-direction:column">{side_title("Send to your phone", "up", "#fff")}{drop}{sent}</div>
<div style="position:absolute;right:0;top:0;width:{right:.0f}px;height:100%;display:flex;flex-direction:column">{side_title("From your phone", "down", V("text"))}<div style="padding-top:{top:.0f}px;display:flex;flex-direction:column;align-items:center;text-align:center">{drawn}{below}</div>{received}</div>'''


def card(from_phone, words, when, end='copy', open_it=False):
    """screens/clipboard: the darker card is the computer's, the lighter one the phone's."""
    opens = f'<span style="display:inline-flex;align-items:center;flex:none;height:32px;border-radius:16px;padding:0 13px;font-size:12px;background:{V("round")};color:{V("accent")}">Open</span>' if open_it else ''
    does = f'<span style="width:32px;height:32px;flex:none;border-radius:16px;background:{V("round")};display:flex;align-items:center;justify-content:center">{ic(end, 16, V("accent"))}</span>'
    return f'<div style="flex:none;border-radius:10px;padding:11px 12px 11px 14px;display:flex;align-items:center;gap:12px;background:{V("from_phone" if from_phone else "from_here")}"><div style="flex:1;min-width:0">{t(words, 14, 20, extra="overflow-wrap:anywhere")}{t(("From your phone" if from_phone else "From this computer") + ", " + when, 12, 17, "muted", "margin-top:2px")}</div>{opens}{does}</div>'


def clipboard_page():
    """With sync off, so the grey card shows too."""
    grey = f'<div style="flex:none;border-radius:10px;padding:11px 14px;background:{V("grey")}">{t("Sync is off", 14, 20, "grey_text")}{t(f"What you copy stays here. What {PHONE} sends is only listed.", 12, 17, "grey_text", "margin-top:2px")}</div>'
    cards = (card(True, 'Rua da Bica 14, 2nd floor, 1200-054 Lisboa', 'just now'), card(False, 'Flight lands 15:55, terminal 1', '12 min ago', 'send'),
             card(True, 'https://museu.example/visit/tickets', '40 min ago', open_it=True), card(False, 'Table for eight, Friday at 20:30', '2 hr ago', 'send'))
    return header('Clipboard', switch('Sync the clipboard', False, False) + icon_button('trash'), new=False) + f'<div style="flex:1;min-height:0;overflow:hidden;padding:14px 20px;display:flex;flex-direction:column;gap:8px">{grey}{"".join(cards)}</div>' + t('Copied text is forgotten after 3 hours', 12, color='muted', extra='flex:none;padding:6px 20px 14px')


def qr(size=192, faint=False):
    """Made up, but drawn the way ui/qr.rs draws the real one: dark on white, violet corners, the mark in the middle."""
    random.seed(12)
    width, corner, hole = 33, 7, range(12, 21)
    dark_at = {(x, y) for x in range(width) for y in range(width) if random.random() < .47}
    far = width - corner
    is_dot = lambda x, y: (x, y) in dark_at and not ((x < corner or x >= far) and y < corner or x < corner and y >= far) and not (x in hole and y in hole)
    dots = corners = ''
    for y in range(width):
        for x in range(width):
            if is_dot(x, y):
                dots += f'<circle cx="{x + .5}" cy="{y + .5}" r=".46"/>'
                if is_dot(x + 1, y):
                    dots += f'<rect x="{x + .5}" y="{y + .04}" width="1" height=".92"/>'
    for x, y in ((0, 0), (far, 0), (0, far)):
        corners += f'<rect x="{x + .5}" y="{y + .5}" width="6" height="6" rx="2" fill="none" stroke="{VIOLET}"/>'
        dots += f'<rect x="{x + 2}" y="{y + 2}" width="3" height="3" rx="1"/>'
    logo = f'<g transform="translate(12.75 12.75) scale(.075)"><rect width="100" height="100" rx="24"/><path d="M78 26H44L30 40L50 60" fill="none" stroke="#F4F6F8" stroke-width="11"/><path d="M22 74H56L70 60L50 40" fill="none" stroke="#9B7BFF" stroke-width="11"/></g>'
    return f'<svg width="{size}" height="{size}" viewBox="0 0 {width} {width}" fill="#0B0D10" style="display:block;{"opacity:.25" if faint else ""}">{dots}{corners}{logo}</svg>'


def connect(title, caption, below='', theme=LIGHT, looking=True, code='shown', new=True, size=BIG):
    """screens/connect and `connecting` in app.rs: the signal, the code on its white card, the words and one row under them."""
    rings = ''
    for index in range(3):
        along = (index + (.5 if looking else 0)) / 3
        across_ = 218 + (486 - 218) * along
        rings += f'<i style="position:absolute;left:{380 - across_ / 2:.0f}px;top:{258 - across_ / 2:.0f}px;width:{across_:.0f}px;height:{across_:.0f}px;border-radius:50%;border:2.6px solid {V("accent")};background:{mix("accent", 5)};opacity:{.8 * (1 - along):.2f}"></i>'
    inside = '' if code == 'none' else qr(faint=code == 'faint')
    copy = link('Copy link', 'frame_text', 'position:absolute;right:9px;bottom:11px') if code != 'none' else ''
    # In the middle of a big window, at the top of a small one.
    place = f'position:absolute;left:{(size[0] - 760) / 2:.0f}px;top:{max((size[1] - 640) / 2, 0):.0f}px;width:760px;height:640px'
    return f'''<div class="w {"new" if new else "old"}" style="display:block;width:{size[0]}px;height:{size[1]}px;{variables(theme)};background:{V("frame")};color:{V("text")}">{LIGHTS}<div style="{place}">{rings}
<div style="position:absolute;left:268px;top:146px;width:224px;height:224px;border-radius:26px;background:#fff;box-shadow:0 8px 28px {mix("shade", 50)};display:flex;align-items:center;justify-content:center">{inside}</div>
<div style="position:absolute;left:0;right:0;top:515px;display:flex;flex-direction:column;align-items:center">{t(title, 20, 28)}{t(caption, 13, 21, "frame_text")}<div style="height:44px;margin-top:20px;display:flex;align-items:center;gap:10px">{below}</div></div></div>{copy}</div>'''


ANSWERS = button('No') + button('Yes, they match', 'main')

# ---- The page ----

CSS = phone11.CSS11 + '''
.w{position:relative;display:flex;overflow:hidden;font:13px/1.45 system-ui,sans-serif;border-radius:12px;text-align:left}.w *,.sheet *{box-sizing:border-box}.w i,.sheet i{font-style:normal}
.pane{position:relative;flex:1;min-width:0;margin:8px 8px 8px 0;background:var(--pane);overflow:hidden;display:flex;flex-direction:column}.old .pane{border-radius:11px}.new .pane{border-radius:12px}
.list{position:relative;flex:1;min-height:0;width:100%;padding:0 max(24px,(100% - 640px)/2);display:flex;flex-direction:column;overflow:hidden}
.lights{position:absolute;left:14px;top:13px;display:flex;gap:8px;z-index:3}.lights i{width:12px;height:12px;border-radius:6px}
.b{display:inline-flex;align-items:center;justify-content:center;gap:8px;flex:none;min-height:28px;padding:0 12px;white-space:nowrap}.old .b{border-radius:7px;font-size:12px}.new .b{border-radius:8px;font-size:13px}
.b.wide{flex:1 1 0;min-height:32px;font-size:13px}
.ib{width:28px;height:28px;display:inline-flex;align-items:center;justify-content:center;flex:none}.old .ib{border-radius:7px}.new .ib{border-radius:8px}
.s{width:30px;height:18px;padding:2px;border-radius:9px;display:inline-flex;flex:none}.s i{display:block;width:14px;height:14px;border-radius:7px}
.n{min-height:40px;padding-left:20px;display:flex;align-items:center;gap:12px}.old .n{border-radius:9px}.new .n{border-radius:8px}
.ring{outline:2px solid var(--accent);outline-offset:2px}
figure{width:min-content}.fit{width:max-content;border-radius:12px;box-shadow:0 0 0 1px #1D183326,0 10px 28px #1a103a22}
figcaption .ref{display:block;margin-top:4px;font-size:12px;color:#6A6388}
.four{display:grid;grid-template-columns:repeat(4,max-content);gap:28px 16px;margin-top:20px}.four .fit{zoom:var(--q,.36)}
.wall h3{width:100%;font-size:15px;font-weight:600;margin:10px 0 -14px}
.sheet{border-collapse:separate;border-spacing:0;font:13px/16px system-ui;border-radius:12px;overflow:hidden}.sheet th{font-weight:400;text-align:left;padding:12px 16px;color:var(--muted);vertical-align:top;border-top:1px solid var(--line)}.sheet tr:first-child th{border-top:0;font-size:12px}
.sheet td{padding:12px 16px;vertical-align:top;border-top:1px solid var(--line);border-left:1px solid var(--line);min-width:150px;max-width:210px}
.sets{border-collapse:collapse;font-size:14px;margin-top:24px}.sets td,.sets th{text-align:left;padding:8px 20px 8px 0;border-bottom:1px solid #1D183322;font-weight:400;vertical-align:middle}.sets th{font-weight:600}
.chip{display:inline-block;min-width:44px;padding:5px 9px;margin-right:4px;border-radius:6px;font:13px/16px system-ui;text-align:center}.chip.fails{font-weight:700;text-decoration:underline}
.block{display:inline-block;width:30px;height:26px;vertical-align:middle}.block:first-child{border-radius:6px 0 0 6px}.block:last-of-type{border-radius:0 6px 6px 0;margin-right:8px}
code{font:13px ui-monospace,monospace}'''
FIT = '<script>for(const row of document.querySelectorAll(".four")){const fit=()=>row.style.setProperty("--q",Math.max(.3,Math.min(.5,(row.clientWidth-48)/4/900)));fit();addEventListener("resize",fit)}</script>'

T, P = 'Today', 'Proposed'


def shot(body, caption, ref, label=P, zoom=.7):
    label = f'<b>{label}.</b> ' if label else ''
    return f'<figure><div class="fit" style="zoom:{zoom}">{body}</div><figcaption>{label}{caption}<span class="ref">DESIGN.md {ref}</span></figcaption></figure>'


def small(body, caption, ref, label=P):
    """Something that's small already, at its real size."""
    return shot(body, caption, ref, label, 1)


def section(title, words, *shots, kind='wall'):
    return f'<section><h2>{title}</h2><p>{words}</p><div class="{kind}">{"".join(shots)}</div></section>'


def four(caption, draw, ref='5.2, question 1'):
    """The same screen in today's dark and in the three sets, so only the colours differ."""
    names = ('Today’s dark', 'Set C, darkest', 'Set B, recommended', 'Set A, lightest')
    return ''.join(f'<figure><div class="fit">{draw(look)}</div><figcaption><b>{name}.</b> {caption if look is DARK_TODAY else ""}<span class="ref">DESIGN.md {ref}</span></figcaption></figure>' for name, look in zip(names, LOOKS))


# The table of the three sets in DESIGN.md 5.2, number for number. What's bold there is bold here.
SPEC = (
    ('Surface against today’s surface', None, ((1.00,), (1.10,), (1.22,), (1.38,))),
    ('Steps: surface to ground, ground to raised', None, ((1.18, 1.12), (1.16, 1.20), (1.19, 1.21), (1.21, 1.22))),
    ('Text <code>#F4F6F8</code> on surface, ground, raised', ('#F4F6F8', 'sgr'), ((15.8, 13.3, 11.9), (14.4, 12.4, 10.3), (12.9, 10.9, 8.9), (11.4, 9.4, 7.7))),
    ('Soft text <code>#CFC9E3</code> on surface, ground, raised, the computer’s card', ('#CFC9E3', 'sgrc'), ((10.7, 9.0, 8.1, 6.0), (9.7, 8.4, 7.0, 5.8), (8.7, 7.3, 6.1, 5.2), (7.7, 6.4, 5.2, 4.4))),
    ('Accent <code>#B9A4FF</code>, today’s, on surface, raised, card', ('#B9A4FF', 'src'), ((8.0, 6.0, 4.5), (7.3, 5.2, 4.4), (6.5, 4.5, 3.9), (5.8, 3.9, 3.3))),
    ('Accent <code>#CBBBFF</code>, proposed, on surface, raised, card', ('#CBBBFF', 'src'), ((9.8, 7.4, 5.6), (9.0, 6.4, 5.4), (8.1, 5.6, 4.8), (7.1, 4.8, 4.1))),
    ('Danger <code>#FFB4AB</code> on surface, raised', ('#FFB4AB', 'sr'), ((10.1, 7.6), (9.2, 6.6), (8.3, 5.7), (7.3, 4.9))),
    ('Off track <code>#9D95C0</code> on surface, ground. Needs 3', ('#9D95C0', 'sg'), ((6.1, 5.2), (5.6, 4.8), (5.0, 4.2), (4.4, 3.6))),
    ('Fill <code>#6242D6</code> between surface and ground', None, ((2.7, 2.3), (2.4, 2.1), (2.2, 1.8), (1.9, 1.6))),
)
DIFFERS = []


def numbers():
    """The spec's numbers, each on the two colours it's about. Worked out again here, and said where it comes out otherwise."""
    rows = ''
    for index, (what, front, per_set) in enumerate(SPEC):
        cells = ''
        for (name, *colors), stated in zip(SETS, per_set):
            behind = dict(zip('sgrc', colors))
            if index == 0:
                found = [contrast(colors[0], SETS[0][1])]
                cell = f'<i class="block" style="background:{SETS[0][1]}"></i><i class="block" style="background:{colors[0]}"></i>{stated[0]:.2f}'
            elif index == 1:
                found = [contrast(colors[0], colors[1]), contrast(colors[1], colors[2])]
                cell = ''.join(f'<i class="block" style="background:{c}"></i>' for c in colors[:3]) + ', '.join(f'{n:.2f}' for n in stated)
            elif index == len(SPEC) - 1:
                found = [contrast(VIOLET, colors[0]), contrast(VIOLET, colors[1])]
                cell = ''.join(f'<i class="block" style="background:{c}"></i>' for c in (colors[0], VIOLET, colors[1])) + ', '.join(f'{n}' for n in stated)
            else:
                found = [contrast(front[0], behind[letter]) for letter in front[1]]
                words = index in (2, 3, 4, 5, 6)
                cell = ''.join(f'<span class="chip {"fails" if words and n < 4.5 else ""}" style="background:{behind[letter]};color:{front[0]}">{n}</span>' for letter, n in zip(front[1], stated))
            for mine, theirs in zip(found, stated):
                if abs(mine - theirs) > (.012 if index < 2 else .12):
                    DIFFERS.append(f'{what}, {name}: the spec says {theirs}, it works out as {mine:.2f}')
            cells += f'<td>{cell}</td>'
        rows += f'<tr><td style="max-width:260px">{what}</td>{cells}</tr>'
    head = ''.join(f'<th>{name}<br><code style="font-weight:400">{colors[0]}</code></th>' for name, *colors in SETS)
    return f'<table class="sets"><tr><th></th>{head}</tr>{rows}</table>'


def picked():
    """The pairs these pictures made that DESIGN.md 6.1 doesn't list, worked out."""
    def flat(theme, name, behind):
        color = theme[name]
        return over(color[:7], behind, int(color[7:], 16) / 255) if len(color) == 9 else color
    rows = []
    for look, theme in (('light, grey control', LIGHT), ('light, lilac control', LILAC), ('dark, set B', DARK_B)):
        on_pane, on_frame = flat(theme, 'control', theme['pane']), flat(theme, 'control', theme['frame'])
        soft = flat(theme, 'muted', theme['pane'])
        for what, front, back, needs in (('“Disconnect” on the control’s fill, in the sidebar', theme['danger'], on_frame, 4.5), ('“Disconnect” on the control’s fill, in Settings', theme['danger'], on_pane, 4.5),
                                         ('A button’s words on the control’s fill', theme['text'], on_pane, 4.5), ('The cross of “Not allowed yet”, and the icon on an icon button', soft, on_pane, 3),
                                         ('The cross of “Not allowed yet” on the pane', soft, theme['pane'], 3), ('The check of “Allowed”, and “In use”', theme['accent'], theme['pane'], 4.5),
                                         ('A sentence on a question or the bubble', soft, theme['raised'], 4.5), ('An app’s letter in its circle', soft, on_pane, 4.5)):
            rows.append((what, look, f'<span class="chip" style="background:{back};color:{front}">{contrast(front, back):.1f}</span>', needs))
    return phone11.table(('What', 'Look', 'Contrast', 'Needs'), rows)


def page():
    w = window
    remote = lambda inside, **more: w('Remote', inside, **more)
    alerts = lambda inside, **more: w('Alerts', inside, **more)
    files = lambda state='empty', size=BIG, theme=LIGHT, **more: w('Files', files_page(size, state, more.pop('finder', False), more.pop('as_spec', False)), theme, size, **more)
    old = dict(theme=LIGHT_TODAY, new=False)
    not_yet = ('close', 'Not allowed on this Mac yet')
    told = f'{PHONE} is told if it’s here now. If it’s away, disconnect there too. '
    stay_first = question(f'Disconnect {PHONE}?', told + 'Files you’ve received stay where they are.', button('Disconnect', 'danger', 'close') + button('Stay connected', 'main', ring=True))
    stay_quiet = question(f'Disconnect {PHONE}?', told + 'Files you’ve received stay where they are.', button('Disconnect', 'danger', 'close') + button('Stay connected', ring=True))
    asked_today = question(f'Disconnect {PHONE}?', told + 'To connect it again, or another one, you’ll scan a new code.', button('Stay connected') + button('Disconnect', 'main', ring=True), False)
    looking = 'Open SyncBridge on your phone, on the same Wi-Fi'
    parts = [
        section('1. Remote', 'A new screen, and a fourth row in the sidebar. The phone asks, this computer answers, and on a Mac the app leads on to macOS’s own question. Nobody is sent to look for a switch. The row only comes back to the sidebar on the day the remote works.',
                shot(w('Settings', settings_today(True), **old), 'There’s no Remote screen. The switch is being built into Settings right now, and isn’t committed yet. When macOS hasn’t allowed it, a line names the place and a button opens it.', '4.13, 4.14', T),
                shot(remote(remote_page()), 'Never asked. The switch is off, with what it means in one sentence. The drawing is this computer’s screen, and the pointer in it stands still.', '4.13'),
                shot(remote(remote_page(), on_top=REMOTE_ASKS), 'The phone asks while the window is in front. Neither answer has the keyboard by itself. The spec doesn’t say where in the window the question comes: here it’s over whichever screen is open, the way “Disconnect” asks.', '4.13, D10'),
                shot(remote(remote_page(False, not_yet, TRUST, 'Continue')), 'Allowed here, but not yet by macOS. The switch stays off and says why. “Continue” brings macOS’s own question, which leads to its page.', '4.13, 2.2'),
                shot(remote(remote_page(False, not_yet, TRUST, 'Open settings')), 'The same once macOS has asked. It asks only once, so from then on the button opens Privacy &amp; Security, Accessibility itself.', '2.2'),
                shot(remote(remote_page(True, ALLOWED)), 'Allowed.', '4.13'),
                shot(remote(remote_page(True, ALLOWED, in_use=True)), 'In use. The drawing lights up and its pointer goes where the phone moves it. The spec doesn’t say where “In use” stands: here it ends the line that says “Allowed”.', '4.13'),
                shot(remote(remote_page(True, ALLOWED, away=True), away=True), 'Away. The switch keeps what it was set to, and can’t be flipped.', '4.13'),
                shot(remote(remote_page(linux=True), linux=True), 'On Linux. A sentence, and no switch. The spec gives no words for it: these are the app’s own today. The row may not be shown on Linux at all until the remote was tried there.', '4.13, 2.2'),
                shot(remote(remote_page(False, not_yet, TRUST, 'Continue'), size=SMALL), 'At the smallest window, 760 by 640, in the state with the most on it. The sidebar holds its fourth row.', '4.13, 6.7')),
        section('2. Settings and Permissions', 'Settings keeps its four groups and gains two lines that open a page each. Permissions is new: one page with everything this Mac has to allow, each with its sentence, how it stands, and the one button that asks or opens the exact page.',
                shot(w('Settings', settings_today(), **old), 'One line about a permission exists, and only while the remote’s is missing. “Disconnect” is an outlined button at the end of the version’s line.', '4.14', T),
                shot(w('Settings', settings_page()), 'The top. Three more lines than today, so the list scrolls, as it already can.', '4.14'),
                shot(w('Settings', settings_page(True)), 'Scrolled to its end. “Disconnect” is the same button as in the sidebar. The spec lists it last in About without saying what it stands beside: here it has a line to itself.', '4.14'),
                shot(w('Settings', settings_page(), size=SMALL), 'The top, at the smallest window.', '4.14, 6.7'),
                shot(w('Settings', permissions_page()), 'Permissions. A line that’s allowed has no button. One whose state can’t be read says so. “Open when the Mac starts” is a switch. The spec doesn’t say how to get back to Settings: here it’s an arrow before the title.', '4.14, 2.2'),
                shot(w('Settings', permissions_page(), size=SMALL), 'At the smallest window, all five lines fit without scrolling.', '4.14, 6.7'),
                shot(files(on_top=first_permissions()), 'Once, over Files, after the first pairing. Nothing here asks by itself, and “Done” is there from the first moment.', '4.14, 2.3'),
                shot(files(size=SMALL, on_top=first_permissions()), 'The same at the smallest window.', '4.14, 6.7'),
                small(states_sheet(), 'Every line in every state. The check is the only icon the spec names: the cross for “Not allowed yet” is one the app already has, and a line that can’t be known has words only.', '4.14, 2.2')),
        section('3. Alerts', 'The phone’s switch is asked for with a button, not explained with directions. What macOS allows is stated in one line above the list, with the button to its page.',
                shot(alerts(alerts_today(), **old), 'With nothing yet, the screen gives directions for the phone. The line at the bottom guesses.', '4.12', T),
                shot(alerts(alerts_page('phone off')), f'The phone’s switch is off. “Ask {PHONE}” makes the phone show its own question.', '4.12, 4.8'),
                shot(alerts(alerts_page('asked')), 'Asked.', '4.12'),
                shot(alerts(alerts_page('nothing')), 'On, with nothing yet.', '4.12'),
                shot(alerts(alerts_today(True), **old), 'The list: a letter in a square, one line of text.', '4.12', T),
                shot(alerts(alerts_page()), 'The list: the letter in a circle, the text on up to two lines. It’s there at once, because there’s nothing to load. The line at the bottom is today’s: the spec neither lists nor removes it.', '4.12'),
                shot(alerts(alerts_page(above=NOT_ALLOWED())), 'macOS doesn’t allow notifications. The spec’s layout puts the line about banners after the list and its table puts this one above it: all three are drawn above.', '4.12'),
                shot(alerts(alerts_page(above=NO_BANNERS())), 'Banners are off.', '4.12'),
                shot(alerts(alerts_page(above=NO_BANNERS()), size=SMALL), 'The same at the smallest window.', '4.12, 6.7'),
                shot(alerts(alerts_page('nothing', above=NOT_ASKED())), 'Not asked yet. The sentence is the one from the table of permissions.', '4.12, 2.2'),
                small(notice(), 'What “Show me one” posts, so that macOS asks while someone is looking. It’s the app speaking for itself, not a pretend message.', '4.12'),
                shot(alerts(alerts_today(shows=False), **old), 'Switched off here: “The switch is at the top.”', '4.12', T),
                shot(alerts(alerts_page('off here')), 'Switched off here, with the switch in the sentence’s own line. The one in the header stays where it is on every other state.', '4.12'),
                shot(alerts(alerts_page(away=True), away=True), 'Away. The list stays.', '4.12')),
        section('4. Disconnect', 'A button that can’t be missed: 28 high, an icon and the word, in the danger colour on the control’s fill, right under the phone. The spec doesn’t name the icon and the app has none for disconnecting, so the cross stands in here.',
                small(sidebar(LIGHT_TODAY, False), 'A pill 24 high in 12-point grey.', '4.14', T), small(sidebar(), 'The button on the control’s fill, as the spec says, and the fourth row. The spec’s 6.0 doesn’t fit this fill: red on it is 5.6.', '4.14, 6.1'), small(sidebar(white=True), 'On the white that today’s pill has. That’s where 6.0 comes from, and it’s also the chosen row’s fill.', '4.14, 6.1'), small(sidebar(away=True), 'While the phone is away.', '4.14'),
                small(sidebar(DARK_TODAY, False), 'Dark.', '4.14', T), small(sidebar(DARK_B), 'Dark, set B.', '4.14, 6.1'),
                shot(files(on_top=asked_today, **old), 'The question. The keyboard starts on “Disconnect”, so Enter disconnects.', '4.14', T),
                shot(files(on_top=stay_first), 'The keyboard starts on “Stay connected”. The sentence is the phone’s. Whether “Stay connected” is also the filled button is open: this is with.', '4.14, 4.2'),
                shot(files(on_top=stay_quiet), 'And this is without.', '4.14, 4.2')),
        section('5. The bubble and the menu', 'The bubble under the menu bar icon gains the remote’s question. Clicking the icon opens its menu, which gains two lines.',
                small(bubble(LIGHT_TODAY, FILE_ASKS, False), 'A file asks.', '4.15', T), small(bubble(LIGHT, REMOTE_BUBBLE), 'The remote asks.', '4.15'),
                small(bubble(DARK_TODAY, FILE_ASKS, False), 'A file asks, dark.', '4.15', T), small(bubble(DARK_B, FILE_ASKS), 'The same in set B: the bubble is a raised layer.', '4.15, 5.2'), small(bubble(DARK_B, REMOTE_BUBBLE), 'The remote asks, set B.', '4.15, 5.2'),
                small(menu(f' Connected to {PHONE}', '-', 'Open SyncBridge', '-', 'Quit SyncBridge'), 'The menu already starts with a line that can’t be clicked.', '4.15', T),
                small(menu(f' {PHONE} is controlling this computer', 'Stop the remote', '-', 'Open SyncBridge', '-', 'Quit SyncBridge'), 'While the phone is in control. This is being built now, and the spec doesn’t mention it.', '4.15', T),
                small(menu(f' {PHONE} is here', 'Send files…', '-', 'Open SyncBridge', '-', 'Quit SyncBridge'), 'The first line in the spec’s words, and “Send files…”.', '4.15'),
                small(menu(f' {PHONE} is away', 'Send files…', '-', 'Open SyncBridge', '-', 'Quit SyncBridge'), 'Away.', '4.15')),
        section('6. Dark: which one?', 'Question 1. Each row is one screen four times: today’s dark, then the three sets from darkest to lightest. The screens are today’s, so only the colours differ. The spec recommends B.',
                four('Files.', lambda look: files('busy', theme=look, new=False)), four('Clipboard, with sync off so the grey card shows.', lambda look: w('Clipboard', clipboard_page(), look, new=False)),
                four('Settings.', lambda look: w('Settings', settings_today(), look, new=False)), kind='four') + numbers()
        + '<p style="margin-top:12px;max-width:75ch;color:#4B4468">The numbers are the spec’s, each shown on the two colours it compares. Words need 4.5. The bold, underlined ones fail.</p>',
        section('Today’s dark and set B, larger', 'The same two, big enough to read.',
                shot(w('Clipboard', clipboard_page(), DARK_TODAY, new=False), 'Clipboard.', '5.2', 'Today’s dark'), shot(w('Clipboard', clipboard_page(), DARK_B, new=False), 'Clipboard.', '5.2', 'Set B'),
                shot(w('Settings', settings_today(), DARK_TODAY, new=False), 'Settings.', '5.2', 'Today’s dark'), shot(w('Settings', settings_today(), DARK_B, new=False), 'Settings.', '5.2', 'Set B')),
        section('The violet half in set B: as it is, or a little lighter', f'On a lighter dark the big violet shape stands out less. The spec offers a lighter fill for large shapes in the dark, <code>{LIGHTER}</code>. It would end “the violet half looks the same in light and in dark”, so it’s yours to decide. Against set B’s surface the fill is {contrast(VIOLET, SETS[2][1]):.1f} as it is and {contrast(LIGHTER, SETS[2][1]):.1f} lighter. White words on it are {contrast("#FFFFFF", VIOLET):.1f} and {contrast("#FFFFFF", LIGHTER):.1f}.',
                shot(files('busy', theme=DARK_B, new=False), f'<code>{VIOLET}</code>, unchanged.', '5.2', 'Set B'), shot(files('busy', theme=dark(*SETS[2][1:], fill=LIGHTER), new=False), f'<code>{LIGHTER}</code> for the large shape.', '5.2', 'Set B')),
        section('The new screens in set B', 'So that nothing new is only ever seen in light.',
                shot(remote(remote_page(True, ALLOWED, in_use=True), theme=DARK_B), 'Remote, in use.', '4.13, 5.2'), shot(w('Settings', permissions_page(), DARK_B), 'Permissions.', '4.14, 5.2'),
                shot(alerts(alerts_page(above=NOT_ALLOWED()), theme=DARK_B), 'Alerts.', '4.12, 5.2'), shot(files(theme=DARK_B, on_top=stay_first), 'The question.', '4.14, 5.2')),
        section('7. The fill of a quiet button: grey or lilac', 'The phone’s quiet buttons are lilac, <code>#F0ECFD</code>, and the desktop’s are grey, <code>#ECEEF2</code>. The spec found no guidance that picks one and leaves it to you. In the dark both are the same.',
                shot(w('Settings', permissions_page()), 'Grey, as today.', '5.2, notes'), shot(w('Settings', permissions_page(), LILAC), 'Lilac, as on the phone.', '5.2, notes'),
                shot(alerts(alerts_page(above=NO_BANNERS())), 'Grey: a button, the bin, the letters’ circles, and “Disconnect” in the sidebar.', '5.2, notes'), shot(alerts(alerts_page(above=NO_BANNERS()), theme=LILAC), 'Lilac.', '5.2, notes'),
                small(bubble(LIGHT, FILE_ASKS), 'Grey: “No thanks”.', '5.2, notes'), small(bubble(LILAC, FILE_ASKS), 'Lilac.', '5.2, notes')),
        section('The two Clipboard cards in light', 'Clipboard keeps its shape. The spec asks for the same two lilacs in both apps: the computer’s card <code>#DDD6F3</code> and the phone’s <code>#F0ECFD</code>, where the desktop has <code>#E2DAF8</code> and <code>#F1EDFC</code> today. The off switch gets darker too, from <code>#868E9C</code> to <code>#6E7686</code>.',
                shot(w('Clipboard', clipboard_page(), **old), 'With sync off, so the grey card and an off switch show.', '4.11, 5.2', T), shot(w('Clipboard', clipboard_page(), new=False), 'The phone’s two lilacs.', '4.11, 5.2')),
        section('8. Connect and Files', 'Both keep their shape. The spec changes one line on Files, and its tables word three states differently from the app.',
                shot(connect(f'Does {PHONE} show 4729?', 'If it shows another number, say no', ANSWERS, LIGHT_TODAY, False, new=False), 'A phone asks. The answers are already the ones in the table of words.', '4.9', T),
                shot(connect(f'Does {PHONE} show 4729?', 'So nobody else can pretend to be your phone', ANSWERS, looking=False), 'One sentence under the number that says what it’s for. The spec only gives the phone’s words, “…pretend to be your computer”. Turned around for this side, which is my reading.', '2.3, 4.17'),
                shot(connect('Scan to connect your phone, Maya', 'Connect this computer to Wi-Fi first', '', LIGHT_TODAY, False, 'none', False), 'No network: the card is empty.', '4.9', T),
                shot(connect('Scan to connect your phone, Maya', 'This computer isn’t on a network', looking=False, code='faint'), 'No network, in the spec’s words, with the code greyed out.', '4.9'),
                shot(connect('Scan to connect your phone, Maya', looking, theme=DARK_TODAY, new=False), 'Looking.', '4.9', 'Today’s dark'),
                shot(connect('Scan to connect your phone, Maya', looking, theme=DARK_B), 'Looking. The code stays dark on white.', '4.9, 5.2', 'Set B'),
                shot(files(**old), 'Empty. Nothing in the window says that the Finder can send too.', '4.10', T),
                shot(files(finder=True), 'One line under the button.', '4.10'),
                shot(files(size=SMALL, finder=True), 'At the smallest window it takes three lines. The line under “Ready to receive” is cut at this width today too.', '4.10, 6.7'),
                shot(files('away', away=True, **old), 'Away.', '4.10', T),
                shot(files('away', away=True, as_spec=True), 'Away, in the spec’s words: both halves say the same two things.', '4.10')),
        '<section><h2>Contrast of what these pictures add</h2><p>The pairs that DESIGN.md 6.1 doesn’t list, worked out with the WCAG formula. Words need 4.5, icons and the parts of controls 3.</p>' + picked() + '</section>',
    ]
    return f"""<!DOCTYPE html><html lang="en"><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><title>SyncBridge on the computer: round twelve, for approval</title><style>{CSS}</style><body>
<h1>Round twelve, the computer</h1><p class="lead">Pictures only. The app stays as it is until you say yes. Everything marked “Proposed” is what DESIGN.md says, and the section is named under each picture. “Today” is the app’s code as it stands on 26 December. The windows are the size the app opens at, 900 by 680, and the smallest there can be, 760 by 640, where that’s the harder fit. Names, files and messages are made up.</p>{"".join(parts)}{FIT}</body></html>"""


if __name__ == '__main__':
    open(os.path.join(here, 'round12.html'), 'w').write(page())
    for line in DIFFERS:
        print(line)
