"""Round thirteen of the desktop app, as pictures to approve before the app changes: what the owner
asked for on 2026-12-27. Each screen is drawn as it was built from round twelve (rust/crates/desktop/src,
colours from theme.rs), in light and in dark set B, with only the new thing added. Where two ways are
reasonable both are drawn, and the caption says what the choice is. Under each picture: the published
guidance it follows. Writes round13.html, and only that. Run: python3 round13.py"""
import importlib.util
import os
import sys

here = os.path.dirname(os.path.abspath(__file__))

# Round twelve has the window, the controls, the bubble and the page's style, as they were approved.
sys.dont_write_bytecode = True
spec = importlib.util.spec_from_file_location('round12', os.path.join(here, 'round12.py'))
r12 = importlib.util.module_from_spec(spec)
spec.loader.exec_module(r12)
V, variables, mix, t, ic, art, button, toggle, contrast, over = r12.V, r12.variables, r12.mix, r12.t, r12.ic, r12.art, r12.button, r12.toggle, r12.contrast, r12.over
PHONE, SHORT, VIOLET, BIG, SMALL = r12.PHONE, r12.SHORT, r12.VIOLET, r12.BIG, r12.SMALL

# theme.rs as built. The dark off switch got darker than the picture's, so its white knob reaches 3:1.
LIGHT = {**r12.LIGHT, 'disabled': '#646C7A', 'track': '#D3D8E0'}
DARK = {**r12.DARK_B, 'off': '#968EBA', 'disabled': '#F4F6F8A6', 'track': '#FFFFFF2E'}
LOOKS = (('Light', LIGHT), ('Dark', DARK))

# ---- The guidance each choice names. Said in my words, from the published pages as I know them ----

SOURCES = {
    'NNg status': 'Nielsen Norman Group, heuristic 1: always show what’s going on, soon enough to matter',
    'NNg control': 'Nielsen Norman Group, heuristic 3: a clearly marked way out of whatever was started',
    'NNg standards': 'Nielsen Norman Group, heuristic 4: the same words and actions mean the same thing everywhere, and the platform’s habits are followed',
    'NNg prevent': 'Nielsen Norman Group, heuristic 5: prevent the slip before it needs an error message',
    'NNg recognise': 'Nielsen Norman Group, heuristic 6: let people recognise a thing instead of recalling it',
    'NNg errors': 'Nielsen Norman Group, heuristic 9: say what went wrong in plain words and offer the way on',
    'NNg time': 'Nielsen Norman Group, response times: under 1 s needs no indicator, up to 10 s needs progress',
    'NNg confirm': 'Nielsen Norman Group, confirmation dialogs: only before what can’t be undone, with answers that name their outcome',
    'HIG menus': 'Apple HIG, Menus: dim an item that can’t be used instead of hiding it, and end one that asks for more with an ellipsis',
    'HIG menubar': 'Apple HIG, The menu bar: a menu bar icon shows a menu, and the system may hide it, so nothing may depend on it alone',
    'HIG notify': 'Apple HIG, Notifications: short, about something the person wants to know, and never several for one thing',
    'HIG alerts': 'Apple HIG, Alerts: answers are verbs that say what happens',
    'HIG settings': 'Apple HIG, Settings: what’s used rarely goes in settings, what’s used in the moment stays where the work is',
    'WCAG 1.4.1': 'WCAG 2.2, 1.4.1: colour is never the only sign',
    'WCAG 1.4.2': 'WCAG 2.2, 1.4.2: sound that goes on for more than 3 seconds can be stopped',
    'WCAG 1.4.3': 'WCAG 2.2, 1.4.3: words reach 4.5:1',
    'WCAG 1.4.11': 'WCAG 2.2, 1.4.11: the parts of a control and of a drawing that carries meaning reach 3:1',
    'WCAG 2.1.1': 'WCAG 2.2, 2.1.1: everything works from the keyboard',
    'WCAG 2.5.8': 'WCAG 2.2, 2.5.8: what’s clicked is at least 24 by 24',
    'WCAG C40': 'WCAG technique C40: an indicator in two colours is visible on any background',
    'MS tray': 'Microsoft, Notification area: a click shows what people most likely want, a right-click shows the menu, and new icons start in the overflow',
    'MS titlebar': 'Microsoft, Title bar: the caption buttons are at the top right, the bar is 32 high and drags the window, and an app may draw its own content into it',
    'MS type': 'Microsoft, Typography in Windows 11: Segoe UI Variable, body 14 on 20, caption 12 on 16',
    'MS geometry': 'Microsoft, Geometry in Windows 11: windows and flyouts have corners of 8, controls of 4',
    'MS nav': 'Microsoft, NavigationView: a pane on the left with an icon and a word for each place, and settings at its end',
    'MS toast': 'Microsoft, Toast notifications: a title, a line or two, up to five buttons, bottom right, kept in the notification centre, and held back by “Do not disturb”',
    'MS menu': 'Microsoft, Menus and context menus: commands in groups with separators, and one that can’t be used is dimmed',
}
USED = []


def by(*keys):
    """The line under a picture that names its guidance."""
    USED.extend(key for key in keys if key not in USED)
    return '<span class="ref">' + '. '.join(SOURCES[key].split(':')[0] for key in keys) + '</span>'


# ---- The window as built ----

def battery(percent, color='frame_text'):
    return f'<span style="width:18px;height:10px;padding:1px;border:1px solid {V(color)};border-radius:3px;display:inline-block"><i style="display:block;height:100%;width:{14 * percent / 100:.0f}px;border-radius:1px;background:{V(color)}"></i></span>'


def device(away=False, ring=None, power=(82, True), red=False, state=None, drawn=True):
    """sidebar/device.rs: the phone's drawing, its name, one line about it, and "Disconnect". `ring` adds
    the new button above it: 'rest', 'ringing', 'cannot' or 'away'."""
    name = f'{PHONE} is away' if away else PHONE
    percent, charging = power
    color = 'danger' if red else 'frame_text'
    line = '' if away else f'{battery(percent, color)}<span style="color:{V(color)}">{percent}%{", charging" if charging else ""}</span>'
    line = state or line
    rings = {'rest': button('Ring my phone', extra=f'background:{V("selected")}'), 'ringing': button('Stop ringing', 'main'),
             'cannot': button('Ring my phone', extra=f'background:{V("selected")};color:{V("disabled")}'), 'away': button('Ring my phone', extra=f'background:{V("selected")};color:{V("disabled")}')}
    more = f'<div style="margin-top:8px">{rings[ring]}</div>' if ring else ''
    phone = r12.drawn_phone(98, V("frame_text"), V("device"), "opacity:.4" if away else "", V("pane")) if drawn else ''
    return f'''<div style="{f"height:{334 if ring else 298}px;" if drawn else ""}flex:none;display:flex;flex-direction:column;align-items:center">{phone}
{t(name, 15, 20, "frame_text" if away else "text", "margin-top:8px;max-width:212px;" + SHORT)}<div style="height:16px;margin-top:4px;display:flex;align-items:center;gap:6px;font-size:12px;line-height:16px;color:{V("frame_text")}">{line}</div>{more}
<div style="margin-top:8px">{button("Disconnect", "danger", "close")}</div></div>'''


ROWS = (('files', 'Files'), ('clipboard', 'Clipboard'), ('notifications', 'Alerts'), ('trackpad', 'Remote'))


def nav(on, count='3'):
    return ''.join(r12.nav_row(name, title, title == on, count if title == 'Alerts' != on else '') for name, title in ROWS)


def window(on, body, theme=LIGHT, size=BIG, away=False, phone=None, count='3', on_top=''):
    """The big window as round twelve built it: the phone, four rows, Settings last."""
    phone = phone or device(away)
    return f'''<div class="w new" style="width:{size[0]}px;height:{size[1]}px;{variables(theme)};background:{V("frame")};color:{V("text")}">{r12.LIGHTS}
<div style="width:244px;flex:none;padding:38px 0 8px;display:flex;flex-direction:column">{phone}<div style="margin-top:10px;padding:0 8px;flex:1">{nav(on, count)}</div><div style="padding:0 8px">{r12.nav_row("settings", "Settings", on == "Settings")}</div></div>
<div class="pane">{body}</div>{on_top}</div>'''


