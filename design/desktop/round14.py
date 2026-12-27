"""Round fourteen of the desktop app, as pictures to approve before the app changes: SyncBridge living
under its icon. The owner asked on 2026-12-27 for an app that starts without a window and is used from
a panel under the menu bar or tray icon. What exists is drawn as it was built (rust/crates/desktop/src),
and the panel is drawn in the app's own colours, type and controls, in light and in dark set B. Where two
ways are reasonable both are drawn, and the caption says what the choice is. Under each picture: the
published guidance it follows. Writes round14.html, and only that. Run: python3 round14.py"""
import importlib.util
import os
import sys

here = os.path.dirname(os.path.abspath(__file__))

# Round thirteen has the bubble, the menus, the Windows corner and the page's style, and round twelve under it.
sys.dont_write_bytecode = True
spec = importlib.util.spec_from_file_location('round13', os.path.join(here, 'round13.py'))
r13 = importlib.util.module_from_spec(spec)
spec.loader.exec_module(r13)
r12 = r13.r12
V, variables, mix, t, ic, art, button, toggle, contrast, over = r13.V, r13.variables, r13.mix, r13.t, r13.ic, r13.art, r13.button, r13.toggle, r13.contrast, r13.over
PHONE, SHORT, DARK, LOOKS = r13.PHONE, r13.SHORT, r13.DARK, r13.LOOKS
shot, real, section, questions, states, by = r13.shot, r13.real, r13.section, r13.questions, r13.states, r13.by

# The guidance this round adds, said in my words from the published pages as I know them.
r13.SOURCES.update({
    'HIG extras': 'Apple HIG, The menu bar, menu bar extras: a click shows a menu, and a popover only when what’s offered is too much for a menu. The system may hide the icon, so nothing may depend on it alone',
    'HIG popovers': 'Apple HIG, Popovers: it points at what opened it, holds a small amount, closes when the person clicks elsewhere, and doesn’t jump in size',
    'HIG tabs': 'Apple HIG, Tab views: a row of tabs switches between parts of equal rank, each with a short name, and what’s in a part only acts on that part',
    'HIG drag': 'Apple HIG, Drag and drop: show where a thing can be dropped',
    'HIG launch': 'Apple HIG, Launching: start people where they can act, and ask for what’s needed at that moment',
    'NNg icons': 'Nielsen Norman Group, icon usability: an icon without a word is guessed at, so give it one',
    'NNg onboard': 'Nielsen Norman Group, onboarding: one hint in its place, once, at the moment it’s needed, beats a tour',
    'MS flyout': 'Microsoft, Flyouts: a light panel beside what opened it, which closes on a click elsewhere or Esc',
    'APG tabs': 'W3C, ARIA Authoring Practices, Tabs: the row is one stop for the Tab key, the arrow keys move along it, and Tab goes on into the part',
    'WCAG 2.1.2': 'WCAG 2.2, 2.1.2: the keyboard can always get out again',
    'WCAG 2.4.3': 'WCAG 2.2, 2.4.3: the keyboard goes through things in an order that makes sense, and comes back to where it was',
    'WCAG 2.4.7': 'WCAG 2.2, 2.4.7: it shows where the keyboard is',
    'WCAG 4.1.2': 'WCAG 2.2, 4.1.2: every control has a name, a kind and a state that a screen reader can say',
    'WCAG 1.4.13': 'WCAG 2.2, 1.4.13: what appears on hover or focus can be dismissed, and stays while it’s pointed at',
    'FD tray': 'freedesktop.org, StatusNotifierItem: a tray icon has a tooltip, reports a click, and has a menu of plain lines that the desktop draws: words, ticks, separators and submenus',
    'FD autostart': 'freedesktop.org, Desktop Application Autostart: a desktop entry in the person’s autostart folder starts a program with their desktop session, on every desktop that follows it',
    'Wayland': 'Wayland, xdg-shell: a program can’t say where on the screen its window goes',
    'systemd': 'systemd, graphical-session.target: a user service that needs the desktop has to be tied to it, or it starts too early',
})

# ---- The panel: the bubble under the icon, grown ----

PARTS = (('files', 'Files'), ('clipboard', 'Clipboard'), ('notifications', 'Alerts'), ('trackpad', 'Remote'))
HEADS = {
    'here': (PHONE, f'{r13.battery(82, "muted")}82%, charging'),
    'looking': (f'Looking for {PHONE}', 'It connects by itself'),
    'away': (f'{PHONE} is away', 'Nothing is kept for later'),
    'in use': (PHONE, f'{ic("trackpad", 14, V("accent"))}<span style="color:{V("accent")}">In use</span>'),
    'ringing': (PHONE, 'Ringing'),
}


def small_phone(lit=True):
    """The phone from the sidebar, small. Lit while it's here, dim while it isn't: the state without reading."""
    return f'<span style="flex:none;width:24px;height:44px;padding:2px;border:2px solid {V("frame_text")};border-radius:8px;{"" if lit else "opacity:.4"}"><i style="display:block;height:100%;border-radius:4px;background:{V("device")}"></i></span>'


