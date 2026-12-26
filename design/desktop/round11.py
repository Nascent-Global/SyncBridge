"""Round eleven of the desktop app, as pictures to approve before the app changes: each screen as it
is today beside what's proposed. Drawn from the app's own numbers (theme.rs, ui/, sidebar/ and each
screen), at its smallest window, 760 by 640, and at 900 by 680, the size it opens at. Writes
round11.html, and only that. Run: python3 round11.py"""
import importlib.util
import os
import re
import sys

here = os.path.dirname(os.path.abspath(__file__))

# The phone's round eleven has the icons, the drawings, the contrast sums and the pages' own style.
sys.dont_write_bytecode = True
spec = importlib.util.spec_from_file_location('phone11', os.path.join(here, '../android/round11.py'))
phone11 = importlib.util.module_from_spec(spec)
spec.loader.exec_module(phone11)
icon, art, over, contrast, table = phone11.icon, phone11.art, phone11.over, phone11.contrast, phone11.table

# ---- The theme. Light is theme.rs as it is, and then what's new in both ----

VIOLET = '#6242D6'
TODAY = dict(frame='#DDD6F3', frame_text='#4B4468', selected='#FFFFFFB8', hover='#FFFFFF33', text='#0B0D10', muted='#565E6C', pane='#FFFFFF',
             line='#E4E6EB', control='#ECEEF2', track='#D3D8E0', row_hover='#F5F6F8', accent=VIOLET, on_accent='#FFFFFF', device=VIOLET,
             ink='#1D1833', shade='#1A103A59', from_phone='#F1EDFC', from_here='#E2DAF8',
             fill=VIOLET, fill_hover='#6242D6E6', off='#D3D8E0', knob_on='#FFFFFF', round='#FFFFFFB3', round_hover='#FFFFFF', paper='#DDD6F3', danger='#B3261E')
NEW = dict(fill_hover='#5535C4', fill_pressed='#4A2CB0', control_pressed='#C3C9D3', selected_pressed='#FFFFFF66', off='#868E9C', off_hover='#737B8A', on_hover='#5535C4',
           disabled='#646C7A', grey='#CBC6DA', grey_text='#2F2A45')
LIGHT = {**TODAY, **NEW}
DARK = dict(frame='#2A2350', frame_text='#D5CDF0', selected='#FFFFFF1C', hover='#FFFFFF0F', text='#F4F6F8', muted='#F4F6F8B3', pane='#1D1833',
            line='#F4F6F81F', control='#FFFFFF1C', track='#FFFFFF2E', row_hover='#FFFFFF0F', accent='#B9A4FF', on_accent='#FFFFFF', device=VIOLET,
            ink='#DDD6F3', shade='#0B0D1099', from_phone='#2A2350', from_here='#453888',
            fill=VIOLET, fill_hover='#6F50DE', fill_pressed='#5535C4', control_pressed='#FFFFFF40', selected_pressed='#FFFFFF14', off='#7D75A0', off_hover='#8E86B3', on_hover='#CBBBFF',
            knob_on='#1D1833', round='#FFFFFF1C', round_hover='#FFFFFF2E', disabled='#F4F6F88C', grey='#352E5C', grey_text='#D5CDF0', paper='#332A5C', danger='#FFB4AB')

V = lambda name: f'var(--{name.replace("_", "-")})'
variables = lambda theme: ';'.join(f'--{name.replace("_", "-")}:{color}' for name, color in theme.items())
ME, PHONE, SHORT = 'Maya’s MacBook Air', 'Maya’s phone', 'text-overflow:ellipsis;overflow:hidden;white-space:nowrap'


def t(words, size=13, line=None, color='text', extra=''):
    """Text the way GPUI lays it out: 1.62 of its size unless the code says otherwise."""
    line = line or round(size * 1.45)
    return f'<div style="font-size:calc({size}px*var(--z));line-height:calc({line}px*var(--z));color:{V(color) if color else "inherit"};{extra}">{words}</div>'


# ---- Controls, in every state ----

def button(words, state='', main=False, wide=False, extra='', height=None):
    height = height or (32 if wide else 28)
    back, color = (V('fill'), '#fff') if main else (V('control'), V('text'))
    if state == 'hover':
        back = V('fill_hover') if main else V('track')
    if state == 'pressed':
        back = V('fill_pressed') if main else V('control_pressed')
    if state == 'disabled':
        back, color = V('control'), V('disabled')
    return f'<span class="b11 {"ring" if state == "focus" else ""}" style="min-height:{height}px;{"flex:1 1 0;padding:4px 8px;font-size:calc(13px*var(--z));" if wide else ""}background:{back};color:{color};{extra}">{words}</span>'


def icon_button(name, state=''):
    back = {'hover': V('track'), 'pressed': V('control_pressed')}.get(state, V('control'))
    return f'<span class="i11 {"ring" if state == "focus" else ""}" style="background:{back}">{icon(name, 16, V("disabled" if state == "disabled" else "muted"))}</span>'


def round_button(name, state=''):
    """The one on a Clipboard card."""
    back = {'hover': V('round_hover'), 'pressed': V('selected_pressed')}.get(state, V('round'))
    return f'<span class="i11 {"ring" if state == "focus" else ""}" style="width:32px;height:32px;border-radius:16px;background:{back}">{icon(name, 16, V("disabled" if state == "disabled" else "accent"))}</span>'


def toggle(on, state=''):
    back = V('on_hover' if on else 'off_hover') if state in ('hover', 'pressed') else V('accent' if on else 'off')
    dark = 'opacity:.45' if state == 'disabled' else ''
    knob = 'width:17px;' if state == 'pressed' else ''
    return f'<span class="s11 {"ring" if state == "focus" else ""}" style="background:{back};justify-content:{"flex-end" if on else "flex-start"};{dark}"><i style="{knob}background:{V("knob_on") if on else "#fff"}"></i></span>'