def sidebar(theme, **phone):
    """The top of the sidebar, down to its first row, at its real size."""
    return f'<div class="w new" style="width:244px;{variables(theme)};background:{V("frame")};color:{V("text")};flex-direction:column;padding:38px 0 12px">{r12.LIGHTS}{device(**phone)}<div style="margin-top:10px;padding:0 8px">{r12.nav_row("files", "Files", True)}</div></div>'


def piece(theme, inside, width, back='pane', pad='12px 16px'):
    """A piece of a screen at its real size, for looking at one row or one card in every state."""
    return f'<div class="w new" style="display:block;width:{width}px;padding:{pad};border-radius:8px;{variables(theme)};background:{V(back)};color:{V("text")}">{inside}</div>'


# ---- 1. Pictures on the clipboard ----

HARBOUR = '<rect width="48" height="48" fill="#F3B97C"/><circle cx="33" cy="21" r="8" fill="#FFE7B0"/><rect y="27" width="48" height="21" fill="#3D6A8C"/><path d="M0 30L14 20L27 30Z" fill="#27364F"/><rect x="29" y="33" width="15" height="2" fill="#FFE7B0" opacity=".7"/>'
SCREEN = '<rect width="48" height="48" fill="#EEF0F4"/><rect width="48" height="9" fill="#27364F"/><rect x="5" y="14" width="24" height="4" rx="2" fill="#8E97A6"/><rect x="5" y="22" width="38" height="3" rx="1.5" fill="#C3C9D3"/><rect x="5" y="28" width="32" height="3" rx="1.5" fill="#C3C9D3"/><rect x="5" y="36" width="14" height="7" rx="3" fill="#6242D6"/>'
MAP = '<rect width="48" height="48" fill="#DCE8D4"/><path d="M0 34C12 26 20 40 48 22V48H0Z" fill="#A9CBE8"/><path d="M8 0L22 48M0 14H48" stroke="#fff" stroke-width="3"/><circle cx="30" cy="17" r="5" fill="#B3261E"/>'


def thumb(drawing, width=48, height=48):
    """A made-up picture, cut to fill its place the way a real one would be."""
    return f'<svg width="{width}" height="{height}" viewBox="0 0 48 48" preserveAspectRatio="xMidYMid slice" style="display:block;flex:none;border-radius:8px">{drawing}</svg>'


def round_button(name, can_press=True, says=''):
    return f'<span title="{says}" style="width:32px;height:32px;flex:none;border-radius:16px;background:{V("round")};display:flex;align-items:center;justify-content:center">{ic(name, 16, V("accent" if can_press else "disabled"))}</span>'


def round_word(words, can_press=True):
    """A word on this computer's card. Today's "Open" is violet on the phone's lighter card. On the darker card violet
    words fall to 3.5:1 in the dark, so these take the colour of a quiet button's words, which reach 5.7."""
    return f'<span style="display:inline-flex;align-items:center;flex:none;height:32px;border-radius:16px;padding:0 13px;font-size:12px;white-space:nowrap;background:{V("round")};color:{V("text" if can_press else "disabled")}">{words}</span>'


def filling(share):
    """`progress_line`, on a card."""
    return f'<i style="display:block;height:4px;margin:5px 0 3px;border-radius:2px;background:{V("round")}"><i style="display:block;height:4px;border-radius:2px;width:{share}%;background:{V("accent")}"></i></i>'


def clip(from_phone, words, about, *ends, picture='', share=None, tall=False):
    """One card of screens/clipboard: the darker one is this computer's. A picture leads with its preview."""
    back = V('from_phone' if from_phone else 'from_here')
    about = filling(share) + t(about, 12, 17, 'muted') if share else t(about, 12, 17, 'muted', 'margin-top:2px')
    if tall:
        return f'<div style="flex:none;border-radius:10px;padding:11px 12px 11px 14px;background:{back}">{thumb(picture, 128, 96)}<div style="margin-top:8px;display:flex;align-items:center;gap:12px"><div style="flex:1;min-width:0">{t(words, 14, 20)}{about}</div>{"".join(ends)}</div></div>'
    lead = thumb(picture) if picture else ''
    return f'<div style="flex:none;border-radius:10px;padding:11px 12px 11px {11 if picture else 14}px;display:flex;align-items:center;gap:12px;background:{back}">{lead}<div style="flex:1;min-width:0">{t(words, 14, 20, extra="overflow-wrap:anywhere")}{about}</div>{"".join(ends)}</div>'


COPY, SEND, ARRIVED, COPIED = round_button('copy', says='Copy'), round_button('send', says='Send again'), round_button('check', says='It arrived'), round_button('check', says='Copied')
CANNOT_SEND = round_button('send', False, 'Send again')
THERE = 'Open on my phone'


def clipboard_page(cards, grey=''):
    """screens/clipboard as built: round twelve's header, then the cards. The last line no longer says "text"."""
    return r12.header('Clipboard', r12.switch('Sync the clipboard', True) + r12.icon_button('trash')) + f'<div style="flex:1;min-height:0;overflow:hidden;padding:14px 20px;display:flex;flex-direction:column;gap:8px">{grey}{"".join(cards)}</div>' + t('What’s copied is forgotten after 3 hours', 12, color='muted', extra='flex:none;padding:6px 20px 14px')


def grey_card(title, means):
    return f'<div style="flex:none;border-radius:10px;padding:11px 14px;background:{V("grey")}">{t(title, 14, 20, "grey_text")}{t(means, 12, 17, "grey_text", "margin-top:2px")}</div>'


def clips(tall=False):
    return (clip(True, 'Picture, 1.4 MB', 'From your phone, just now', COPY, picture=HARBOUR, tall=tall), clip(False, 'Flight lands 15:55, terminal 1', 'From this computer, 12 min ago', SEND),
            clip(False, 'Picture, 640 KB', 'From this computer, 20 min ago', SEND, picture=SCREEN, tall=tall), clip(True, 'Rua da Bica 14, 2nd floor, 1200-054 Lisboa', 'From your phone, 40 min ago', COPY))


AS_FILE = round_word('Send as a file')
PICTURE_STATES = (
    ('From the phone. It’s on this computer’s clipboard already, and the button copies it again', lambda: clip(True, 'Picture, 1.4 MB', 'From your phone, just now', COPY, picture=HARBOUR)),
    ('After the button', lambda: clip(True, 'Picture, 1.4 MB', 'From your phone, just now', COPIED, picture=HARBOUR)),
    ('Copied here, going to the phone. A picture takes a moment, so a line fills, as it does for a file', lambda: clip(False, 'Picture, 3.8 MB', f'2.4 MB of 3.8 MB to {PHONE}', picture=SCREEN, share=63)),
    ('It arrived', lambda: clip(False, 'Picture, 3.8 MB', 'From this computer, just now', ARRIVED, picture=SCREEN)),
    ('Too big. Nothing was sent, and the way on is on the card', lambda: clip(False, 'Picture, 8.4 MB', 'Too big for the clipboard, which takes pictures up to 5 MB. It can go as a file.', AS_FILE, picture=MAP)),
    ('After “Send as a file”: it goes the way files go, and is asked about on the phone', lambda: clip(False, 'Picture, 8.4 MB', 'Sent as a file. It’s in Files', round_button('check', says='Sent as a file'), picture=MAP)),
    ('The phone doesn’t take pictures: an older SyncBridge on it', lambda: clip(False, 'Picture, 640 KB', f'{PHONE} can’t take a picture on its clipboard. It can go as a file.', AS_FILE, picture=SCREEN)),
    ('The phone is away. Sending can’t be pressed, as for text', lambda: clip(False, 'Picture, 640 KB', 'From this computer, 2 min ago', CANNOT_SEND, picture=SCREEN)),
    ('The other way to show one: a taller preview, 96 high', lambda: clip(True, 'Picture, 1.4 MB', 'From your phone, just now', COPY, picture=HARBOUR, tall=True)),
)


def states(rows, width, back='pane', pad='12px 16px', first='What'):
    """Every state of one small thing, once in light and once in dark."""
    body = ''.join(f'<tr><td class="says">{says}</td>' + ''.join(f'<td>{piece(theme, draw(), width, back, pad)}</td>' for _, theme in LOOKS) + '</tr>' for says, draw in rows)
    return f'<table class="states"><tr><th>{first}</th><th>Light</th><th>Dark, set B</th></tr>{body}</table>'