def head(state='here'):
    """Which phone, and how things stand with it, in the sidebar's words. "Ring my phone" is where it is in the big window: with the phone."""
    name, line = HEADS[state]
    can_ring = state in ('here', 'in use')
    ring = button('Stop ringing', 'main') if state == 'ringing' else button('Ring my phone', extra='' if can_ring else f'color:{V("disabled")}')
    return f'''<div style="display:flex;align-items:center;gap:12px">{small_phone(state in ("here", "in use", "ringing"))}<div style="flex:1;min-width:0">{t(name, 15, 20, "text" if can_ring or state == "ringing" else "muted", SHORT)}
<div style="margin-top:2px;display:flex;align-items:center;gap:8px"><div style="flex:1;min-width:0;display:flex;align-items:center;gap:6px;font-size:12px;line-height:16px;white-space:nowrap;overflow:hidden;color:{V("muted")}">{line}</div>{ring}</div></div></div>'''


def tabs(chosen, worded=True, focus=None, tip=None):
    """The row that switches between the parts: the sidebar's four, with the sidebar's icons. The chosen one is tinted
    and its icon is violet, as the chosen row is in the sidebar."""
    drawn = ''
    for name, words in PARTS:
        is_chosen, color = words == chosen, 'accent' if words == chosen else 'muted'
        ring = f'outline:2px solid {V("accent")};outline-offset:-2px;' if words == focus else ''
        hint = f'<span style="position:absolute;left:50%;top:{54 if worded else 42}px;transform:translateX(-50%);z-index:3;padding:4px 8px;border-radius:6px;white-space:nowrap;font-size:12px;line-height:15px;background:{V("text")};color:{V("raised")}">{words}</span>' if words == tip else ''
        word = t(words, 12, 15, 'text' if is_chosen else 'muted') if worded else ''
        drawn += f'<span title="{words}" style="position:relative;flex:1;height:{48 if worded else 36}px;border-radius:8px;display:flex;flex-direction:column;align-items:center;justify-content:center;gap:2px;{ring}background:{mix("accent", 12) if is_chosen else "none"}">{ic(name, 20, V(color))}{word}{hint}</span>'
    return f'<div style="margin-top:12px;display:flex;gap:4px">{drawn}</div>'


def foot():
    """Settings and Quit at the bottom, and the way to the big window, which opens on the part that's chosen."""
    return f'<div style="margin-top:12px;padding-top:12px;border-top:1px solid {V("line")};display:flex;gap:8px">{button("Open SyncBridge", extra="flex:1")}{button("Settings")}{button("Quit")}</div>'


def panel(part, state='here', chosen='Files', above='', only='', **row):
    """Everything in the panel, top to bottom. `above` is a question, which comes before the row of icons.
    `only` takes the place of the row and the part."""
    middle = only or tabs(chosen, **row) + f'<div style="height:232px;padding-top:12px;display:flex;flex-direction:column;overflow:hidden">{part}</div>'
    return head(state) + above + middle + foot()


def hang(theme, inside):
    """Hanging from the menu bar icon, as the bubble does: 320 wide, raised, a line around it, its tail at the icon."""
    return r13.bubble(theme, inside)


# ---- The parts ----

def line(words, end, extra=''):
    """A switch with its words, as in the header of a screen."""
    return f'<div style="flex:none;min-height:32px;display:flex;align-items:center;gap:12px;{extra}">{t(words, extra="flex:1;min-width:0")}{end}</div>'


def moved(drawing, name, detail, end='', share=None):
    """A file that moved, as the bubble lists one. The words say which way: "It arrived" there, "Saved in" here."""
    bar = f'<i style="display:block;height:4px;margin-top:5px;border-radius:2px;background:{V("control")}"><i style="display:block;height:4px;border-radius:2px;width:{share}%;background:{V("accent")}"></i></i>' if share else ''
    return f'<div style="flex:none;min-height:40px;display:flex;align-items:center;gap:8px">{art(drawing, 26, V("accent"))}<div style="flex:1;min-width:0">{t(name, 13, 16, extra=SHORT)}{t(detail, 12, 15, "muted", SHORT)}{bar}</div>{end}</div>'


SHOW, DONE = button('Show', extra='padding:0 10px'), f'<span title="It arrived" style="width:28px;display:flex;justify-content:center">{ic("check", 16, V("accent"))}</span>'
STOP = f'<span title="Stop" style="width:26px;height:26px;flex:none;border-radius:13px;display:flex;align-items:center;justify-content:center">{ic("close", 14, V("text"))}</span>'


def drop(can_send=True, held=False):
    """The dashed frame is the app's sign for "drop it here". Held over it, it fills, as the big window's does."""
    edge, back = (V('accent'), mix('accent', 12)) if held else (V('accent') if can_send else mix('accent', 30), 'none')
    words = 'Let go to send' if held else 'Drop files here' if can_send else 'Can’t send right now'
    choose = '' if held else button('Choose files', extra='' if can_send else f'color:{V("disabled")}')
    return f'<div style="flex:none;height:48px;padding:0 8px 0 12px;border:2px dashed {edge};border-radius:12px;background:{back};display:flex;align-items:center;gap:12px">{t(words, color="text" if can_send else "muted", extra="flex:1")}{choose}</div>'