def nav_row(name, words, selected=False, count='', state=''):
    back = {'hover': V('hover'), 'pressed': V('selected_pressed')}.get(state, V('selected') if selected else 'none')
    color = 'accent' if selected else 'frame_text'
    return f'<div class="n11 {"ring in" if state == "focus" else ""}" style="background:{back}">{icon(name, 20, V(color))}{t(words, color="text", extra="flex:1")}{t(count, 12, color="frame_text", extra="margin-right:12px") if count else ""}</div>'


# ---- The window ----

def drawn_phone(width, theme_edge, screen, extra='', solid=False):
    """`phone_drawing` and `card_to_phone` in ui/drawings.rs."""
    return f'<div style="width:{width}px;height:{width * 2.08:.0f}px;padding:4px;border:2px solid {theme_edge};border-radius:{width * .19:.0f}px;background:{V("pane")};{extra}"><div style="height:100%;border-radius:{width * .13:.0f}px;background:{screen};padding-top:7px"><i style="display:block;margin:0 auto;width:6px;height:6px;border-radius:3px;background:{V("pane") if solid else theme_edge}"></i></div></div>'


def battery(percent=82):
    return f'<span style="width:18px;height:10px;padding:1px;border:1px solid {V("frame_text")};border-radius:3px;display:inline-block"><i style="display:block;height:100%;width:{14 * percent / 100:.0f}px;border-radius:1px;background:{V("frame_text")}"></i></span>'


def side_pill(words, back=None, color='frame_text', extra=''):
    return f'<span class="p11" style="background:{back or V("selected")};color:{V(color) if color in LIGHT else color};{extra}">{words}</span>'


def device(away=False, under=None):
    """The phone in the sidebar: 298 high, so that nothing under it moves."""
    state = '' if away else f'{battery()}82%, charging'
    under = side_pill('Disconnect') if under is None else under
    name = f'{PHONE} is away' if away else PHONE
    return f'''<div style="min-height:298px;flex:none;display:flex;flex-direction:column;align-items:center">{drawn_phone(98, V("frame_text"), V("device"), "opacity:.4" if away else "", True)}
{t(name, 15, 22, "frame_text" if away else "text", "margin-top:8px;max-width:212px;" + SHORT)}<div style="min-height:16px;margin-top:4px;display:flex;align-items:center;gap:6px;line-height:1.33;font-size:calc(12px*var(--z));color:{V("frame_text")}">{state}</div>
<div style="margin-top:8px;display:flex;flex-wrap:wrap;justify-content:center;gap:6px;align-items:center">{under}</div></div>'''


ALERTS = {'today': 'Notifications', 'new': 'Alerts'}


def window(on, body, theme=LIGHT, size=(760, 640), away=False, today=False, z=1, count='3', under=None):
    words = ALERTS['today' if today else 'new']
    rows = ''.join(nav_row(name, title, title == on, number) for name, title, number in
                   (('files', 'Files', ''), ('clipboard', 'Clipboard', ''), ('notifications', words, '' if on == words else count)))
    lights = ''.join(f'<i style="background:{c}"></i>' for c in ('#FF5F57', '#FEBC2E', '#28C840'))
    return f'''<div class="w11" style="width:{size[0]}px;height:{size[1]}px;{variables(theme)};--z:{z};background:{V("frame")};color:{V("text")}"><div class="l11">{lights}</div>
<div style="width:244px;flex:none;padding:38px 0 8px;display:flex;flex-direction:column">{device(away, under)}<div style="margin-top:10px;padding:0 8px;flex:1">{rows}</div><div style="padding:0 8px">{nav_row("settings", "Settings", on == "Settings")}</div></div>
<div class="pane11">{body}</div></div>'''


def header(title, more=''):
    return f'<div style="flex:none;min-height:48px;padding:0 16px;display:flex;align-items:center;gap:12px;border-bottom:1px solid {V("line")}">{t(title, 14, extra="flex:1")}{more}</div>'


def switch(words, on):
    return f'<span style="display:flex;align-items:center;gap:8px">{t(words, 12, color="muted")}{toggle(on)}</span>'


# ---- 8. Clipboard ----

def card(from_phone, words, when, end, open_it=False, today=False):
    names = {'copy': ('copy', ''), 'send': ('send', ''), 'off': ('send', 'disabled')}
    name, state = names[end]
    opens = f'<span class="b11" style="min-height:32px;border-radius:16px;padding:0 13px;background:{V("round")};color:{V("accent")}">Open</span>' if open_it else ''
    who = ('From your phone' if today else f'From {PHONE}') if from_phone else 'From this computer'
    return f'<div style="flex:none;border-radius:10px;padding:11px 12px 11px 14px;display:flex;align-items:center;gap:12px;background:{V("from_phone" if from_phone else "from_here")}"><div style="flex:1;min-width:0">{t(words, 14, 20, extra="overflow-wrap:anywhere")}{t(who + ", " + when, 12, color="muted", extra="margin-top:2px")}</div>{opens}{round_button(name, state)}</div>'


def note(title, detail):
    """The phone's grey card, for "sending is off". There's no button: it connects by itself."""
    return f'<div style="flex:none;border-radius:10px;padding:11px 14px;background:{V("grey")}">{t(title, 14, 20, "grey_text")}{t(detail, 12, color="grey_text", extra="margin-top:2px")}</div>'


def clipboard_page(syncs=True, away=False, today=False, first=''):
    send = 'off' if away and not today else 'send'
    cards = [card(True, 'Rua da Bica 14, 2nd floor, 1200-054 Lisboa', 'just now', 'copy', today=today), card(False, 'Flight lands 15:55, terminal 1', '12 min ago', send),
             card(True, 'https://museu.example/visit/tickets', '40 min ago', 'copy', not today, today), card(False, 'Table for eight, Friday at 20:30', '2 hr ago', send)]
    return header('Clipboard', switch('Sync the clipboard', syncs) + icon_button('trash')) + f'<div style="flex:1;min-height:0;overflow:hidden;padding:14px 20px;display:flex;flex-direction:column;gap:8px">{first}{"".join(cards)}</div>' + t('Copied text is forgotten after 3 hours', 12, color='muted', extra='flex:none;padding:6px 20px 14px')