# ---- 2. A link opens on the other device ----

HOST, ADDRESS = 'museu.example', 'https://museu.example/visit/tickets'


def desk(theme, inside, width=360):
    """A piece of the desktop under the menu bar, with SyncBridge's icon in it. As tall as what's on it."""
    bar = f'<div style="height:26px;background:{V("bar")};display:flex;align-items:center;justify-content:flex-end;gap:14px;padding:0 14px;color:{V("bar_ink")};font-size:12px"><span style="margin-right:{width - 291}px">{r12.MARK(V("bar_ink"), 16)}</span><span>Sun 27 Dec&ensp;16:20</span></div>'
    return f'<div class="w new" style="display:block;width:{width}px;{variables(theme)};background:{V("wall")};color:{V("text")}">{bar}{inside}</div>'


def bubble(theme, inside):
    """small/bubble.rs as built: 320 wide, raised, a line around it, its tail under the icon."""
    tail = f'<svg style="position:absolute;left:142px;top:-8px;color:{V("raised")}" width="18" height="8.5" viewBox="0 0 18 8"><path d="M0 8L7.2 1.1Q9-.6 10.8 1.1L18 8Z" fill="currentColor"/></svg>'
    return desk(theme, f'<div style="position:relative;margin:10px 20px 18px;border-radius:16px;border:1px solid {V("line")};background:{V("raised")};padding:14px">{tail}{inside}</div>')


def asks(drawing, words, yes, under=''):
    """A question in the bubble, as `remote_question` in small/bubble.rs builds it: no answer has the keyboard by itself."""
    under = t(under, 12, 17, 'muted', 'margin-top:2px;overflow-wrap:anywhere') if under else ''
    answers = f'<div style="margin-top:12px;display:flex;gap:8px">{button("No thanks", wide=True)}{button(yes, "main", wide=True)}</div>' if yes else ''
    return f'<div style="min-height:36px;display:flex;align-items:center;gap:10px">{art(drawing, 30, V("accent"))}<div style="flex:1;min-width:0">{t(words, 14, 18)}{under}</div></div>{answers}'


def says(drawing, title, detail, end='', color='muted'):
    """One thing the bubble says, as it says where a file was saved."""
    return f'<div style="min-height:36px;display:flex;align-items:center;gap:10px">{art(drawing, 30, V("accent"))}<div style="flex:1;min-width:0">{t(title, 14, 18, extra=SHORT)}{t(detail, 12, 18, color)}</div>{end}</div>'


CROSS = f'<span title="Close" style="width:26px;height:26px;flex:none;border-radius:13px;display:flex;align-items:center;justify-content:center">{ic("close", 14, V("text"))}</span>'
LINK_ASKS = f'Open {HOST} from {PHONE}?'


def menu(theme, *lines, mac=True):
    """The menu under the icon. The system draws it, so its look is the system's. A line that starts with a space is dimmed."""
    dark = theme is DARK
    ink, dim, rule, back = ('#FFFFFFE0', '#FFFFFF52', '#FFFFFF24', '#34313FF5') if dark else ('#000000D9', '#00000059', '#0000001F', '#F6F4FBF2')
    drawn = ''
    for words in lines:
        if words == '-':
            drawn += f'<i style="display:block;height:1px;margin:5px 10px;background:{rule}"></i>'
        else:
            drawn += f'<div style="height:22px;padding:0 10px;display:flex;align-items:center;white-space:nowrap;color:{dim if words.startswith(" ") else ink}">{words.strip()}</div>'
    return desk(theme, f'<div style="width:max-content;min-width:200px;margin:4px 0 20px 120px;padding:5px;border-radius:7px;background:{back};box-shadow:0 0 0 1px #00000030,0 10px 24px #00000040;font-size:13px">{drawn}</div>', 380)


def files_asking(theme, size=BIG):
    """The question in the big window sits under the slot, where a file's and the remote's are (`below_slot` in screens/files/receive.rs)."""
    width, height = size[0] - 252, size[1] - 16
    edge = width * .36
    left, right = edge - r12.LEAN - 10, width - edge - r12.LEAN - 10
    half = f'<svg style="position:absolute;inset:0" width="{width}" height="{height}"><path d="M0 0H{edge + r12.LEAN}L{edge - r12.LEAN} {height}H0Z" fill="{V("fill")}"/><path d="M{edge + r12.LEAN + 5} 0H{edge + r12.LEAN + 11}L{edge - r12.LEAN + 11} {height}H{edge - r12.LEAN + 5}Z" fill="{V("stripe")}"/></svg>'
    top = max((height - 330) / 2 - 30, 0)
    drop = f'''<div style="margin:{top:.0f}px 14px 0;padding:18px 0;border:2px dashed #FFFFFF73;border-radius:22px;background:#FFFFFF0F;display:flex;flex-direction:column;align-items:center;overflow:hidden">{r12.trail(True, "#fff")}{r12.papers(.6, .62)}
{t("Drop files here", 17, 24, None, "text-align:center")}{t("or", 13, 19, None, "opacity:.85")}{r12.CHOOSE}</div>'''
    answers = f'<div style="margin-top:14px;display:flex;gap:8px">{button("No thanks")}{button("Open", "main")}</div>'
    below = f'<div style="width:100%;padding:0 18px;display:flex;flex-direction:column;align-items:center">{t(LINK_ASKS, 17, 24, extra="text-align:center")}{t(ADDRESS, color="muted", extra="margin-top:2px;text-align:center;overflow-wrap:anywhere")}{answers}</div>'
    body = f'''{half}<div style="position:absolute;left:0;top:0;width:{left:.0f}px;height:100%;color:#fff;display:flex;flex-direction:column">{r12.side_title("Send to your phone", "up", "#fff")}{drop}</div>
<div style="position:absolute;right:0;top:0;width:{right:.0f}px;height:100%;display:flex;flex-direction:column">{r12.side_title("From your phone", "down", V("text"))}<div style="padding-top:{top:.0f}px;display:flex;flex-direction:column;align-items:center;text-align:center">{r12.slot(1, "link")}{below}</div></div>'''
    return window('Files', body, theme, size)


LINK = ADDRESS
LINK_STATES = (
    ('A web address copied here gets “Open on my phone”. “Open” on the phone’s cards stays as it is', lambda: clip(False, LINK, 'From this computer, just now', round_word(THERE), SEND)),
    ('Pressed: the phone is asking its owner', lambda: clip(False, LINK, f'Asked. Look at {PHONE}', round_word(THERE, False), SEND)),
    ('The phone said yes', lambda: clip(False, LINK, f'It opened on {PHONE}', round_word(THERE), SEND)),
    ('The phone said no', lambda: clip(False, LINK, f'{PHONE} said no thanks', round_word(THERE), SEND)),
    ('Away: neither can be pressed. The grey card on top of the list says why, as today', lambda: clip(False, LINK, 'From this computer, 2 min ago', round_word(THERE, False), CANNOT_SEND)),
)


# ---- 3. Ring my phone, and 4. its battery ----

def notification(theme, title, words, width=400):
    """A notification of this computer's own. macOS draws it."""
    dark = theme is DARK
    back, ink, soft = ('#3A3745F0', '#FFFFFFE6', '#FFFFFF99') if dark else ('#F6F4FBF0', '#000000E0', '#00000080')
    app = f'<span style="width:36px;height:36px;flex:none;border-radius:9px;background:{VIOLET};display:flex;align-items:center;justify-content:center">{r12.MARK("#fff", 22)}</span>'
    banner = f'<div style="margin:10px 12px 20px;padding:12px;border-radius:16px;background:{back};box-shadow:0 0 0 1px #00000024,0 10px 24px #00000033;display:flex;align-items:center;gap:10px;font-size:13px;line-height:16px">{app}<div style="flex:1;min-width:0"><div style="display:flex;color:{ink}"><b style="flex:1;font-weight:600">{title}</b><span style="font-size:12px;color:{soft}">now</span></div><div style="color:{ink}">{words}</div></div></div>'
    return desk(theme, banner, width)