def files_part(state=''):
    """`state` is '', 'moving', 'held', 'away', or 'asked' while the newest file is still only a question."""
    first = moved('image', 'Harbour at sunset.jpg', '2.4 MB of 3.8 MB', STOP, share=63) if state == 'moving' else moved('image', 'Harbour at sunset.jpg', 'It arrived', DONE)
    if state == 'asked':
        first = moved('file-text', 'Notes from Friday.txt', 'It arrived', DONE)
    rows = first + moved('file-text', 'Boarding pass.pdf', 'Saved in Downloads/SyncBridge', SHOW) + moved('folder', 'Trip', 'It arrived', DONE)
    return drop(state != 'away', state == 'held') + f'<div style="margin-top:12px;display:flex;flex-direction:column;gap:8px">{rows}</div>'


def small_clip(from_phone, words, about, end, opens=False):
    """A card of Clipboard on one line: the darker one is this computer's."""
    back = V('from_phone' if from_phone else 'from_here')
    more = r13.round_word('Open').replace(V('text'), V('accent')) if opens else ''
    return f'<div style="flex:none;border-radius:10px;padding:7px 8px 7px 12px;display:flex;align-items:center;gap:8px;background:{back}"><div style="flex:1;min-width:0">{t(words, 13, 16, extra=SHORT)}{t(about, 12, 15, "muted", SHORT)}</div>{more}{end}</div>'


def clipboard_part(away=False):
    send = r13.CANNOT_SEND if away else r13.SEND
    cards = small_clip(True, 'Rua da Bica 14, 1200-054 Lisboa', 'From your phone', r13.COPY) + small_clip(False, 'Flight lands 15:55, terminal 1', 'From this computer', send) + small_clip(True, 'museu.example/visit/tickets', 'From your phone', r13.COPY, True)
    return line('Sync the clipboard', toggle(True)) + f'<div style="margin-top:8px;display:flex;flex-direction:column;gap:8px">{cards}</div>'


def small_alert(app, headline, words, when, can_close=True):
    cross = f'<span title="{r13.TIP}" style="width:26px;height:26px;flex:none;border-radius:13px;display:flex;align-items:center;justify-content:center">{ic("close", 14, V("text" if can_close else "disabled"))}</span>'
    return f'<div style="flex:none;min-height:40px;display:flex;align-items:center;gap:10px">{r12.letter(app)}<div style="flex:1;min-width:0">{t(headline, 13, 16, extra=SHORT)}{t(words, 12, 15, "muted", SHORT)}</div>{t(when, 12, 15, "muted", "flex:none")}{cross}</div>'


def alerts_part(away=False):
    rows = ''.join(small_alert(app, headline, words, when.replace(' ago', ''), not away) for app, headline, words, when in r13.ALERTS[:3])
    gone = t(f'{PHONE} is away. Nothing new arrives', 12, 15, 'muted', 'margin-top:4px') if away else ''
    return line('Show alerts on this computer', toggle(True)) + gone + f'<div style="margin-top:8px;display:flex;flex-direction:column;gap:8px">{rows}</div>'


def remote_part(state='allowed'):
    """The switch, how macOS stands, and the drawing of this computer's screen. While the phone is in control, the way to stop it."""
    pointer = f'<div style="position:absolute;left:{"64%" if state == "in use" else "50%"};top:{"34%" if state == "in use" else "50%"};margin:-10px 0 0 -10px">{ic("trackpad", 20, V("accent" if state == "in use" else "frame_text"))}</div>'
    drawing = f'<div style="flex:1;min-height:0;display:flex;align-items:center;justify-content:center">{r12.drawn_laptop(132, state == "in use", pointer)}</div>'
    switch = line(f'Let {PHONE} control this computer', toggle(True))
    if state == 'not yet':
        stands = f'<div style="flex:none;margin-top:4px;display:flex;align-items:center;gap:12px"><div style="flex:1;min-width:0">{r12.state_line(("close", "Not allowed on this Mac yet"))}{t("macOS has to trust SyncBridge first.", 12, 15, "muted", "margin-top:2px")}</div>{button("Continue")}</div>'
        return switch + stands + drawing
    if state == 'in use':
        stop = f'<div style="flex:none;margin-top:4px;display:flex;align-items:center;gap:12px">{t("Or press Esc twice", 12, 15, "muted", "flex:1")}{button("Stop the remote", "main")}</div>'
        return switch + drawing + stop
    return switch + f'<div style="flex:none;margin-top:4px">{r12.state_line(r12.ALLOWED)}</div>' + drawing


def no_phone():
    """Without a phone there's nothing behind the four parts, so they aren't there: nothing shows that wouldn't work."""
    top = f'<div style="display:flex;align-items:center;gap:12px"><span style="flex:none;width:24px;height:44px;border:2px dashed {V("frame_text")};border-radius:8px;opacity:.6"></span><div style="flex:1;min-width:0">{t("No phone yet", 15, 20)}{t("Connecting one takes the code, and the window shows it.", 12, 16, "muted", "margin-top:2px")}</div></div>'
    return top + f'<div style="margin-top:14px;display:flex">{button("Connect a phone", "main", extra="flex:1;min-height:32px")}</div>' + foot()


# ---- Questions ----

def question(inside):
    """A question from the phone, on the phone's own card colour, before everything else in the panel."""
    return f'<div style="margin-top:12px;padding:12px;border-radius:12px;background:{V("from_phone")}">{inside}</div>'


def answers(yes):
    """The bubble's two answers. On a card the quiet one is the card's round fill, as "Open" is."""
    quiet = f'<span class="b wide" style="background:{V("round")};color:{V("text")}">No thanks</span>'
    return f'<div style="margin-top:12px;display:flex;gap:8px">{quiet}{button(yes, "main", wide=True)}</div>'