def stage(kind='text-aa', at=0, phone_off=False, tight=True):
    """The laptop, the phone and the note between them. `at` is where the note is, from the middle."""
    edge, screen = V('frame_text'), V('frame')
    lid = 172
    return f'''<div style="position:relative;width:460px;height:230px;flex:none"><div style="position:absolute;left:15px;top:58px;width:210px;display:flex;flex-direction:column;align-items:center"><div style="width:{lid}px;height:114px;padding:4px;border:2px solid {edge};border-radius:12px 12px 0 0;background:{V("pane")}"><div style="height:100%;border-radius:6px;background:{screen}"></div></div><i style="width:210px;height:9px;border-radius:0 0 9px 9px;background:{edge}"></i></div>
<div style="position:absolute;left:337px;top:26px;{"opacity:.4" if phone_off else ""}">{drawn_phone(86, edge, screen)}</div>
<div style="position:absolute;left:{198 + at}px;top:{83 - (0 if at < -90 else 74)}px;width:64px;height:64px;border-radius:15px;border:1px solid {V("accent")};background:{V("pane")};box-shadow:0 4px 10px #0002;display:flex;align-items:center;justify-content:center">{art(kind, 34, V("accent"))}</div></div>'''


def empty(title, caption, more='', syncs=True, **drawn):
    return header('Clipboard', switch('Sync the clipboard', syncs)) + f'<div style="flex:1;display:flex;flex-direction:column;align-items:center;justify-content:center;text-align:center;overflow:hidden">{stage(**drawn)}{t(title, 20, 28, extra="margin-top:20px;max-width:440px")}{t(caption, 13, 19, "muted", "margin-top:4px;max-width:380px")}{t(more, 13, 19, "muted", "margin-top:4px;max-width:380px") if more else ""}</div>'


# ---- 9. Alerts ----

def alert(app, head, words, when):
    return f'''<div style="min-height:52px;border-radius:7px;display:flex;align-items:center;gap:10px;padding:0 9px"><span style="width:30px;height:30px;flex:none;border-radius:6px;background:{V("control")};color:{V("muted")};display:flex;align-items:center;justify-content:center">{app[0]}</span>
<div style="flex:1;min-width:0">{t(head, 13, 18, extra=SHORT)}{t(words, 12, 18, "muted", SHORT)}</div>{t(when, 12, color="muted")}</div>'''


ARRIVED = ''.join(alert(*row) for row in (('Messages', 'Messages: Ines', 'Landed! Can you send the photos?', 'just now'), ('Messages', 'Messages: Jonas', 'Table’s booked for eight', '30 min ago'),
                                          ('Calendar', 'Calendar', 'Pick up the car at 17:30', '45 min ago'), ('Weather', 'Weather', 'Rain expected after 21:00', '2 hr ago')))
BANNERS = f'<div style="flex:none;border-top:1px solid {V("line")};padding:10px 16px 10px 20px;display:flex;flex-wrap:wrap;gap:8px 12px;align-items:center">{t("No banners? The Mac may be holding them back.", 12, color="muted", extra="flex:1 1 240px")}{button("Open notification settings")}</div>'


def alerts_page(today=False, listed=False):
    words = ALERTS['today' if today else 'new']
    top = header(words, switch('Show on this computer', True) + (icon_button('trash') if listed else ''))
    if listed:
        foot = t('What arrived on your phone since SyncBridge opened. Forgotten when you quit.', 12, color='muted', extra='flex:none;padding:6px 20px 12px')
        return top + f'<div style="flex:1;padding:6px;overflow:hidden">{ARRIVED}</div>{foot}{"" if today else BANNERS}'
    title = 'Nothing from your phone yet, Maya' if today else f'Nothing from {PHONE} yet'
    if today:
        how = t('On your phone, open SyncBridge, go to Settings and switch on “Show notifications on the computer”. What arrives there then shows up here too.', 13, 19, 'muted', 'max-width:380px')
    else:
        how = t(f'On {PHONE}, open SyncBridge and go to Alerts. Switch on “Show this phone’s alerts on your Mac”, and say yes when Android asks.', 13, 19, 'muted', 'max-width:360px')
    return top + f'<div style="flex:1;display:flex;flex-direction:column;align-items:center;justify-content:center;gap:10px;text-align:center;padding:0 20px">{icon("notifications", 34, V("accent"))}{t(title, 17, 25)}{how}</div>{"" if today else BANNERS}'


# ---- 10. The small sending window ----

def progress(share):
    return f'<i style="display:block;height:4px;border-radius:2px;background:{V("control")};margin-top:6px"><i style="display:block;height:4px;border-radius:2px;width:{share}%;background:{V("accent")}"></i></i>'


def file_row(drawing, name, detail, share=None, end='', color='muted'):
    return f'<div style="display:flex;align-items:center;gap:12px;min-height:{46 if share else 36}px">{art(drawing, 30, V("accent"))}<div style="flex:1;min-width:0">{t(name, 14, 18, extra=SHORT)}{t(detail, 12, 18, color, SHORT)}{progress(share) if share else ""}</div>{end}</div>'


def sending(title, state, rows, buttons, theme=LIGHT, z=1):
    return f'''<div class="w11 small11" style="width:340px;{variables(theme)};--z:{z};background:{V("pane")};color:{V("text")};padding:16px 18px 18px;display:block"><div style="display:flex;align-items:center;gap:10px"><span style="width:36px;height:36px;flex:none;border-radius:18px;background:color-mix(in srgb,{V("accent")} 10%,transparent);display:flex;align-items:center;justify-content:center">{art("device-mobile", 22, V("accent"))}</span>
<div style="min-width:0;flex:1">{t(title, 14, 18, extra=SHORT)}{t(state, 12, 18, "muted", SHORT if z == 1 else "")}</div></div><div style="margin-top:14px;display:flex;flex-direction:column;gap:10px">{rows}</div><div style="margin-top:14px;display:flex;flex-wrap:wrap;gap:8px">{buttons}</div></div>'''