RING_STATES = (
    ('Under the phone, at rest. The button has a line to itself, above “Disconnect”.', dict(ring='rest')),
    ('Ringing. The same place stops it, and the line under the name says so.', dict(ring='ringing', state='Ringing')),
    ('The phone answered that it can’t. The line says so, and the button is dimmed until the phone can again.', dict(ring='cannot', state='Couldn’t ring it')),
    ('Away. It can’t ring, and nothing is kept for later, so the button is dimmed in its place.', dict(ring='away', away=True)),
)


def settings_ring():
    """The other place: a line in Settings, in the group about the phone."""
    return r12.group(f'With {PHONE}') + r12.row('Sync the clipboard', 'What you copy here goes to the phone, and back', toggle(True)) + r12.row('Ring my phone', 'For when it’s somewhere in the room', button('Ring'))


# ---- 5. The pointer spot ----

POINTER = '<svg width="18" height="24" viewBox="0 0 18 24" style="position:absolute;left:50%;top:50%;margin:-1px 0 0 -1px"><path d="M1 1V19L5.6 14.8L8.6 22L11.6 20.7L8.7 13.8H15Z" fill="#000" stroke="#fff" stroke-width="1.4" stroke-linejoin="round"/></svg>'
SLIDES = {'light': ('#FFFFFF', '#14161A', '#5B6472', '#E4E6EB'), 'dark': ('#101216', '#F4F6F8', '#A9B0BC', '#2A2E36'), 'violet': ('#5746C9', '#FFFFFF', '#E3DEFF', '#6F5FE0')}


def slide(kind, spot, at=(250, 118)):
    """A piece of a slide at its real size, with the pointer and what's drawn around it. `spot` is 'ring', 'light' or ''."""
    back, ink, soft, block = SLIDES[kind]
    x, y = at
    drawn = ''
    if spot == 'ring':
        # Violet between two white edges: one of the two is 3:1 or more against anything.
        drawn = f'<i style="position:absolute;left:{x - 36}px;top:{y - 36}px;width:72px;height:72px;border-radius:50%;border:4px solid {VIOLET};box-shadow:0 0 0 1.5px #fff,inset 0 0 0 1.5px #fff"></i>'
    if spot == 'light':
        drawn = f'<i style="position:absolute;left:{x - 70}px;top:{y - 70}px;width:140px;height:140px;border-radius:50%;box-shadow:0 0 0 999px #00000080"></i>'
    return f'''<div style="position:relative;width:400px;height:226px;overflow:hidden;border-radius:6px;background:{back};font:13px/1.4 system-ui,sans-serif;color:{ink}"><div style="padding:22px 26px"><div style="font-size:22px;font-weight:600">Where the visitors come from</div>
<div style="margin-top:14px;display:flex;gap:18px"><div style="flex:1;color:{soft};font-size:14px;line-height:24px">By tram, 46 in a hundred<br>On foot, 31<br>By car, 14<br>By bicycle, 9</div><div style="width:150px;height:104px;border-radius:6px;background:{block};display:flex;align-items:flex-end;gap:8px;padding:10px">{"".join(f'<i style="flex:1;height:{h}%;border-radius:3px;background:{soft}"></i>' for h in (92, 62, 28, 18))}</div></div></div>{drawn}<div style="position:absolute;left:{x}px;top:{y}px;width:0;height:0">{POINTER}</div></div>'''


CONTROL_MEANS = f'It can move the pointer, click, scroll, type and press the arrow keys. Only {PHONE}, and only while it’s connected'


def remote_page(spot=False):
    """screens/remote.rs while the phone is in control. With the spot on, the drawing's pointer has it too, and the line says so."""
    use = f'<div style="display:flex;align-items:center;gap:8px">{ic("trackpad", 16, V("accent"))}{t("In use, with the pointer spot" if spot else "In use", color="accent")}</div>'
    allowed = f'<div style="min-height:52px;padding:10px 0;display:flex;align-items:center;gap:16px;border-bottom:1px solid {V("line")}"><div style="flex:1;min-width:0">{r12.state_line(r12.ALLOWED)}</div>{use}</div>'
    around = f'<i style="position:absolute;left:50%;top:50%;width:40px;height:40px;margin:-20px 0 0 -20px;border-radius:50%;border:3px solid {V("accent")}"></i>' if spot else ''
    pointer = f'<div style="position:absolute;left:66%;top:34%;width:0;height:0">{around}<div style="position:absolute;left:-13px;top:-13px">{ic("trackpad", 26, V("accent"))}</div></div>'
    drawing = f'<div style="flex:1;min-height:200px;display:flex;align-items:center;justify-content:center">{r12.drawn_laptop(280, True, pointer)}</div>'
    return r12.header('Remote') + f'<div class="list">{r12.row(f"Let {PHONE} control this computer", CONTROL_MEANS, toggle(True))}{allowed}{drawing}</div>'


# ---- 6. Alerts: closing one here closes it on the phone ----

ALERTS = (('Messages', 'Messages: Zoë', 'See you at six? I’ll bring the charger you left here, and the book you asked about last week', 'just now'), ('Messages', 'Messages: Jonas', 'Table’s booked for eight', '30 min ago'),
          ('Calendar', 'Calendar', 'Pick up the car at 17:30', '45 min ago'), ('Weather', 'Weather', 'Rain expected after 21:00', '2 hr ago'))
BOTH = f'Closing one here closes it on {PHONE} too. “Clear” only empties this list.'
TIP = f'Close here and on {PHONE}'


def close(state=''):
    """The cross at the end of a row, 26 across. With the keyboard on it, the ring and its name show."""
    ring = f'outline:2px solid {V("accent")};outline-offset:2px;' if state == 'focus' else ''
    back = f'background:{mix("text", 10)};' if state else ''
    tip = f'<span style="position:absolute;right:0;top:32px;z-index:2;padding:4px 8px;border-radius:6px;white-space:nowrap;font-size:12px;line-height:15px;background:{V("text")};color:{V("pane")}">{TIP}</span>' if state else ''
    return f'<span title="{TIP}" style="position:relative;width:26px;height:26px;flex:none;border-radius:13px;display:flex;align-items:center;justify-content:center;{ring}{back}">{ic("close", 14, V("disabled" if state == "off" else "text"))}{tip if state != "off" else ""}</span>'


def alert(app, head, words, when, end=None):
    clamp = 'display:-webkit-box;-webkit-line-clamp:2;-webkit-box-orient:vertical;overflow:hidden'
    return f'<div style="min-height:52px;padding:8px;display:flex;align-items:center;gap:12px">{r12.letter(app)}<div style="flex:1;min-width:0">{t(head, extra=SHORT)}{t(words, color="muted", extra=clamp)}</div>{t(when, 12, color="muted", extra="flex:none")}{close() if end is None else end}</div>'


def alerts_page(rows=ALERTS, away=False):
    top = r12.header('Alerts', r12.switch('Show alerts on this computer', True) + r12.icon_button('trash'))
    gone = f'<div style="flex:none;padding:12px 24px;border-bottom:1px solid {V("line")}">{t(PHONE + " is away. Nothing new arrives")}</div>' if away else ''
    foot = f'What arrived on your phone since SyncBridge opened. Forgotten when you quit. {BOTH}'
    return top + gone + f'<div style="flex:1;min-height:0;padding:8px 16px;overflow:hidden">{"".join(alert(*one, end=close("off") if away else None) for one in rows)}</div>{t(foot, color="muted", extra="flex:none;padding:8px 24px 16px")}'


CLOSED = f'<div style="min-height:52px;padding:8px;display:flex;align-items:center;gap:12px">{t(f"Closed here and on {PHONE}", color="muted", extra="flex:1;padding-left:42px")}</div>'
ALERT_STATES = (
    ('At rest: the cross ends every row', lambda: alert(*ALERTS[1])),
    ('Under the pointer, or with the keyboard on it: its name says that it reaches the phone', lambda: f'<div style="padding-bottom:26px">{alert(*ALERTS[1], end=close("focus"))}</div>'),
    ('After, one way: the row says so for 2 seconds, then leaves. The other way has no picture: the row leaves at once, with the 200 ms fade it already leaves with when it’s closed on the phone', lambda: CLOSED),
    ('The phone is away: the cross can’t be pressed, because it couldn’t close anything there', lambda: alert(*ALERTS[1], end=close('off'))),
)


# ---- 7. Windows ----