FILE_ASKS = r12.file_row('image', 'Harbour at sunset.jpg', f'3.8 MB from {PHONE}') + answers('Take it')
REMOTE_ASKS = f'<div style="min-height:36px;display:flex;align-items:center;gap:10px">{art("device-mobile", 30, V("accent"))}{t(f"Let {PHONE} move the pointer, click and type here?", 14, 18, extra="flex:1")}</div>' + answers('Allow')
WAITING = t('1 more is waiting for its answer', 12, 15, 'muted', 'margin-top:8px;text-align:center')

# ---- Living without a window ----

def hint(title, words):
    """Said once from the icon, the first time SyncBridge is there without its window."""
    return f'<div style="min-height:36px;display:flex;align-items:center;gap:10px">{r13.APP(30)}<div style="flex:1;min-width:0">{t(title, 14, 18)}{t(words, 12, 16, "muted")}</div></div><div style="margin-top:12px;display:flex">{button("Got it", wide=True)}</div>'


STILL = 'Click this icon for files, the clipboard, alerts and the remote. Quit is in there too.'


def settings_start(name, means, system='Mac'):
    return r12.group('This computer') + r12.row(name.format(system), means, toggle(True)) + r12.row('Permissions', '4 of 4 allowed', ic('caret', 16, V('muted')))


SHOWS = (
    ('Started with the computer', 'None', 'There, with the panel behind it', 'Not there'),
    ('Opened by hand, with a phone paired', 'The big window', 'There', 'There while the window is open'),
    ('Opened for the first time, or with no phone paired', 'The big window, on its code', 'There', 'There while the window is open'),
    ('The window is closed', 'None', 'There', 'Leaves with the window'),
    ('A question while there’s no window', 'None: the bubble under the icon', 'There', 'Not there'),
    ('macOS has hidden the icon, because the menu bar is full', 'The big window opens for a question', 'Hidden', 'Stays, so there’s a way back'),
)

# ---- Keyboard and screen reader ----

KEYS = (
    ('Open it', 'On a Mac, the system’s own key for the menu bar’s icons (Control with F8), then the arrows to SyncBridge, then Space. On Windows, the Windows key with B, the arrows, Enter. SyncBridge adds no key of its own', '“SyncBridge, Maya’s phone is here, button”'),
    ('Where the keyboard lands', 'On the chosen icon in the row. Never on an answer to a question: a key that was on its way elsewhere must not say yes', '“Files, tab, 1 of 4, selected”'),
    ('Along the row', 'Left and Right move along it and choose as they go. Home and End jump to its ends. The row is one stop for Tab', '“Clipboard, tab, 2 of 4, selected”'),
    ('Into the part and on', 'Tab goes from the row into the chosen part, through its controls in reading order, then to “Open SyncBridge”, “Settings”, “Quit”, and round to “Ring my phone”. Shift with Tab goes back', '“Sync the clipboard, on, switch”'),
    ('A question', 'It’s first in the order after the phone’s line. It’s also said by itself when it arrives', '“Maya’s phone offers Harbour at sunset.jpg, 3.8 MB. No thanks, button. Take it, button”'),
    ('Close it', 'Esc, or a click anywhere else. The keyboard goes back to the icon in the menu bar, where it came from', '“SyncBridge, button”'),
)


def table(heads, rows):
    return '<table class="words wide"><tr>' + ''.join(f'<th>{h}</th>' for h in heads) + '</tr>' + ''.join('<tr>' + ''.join(f'<td>{cell}</td>' for cell in one) + '</tr>' for one in rows) + '</table>'


# ---- Windows and Linux ----

def flyout(theme, inside, height=560):
    """The same panel on Windows 11: above the tray, 12 from the edges, corners of 8, no tail, opening upwards."""
    return r13.windows_bubble(theme, inside, height)


def linux_menu(theme, *lines):
    """A tray menu on Linux. The desktop draws it from plain lines, so its look is the desktop's. A line is
    words, or (kind, words): 'off' can't be clicked, 'tick' has a tick, 'more' opens a submenu."""
    dark = theme is DARK
    back, ink, dim, rule, bar = ('#303030', '#FFFFFF', '#FFFFFF73', '#FFFFFF1F', '#1A1A1A') if dark else ('#FAFAFA', '#1E1E1E', '#00000073', '#00000019', '#2A2A2A')
    drawn = ''
    for one in lines:
        kind, words = one if isinstance(one, tuple) else ('', one)
        if words == '-':
            drawn += f'<i style="display:block;height:1px;margin:4px 0;background:{rule}"></i>'
            continue
        tick = '✓' if kind == 'tick' else ''
        more = '<span style="margin-left:16px">▸</span>' if kind == 'more' else ''
        drawn += f'<div style="height:30px;padding:0 12px 0 8px;display:flex;align-items:center;white-space:nowrap;color:{dim if kind == "off" else ink}"><span style="width:20px;flex:none">{tick}</span><span style="flex:1">{words}</span>{more}</div>'
    top = f'<div style="height:28px;background:{bar};display:flex;align-items:center;justify-content:flex-end;gap:14px;padding:0 14px;color:#fff;font-size:12px"><span>{r12.MARK("#fff", 16)}</span><span>Sun 27 Dec&ensp;16:20</span></div>'
    panel_ = f'<div style="width:max-content;min-width:220px;margin:4px 12px 20px auto;padding:4px 0;border-radius:6px;background:{back};box-shadow:0 0 0 1px #00000033,0 8px 20px #00000040;font-size:13px">{drawn}</div>'
    return f'<div class="w new" style="display:block;width:400px;{variables(theme)};background:{V("wall")};color:{V("text")}">{top}{panel_}</div>'