MOVING = file_row('image', 'Harbour at sunset.jpg', '2.4 MB of 3.8 MB', 63) + file_row('file-text', 'Rental agreement, signed by both.pdf', 'Up next')
SENDING = [
    ('While it sends', ('The only button stops everything. Whoever wants the window gone has to know that closing it is harmless.', sending(PHONE, 'On its way', MOVING, button('Stop', wide=True))),
     ('A second button says what closing does. Cmd+W does the same.', sending(PHONE, 'On its way', MOVING, button('Stop', wide=True, extra='flex:0 1 96px') + button('Hide, keep sending', wide=True)))),
    ('With no phone paired', ('Says to connect one, and leaves you to find out where. Each file repeats that it failed.', sending('No phone yet', 'Connect one in SyncBridge first', file_row('image', 'Harbour at sunset.jpg', 'Not connected to your phone'), button('Close', wide=True))),
     ('The button opens the big window on its code. The file isn’t kept.', sending('No phone yet', 'Connect one, then send it again', file_row('image', 'Harbour at sunset.jpg', 'Nothing was sent'), button('Close', wide=True) + button('Connect a phone', main=True, wide=True)))),
    ('When a file failed', ('The only way on is to start over from the Finder.', sending(PHONE, 'Not everything went', file_row('image', 'Harbour at sunset.jpg', '3.8 MB, sent') + file_row('file-text', 'Rental agreement, signed by both.pdf', 'The other device stopped it'), button('Close', wide=True))),
     ('“Try again” sends only what failed. The reason is in red, as on the phone, and what arrived has its tick.', sending(PHONE, 'Not everything went', file_row('image', 'Harbour at sunset.jpg', '3.8 MB, it arrived', end=icon('check', 16, V('accent'))) + file_row('file-text', 'Rental agreement, signed by both.pdf', 'The other device stopped it', color='danger'), button('Close', wide=True) + button('Try again', main=True, wide=True)))),
]


# ---- 12. Files and Settings ----

LEAN = 34


def item(drawing, name, detail, white, share=None, end='check'):
    ink = '#fff' if white else V('text')
    base = '#FFFFFF1F' if white else V('row_hover')
    full = f'<i style="position:absolute;left:0;top:0;bottom:0;width:{share}%;border-radius:12px;background:{"#FFFFFF33" if white else "color-mix(in srgb," + V("accent") + " 14%,transparent)"}"></i>' if share else ''
    return f'<div style="position:relative;flex:none;height:54px;border-radius:12px;overflow:hidden;background:{base};color:{ink}">{full}<div style="position:absolute;inset:0;padding:0 12px;display:flex;align-items:center;gap:10px">{art(drawing, 26, ink)}<div style="flex:1;min-width:0">{t(name, 13, 18, None, SHORT)}{t(detail, 12, 18, None, "opacity:.78;" + SHORT)}</div>{icon(end, 16 if end == "check" else 14, ink)}</div></div>'


def side_title(words, arrow, color):
    return f'<div style="height:52px;flex:none;padding:6px 20px 0;display:flex;align-items:center"><span style="height:30px;padding:0 13px 0 9px;border-radius:15px;display:flex;align-items:center;gap:7px;background:color-mix(in srgb,{color} 10%,transparent);color:{color};white-space:nowrap">{icon(arrow, 16, color)}{words}</span></div>'


def paper(drawing, x, y, turn, back):
    """On the violet half in the light's own colours, whichever look the app is in."""
    return f'<div style="position:absolute;left:{115 + x - 26}px;top:{54 + y - 32}px;width:52px;height:63px;transform:rotate({turn}deg)"><svg viewBox="0 0 78 96" style="position:absolute;inset:0;width:100%;height:100%"><path d="M13 0H54L78 24V83A13 13 0 0 1 65 96H13A13 13 0 0 1 0 83V13A13 13 0 0 1 13 0Z" fill="{back}"/></svg><div style="position:absolute;inset:0;display:flex;align-items:center;justify-content:center">{art(drawing, 24, VIOLET)}</div></div>'