SEGOE = "font-family:'Segoe UI Variable Text','Segoe UI Variable','Segoe UI',system-ui,sans-serif"
CAPTION = ('<path d="M0 5H10"/>', '<rect x=".5" y=".5" width="9" height="9" rx="1.5"/>', '<path d="M0 0L10 10M10 0L0 10"/>')


def caption_buttons(ink):
    return ''.join(f'<span style="width:46px;height:32px;display:flex;align-items:center;justify-content:center"><svg width="10" height="10" viewBox="0 0 10 10" fill="none" stroke="{ink}" stroke-width="1" style="overflow:visible">{glyph}</svg></span>' for glyph in CAPTION)


APP = lambda size=16: f'<span style="width:{size}px;height:{size}px;flex:none;border-radius:{size / 4:.0f}px;background:{VIOLET};display:flex;align-items:center;justify-content:center">{r12.MARK("#fff", round(size * .7))}</span>'


def windows_window(on, body, theme=LIGHT, size=BIG, own_bar=True):
    """The big window on Windows 11: the bar on top with the system's three buttons at the right, and corners of 8.
    With `own_bar` the app's lilac runs up into it. Without, it's the bar that Windows draws."""
    dark = theme is DARK
    bar, ink = (V('frame'), V('text')) if own_bar else (('#202020', '#FFFFFF') if dark else ('#F3F3F3', '#1A1A1A'))
    top = f'<div style="flex:none;height:32px;display:flex;align-items:center;background:{bar};color:{ink}"><div style="flex:1;display:flex;align-items:center;gap:8px;padding-left:12px;font-size:12px;line-height:16px">{APP()}SyncBridge</div>{caption_buttons(ink)}</div>'
    return f'''<div class="w new" style="width:{size[0]}px;height:{size[1]}px;border-radius:8px;flex-direction:column;{SEGOE};{variables(theme)};background:{V("frame")};color:{V("text")}">{top}
<div style="flex:1;min-height:0;display:flex"><div style="width:244px;flex:none;padding:6px 0 8px;display:flex;flex-direction:column">{device()}<div style="margin-top:10px;padding:0 8px;flex:1">{nav(on)}</div><div style="padding:0 8px">{r12.nav_row("settings", "Settings", on == "Settings")}</div></div>
<div class="pane" style="margin-top:0">{body}</div></div></div>'''


def files_windows(theme, size=BIG, **more):
    """Files, empty, with the line about Explorer where the Mac's is about the Finder."""
    height = size[1] - 40
    inside = r12.files_page((size[0], height + 16), 'empty')
    line = t('Or right-click a file in Explorer, then Send to, SyncBridge', 13, 19, None, 'margin-top:10px;padding:0 14px;opacity:.85;text-align:center')
    return windows_window('Files', inside.replace(r12.CHOOSE, r12.CHOOSE + line), theme, size, **more)


def taskbar(theme, inside, width=400, height=250, hidden=False):
    """The bottom right corner of a Windows 11 desktop: the taskbar is 48 high, with the tray beside the clock."""
    dark = theme is DARK
    wall, bar, ink = ('#2B2640', '#1C1C1CF2', '#FFFFFF') if dark else ('#B9AEE0', '#F3F3F3F2', '#1A1A1A')
    chevron = f'<svg width="10" height="6" viewBox="0 0 10 6" fill="none" stroke="{ink}" stroke-width="1.2"><path d="M1 5L5 1L9 5"/></svg>'
    icon = '' if hidden else f'<span style="width:24px;height:24px;display:flex;align-items:center;justify-content:center">{r12.MARK(ink, 16)}</span>'
    tray = f'<div style="position:absolute;left:0;right:0;bottom:0;height:48px;background:{bar};display:flex;align-items:center;justify-content:flex-end;gap:10px;padding-right:14px;color:{ink};font-size:12px;line-height:16px"><span style="width:24px;display:flex;justify-content:center">{chevron}</span>{icon}<span style="text-align:right;margin-left:4px">16:20<br>27/12/2026</span></div>'
    return f'<div class="w new" style="display:block;width:{width}px;height:{height}px;border-radius:8px;{SEGOE};{variables(theme)};background:{wall};color:{V("text")}">{inside}{tray}</div>'


def windows_menu(theme, *lines):
    """The tray icon's menu as Windows 11 draws a context menu: corners of 8, lines 32 high, 14 on 20."""
    dark = theme is DARK
    back, ink, dim, rule = ('#2C2C2C', '#FFFFFF', '#FFFFFF5D', '#FFFFFF15') if dark else ('#F9F9F9', '#1A1A1AE4', '#0000005C', '#0000000F')
    drawn = ''
    for words in lines:
        if words == '-':
            drawn += f'<i style="display:block;height:1px;margin:3px 0;background:{rule}"></i>'
        else:
            drawn += f'<div style="height:32px;padding:0 12px;border-radius:4px;display:flex;align-items:center;white-space:nowrap;color:{dim if words.startswith(" ") else ink}">{words.strip()}</div>'
    tall = 32 * len([w for w in lines if w != '-']) + 7 * lines.count('-') + 10
    panel = f'<div style="position:absolute;right:44px;bottom:56px;min-width:220px;padding:4px;border-radius:8px;background:{back};box-shadow:0 0 0 1px #00000026,0 8px 16px #00000036;font-size:14px;line-height:20px">{drawn}</div>'
    return taskbar(theme, panel, 400, tall + 48 + 28)


def windows_bubble(theme, inside, height=210, hidden=False):
    """The app's own bubble on Windows: above the tray, 12 from the edges, corners of 8, and no tail, because Windows' own flyouts have none."""
    card = f'<div style="position:absolute;right:12px;bottom:60px;width:320px;border-radius:8px;border:1px solid {V("line")};background:{V("raised")};padding:14px;box-shadow:0 8px 16px #00000024">{inside}</div>'
    return taskbar(theme, card, 400, height, hidden)


def toast(theme, title, words, *answers, height=236):
    """A Windows toast: the system draws it, with the app's name and icon on top."""
    dark = theme is DARK
    back, ink, soft, knob, edge = ('#2B2B2BF5', '#FFFFFF', '#FFFFFFC8', '#FFFFFF10', '#FFFFFF18') if dark else ('#F3F3F3F5', '#1A1A1AE4', '#0000009E', '#FFFFFFB3', '#0000000F')
    buttons = f'<div style="margin-top:14px;display:flex;gap:8px">{"".join(f"""<span style="flex:1;height:32px;border-radius:4px;display:flex;align-items:center;justify-content:center;background:{knob};border:1px solid {edge}">{words_}</span>""" for words_ in answers)}</div>' if answers else ''
    card = f'<div style="position:absolute;right:12px;bottom:60px;width:364px;padding:14px 16px 16px;border-radius:8px;background:{back};box-shadow:0 0 0 1px #00000026,0 8px 16px #00000036;font-size:14px;line-height:20px;color:{ink}"><div style="display:flex;align-items:center;gap:8px;font-size:12px;line-height:16px;color:{soft}">{APP()}<span style="flex:1">SyncBridge</span><span style="letter-spacing:1px">···</span><span style="font-size:14px">✕</span></div><div style="margin-top:10px;font-weight:600">{title}</div><div style="color:{soft}">{words}</div>{buttons}</div>'
    return taskbar(theme, card, 400, height)