def linux_window(theme, inside):
    """The panel as a small window of its own, with a bar that the app draws, because not every Linux desktop draws one."""
    cross = '<svg width="10" height="10" viewBox="0 0 10 10" fill="none" stroke="currentColor" stroke-width="1.2"><path d="M0 0L10 10M10 0L0 10"/></svg>'
    top = f'<div style="height:36px;display:flex;align-items:center;padding:0 12px;gap:8px;border-bottom:1px solid {V("line")};font-size:12px;line-height:16px">{r13.APP()}<span style="flex:1">SyncBridge</span><span title="Close" style="width:24px;height:24px;display:flex;align-items:center;justify-content:center">{cross}</span></div>'
    return f'<div class="w new" style="display:block;width:348px;border-radius:12px;{variables(theme)};background:{V("raised")};color:{V("text")};box-shadow:0 0 0 1px {V("line")}">{top}<div style="padding:14px">{inside}</div></div>'


def terminal(*lines):
    """What a person sees who starts it from a terminal."""
    drawn = ''.join(f'<div style="color:{"#9FE6A0" if text.startswith("$") else "#E8E8E8"}">{text or "&nbsp;"}</div>' for text in lines)
    return f'<div class="term">{drawn}</div>'


def written(name, *lines):
    return f'<div class="term file"><div style="color:#A9A9B8;margin-bottom:8px">{name}</div>{"".join(f"<div>{text or chr(160)}</div>" for text in lines)}</div>'


# ---- The page ----

CSS = r13.CSS + '''
.term{width:max-content;max-width:640px;padding:14px 18px;border-radius:10px;background:#1E1E24;color:#E8E8E8;font:13px/20px ui-monospace,SFMono-Regular,Menlo,monospace;white-space:pre-wrap}
.term.file{background:#FFFFFF;color:#1D1833;box-shadow:0 0 0 1px #1D183326}'''


def pairs():
    """Every new pair of colours in the panel, worked out with the WCAG formula."""
    def flat(theme, name, behind):
        color = theme[name]
        return over(color[:7], behind, int(color[7:], 16) / 255) if len(color) == 9 else color
    rows = []
    for look, theme in LOOKS:
        raised = theme['raised']
        tint = over(theme['accent'], raised, .12)
        for what, front, behind, needs in (
                ('The chosen part’s word, on its tint', theme['text'], tint, 4.5), ('The chosen part’s icon, on its tint', theme['accent'], tint, 3), ('Another part’s word', flat(theme, 'muted', raised), raised, 4.5),
                ('Another part’s icon', flat(theme, 'muted', raised), raised, 3), ('The phone’s name and a part’s words', theme['text'], raised, 4.5), ('Second lines in the panel', flat(theme, 'muted', raised), raised, 4.5),
                ('“In use”', theme['accent'], raised, 4.5), ('The dashed frame', theme['accent'], raised, 3), ('A question’s words, on the phone’s card', theme['text'], theme['from_phone'], 4.5),
                ('Its second line', flat(theme, 'muted', theme['from_phone']), theme['from_phone'], 4.5), ('“No thanks” on the card', theme['text'], flat(theme, 'round', theme['from_phone']), 4.5),
                ('The quiet buttons at the bottom', theme['text'], flat(theme, 'control', raised), 4.5), ('A tooltip', raised, theme['text'], 4.5)):
            reaches = contrast(front, behind)
            rows.append((what, look.lower(), f'<span class="chip {"fails" if reaches < needs else ""}" style="background:{behind};color:{front}">{reaches:.1f}</span>', needs))
    return r12.phone11.table(('What', 'Look', 'Contrast', 'Needs'), rows)