def files_page(size=(760, 640)):
    width, height = size[0] - 252, size[1] - 16
    middle = width * .58
    left, right = middle - LEAN - 10, width - middle - LEAN - 10
    half = f'<svg style="position:absolute;inset:0" width="{width}" height="{height}"><path d="M0 0H{middle + LEAN}L{middle - LEAN} {height}H0Z" fill="{VIOLET}"/><path d="M{middle + LEAN + 5} 0H{middle + LEAN + 11}L{middle - LEAN + 11} {height}H{middle - LEAN + 5}Z" fill="{VIOLET}" opacity=".32"/></svg>'
    papers = f'<div style="position:relative;width:230px;height:109px">{paper("music-notes", -26, 5, -9, "#DDD6F3")}{paper("film-strip", 26, 5, 9, "#DDD6F3")}{paper("image", 0, 0, 0, "#fff")}</div>'
    drop = f'''<div style="margin:0 14px;padding:10px 0;border:2px dashed #FFFFFF73;border-radius:22px;background:#FFFFFF0F;display:flex;flex-direction:column;align-items:center;overflow:hidden">{papers}{t("On its way", 20, 28, None)}{t("Drop more any time", 13, 19, None, "opacity:.85")}
<span style="margin-top:10px;height:36px;padding:0 16px 0 12px;border-radius:18px;background:#fff;color:{VIOLET};display:flex;align-items:center;gap:7px">{icon("plus", 16, VIOLET)}Choose files</span></div>'''
    slot = f'<div style="position:relative;width:152px;height:109px"><div style="position:absolute;left:47px;top:21px;width:57px;height:50px;border-radius:0 0 8px 8px;border:1px solid color-mix(in srgb,{V("accent")} 45%,transparent);background:{V("paper")};display:flex;align-items:flex-end;justify-content:center;padding-bottom:8px">{art("file-text", 25, V("accent"))}</div><div style="position:absolute;left:10px;top:16px;width:132px;height:11px;border-radius:6px;background:{V("ink")}"><i style="position:absolute;right:5px;top:3px;width:5px;height:5px;border-radius:3px;background:{V("slotlight")}"></i></div></div>'
    return f'''{half}<div style="position:absolute;left:0;top:0;width:{left}px;height:100%;color:#fff;display:flex;flex-direction:column">{side_title("Send to your phone", "up", "#fff")}{drop}<div style="margin-top:18px;padding:0 16px;display:flex;flex-direction:column;gap:8px">{item("image", "Harbour at sunset.jpg", "2.4 MB of 3.8 MB", True, 63, "close")}{item("folder", "Trip", "3 files, 2.5 MB, 4 min ago", True)}</div></div>
<div style="position:absolute;right:0;top:0;width:{right}px;height:100%;display:flex;flex-direction:column">{side_title("From your phone", "down", V("text"))}<div style="display:flex;flex-direction:column;align-items:center;text-align:center">{slot}{t("Ready to receive", 20, 28)}{t("Files from your phone land here", 13, 19, "muted", "max-width:100%;padding:0 8px;" + SHORT)}{t("Open the folder", 12, 18, "accent", "margin-top:11px")}</div>
<div style="margin-top:18px;padding:0 16px;display:flex;flex-direction:column;gap:8px">{item("file-text", "Boarding pass.pdf", "212 KB, 2 min ago", False)}</div></div>'''


def choice(title, detail, end):
    return f'<div style="min-height:52px;display:flex;align-items:center;gap:16px;border-bottom:1px solid {V("line")}"><div style="flex:1;min-width:0">{t(title, 13, 18)}{t(detail, 12, 18, "muted") if detail else ""}</div>{end}</div>'


def settings_page(today=False):
    group = lambda words: t(words, 12, color='muted', extra='margin:16px 0 2px')
    alerts = choice('Show the phone’s notifications', 'As notifications of this computer', toggle(True))
    out = f'<span class="b11" style="min-height:28px;background:{V("pane")};border:1px solid {V("line")};color:{V("danger")}">Disconnect</span>'
    return header('Settings') + f'''<div style="max-width:600px;padding:0 24px 16px;overflow:hidden">{group("This computer")}{choice("Open when the Mac starts", "So your phone finds it without you", toggle(True))}
{group(f"With {PHONE}")}{choice("Sync the clipboard", "What you copy here goes to the phone, and back", toggle(True))}{alerts}{choice("Take files without asking", f"Only from {PHONE}", toggle(False))}
{group("Files")}{choice("Saved in Downloads/SyncBridge", "", button("Show"))}{group("About")}{choice("SyncBridge 0.1.0", f"This computer shows as {ME}", out)}</div>'''


MARK = lambda color, size=18: f'<svg width="{size}" height="{size}" viewBox="0 0 100 100" fill="none" stroke-width="13"><path d="M78 26H44L30 40L50 60M22 74H56L70 60L50 40" stroke="{color}"/></svg>'


def bubble(theme, says, wall='#B9AEE0', bar='#FFFFFFD9', ink='#1D1833'):
    if says == 'asks':
        inside = file_row('image', 'Harbour at sunset.jpg', f'3.8 MB from {PHONE}') + f'<div style="margin-top:12px;display:flex;gap:8px">{button("No thanks", wide=True)}{button("Take it", main=True, wide=True)}</div>'
    else:
        inside = file_row('image', 'Harbour at sunset.jpg', '2.4 MB of 3.8 MB', 63, icon('close', 14, V('text')))
    return f'''<div style="position:relative;width:360px;height:160px;border-radius:12px;overflow:hidden;background:{wall};{variables(theme)};--z:1;font:13px system-ui;color:{V("text")}"><div style="height:26px;background:{bar};display:flex;align-items:center;justify-content:flex-end;gap:14px;padding:0 14px;color:{ink};font-size:12px"><span style="margin-right:69px">{MARK(ink, 16)}</span><span>Sat 26 Dec&ensp;16:20</span></div>
<div style="position:absolute;left:30px;top:36px;width:300px;border-radius:18px;border:1px solid {V("line")};background:{V("pane")};padding:14px">{inside}</div><svg style="position:absolute;left:161px;top:29px" width="18" height="8.5" viewBox="0 0 18 8"><path d="M0 8L7.2 1.1Q9-.6 10.8 1.1L18 8Z" fill="{V("pane")}"/></svg></div>'''


# ---- 13. Ring my phone ----

def side(under=None, away=False, theme=LIGHT, state=None, z=1, alerts='Alerts'):
    drawn = device(away, under)
    if state:
        drawn = re.sub(r'<span style="width:18px;height:10px.*?82%, charging', state, drawn, flags=re.S)
    return f'<div class="w11" style="width:244px;height:{476 if z == 1 else 560}px;{variables(theme)};--z:{z};background:{V("frame")};color:{V("text")};flex-direction:column;padding-top:38px"><div class="l11">{"".join(f"""<i style="background:{c}"></i>""" for c in ("#FF5F57", "#FEBC2E", "#28C840"))}</div>{drawn}<div style="margin-top:10px;padding:0 8px">{nav_row("files", "Files", True)}{nav_row("clipboard", "Clipboard")}{nav_row("notifications", alerts)}</div></div>'


QUIET = f'<span class="p11" style="color:{V("frame_text")};padding:0 6px">Disconnect</span>'
RING = side_pill('Ring my phone') + QUIET
RINGING = side_pill('Stop ringing', V('fill'), '#fff')