COUNTERPARTS = (
    ('The menu bar icon, clicked for its menu', 'The tray icon, beside the clock. Windows puts a new icon in the overflow behind the arrow, until the person drags it out. A click opens the big window, a right-click opens the menu', 'MS tray'),
    ('The bubble under the menu bar icon', 'The same bubble above the tray, without a tail. If the icon is in the overflow it still comes up there, so it doesn’t depend on the icon', 'MS tray'),
    ('The Mac’s own notifications: alerts, and the phone’s low battery', 'Windows toasts, bottom right, kept in the notification centre. “Do not disturb” holds them back, and the app isn’t told', 'MS toast'),
    ('The Dock icon while the window is open', 'The taskbar button while the window is open. Closing the window keeps SyncBridge in the tray', ''),
    ('“Send to phone” in the Finder’s right-click menu', '“Send to”, then “SyncBridge”, in Explorer’s right-click menu: a shortcut in the person’s Send to folder, which needs no installer rights. On Windows 11 it’s one step down, under “Show more options”. A place in the first menu needs the app to be packaged', ''),
    ('“Open With”', '“Open with”, the same', ''),
    ('“SyncBridge” in the Share menu', 'None, unless the app is packaged for the Store’s kind of install. Windows only lists such apps under Share', ''),
    ('Dropping files on the Dock icon', 'None. Holding files over the taskbar button brings the window forward, and then they’re dropped on the window', ''),
    ('“Open when the Mac starts”', '“Open when Windows starts”: an entry among the person’s start-up apps. They can switch it off in Settings, Apps, Startup, and the app can read that and open that page', ''),
    ('macOS asks about the local network', 'Windows Firewall asks once, when SyncBridge first listens: “allow on private networks”. On a network marked Public nothing gets in. The line opens the network’s page', ''),
    ('macOS asks about notifications. Banners can be off', 'Nothing is asked: they’re on until the person switches them off in Settings, System, Notifications. The line opens that page', 'MS toast'),
    ('Accessibility, for the remote', 'Nothing to allow. Windows lets a program move the pointer and type. It can’t reach a window that runs as administrator, or the sign-in screen, and the Remote screen has to say that in one sentence', ''),
    ('The window’s three buttons at the top left, and the bar at the top of the screen with “Settings…”', 'Three buttons at the top right. There’s no bar at the top of the screen, so the keys stay the only shortcut: Ctrl with 1 to 4 and comma', 'MS titlebar'),
    ('“Quit SyncBridge”, Cmd and Q', 'Windows programs say “Exit”, and Alt with F4 closes a window. Which word is yours to choose', 'NNg standards'),
    ('Settings pages opened by the app', 'The same: Windows has an address for each page of Settings', ''),
    ('Light or dark follows the Mac', 'Follows Windows’ app mode. The app keeps its own violet and doesn’t take Windows’ accent colour', ''),
    ('“Saved in Downloads/SyncBridge”', 'The same folder, in the person’s Downloads', ''),
)


def counterparts():
    rows = ''.join(f'<tr><td>{mac}</td><td>{windows}</td><td>{SOURCES[source].split(":")[0] if source else ""}</td></tr>' for mac, windows, source in COUNTERPARTS)
    USED.extend(source for *_, source in COUNTERPARTS if source and source not in USED)
    return f'<table class="words wide"><tr><th>On the Mac</th><th>On Windows</th><th>Guidance</th></tr>{rows}</table>'


# ---- The page ----

CSS = r12.CSS + '''
.states{border-collapse:collapse;margin-top:8px}.states th{font-size:13px;font-weight:600;text-align:left;padding:6px 16px 6px 0}.states td{padding:8px 16px 8px 0;vertical-align:middle;border-top:1px solid #1D183322}
.states td.says{width:250px;font-size:14px;line-height:1.4;color:#3B3558}.states .w{box-shadow:0 0 0 1px #1D183326}
.words.wide td{max-width:430px;vertical-align:top}.ask{max-width:80ch;margin-top:14px;padding-left:18px}.ask li{margin-bottom:8px;color:#3B3558}.ask b{color:#1D1833;font-weight:600}
.note{max-width:80ch;margin-top:14px;color:#3B3558}.duo{display:flex;gap:24px;align-items:flex-start}'''


def shot(body, caption, source, label='', zoom=.7):
    label = f'<b>{label}.</b> ' if label else ''
    return f'<figure><div class="fit" style="zoom:{zoom}">{body}</div><figcaption>{label}{caption}{source}</figcaption></figure>'


def both(draw, caption, source, zoom=.7):
    """The same picture in light and in dark. The words are under the light one."""
    return f'<div class="duo">{shot(draw(LIGHT), caption, source, "Light", zoom)}{shot(draw(DARK), "", source, "Dark", zoom)}</div>'


def real(draw, caption, source):
    return both(draw, caption, source, 1)


def section(title, words, *shots, after=''):
    return f'<section><h2>{title}</h2><p>{words}</p><div class="wall">{"".join(shots)}</div>{after}</section>'


def questions(*asked):
    return '<ol class="ask">' + ''.join(f'<li><b>{what}</b> {rest}</li>' for what, rest in asked) + '</ol>'


def pairs():
    """Every new pair of colours in these pictures, worked out with the WCAG formula."""
    def flat(theme, name, behind):
        color = theme[name]
        return over(color[:7], behind, int(color[7:], 16) / 255) if len(color) == 9 else color
    rows = []
    for look, theme in LOOKS:
        for what, front, back, on, needs in (
                ('A picture’s words on the phone’s card', 'text', 'from_phone', None, 4.5), ('Its second line there', 'muted', 'from_phone', None, 4.5), ('Its second line on this computer’s card', 'muted', 'from_here', None, 4.5),
                ('“Send as a file” and “Open on my phone” on this computer’s card', 'text', 'round', 'from_here', 4.5), ('The same when it can’t be pressed', 'disabled', 'round', 'from_here', None),
                ('The line that fills, against its track on a card', 'accent', 'round', 'from_here', 3), ('“Ring my phone” in the sidebar', 'text', 'selected', 'frame', 4.5), ('The same when it can’t be pressed', 'disabled', 'selected', 'frame', None),
                ('“Stop ringing”', 'on_accent', 'fill', None, 4.5), ('A low battery in the danger colour, in the sidebar', 'danger', 'frame', None, 4.5), ('The cross on a row of Alerts', 'text', 'pane', None, 3),
                ('The cross when it can’t be pressed', 'disabled', 'pane', None, None), ('“Closed here and on (phone)”', 'muted', 'pane', None, 4.5), ('“In use, with the pointer spot”', 'accent', 'pane', None, 4.5)):
            behind = flat(theme, back, theme[on]) if on else theme[back]
            color = {'on_accent': '#FFFFFF'}.get(front) or flat(theme, front, behind)
            reaches = contrast(color, behind)
            rows.append((what, look.lower(), f'<span class="chip {"fails" if needs and reaches < needs else ""}" style="background:{behind};color:{color}">{reaches:.1f}</span>', needs or 'Nothing: it can’t be pressed'))
    for name, (back, *_rest) in SLIDES.items():
        rows.append((f'The spot’s ring on a {name} slide: its violet, its white edges', '', f'<span class="chip" style="background:{back};color:{VIOLET}">{contrast(VIOLET, back):.1f}</span><span class="chip" style="background:{back};color:#fff">{contrast("#FFFFFF", back):.1f}</span>', '3, by one of the two'))
    return r12.phone11.table(('What', 'Look', 'Contrast', 'Needs'), rows)