def page():
    full = lambda part, **more: lambda theme: hang(theme, panel(part, **more))
    plain_menu = lambda theme: r13.menu(theme, f' {PHONE} is here', 'Send files…', 'Ring my phone', '-', 'Open SyncBridge', 'Settings…', '-', 'Quit SyncBridge')
    panel_words = 'It’s the bubble that already hangs from the icon, grown: the same width of 320, the same raised surface with a line around it, the same tail. Its parts are the sidebar’s four, with the sidebar’s icons and names, and the phone is on top with “Ring my phone”, as it is on top of the sidebar. A part isn’t a card: the four share one plain surface, and what’s in them is what each screen already has, a dashed frame, the two shades of Clipboard’s cards, a list with letters, a drawing. So they don’t look alike. Every part is 232 high, so the row above and the buttons below never move when the part changes.'
    parts = [
        section('1. The panel under the menu bar icon', panel_words,
                real(full(files_part()), 'Files. A frame to drop onto, “Choose files” for the same without dragging, and the last three that moved, in the bubble’s words: “It arrived” for what went to the phone, “Saved in Downloads/SyncBridge” with “Show” for what came from it. The row of icons carries each part’s name under it.', by('HIG extras', 'HIG popovers', 'HIG tabs', 'HIG drag', 'NNg icons')),
                real(full(files_part(), worded=False, tip='Files'), 'The other way: icons alone, as in the picture you sent, with the name in a tooltip and for a screen reader. The row is 12 lower and the names have to be learned.', by('HIG tabs', 'NNg icons', 'WCAG 1.4.13', 'WCAG 4.1.2')),
                real(full(clipboard_part(), chosen='Clipboard'), 'Clipboard. The switch, and the last three, each on one line with the device it’s from. Copy, send again and “Open” work as on the screen. When each was copied, pictures and the rest of the list are in the big window.', by('HIG tabs', 'NNg recognise')),
                real(full(alerts_part(), chosen='Alerts'), 'Alerts. The switch, and the last three, with the cross that closes one here and on the phone. Each has one line of its text, cut at the end. The whole of it is in the big window and in the notification.', by('HIG tabs', 'NNg standards')),
                real(full(remote_part(), chosen='Remote'), 'Remote. The switch, how macOS stands, and this computer’s screen with its pointer. The computer’s own volume isn’t here: it has its keys and its own place in the menu bar, and the panel is for what’s between the two devices.', by('HIG tabs', 'NNg status')),
                real(full(remote_part('not yet'), chosen='Remote'), 'Remote, not allowed by macOS yet. The line and “Continue” are here too, so nobody is sent to the big window for it.', by('NNg errors', 'NNg status')),
                after='<h3 style="margin-top:28px;font-size:15px">The states that change it</h3><div class="wall">'
                + real(lambda theme: hang(theme, no_phone()), 'No phone paired. There’s nothing behind the four parts, so they aren’t there. One button leads to the window with the code.', by('HIG popovers', 'NNg status'))
                + real(full(files_part('away'), state='away'), 'Away. The phone dims and the top says so, in the sidebar’s words. Sending and ringing can’t be pressed, and what already moved can still be shown.', by('NNg status', 'HIG extras'))
                + real(full(clipboard_part(True), state='away', chosen='Clipboard'), 'Away, on Clipboard: sending again can’t be pressed, copying can.', by('NNg status'))
                + real(full(files_part(), state='looking'), 'Looking, after starting or waking. Files dropped now wait those few seconds, as they do in the big window.', by('NNg status'))
                + real(full(files_part('moving')), 'A file moving: how far it is, a line that fills, and the cross that stops it.', by('NNg status', 'NNg control'))
                + real(full(files_part('held')), 'Files held over the panel: the frame fills and says what letting go does.', by('HIG drag'))
                + real(full(remote_part('in use'), state='in use', chosen='Remote'), 'The remote running. The top says “In use”, as the Remote screen does, the drawing lights up, and the way to stop it is the one filled button.', by('NNg status', 'NNg control'))
                + '</div>'
                + questions(('The row of icons: with each part’s name under it, or icons alone?', 'I’d put the names under them: an icon without a word is guessed at (Nielsen Norman Group, icon usability), and the phone’s bar has names too. Icons alone are what your picture shows, and are drawn beside it.'),
                            ('A click on the icon opens the panel. Does a right-click still open today’s plain menu?', 'I’d keep it, with “Open SyncBridge”, “Settings…” and “Quit SyncBridge”: Apple’s guidance is a menu first, and a panel only for what a menu can’t hold, which the switches, the lists and the frame are.'),
                            ('The phone on top with “Ring my phone”, or a fifth part for the phone?', 'I’d keep it on top: it’s the same order as the sidebar, and how things stand with the phone is then in sight on every part (Nielsen Norman Group, heuristics 1 and 4).'),
                            ('“Disconnect” is not in the panel. Should it be?', 'I’d leave it in the big window and in Settings: it’s rare, it can’t be taken back, and beside “Ring my phone” it would be a slip waiting to happen (heuristic 5).'))),
        section('2. Questions in the panel', 'While the panel is closed nothing changes: a question comes down from the icon in the bubble, as built. When the panel is open, or is opened while a question waits, the question is in it, before the row of icons, on the phone’s own card colour, because it’s the phone that asks. No answer has the keyboard by itself. One question shows at a time, and the first stays until it’s answered: if a newer one took its place, a click on its way to “No thanks” could land on something else. That’s how the app already decides.',
                real(lambda theme: r13.bubble(theme, r12.FILE_ASKS), 'The panel closed: the bubble, unchanged.', by('HIG popovers', 'NNg standards')),
                real(full(files_part('asked'), above=question(FILE_ASKS)), 'The panel open: the question comes first, above the row, and the panel grows by its height. Everything under it still works.', by('NNg control', 'NNg prevent', 'HIG popovers')),
                real(lambda theme: hang(theme, panel('', only=question(FILE_ASKS))), 'The other way: the question takes the place of the row and the part until it’s answered. Nothing else is in sight, and nothing else can be done meanwhile.', by('NNg prevent')),
                real(full(files_part('asked'), above=question(FILE_ASKS + WAITING)), 'A second question arrived. The first stays, and one line says that another waits.', by('NNg prevent', 'NNg status')),
                real(full(files_part('moving'), above=question(REMOTE_ASKS)), 'After “Take it”: the file is moving in its part, and the question that waited has taken the place.', by('NNg status')),
                after=questions(('A question in the open panel: above the row, or in place of the row and the part?', 'I’d put it above the row: someone who opened the panel to do something keeps what they came for (Nielsen Norman Group, heuristic 3). In its place is quieter, and is drawn beside it.'),)),
        section('3. Living without a window', 'Most of this exists: closing the window keeps SyncBridge running, the system can start it with no window, and the Dock follows the window. What’s new is that the panel makes the window unnecessary for a day’s use, and that the app says once where it went.',
                real(lambda theme: r13.bubble(theme, hint('SyncBridge started with your Mac', STILL)), 'The first time it starts with the computer: no window, the icon appears, and the bubble comes down from it once. It needs no permission and it points at the place. “Got it” or a click elsewhere closes it, and it never comes again.', by('NNg onboard', 'HIG extras', 'NNg status')),
                real(lambda theme: r13.bubble(theme, hint('SyncBridge is still running', STILL)), 'The first time the window is closed: the same, once.', by('NNg onboard', 'NNg status')),
                real(lambda theme: r13.notification(theme, 'SyncBridge is still running', 'It’s under its icon in the menu bar.'), 'The other way: a notification of the system’s. It’s what Windows programs do, but it needs notifications to be allowed, and it doesn’t point at the icon.', by('MS tray', 'HIG notify')),
                shot(r12.connect('Scan to connect your phone, Maya', 'Open SyncBridge on your phone, on the same Wi-Fi'), 'The very first start, and every start by hand with no phone paired: the big window, on its code. Pairing needs room for the code and for the number to compare, and it’s the one thing there is to do. Started by the computer with no phone paired, there’s still no window: the panel says “No phone yet”.', by('HIG launch', 'NNg onboard'), 'Light'),
                after='<h3 style="margin-top:28px;font-size:15px">In Settings, under “This computer”</h3>'
                + states((('Today’s name. “Open” promises a window that doesn’t come', lambda: settings_start('Open when the {} starts', 'So your phone finds it without you')),
                          ('A name that says what happens, with the place it goes to. On Linux “Start with this computer”, on Windows “Start with Windows”', lambda: settings_start('Start with this {}', 'Without a window. It waits under its icon in the menu bar'))), 560, pad='0 24px 4px') + by('NNg standards', 'NNg status')
                + '<h3 style="margin-top:28px;font-size:15px">What shows when, on a Mac</h3>' + table(('When', 'Window', 'Icon in the menu bar', 'Icon in the Dock'), SHOWS) + by('HIG extras')
                + questions(('What tells someone that it’s running without a window: the bubble from the icon, or a notification?', 'I’d use the bubble: it points at the icon and needs no permission (Nielsen Norman Group, onboarding). It shows once for starting with the computer and once for the first close.'),
                            ('The switch’s name: “Open when the Mac starts”, or “Start with this Mac”?', 'I’d rename it: a name should say what happens (heuristic 2, the system speaks the person’s language), and no window opens. The Permissions page and “What you can do” would say the same.'),
                            ('Should there be a choice to start with the window instead?', 'I’d say no: you asked for no window, the icon and the Dock both bring it back, and every choice is one more thing to understand (Apple HIG, Settings).'))),
        section('4. Keyboard and screen reader', 'The panel takes the keyboard when a person opens it, which the bubble never does. Everything in it is reached with Tab and pressed with Space or Enter, and the ring shows where the keyboard is.',
                real(full(clipboard_part(), chosen='Clipboard', focus='Clipboard'), 'The keyboard in the row. The row is one stop, and the arrows move along it.', by('APG tabs', 'WCAG 2.4.7', 'WCAG 2.1.1')),
                real(full(alerts_part(), chosen='Alerts', focus='Alerts', tip='Alerts', worded=False), 'With icons alone, the name shows while the keyboard or the pointer is on one, and Esc takes it away before it closes the panel.', by('WCAG 1.4.13', 'WCAG 4.1.2')),
                after=table(('What', 'With the keyboard', 'What a screen reader says'), KEYS) + by('APG tabs', 'WCAG 2.1.1', 'WCAG 2.1.2', 'WCAG 2.4.3', 'WCAG 4.1.2', 'HIG popovers')
                + questions(('A key of its own to open the panel from anywhere?', 'I’d leave it out for now: the system’s own keys reach it (WCAG 2.1.1), and a key that works everywhere can collide with other programs’.'),)),
        section('5. On Windows 11', 'The same panel, as a flyout from the tray icon: bottom right, 12 from the edges, opening upwards, corners of 8 and no tail, because Windows’ own flyouts have none. The order inside stays top to bottom. A click opens it, a right-click opens the menu, which is the reverse of round thirteen’s plan, where a click opened the big window. If Windows has put the icon in the overflow, the flyout still opens in the same corner. Segoe UI Variable isn’t on this Mac, so this computer’s font stands in. Nothing here has run on Windows.',
                real(lambda theme: flyout(theme, panel(files_part())), 'The flyout.', by('MS tray', 'MS flyout', 'MS geometry')),
                real(lambda theme: r13.windows_menu(theme, f' {PHONE} is here', 'Send files…', 'Ring my phone', '-', 'Open SyncBridge', 'Settings', '-', 'Quit SyncBridge'), 'On a right-click: the menu, with the same lines as the Mac’s.', by('MS tray', 'MS menu'))),
        section('6. On Linux', 'A tray icon on Linux can do less, and it’s better said than hidden. Its menu is drawn by the desktop from plain lines: words, ticks, separators and submenus. No switch, no list with buttons, no frame to drop onto. On Wayland a program can’t place its own window, so nothing can hang from the icon. GNOME shows no tray icon at all without an extension, and with it a click only opens the menu. KDE and others pass a click on to the app. The remote doesn’t work on Linux yet, so it has no line here. None of this has run on Linux.',
                real(lambda theme: linux_menu(theme, ('off', f'{PHONE} is here, 82%'), 'Ring my phone', 'Send files…', ('more', 'Latest files'), '-', ('tick', 'Sync the clipboard'), ('tick', 'Show alerts on this computer'), '-', 'Open the panel', 'Open SyncBridge', 'Settings', '-', 'Quit SyncBridge'), 'The most a plain menu can hold and stay clear: how things stand, the two things to start, the latest files in a submenu where choosing one shows it, the two switches as ticks, then the ways in and out.', by('FD tray', 'NNg standards')),
                real(lambda theme: linux_window(theme, panel(files_part())), 'The panel as a small window of its own, with its own bar. It opens from “Open the panel”, and from a click on the icon where the desktop passes that on. The desktop decides where it goes. A question opens it too, where today it opens the big window.', by('Wayland', 'FD tray', 'HIG popovers')),
                after='<h3 style="margin-top:28px;font-size:15px">Running in the background</h3><p class="note">It’s started with the desktop session, with no window, by the entry that the switch in Settings already writes. That’s the way every desktop follows, and it starts SyncBridge when there’s a desktop to put an icon on. A user service is the usual way for programs that need no screen. For one that has an icon it has to be tied to the desktop session, or it starts too early, and not every Linux has systemd. So I’d keep the entry as what the switch does, and put the service in the notes for people who want one: the same program with the same word after it.</p><div class="wall">'
                + shot(written('~/.config/autostart/syncbridge.desktop', '[Desktop Entry]', 'Type=Application', 'Name=SyncBridge', 'Exec=/usr/bin/syncbridge --in-background', 'X-GNOME-Autostart-enabled=true'), 'What the switch writes, as today.', by('FD autostart'), 'The entry', 1)
                + shot(written('~/.config/systemd/user/syncbridge.service', '[Unit]', 'Description=SyncBridge', 'PartOf=graphical-session.target', 'After=graphical-session.target', '', '[Service]', 'ExecStart=/usr/bin/syncbridge --in-background', 'Restart=on-failure', '', '[Install]', 'WantedBy=graphical-session.target'), 'For the notes: the same thing as a service of the person’s own.', by('systemd'), 'The other way', 1)
                + shot(terminal('$ syncbridge --in-background', 'SyncBridge is running without a window.', f'Looking for {PHONE} on this network.', 'Its icon is beside the clock. Quit from there, or with Ctrl+C here.'), 'Started by hand in a terminal, on a desktop with a tray.', by('NNg status'), 'In a terminal', 1)
                + shot(terminal('$ syncbridge --in-background', 'This desktop has no place for SyncBridge’s icon,', 'so its window is open instead.'), 'Where there’s no tray, the window opens, as today, and the terminal says why.', by('NNg errors'), 'Without a tray', 1)
                + shot(terminal('$ syncbridge --in-background', 'SyncBridge needs a desktop to run on, and found none.', 'Start it from your desktop session.'), 'With no desktop at all, as over a remote shell: it says so and stops. It can’t ask about a file with nobody to see the question.', by('NNg errors'), 'With no desktop', 1)
                + '</div>'
                + questions(('On Linux: the entry that Settings writes, or a user service?', 'I’d keep the entry and document the service (freedesktop.org, Desktop Application Autostart). The entry works on every desktop and starts when there’s a tray to sit in.'),
                            ('The line that opens the small window: “Open the panel”?', 'It needs a name on Linux, where it can’t hang from the icon. “Open the panel” is the plainest I have. It’s yours to word.'),
                            ('The latest files as a submenu?', 'I’d keep it: “Show” is the thing people do most after a file arrives, and it’s the one list a plain menu can hold.'))),
        '<section><h2>Contrast of what the panel adds</h2><p>Words need 4.5, the parts of controls 3.</p>' + pairs() + '</section>',
    ]
    used = ''.join(f'<li>{r13.SOURCES[key]}</li>' for key in r13.SOURCES if key in r13.USED)
    return f'''<!DOCTYPE html><html lang="en"><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><title>SyncBridge on the computer: round fourteen, for approval</title><style>{CSS}</style><body>
<h1>Round fourteen, the computer</h1><p class="lead">Pictures only. The app stays as it is until you say yes. This round is one thing: SyncBridge living under its icon, with a panel for what’s done day to day, so that the big window is only needed for pairing and for the rest. The manner is the picture you sent. The look is SyncBridge’s own: its colours, type, controls and drawings, and no label in small capitals. Everything is at its real size, in light and in dark. Under each picture is the guidance it follows, and the questions at the end of each part are yours. Names, files and messages are made up.</p>{"".join(parts)}
<section><h2>The guidance, in a sentence each</h2><p>Named from the published pages as I know them. I didn’t open them again for this round.</p><ul class="ask">{used}</ul></section></body></html>'''


if __name__ == '__main__':
    open(os.path.join(here, 'round14.html'), 'w').write(page())