def ringing_phone(look, z=1):
    p = phone11
    notice = f'''<div style="position:absolute;left:12px;right:12px;top:250px;border-radius:26px;background:{p.V("raised")};padding:14px 16px 6px;z-index:5"><div style="display:flex;gap:12px"><b class="rnd" style="width:36px;height:36px;background:#6242D6">{MARK("#fff", 20)}</b>
<div style="flex:1;min-width:0">{p.small("SyncBridge, now")}{p.text(f"{ME} is ringing this phone", weight=500, extra="margin-top:2px")}{p.small("It stops by itself after a minute", extra="margin-top:2px")}<div style="min-height:48px;display:flex;align-items:center;margin-top:2px">{p.text("Stop", color="softtext", weight=500)}</div></div></div></div>'''
    time = f'<div style="position:absolute;left:0;right:0;top:86px;text-align:center"><p style="font-size:76px;line-height:84px;font-weight:300">16:20</p>{p.text("Saturday 26 December", 16, 22)}</div>'
    return p.phone(time + notice, look, z, back='back', height=560).replace('<span>9:41</span>', '<span></span>')


# ---- The page ----

CSS = phone11.CSS11 + '''
.w11{position:relative;display:flex;overflow:hidden;font:13px/1.45 system-ui,sans-serif;border-radius:12px}.w11 *{box-sizing:border-box}.w11 i{font-style:normal}
.pane11{position:relative;flex:1;min-width:0;margin:8px 8px 8px 0;border-radius:11px;background:var(--pane);overflow:hidden;display:flex;flex-direction:column}
.l11{position:absolute;left:14px;top:13px;display:flex;gap:8px;z-index:3}.l11 i{width:12px;height:12px;border-radius:6px}
.b11{display:inline-flex;align-items:center;justify-content:center;text-align:center;flex:none;padding:0 12px;border-radius:7px;font-size:calc(12px*var(--z))}
.p11{display:inline-flex;align-items:center;min-height:24px;padding:0 11px;border-radius:18px;font-size:calc(12px*var(--z));white-space:nowrap}
.i11{width:28px;height:28px;border-radius:7px;display:inline-flex;align-items:center;justify-content:center;flex:none}
.s11{width:30px;height:18px;padding:2px;border-radius:9px;display:inline-flex;flex:none}.s11 i{display:block;width:14px;height:14px;border-radius:7px}
.n11{min-height:40px;padding-left:20px;border-radius:9px;display:flex;align-items:center;gap:12px}
.ring{outline:2px solid var(--accent);outline-offset:2px}.ring.in{outline-offset:-2px}
.big11{width:592px}.big11 .fit{zoom:.78}.big11.wide{width:702px}.big11 .fit,.asis .fit{width:max-content;border-radius:12px;box-shadow:0 0 0 1px #1D183326,0 10px 28px #1a103a22}
.asis .fit{border-radius:14px}.asis{width:min-content}.shot.phone{width:288px}
.wall h3{width:100%;font-size:15px;font-weight:600;margin:10px 0 -14px}
.sheet{border-collapse:separate;border-spacing:0;font:13px system-ui;border-radius:12px;box-shadow:0 0 0 1px #1D183326;overflow:hidden}.sheet th{font-weight:500;font-size:12px;text-align:left;padding:10px 14px;color:var(--muted)}.sheet td{padding:9px 14px;vertical-align:middle;color:var(--text)}.sheet td.side{background:var(--frame);width:158px}.sheet .n11{width:150px}
.swatch{display:inline-block;width:16px;height:16px;border-radius:5px;vertical-align:-3px;margin-right:8px;box-shadow:inset 0 0 0 1px #1D183340}
code{font:13px ui-monospace,monospace}'''


def shot(caption, body, label='', kind='big11'):
    label = f'<b>{label}.</b> ' if label else ''
    return f'<figure class="{kind}"><div class="fit">{body}</div><figcaption>{label}{caption}</figcaption></figure>'


def section(title, words, *shots):
    return f'<section><h2>{title}</h2><p>{words}</p><div class="wall">{"".join(shots)}</div></section>'


T, P = 'Today', 'Proposed'
STATES = (('', 'At rest'), ('hover', 'Hovered'), ('pressed', 'Pressed'), ('focus', 'Keyboard focus'), ('disabled', 'Can’t be used'))


def sheet(theme, today=False):
    """Every control in every state. Where today's app has no such look, it says so."""
    kinds = (('Button', lambda s: button('Show', s), 0), ('Main button', lambda s: button('Take it', s, True), 0), ('Icon button', lambda s: icon_button('trash', s), 0),
             ('Round button', lambda s: round_button('copy', s), 2), ('Sidebar row', lambda s: nav_row('files', 'Files', state=s) if s != 'disabled' else '', 1), ('Sidebar row, selected', lambda s: nav_row('files', 'Files', True, state='' if s in ('hover', 'disabled') else s) if s != 'disabled' else '', 1),
             ('Switch, off', lambda s: toggle(False, s), 0), ('Switch, on', lambda s: toggle(True, s), 0))
    rows = ''
    for name, draw, place in kinds:
        cells = ''
        for state, _ in STATES:
            has = state == '' or state == 'hover' and not name.startswith('Switch') and 'selected' not in name
            inside = draw(state) if has or not today else ''
            cells += f'<td class="{"side" if place == 1 else ""}" style="{"background:" + V("from_phone") if place == 2 else ""}">{inside}</td>'
        rows += f'<tr><th>{name}</th>{cells}</tr>'
    return f'<table class="sheet" style="{variables(theme)};--z:1;background:{V("pane")}"><tr><th></th>' + ''.join(f'<th>{words}</th>' for _, words in STATES) + f'</tr>{rows}</table>'


def solid(theme, name, behind=None):
    """A see-through colour as it comes out on what's behind it."""
    color = theme[name]
    if len(color) == 7:
        return color
    return over(color[:7], solid(theme, behind) if behind else theme['pane'], int(color[7:], 16) / 255)