def page():
    w = window
    clipboard = lambda cards, theme, size=BIG, **more: w('Clipboard', clipboard_page(cards, more.pop('grey', '')), theme, size, **more)
    here_menu = lambda theme, *new: menu(theme, f' {PHONE} is here', 'Send files…', *new, '-', 'Open SyncBridge', '-', 'Quit SyncBridge')
    away_card = grey_card(f'{PHONE} is away', 'What you copy now isn’t sent. Nothing is kept for later.')
    ringing = says('device-mobile', f'{PHONE} is ringing', 'It stops by itself after a minute') + f'<div style="margin-top:12px;display:flex">{button("Stop ringing", "main", wide=True)}</div>'
    could_not = says('device-mobile', f'{PHONE} couldn’t ring', 'It’s on a call', CROSS)
    parts = [
        section('1. Pictures on the clipboard', f'A picture that’s copied goes across like text, up to 5 MB. In the list it’s a card like the others, led by a small preview: what it is and how big, where it came from and when, and the one thing to do with it. The last line under the list no longer says “text”, and the empty screen’s line becomes “Text, links and pictures. {PHONE} sends while SyncBridge is open on it”.',
                both(lambda theme: clipboard(clips(), theme), 'Pictures between text. The preview is 48 square, cut to fill, so every card keeps the same places for the same things. A preview lets someone tell two screenshots apart, which a size can’t.', by('NNg recognise', 'NNg standards')),
                shot(clipboard(clips(), LIGHT, SMALL), 'At the smallest window, 760 by 640.', by('NNg recognise'), 'Light'),
                shot(clipboard(clips(True), LIGHT), 'The other way: a preview 96 high, above the words. It shows more of the picture, and a card with one is three times as tall.', by('NNg recognise'), 'Light'),
                shot(clipboard((clip(False, 'Picture, 640 KB', 'From this computer, 2 min ago', CANNOT_SEND, picture=SCREEN), *clips()[:2]), LIGHT, away=True, grey=away_card), 'Away: the grey card is on top, as today, and sending can’t be pressed.', by('NNg status'), 'Light'),
                after='<h3 style="margin-top:28px;font-size:15px">Every state of a picture’s card, at its real size</h3>' + states(PICTURE_STATES, 420) + by('NNg status', 'NNg time', 'NNg errors', 'WCAG 1.4.3')
                + questions(('The preview: 48 square in the row, or 96 high above the words?', 'I’d take 48: the list stays a list, and a list’s rows keep one shape (Nielsen Norman Group, heuristics 4 and 6).'),
                            ('Is “Send as a file” the right way on for a picture over 5 MB?', 'I’d say yes: an error should offer the way on (heuristic 9). The other way is only to say that it’s too big.'))),
        section('2. A link opens on the other device', 'The phone offers a web address, and this computer asks before it opens anything, the way it asks about a file: nothing arrives without a yes. The question is in the bubble under the menu bar icon, or under the slot when the big window is in front on Files. The answers are “No thanks” and “Open”. The question names the site and the whole address is under it, never a page’s title, so the place it leads to can be read. The words are the phone’s. Only web addresses are offered at all.',
                real(lambda theme: bubble(theme, asks('link', LINK_ASKS, 'Open', ADDRESS)), 'The question in the bubble. It’s built like the remote’s: the drawing, the question, the whole address under it, the two answers. Neither has the keyboard by itself.', by('HIG alerts', 'NNg prevent', 'WCAG 2.1.1')),
                both(files_asking, 'The same question in the big window, under the slot, where a file’s and the remote’s are. A long address wraps, and its start is never cut.', by('NNg standards', 'HIG alerts')),
                real(lambda theme: here_menu(theme, f'Open {HOST} on my phone'), 'Offering one from here: a line in the icon’s menu, for the web address that’s on this computer’s clipboard. It names the site, so it’s plain what goes.', by('HIG menus', 'NNg recognise')),
                real(lambda theme: here_menu(theme, ' Open a copied link on my phone'), 'With no web address copied, the line is dimmed and stays in its place.', by('HIG menus')),
                real(lambda theme: menu(theme, f' {PHONE} is away', 'Send files…', f' Open {HOST} on my phone', '-', 'Open SyncBridge', '-', 'Quit SyncBridge'), 'Away: dimmed too. Nothing is kept for later.', by('HIG menus')),
                real(lambda theme: bubble(theme, says('link', HOST, f'Asked. Look at {PHONE}')), 'After the menu’s line, the bubble says how it’s going, because there may be no window to say it. Waiting.', by('NNg status')),
                real(lambda theme: bubble(theme, says('link', HOST, f'It opened on {PHONE}')), 'Yes. It closes after 4 seconds, as it does after a file was saved.', by('NNg status')),
                real(lambda theme: bubble(theme, says('link', HOST, f'{PHONE} said no thanks. The link wasn’t opened.', CROSS)), 'No. It stays until its cross is clicked, as what went wrong with a file does.', by('NNg status', 'NNg errors')),
                after='<h3 style="margin-top:28px;font-size:15px">On Clipboard: a card that is a web address</h3>' + states(LINK_STATES, 560) + by('NNg status', 'NNg standards', 'WCAG 1.4.3')
                + questions(('Does choosing the line in the menu bring up the bubble with how it went?', 'I’d say yes: someone who clicked has to see that it was taken (heuristic 1). The other way is silence, and looking at the phone.'),
                            ('The menu’s line: with the site’s name, or always “Open the copied link on my phone”?', 'I’d name the site, so it’s recognised before it goes (heuristic 6).'),
                            ('Also “SyncBridge” in the Share menu of Safari and other browsers?', 'I’d say yes, later: sharing is where a page is sent from. It isn’t drawn here, because the extension only takes files today.'))),
        section('3. Ring my phone', 'For a phone that’s somewhere in the room. It’s a line in the icon’s menu, and a button in the big window under the phone, because the menu bar icon can be hidden by macOS and nothing may depend on it alone. Under the phone is where the phone’s own things already are: its name, its battery, “Disconnect”. The other place would be Settings, which is for what’s set once, not for what’s needed in a hurry.',
                real(lambda theme: here_menu(theme, 'Ring my phone'), 'In the menu.', by('HIG menubar', 'HIG menus')),
                real(lambda theme: menu(theme, f' {PHONE} is ringing', 'Stop ringing', 'Send files…', '-', 'Open SyncBridge', '-', 'Quit SyncBridge'), 'While it rings: the first line says so, and the same place stops it.', by('NNg status', 'NNg control', 'WCAG 1.4.2')),
                real(lambda theme: menu(theme, f' {PHONE} is away', 'Send files…', ' Ring my phone', '-', 'Open SyncBridge', '-', 'Quit SyncBridge'), 'Away, or a phone that can’t: dimmed, in its place.', by('HIG menus')),
                real(lambda theme: bubble(theme, ringing), 'Started from the menu, the bubble says that it’s ringing and stops it. Someone who can’t hear the phone has to know whether it rang at all.', by('NNg status', 'NNg control', 'WCAG 1.4.2')),
                real(lambda theme: bubble(theme, could_not), 'The phone answered that it can’t, with its reason. It stays until its cross is clicked. The reason here is made up: the phone gives the real one.', by('NNg errors')),
                both(lambda theme: w('Remote', remote_page(), theme, SMALL, phone=device(ring='rest')), 'In the window, at the smallest size, 760 by 640: the phone’s block is 36 taller, and the four rows and Settings still fit under it.', by('HIG menubar', 'NNg standards')),
                *(real(lambda theme, phone=phone: sidebar(theme, **phone), what, by('NNg status', 'NNg control', 'WCAG 2.5.8')) for what, phone in RING_STATES),
                after='<h3 style="margin-top:28px;font-size:15px">The other place: a line in Settings</h3>' + states((('In the group about the phone', settings_ring),), 560, pad='0 24px 4px') + by('HIG settings')
                + questions(('In the window: under the phone, or a line in Settings?', 'I’d put it under the phone: it’s needed in the moment, and Settings is for what’s set once (Apple HIG, Settings). “Disconnect” stays the same button in the same place, and asks first, so a slip costs nothing (Nielsen Norman Group, confirmation dialogs).'),
                            ('Does the bubble come up when ringing was started from the menu?', 'I’d say yes, for the same reason as for a link (heuristic 1), and because sound has to have a stop within reach (WCAG 1.4.2).'),
                            ('“Ring my phone”, or “Ring (name)”?', 'I’d keep your words. There’s only ever one phone.'))),
        section('4. The phone’s battery is low', 'One notification of this computer’s own, when the phone falls to 15% and isn’t charging. It comes once, and not again until the phone has been charged past that. macOS draws it, so only the words are ours. It needs the same permission as alerts do, and Permissions already has that line.',
                real(lambda theme: notification(theme, f'{PHONE} is at 15%', 'It isn’t charging.'), 'The words: the phone’s real name and the number, then the one fact that makes it matter.', by('HIG notify')),
                after='<h3 style="margin-top:28px;font-size:15px">The line under the phone’s name</h3>'
                + f'<table class="states"><tr><th>What</th><th>Light</th><th>Dark, set B</th></tr>{"".join(f"<tr><td class=says>{what}</td>" + "".join(f"<td>{piece(theme, device(drawn=False, **phone), 244, "frame", "6px 0 14px")}</td>" for _, theme in LOOKS) + "</tr>" for what, phone in (("As built: the small battery is nearly empty and the number says the rest", dict(power=(15, False))), ("The other way: at 15% or less and not charging, the battery and its number take the danger colour", dict(power=(15, False), red=True)), ("Charging again, it’s as it was", dict(power=(15, True)))))}</table>' + by('WCAG 1.4.1', 'WCAG 1.4.3', 'NNg status')
                + questions(('Does the line in the sidebar turn red when the phone is low?', 'I’d say yes: the notification passes, and the sidebar is where the state stays (heuristic 1). The number and the drawn battery carry it too, so red isn’t the only sign (WCAG 1.4.1).'),)),
        section('5. The pointer spot for slides', 'While the phone has it on, something is drawn around the pointer on this computer’s screen, so a room can follow it. It’s centred on the pointer’s tip and moves with it without delay. It comes and goes with a 150 ms fade, also under “Reduce motion”, and it’s gone the moment the phone lets go or the remote stops. It takes no clicks: what’s under it works as before.',
                shot(slide('light', 'ring'), 'A ring 72 across, 4 thick, in the app’s violet between two white edges. Nothing under it is covered.', by('WCAG 1.4.11', 'WCAG C40'), 'A ring, on a light slide', 1),
                shot(slide('dark', 'ring'), 'On black the violet alone is under 3:1. The white edges carry it.', by('WCAG C40'), 'On a dark slide', 1),
                shot(slide('violet', 'ring'), 'On a slide of its own colour, the same.', by('WCAG C40'), 'On a violet slide', 1),
                shot(slide('light', 'light'), 'The other way: the rest of the screen dims by half, and a circle 140 across stays clear. It points harder, and it changes how the whole slide looks.', by('WCAG 1.4.11'), 'A spotlight, on a light slide', 1),
                shot(slide('dark', 'light'), 'On a dark slide the dimming hardly shows, so the spotlight is weakest where slides are darkest.', by('WCAG 1.4.11'), 'On a dark slide', 1),
                both(lambda theme: w('Remote', remote_page(True), theme), 'Where the Remote screen says it: the line that says “In use” says so, and the pointer in the drawing has the ring.', by('NNg status')),
                after=questions(('A ring, or a spotlight?', 'I’d take the ring: it hides nothing, it reads on any slide (WCAG technique C40), and the slide keeps its colours.'),)),
        section('6. Alerts: closing one here closes it on the phone', 'Every row gets a cross at its end. The line under the list says what it does, before anyone presses it, because it reaches another device and can’t be taken back. “Clear” stays what it is: it empties this list and leaves the phone alone.',
                both(lambda theme: w('Alerts', alerts_page(), theme, count=''), 'The list. The cross is 26 across, always there, and reached with Tab.', by('NNg prevent', 'WCAG 2.1.1', 'WCAG 2.5.8')),
                both(lambda theme: w('Alerts', alerts_page(away=True), theme, away=True, count=''), 'Away: the crosses are dimmed. The bin still empties the list.', by('NNg status')),
                after='<h3 style="margin-top:28px;font-size:15px">One row, in every state</h3>' + states(ALERT_STATES, 500, pad='4px 8px') + by('NNg status', 'NNg prevent', 'WCAG 1.4.11')
                + f'<p class="note"><b>Closing one in the system’s notification centre.</b> It can count: macOS, Windows and the Linux desktops each tell an app when a person closes its notification by hand, and say so apart from one that only timed out. Whether SyncBridge can hear that through what it’s built on is not checked.</p>'
                + questions(('After the cross: does the row just leave, or say “Closed here and on (phone)” for 2 seconds first?', 'I’d let it leave. A row already leaves that way when it’s closed on the phone, and the line under the list has said what the cross does (heuristic 4).'),
                            ('Does closing one in the notification centre close it on the phone too?', 'I’d say yes, for one closed by hand, and never for a banner that only went away. Closing should mean the same wherever it’s done (heuristic 4). What it costs: someone who sweeps banners aside to get on with work clears their phone as well. If that worries you, say no, and only the cross in the app counts.'),
                            ('Should “Clear” close them all on the phone too?', 'I’d say no. One click that empties another device is the slip to prevent (heuristic 5).'))),
        section('7. On Windows', 'SyncBridge on Windows 11 is the same app: its own colours, drawings and controls. What changes is what Windows owns: the bar on top with its three buttons at the right, corners of 8, the tray at the bottom right, and the font. Segoe UI Variable isn’t on this Mac, so these pictures show this computer’s font in its place. Nothing here has run on Windows.',
                both(lambda theme: files_windows(theme), 'The big window. The app’s lilac runs up into the bar, so the sidebar and the bar are one surface. The app’s mark and name are at the left, where Windows puts them. The pane on the left with a word and an icon for each place, and Settings at its end, is already how Windows apps are laid out.', by('MS titlebar', 'MS geometry', 'MS nav', 'MS type')),
                shot(files_windows(LIGHT, own_bar=False), 'The other way: the bar that Windows draws by itself, in Windows’ own grey.', by('MS titlebar'), 'Light'),
                real(lambda theme: windows_menu(theme, f' {PHONE} is here', 'Send files…', '-', 'Open SyncBridge', '-', 'Quit SyncBridge'), 'The tray icon’s menu, on a right-click. The same lines in the same order, drawn the way Windows draws a menu.', by('MS tray', 'MS menu', 'MS geometry', 'MS type')),
                real(lambda theme: windows_bubble(theme, r12.FILE_ASKS), 'The bubble, above the tray. It’s the app’s own, as on the Mac, so a question looks and works the same on every computer and nothing can hold it back.', by('MS tray', 'MS geometry', 'NNg standards')),
                real(lambda theme: windows_bubble(theme, r12.FILE_ASKS, hidden=True), 'With the icon in the overflow, where Windows puts it at first: the bubble comes up in the same place.', by('MS tray')),
                real(lambda theme: toast(theme, 'Harbour at sunset.jpg', f'3.8 MB from {PHONE}', 'No thanks', 'Take it'), 'The other way: the question as a toast that Windows draws. It’s in Windows’ look and stays in the notification centre, but “Do not disturb” holds it back while the phone waits for an answer.', by('MS toast')),
                real(lambda theme: toast(theme, f'{PHONE} is at 15%', 'It isn’t charging.', height=180), 'The phone’s low battery, which is a notification on every system.', by('MS toast', 'HIG notify')),
                after='<h3 style="margin-top:28px;font-size:15px">What each thing on the Mac is on Windows</h3>' + counterparts() + '<p class="note">The right-hand column is from Microsoft’s pages as I know them. None of it was tried, and each line has to be before it’s built.</p>'
                + questions(('The bar on top: the app’s lilac, or Windows’ own?', 'I’d take the lilac: Microsoft lets an app draw into the bar, and the window then looks like SyncBridge on every system.'),
                            ('A question about a file: the app’s bubble, or a Windows toast?', 'I’d keep the bubble: a toast can be held back by “Do not disturb”, and then a file waits unseen. Toasts stay for alerts and the low battery, where being held back is what the person asked for.'),
                            ('Text sizes: the app’s own, 13 on 16, or Windows’ 14 on 20?', 'I’d take Windows’ sizes on Windows, as the Mac’s are taken on the Mac (Microsoft, Typography). Every row gets a little taller. These pictures are drawn at the app’s own.'),
                            ('“Quit SyncBridge” or “Exit SyncBridge” on Windows?', 'I’d say “Exit”: it’s the word Windows programs use (heuristic 4). It’s the one place where the two systems would word a thing differently.'),
                            ('A click on the tray icon: the big window, with the menu on a right-click?', 'I’d say yes. That’s how Windows’ tray works, and it’s the reverse of the Mac.'))),
        '<section><h2>Contrast of what these pictures add</h2><p>Words need 4.5, the parts of controls 3. A control that can’t be pressed needn’t reach either (WCAG 1.4.3). Two of those are under 4.5 in the dark, which the app’s own test doesn’t allow elsewhere: whoever builds them should know.</p>' + pairs() + '</section>',
    ]
    used = ''.join(f'<li>{SOURCES[key]}</li>' for key in SOURCES if key in USED)
    return f'''<!DOCTYPE html><html lang="en"><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><title>SyncBridge on the computer: round thirteen, for approval</title><style>{CSS}</style><body>
<h1>Round thirteen, the computer</h1><p class="lead">Pictures only. The app stays as it is until you say yes. Each screen is as it was built from round twelve, with only the new thing added, in light and in dark. Windows are the size the app opens at, 900 by 680, unless it says otherwise, and small things are at their real size. Under each picture is the guidance it follows. Where two ways are reasonable both are drawn, and the questions at the end of each part are yours. Names, pictures and messages are made up.</p>{"".join(parts)}
<section><h2>The guidance, in a sentence each</h2><p>Named from the published pages as I know them. I didn’t open them again for this round.</p><ul class="ask">{used}</ul></section></body></html>'''


if __name__ == '__main__':
    open(os.path.join(here, 'round13.html'), 'w').write(page())