def sums():
    out = []
    for name, theme in (('light', LIGHT), ('dark', DARK)):
        def pair(what, front, back, front_on=None, back_on=None):
            ground = solid(theme, back, back_on)
            color = theme[front] if front in theme else front
            if len(color) == 9:
                color = over(color[:7], ground, int(color[7:], 16) / 255)
            out.append((what, name, color, ground, f'{contrast(color, ground):.1f}:1'))
        pair('Text on the pane', 'text', 'pane')
        pair('Small text on the pane', 'muted', 'pane')
        pair('Small text on the phone’s card', 'muted', 'from_phone')
        pair('Small text on this computer’s card', 'muted', 'from_here')
        pair('Icons and links on the pane', 'accent', 'pane')
        pair('“Open” and the round button, on the phone’s card', 'accent', 'round', back_on='from_phone')
        pair('Send, on this computer’s card', 'accent', 'round', back_on='from_here')
        pair('Text on a button', 'text', 'control', back_on='pane')
        pair('Icon on an icon button', 'muted', 'control', back_on='pane')
        pair('A button that can’t be used', 'disabled', 'control', back_on='pane')
        pair('White on the main button', '#FFFFFF', 'fill')
        pair('White on it, hovered', '#FFFFFF', 'fill_hover')
        pair('White on it, pressed', '#FFFFFF', 'fill_pressed')
        pair('An off switch on the pane', 'off', 'pane')
        pair('Its white knob', '#FFFFFF', 'off')
        pair('An off switch, hovered or pressed', 'off_hover', 'pane')
        pair('An on switch on the pane', 'accent', 'pane')
        pair('Its knob', 'knob_on', 'accent')
        pair('An on switch, hovered or pressed', 'on_hover', 'pane')
        pair('Sidebar text', 'text', 'frame')
        pair('Sidebar icons and the phone’s battery', 'frame_text', 'frame')
        pair('The selected row’s icon', 'accent', 'selected', back_on='frame')
        pair('Focus ring in the sidebar', 'accent', 'frame')
        pair('“Disconnect” and reasons a file failed', 'danger', 'pane')
        pair('The grey “is away” card', 'grey_text', 'grey')
        pair('Drawings’ outlines on the pane', 'frame_text', 'pane')
    out.append(('An off switch today', 'light', TODAY['off'], '#FFFFFF', f'{contrast(TODAY["off"], "#FFFFFF"):.2f}:1'))
    return out


USES = [('frame', 'Behind the sidebar'), ('frame_text', 'Sidebar text and icons'), ('selected', 'The selected row, and pills in the sidebar'), ('hover', 'A sidebar row, hovered'), ('text', ''), ('muted', ''), ('pane', ''), ('line', ''),
        ('control', 'Buttons'), ('track', 'Buttons, hovered'), ('row_hover', ''), ('accent', 'Icons, links, progress, an on switch, the focus ring'), ('on_accent', ''), ('device', ''), ('ink', 'The slot'), ('shade', ''), ('from_phone', ''), ('from_here', ''),
        ('fill', 'New. The main button and the violet half of Files, which today use accent'), ('fill_hover', 'New'), ('fill_pressed', 'New'), ('control_pressed', 'New'), ('selected_pressed', 'New. A sidebar row or a round button, pressed'), ('off', 'New. An off switch'), ('off_hover', 'New'), ('on_hover', 'New. An on switch, hovered or pressed'), ('knob_on', 'New. The knob of an on switch'),
        ('round', 'New. The round button on a card, white at .7 today'), ('round_hover', 'New'), ('disabled', 'New. The words of a button that can’t be used'), ('grey', 'New. “Sending is off”'), ('grey_text', 'New'), ('paper', 'New. The paper in the slot, frame today'), ('danger', 'New. Written out in Settings today')]
LIGHT['slotlight'] = TODAY['slotlight'] = '#B9A4FF'
DARK['slotlight'] = VIOLET


def values():
    def swatch(color): return f'<i class="swatch" style="background:{color}"></i><code>{color}</code>'
    return table(('In theme.rs', 'Light', 'Dark', 'For'), [(f'<code>{name}</code>', swatch(LIGHT[name]), swatch(DARK[name]), use) for name, use in USES])


def page():
    away_note = note(f'{PHONE} is away', 'What you copy now isn’t sent. Nothing is kept for later.')
    off_note = note('Sync is off', f'What you copy stays here. What {PHONE} sends is only listed.')
    clip = lambda body, **more: window('Clipboard', body, **more)
    parts = [
        section('8. Clipboard', 'Only text and links are synced, and the phone can only send while SyncBridge is open on it. The screen says both now.',
                shot('Promises pictures.', clip(empty('Hi Maya, copy here, paste there', 'Text, links and pictures, both ways', kind='image'), theme=TODAY, today=True), T),
                shot('The note carries text or a link, never a picture. The last line follows the phone’s real name.', clip(empty('Hi Maya, copy here, paste there', 'Text and links, both ways', f'{PHONE} sends while SyncBridge is open on it')), P),
                shot('Looks as if everything works. The send button does nothing.', clip(clipboard_page(today=True, away=True), theme=TODAY, away=True, today=True), T),
                shot('The phone’s grey card, without a button, because it connects by itself. Send can’t be pressed. Copy and “Open” can.', clip(clipboard_page(away=True, first=away_note), away=True), P),
                shot('Only the switch tells.', clip(clipboard_page(False, today=True), theme=TODAY, today=True), T),
                shot('Says what off means. The buttons still work, because they are pressed by hand.', clip(clipboard_page(False, first=off_note)), P),
                shot('Empty, with the phone away. The note stays on the laptop.', clip(empty(f'{PHONE} is away', 'What you copy now isn’t sent. Nothing is kept for later.', at=-110, phone_off=True), away=True), P),
                shot('Empty, with sync off.', clip(empty('Sync is off', 'What you copy stays here. The switch is at the top.', syncs=False, at=-110)), P),
                shot('At the size it opens at. A card that is one web address has “Open”.', clip(clipboard_page(), size=(900, 680)), P, 'big11 wide')),
        section('9. Alerts', 'The screen and its row are called Alerts, as on the phone.',
                shot('Sends you to Settings, where there is no such switch.', window('Notifications', alerts_page(True), TODAY, today=True), T),
                shot('The right tab, and the switch in the phone’s own words. On a Mac, one line at the bottom for banners that don’t show.', window('Alerts', alerts_page()), P)),
    ]
    small = ''
    for title, today, new in SENDING:
        small += f'<h3>{title}</h3>' + shot(today[0], today[1], T, 'asis') + shot(new[0], new[1], P, 'asis')
    parts.append(f'<section><h2>10. The small sending window</h2><p>It stays 340 wide and as tall as today. Only the bottom row and a few words change.</p><div class="wall">{small}</div></section>')
    parts.append(section('11. Buttons, rows and the switch, in every state', 'Today they only answer to the pointer. The ring is 2 px of violet with 2 px of air, inside the edge for sidebar rows, and shows only when the keyboard is used. A control that can’t be used loses its violet, because violet means “yours to press”.',
                         shot('Where a cell is empty, the app has no such look.', sheet({**TODAY, **{k: v for k, v in LIGHT.items() if k not in TODAY}}, True), T, 'asis11'), shot('The off switch goes from 1.43:1 to 3.3:1. Pressed, its knob gets 3 px wider. The selected row is where you already are, so hovering it changes nothing. A sidebar row can always be used.', sheet(LIGHT), P, 'asis11'), shot('The same, dark.', sheet(DARK), P, 'asis11')))
    today_light = 'Light, as today. There is no dark one.'
    parts.append(section('12. Dark mode', 'The phone’s own dark colours. The app follows the computer’s look, without a setting. The violet half of Files is the same in both, papers and all.',
                         shot(today_light, window('Files', files_page(), TODAY, today=True), T), shot('Files.', window('Files', files_page(), DARK), P),
                         shot(today_light, clip(clipboard_page(today=True), theme=TODAY, today=True), T), shot('Clipboard.', clip(clipboard_page(), theme=DARK), P),
                         shot(today_light, window('Notifications', alerts_page(True, True), TODAY, today=True), T), shot('Alerts, with the line about banners under a list.', window('Alerts', alerts_page(listed=True), DARK), P),
                         shot(today_light, window('Settings', settings_page(), TODAY, today=True), T), shot('Settings.', window('Settings', settings_page(), DARK), P),
                         shot(today_light, bubble(TODAY, 'asks'), T, 'asis'), shot('The question.', bubble(DARK, 'asks', '#3B3263', '#1D1833D9', '#F4F6F8'), P, 'asis'), shot('Arriving.', bubble(DARK, 'arrives', '#3B3263', '#1D1833D9', '#F4F6F8'), P, 'asis'),
                         shot('The small sending window.', sending(PHONE, 'On its way', MOVING, button('Stop', wide=True, extra='flex:0 1 96px') + button('Hide, keep sending', wide=True), DARK), P, 'asis')))
    parts.append(section('Files in the dark, at the size it opens at', 'The same screen with more room.', shot('Names fit here.', window('Files', files_page((900, 680)), DARK, (900, 680)), P, 'big11 wide')))
    parts.append(f'<section><h2>Every value for theme.rs</h2><p>Light stays as it is, apart from the new names.</p>{values()}</section>')
    parts.append(section('13. Ring my phone', 'It takes the pill that “Disconnect” has now. “Disconnect” stays beside it as plain words, and is also in Settings. Nothing gets taller.',
                         shot('One pill, to disconnect.', side(theme=TODAY, alerts='Notifications'), T, 'asis'), shot('At rest.', side(RING), P, 'asis'), shot('While it rings, the same place stops it.', side(RINGING, state='Ringing'), P, 'asis'), shot('Away, it can’t ring, so it isn’t offered.', side(QUIET, True), P, 'asis'), shot('At rest, dark.', side(RING, theme=DARK), P, 'asis'),
                         shot('The phone, locked. “Stop” here ends it on both.', ringing_phone(phone11.LIGHT), P, 'shot phone'), shot('The same.', ringing_phone(phone11.DARK), 'Proposed, dark', 'shot phone')))
    parts.append(section('With text at 1.5 times the size', 'The smallest window again. Lists scroll.',
                         shot('Clipboard, away', clip(clipboard_page(away=True, first=away_note), away=True, z=1.5)), shot('Alerts', window('Alerts', alerts_page(), z=1.5)),
                         shot('Sending', sending(PHONE, 'On its way', MOVING, button('Stop', wide=True, extra='flex:0 1 96px') + button('Hide, keep sending', wide=True), z=1.5), kind='asis'), shot('No phone', SENDING[1][2][1].replace('--z:1;', '--z:1.5;'), kind='asis'), shot('The sidebar', side(RING, z=1.5), kind='asis'), shot('The notification', ringing_phone(phone11.LIGHT, 1.5), kind='shot phone')))
    parts.append('<section><h2>Contrast</h2><p>Text needs 4.5:1, icons and the parts of controls 3:1. Controls that can’t be used keep their words readable too.</p>' + table(('What', 'Look', 'Front', 'Behind', 'Contrast'), sums()) + '</section>')
    return f'''<!DOCTYPE html><html lang="en"><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><title>SyncBridge on the computer: round eleven, for approval</title><style>{CSS}</style><body>
<h1>Round eleven, the computer</h1><p class="lead">Pictures only. The app stays as it is until you say yes. The windows are the smallest there can be, 760 by 640, unless it says otherwise. The names, files and messages are made up.</p>{"".join(parts)}</body></html>'''


if __name__ == '__main__':
    open(os.path.join(here, 'round11.html'), 'w').write(page())
    for row in sums():
        print(*row, sep='  ')
