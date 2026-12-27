"""Round thirteen of the phone, as pictures to approve before the app changes: what the owner asked
for on 2026-12-27, with his answers on it drawn in since. Each screen is drawn as the app has it today (the code on the branch
windows-and-more, read on 2026-12-27), and only what's new is added to it. Light and dark set B,
360 dp wide. Where two ways are reasonable both are drawn, and the page says what the choice is.
Writes round13.html, and only that. Run: python3 round13.py"""
import os
import sys

sys.dont_write_bytecode = True  # Reading round 12's parts must leave no file behind.
from round12 import (ALLOWED, CSS, D_NEW as D, DOTS, FILL, L_NEW as L, NAME, SPACE, T, V, art, away_note, back_row, bar, card, chip,
                     choice, contrast, faint, glyph, group, h3, handset, here, lap, line, over, p, permission, phone, pill, rings, rnd, section,
                     sized, table, toggle, wall)

HOST, ADDRESS = 'example.com', 'https://example.com/tickets/2041?seat=14C'

# Phosphor's regular icons that aren't in the repository yet, typed in from memory. The app must
# take the real files, as it did for the others (assets/icons/LICENSE).
SPEAKER = 'M155.51,24.81a8,8,0,0,0-8.42.88L77.25,80H32A16,16,0,0,0,16,96v64a16,16,0,0,0,16,16H77.25l69.84,54.31A8,8,0,0,0,160,224V32A8,8,0,0,0,155.51,24.81ZM32,96H72v64H32ZM144,207.64,88,164.09V91.91l56-43.55Z'
NEAR = 'M198,101.56a40,40,0,0,1,0,52.88,8,8,0,0,1-12-10.58,24,24,0,0,0,0-31.72,8,8,0,0,1,12-10.58Z'
FAR = 'M248,128a79.9,79.9,0,0,1-20.37,53.34,8,8,0,0,1-11.92-10.67,64,64,0,0,0,0-85.33,8,8,0,1,1,11.92-10.67A79.83,79.83,0,0,1,248,128Z'
NEW_ICONS = {
    'play': 'M232.4,114.49,88.32,26.35a16,16,0,0,0-16.2-.3A15.86,15.86,0,0,0,64,39.87V216.13A15.94,15.94,0,0,0,80,232a16.07,16.07,0,0,0,8.36-2.35L232.4,141.51a15.81,15.81,0,0,0,0-27ZM80,215.94V40l143.83,88Z',
    'pause': 'M200,32H160a16,16,0,0,0-16,16V208a16,16,0,0,0,16,16h40a16,16,0,0,0,16-16V48A16,16,0,0,0,200,32Zm0,176H160V48h40ZM96,32H56A16,16,0,0,0,40,48V208a16,16,0,0,0,16,16H96a16,16,0,0,0,16-16V48A16,16,0,0,0,96,32Zm0,176H56V48H96Z',
    'skip': 'M200,32a8,8,0,0,0-8,8v69.23L72.43,34.45A15.95,15.95,0,0,0,48,47.88V208.12a16,16,0,0,0,24.43,13.43L192,146.77V216a8,8,0,0,0,16,0V40A8,8,0,0,0,200,32ZM64,207.93V48.05l127.84,80Z',
    'quieter': SPEAKER + NEAR, 'louder': SPEAKER + NEAR + FAR,
    'sun': 'M120,40V16a8,8,0,0,1,16,0V40a8,8,0,0,1-16,0Zm72,88a64,64,0,1,1-64-64A64.07,64.07,0,0,1,192,128Zm-16,0a48,48,0,1,0-48,48A48.05,48.05,0,0,0,176,128ZM58.34,69.66A8,8,0,0,0,69.66,58.34l-16-16A8,8,0,0,0,42.34,53.66Zm0,116.68-16,16a8,8,0,0,0,11.32,11.32l16-16a8,8,0,0,0-11.32-11.32ZM192,72a8,8,0,0,0,5.66-2.34l16-16a8,8,0,0,0-11.32-11.32l-16,16A8,8,0,0,0,192,72Zm5.66,114.34a8,8,0,0,0-11.32,11.32l16,16a8,8,0,0,0,11.32-11.32ZM48,128a8,8,0,0,0-8-8H16a8,8,0,0,0,0,16H40A8,8,0,0,0,48,128Zm80,80a8,8,0,0,0-8,8v24a8,8,0,0,0,16,0V216A8,8,0,0,0,128,208Zm112-88H216a8,8,0,0,0,0,16h24a8,8,0,0,0,0-16Z',
    'mute': SPEAKER + 'M245.66,146.34a8,8,0,0,1-11.32,11.32L216,139.31l-18.34,18.35a8,8,0,0,1-11.32-11.32L204.69,128l-18.35-18.34a8,8,0,0,1,11.32-11.32L216,116.69l18.34-18.35a8,8,0,0,1,11.32,11.32L227.31,128Z',
}


def icon(name, size, color, flip=False):
    drawn = sized(f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 256 256" fill="currentColor"><path d="{NEW_ICONS[name]}"/></svg>', size, color)
    return f'<span style="display:block;transform:scaleX(-1)">{drawn}</span>' if flip else drawn


def mark(size, top, low):
    """SyncBridge's own mark, as on its notifications."""
    return f'<svg width="{size}" height="{size}" viewBox="0 0 100 100" fill="none" stroke-width="11" style="flex:none"><path d="M78 26H44L30 40L50 60" stroke="{top}"/><path d="M22 74H56L70 60L50 40" stroke="{low}"/></svg>'


# ---- 1 and 2. Remote. Always in the dark look (RemoteScreen.kt) ----

def modes(on, names):
    """The joined buttons on top: soft behind, the chosen one violet, each 48 high."""
    return f'<div style="display:flex;margin:12px 24px;padding:4px;border-radius:28px;background:{V("control")};flex:none">' + ''.join(
        f'<span class="pill t-body" style="flex:1;min-height:48px;font-weight:500;color:{"#FFFFFF" if name == on else V("text")};background:{FILL if name == on else "none"}">{name}</span>' for name in names) + '</div>'


ALL = ('Trackpad', 'Slides', 'Media')


def remote(on, inside, names=ALL, away=False):
    return phone(f'''{SPACE}{chip(D, "Away" if away else "Connected", away)}{modes(on, names)}
<div style="flex:1;min-height:0;display:flex;flex-direction:column;gap:10px;padding:0 16px 16px">{inside}</div>{bar("Remote", D)}''', D)


def block(inner, grow, back, radius=32, extra=''):
    return f'<div style="flex:{grow};min-height:0;min-width:0;border-radius:{radius}px;background:{back};display:flex;flex-direction:column;align-items:center;justify-content:center;{extra}">{inner}</div>'


def pad(hint, grow=1):
    return f'''<div style="flex:{grow};min-height:0;position:relative;border-radius:28px;background-color:#FFFFFF0F;{DOTS.format(dot="#F4F6F829")}">{T(hint, 'small', 'soft', extra="position:absolute;left:16px;right:16px;bottom:22px;text-align:center")}</div>'''


def soft_key(words, front='', height=76):
    return f'<span class="pill t-body" style="flex:1;min-height:{height}px;gap:10px;border-radius:24px;background:{V("control")};color:{V("text")}">{front}{words}</span>'


def trackpad(spot_on=None):
    """As built: the pad, "Click" and "Right click" 76 high, and "Keyboard" 56 high under them.
    With `spot_on` given, the switch for the pointer spot is under those."""
    more = '' if spot_on is None else spot(spot_on)
    return pad('Move one finger to point' if spot_on else 'Move one finger to move the pointer') + f'<div style="display:flex;gap:10px;flex:none">{soft_key("Click")}{soft_key("Right click")}</div><div style="display:flex;flex:none">{soft_key("Keyboard", glyph("keyboard", 24, V("text")), 56)}</div>' + more


def nexts(grow=2):
    volume = T('The volume keys work too', 'small', '#FFFFFFD9', extra='margin-top:4px;text-align:center')
    return block(glyph('caret', 64, '#fff') + T('Next', 'head', '#FFFFFF') + volume, grow, FILL)


def backs(grow=1):
    return block(f'<span style="display:flex;gap:8px;align-items:center">{glyph("caret", 26, V("text"), 180)}{T("Back", "btn", weight=500)}</span>', grow, V('control'))


def slides_today():
    """As built: the time since the tab was opened, thin, with a tap on it to start over."""
    return f'''<p style="align-self:center;color:{V("text")};font-size:44px;line-height:40px;font-weight:300;font-variant-numeric:tabular-nums;padding:6px 18px;flex:none">12:47</p>{nexts()}{backs()}'''


def timer(started):
    """It counts from the first slide that was turned. Regular weight at 44, as DESIGN.md 4.6 has it."""
    end = pill('Start over', V('control'), V('text'), 48, 18, 'body') if started else T('Starts with your first slide', 'small', 'soft', extra='text-align:right;max-width:150px')
    return f'''<div style="display:flex;align-items:center;justify-content:space-between;gap:12px;min-height:56px;padding:0 4px 0 10px;flex:none"><p style="color:{V("text" if started else "soft")};font-size:44px;line-height:52px;font-weight:400;font-variant-numeric:tabular-nums">{"12:47" if started else "0:00"}</p>{end}</div>'''


def spot(on):
    """The plain way to the pointer spot, on Trackpad: one switch in the house style. Its line
    says what on means, and the second line how it stands."""
    under = f'On. A bright spot follows the pointer on {NAME}' if on else 'Off'
    return f'''<div style="display:flex;align-items:center;gap:14px;min-height:56px;padding:8px 14px 8px 18px;border-radius:24px;background:{V("control")};flex:none"><div style="flex:1;min-width:0">{T("Pointer spot", weight=500)}{T(under, 'small', 'soft')}</div>{toggle(on)}</div>'''


def hold(held):
    """The round control on Slides. Held, the phone points like a laser pointer: turning and
    tilting it moves the computer's pointer, and the spot shows there. Round, where everything
    else on the screen has corners, so it can't be taken for "Back"."""
    dot = lambda ink: f'<i style="display:block;width:28px;height:28px;border-radius:14px;border:2px solid {ink};padding:6px"><i style="display:block;width:100%;height:100%;border-radius:50%;background:{ink}"></i></i>'
    if held:
        halo = ''.join(f'<i style="position:absolute;inset:-{d}px;border-radius:50%;border:2px solid {V("accent")};opacity:{o}"></i>' for d, o in ((8, .9), (18, .45)))
        return f'<b class="rnd" style="position:relative;align-self:center;width:104px;height:104px;background:{FILL};flex-direction:column;gap:6px;margin:0 18px">{halo}{dot("#FFFFFF")}{T("Pointing", "small", "#FFFFFF", 500)}</b>'
    return f'<b class="rnd" style="align-self:center;width:104px;height:104px;background:{V("control")};flex-direction:column;gap:6px;margin:0 18px">{dot(V("accent"))}{T("Hold to<br>point", "small", weight=500, extra="text-align:center;line-height:16px")}</b>'


def slides(started=True, state='rest', says='', has_gyro=True):
    """The timer on top, "Next" with all the room, and at the bottom "Back" beside the round
    control, where a thumb rests. The line above them has its room always, so nothing moves under
    a thumb that's holding."""
    says = T(says, 'small', 'text' if state == 'held' else 'soft', 500 if state == 'held' else 400, 'text-align:center')
    below = backs() + (hold(state == 'held') if has_gyro else '')
    return timer(started) + nexts() + f'<div style="min-height:20px;flex:none">{says}</div><div style="display:flex;gap:10px;align-items:stretch;height:140px;flex:none">{below}</div>'


def tile(name, words, flip=False, grow=1, height=None, on=False, state=''):
    """A tile: an icon and its word, on the soft colour, 24 at the corners. One that's on is violet
    and says so in words too."""
    ink = '#FFFFFF' if on else V('text')
    under = T(state, 'small', '#FFFFFFD9' if on else 'soft') if state else ''
    return f'''<div style="flex:{grow};min-width:0;{f"height:{height}px;" if height else "align-self:stretch;"}display:flex;align-items:center;gap:12px;padding:0 18px;border-radius:24px;background:{FILL if on else V("control")}">{icon(name, 26, ink, flip)}<div style="min-width:0">{T(words, 'btn', ink, 500)}{under}</div></div>'''


def level(width, name, words, share, value='', is_off=False):
    """A slider in the manner of a quick tile: the whole bar is the control, 64 high. The filled
    part is how far it's up. What lies on the filled part is drawn dark and the rest light, so the
    icon and the words can be read at any level."""
    inside = lambda ink: f'<div style="position:absolute;left:0;top:0;width:{width}px;height:64px;display:flex;align-items:center;gap:12px;padding:0 20px 0 18px">{icon(name, 26, ink)}{T(words, "btn", ink, 500, "flex:1")}{T(value, "btn", ink, 500, "font-variant-numeric:tabular-nums")}</div>'
    return f'''<div style="position:relative;flex:none;width:{width}px;height:64px;border-radius:24px;background:{V("control")};overflow:hidden">{inside(V("text"))}<div style="position:absolute;left:0;top:0;bottom:0;width:{share}%;overflow:hidden;background:{V("off" if is_off else "accent")}">{inside(V("surface"))}</div></div>'''


def media(volume=62, muted=False, knows=True, bright=False, says='A tap on the bar sets it there. The volume keys move it too'):
    """Tiles of different sizes for different things: the one used most is the biggest, the two
    for the track share a row, "Mute" is small beside the long bar for the volume."""
    play = block(f'<span style="display:flex;gap:6px">{icon("play", 48, V("text"))}{icon("pause", 48, V("text"))}</span>' + T('Play or pause', 'head', extra='margin-top:6px'), 1, V('control'), 24)
    tracks = f'<div style="display:flex;gap:10px;height:84px;flex:none">{tile("skip", "Previous", True)}{tile("skip", "Next")}</div>'
    if knows:
        sound = f'<div style="display:flex;gap:10px;flex:none">{tile("mute", "Muted" if muted else "Mute", grow="0 0 128px", height=64, on=muted)}{level(190, "mute" if muted else "louder", "Volume", volume, str(volume), muted)}</div>'
    else:
        sound = f'<div style="display:flex;height:64px;flex:none">{tile("mute", "Mute")}</div>'
        says = f'This phone’s volume keys make {NAME} louder and quieter'
    light = level(328, 'sun', 'Screen brightness', 80, '80') if bright else ''
    return play + tracks + sound + light + T(says, 'small', 'soft', extra='text-align:center;flex:none;padding:0 8px')


def reason(inner):
    """Why there's nothing to control, where the controls were (Words in RemoteScreen.kt)."""
    return f'<div style="flex:1;border-radius:28px;background:#FFFFFF0F;display:flex;flex-direction:column;align-items:center;justify-content:center;padding:20px">{inner}</div>'


# ---- 3. Clipboard ----

def thumb(size=56, sky='#BFD4F2', far='#8FB59A', hill='#4F7F5E', sun='#F4D58A'):
    """A made-up picture, small. In the app it's the real one."""
    return f'<svg width="{size}" height="{size}" viewBox="0 0 56 56" style="flex:none;border-radius:12px;display:block"><rect width="56" height="56" fill="{sky}"/><circle cx="40" cy="17" r="7" fill="{sun}"/><path d="M0 40L18 24L34 38L44 30L56 40V56H0Z" fill="{far}"/><path d="M0 48L16 38L34 50L56 42V56H0Z" fill="{hill}"/></svg>'


DUSK = dict(sky='#F2C9B8', far='#B78AA6', hill='#5B4A7A', sun='#FFF1D6')


def picture(mine, when, size, end=None, problem='', button='', share=None, colours=None):
    """A picture among the copied things, built like a text card: the shade and the small drawing
    say which device it's from, then a small preview with its size, then what can be done."""
    act = rnd(end, color=V('link'), icon=21) if end else ''
    how_far = f'<i class="thin" style="max-width:none;margin:8px 10px 0 0"><i style="width:{share}%;background:{V("accent")}"></i></i>' if share else ''
    trouble = T(problem, 'small', 'soft', extra='margin-top:8px;padding-right:10px') if problem else ''
    ask = f'<div style="margin-top:10px">{pill(button, height=48, pad=20)}</div>' if button else ''
    return f'''<div style="border-radius:22px;background:{V("mine" if mine else "pc")};padding:12px 6px 12px 16px;margin-bottom:10px;display:flex;align-items:center"><div style="flex:1;min-width:0"><div style="display:flex;gap:6px;align-items:center">{art("device-mobile" if mine else "laptop", 18, V("accent"))}{T(when, 'small', 'soft')}</div>
<div style="display:flex;gap:12px;align-items:center;margin-top:8px">{thumb(**(colours or {}))}<div style="min-width:0">{T("Picture", 'btn', weight=500)}{T(size, 'small', 'soft')}</div></div>{how_far}{trouble}{ask}</div>{act}</div>'''


FADED = '<b class="rnd" style="opacity:.6;'  # A send icon that can't be pressed while the computer is away (OFF in Parts.kt).
TEXTS = lambda off=False: card(False, '5 min. ago', 'Dinner at 7, Rua das Flores 12', 'copy') + card(True, '2 hr. ago', 'Gate B12, boarding 18:40', 'send').replace('<b class="rnd" style="', FADED if off else '<b class="rnd" style="')


def clips(look, cards, away=False):
    sync = f'<b class="rnd" style="width:48px;height:48px"><b class="rnd" style="width:40px;height:40px;background:{V("accent")}">{glyph("sync", 20, V("surface"))}</b></b>'
    note = away_note(look, 'margin-bottom:10px') if away else ''
    return phone(f'{SPACE}{chip(look, "Away" if away else "Connected", away, more=sync + rnd("trash", icon=21))}<div class="page" style="padding:12px 24px 0">{note}{cards}</div>{bar("Clipboard", look)}', look)


# ---- Sheets, as OfferActivity.kt, AlertsQuestion.kt and SendSheet.kt build them ----

def behind(look, kind='page'):
    """Another app, behind a sheet of SyncBridge's. Made up, and grey on purpose."""
    is_light = look['text'] == L['text']
    ink = '#00000014' if is_light else '#FFFFFF14'
    bars = ''.join(f'<i style="display:block;height:{h}px;width:{w}%;border-radius:8px;background:{ink};margin-bottom:14px"></i>' for h, w in ((120, 100), (18, 82), (18, 94), (18, 60), (150, 100), (18, 88), (18, 70)))
    top = f'<div style="height:44px;border-radius:22px;background:{ink};margin-bottom:20px;display:flex;align-items:center;padding:0 18px">{T(HOST + "/tickets/2041", "small", "soft")}</div>' if kind == 'page' else ''
    return f'<div style="position:absolute;inset:0;padding:48px 20px 0;background:{"#F7F7F9" if is_light else "#1C1B1F"}">{top}{bars}</div><div style="position:absolute;inset:0;background:#00000099;z-index:5"></div>'


def sheet(look, inner, colour='surface'):
    return f'<div class="sheet" style="background:{V(colour)};border-radius:24px;align-items:stretch">{inner}</div>'


def who(state, title=NAME, weight=400):
    """The computer on top of a sheet: its drawing in a circle, its name, and one line under it."""
    return f'''<div style="display:flex;align-items:center;gap:12px"><b class="rnd" style="width:44px;height:44px;background:{V("control")}">{art("laptop", 26, V("accent"))}</b><div style="flex:1;min-width:0">{T(title, 'btn' if weight == 500 else 'body', weight=weight)}{T(state, 'small', 'soft', extra="overflow-wrap:anywhere" + (";margin-top:4px" if weight == 500 else ""))}</div></div>'''


def answers(yes, height=60):
    """OfferAnswers: equally wide, "No thanks" the soft one, the yes in violet."""
    return f'<div style="display:flex;gap:8px;margin-top:16px">{pill("No thanks", V("control"), V("text"), height, 8, extra="flex:1")}{pill(yes, height=height, pad=8, extra="flex:1")}</div>'


def link_question(look, colour='surface'):
    """The sheet that asks about alerts, with a link in it: the question, the whole address under it, two answers 60 high."""
    return sheet(look, who(ADDRESS, f'Open {HOST} from {NAME}?', 500) + answers('Open'), colour)


def link_row(end=''):
    return f'''<div style="display:flex;align-items:center;gap:14px;min-height:60px;margin-top:14px">{art("link", 32, V("accent"))}<div style="flex:1;min-width:0">{T(HOST, weight=500)}{T(ADDRESS, 'small', 'soft', extra="white-space:nowrap;overflow:hidden;text-overflow:ellipsis")}</div>{end}</div>'''


def lost(heading, detail, again=None):
    """SendSheet when nothing went: what happened, why, "Close", and "Try again" where trying can help."""
    buttons = pill('Close', V('control'), V('text'), 48, extra='flex:1') + (pill(again, height=48, extra='flex:1') if again else '')
    return f'<div style="margin-top:14px">{T(heading, "head")}{T(detail, color="soft", extra="margin-top:4px")}</div><div style="display:flex;gap:10px;margin-top:18px">{buttons}</div>'


def over_app(look, inner, kind='page'):
    return phone(behind(look, kind) + inner, look, top='#FFFFFF')


def in_app(look, inner):
    """Inside SyncBridge the sheet lies on the shade, in the raised colour (MainActivity.kt)."""
    under = clips(look, picture(False, 'Just now', '1.2 MB', 'copy') + TEXTS())
    return under.replace('<div class="gesture">', f'<div style="position:absolute;inset:0;background:{V("shade")};z-index:8"></div>{inner}<div class="gesture">', 1)


# ---- Android's own parts: notifications and the share sheet. Roughly drawn: their look is the phone's ----

SYS_L = {**L, 'surface': '#E7E4EE', 'card': '#FCFAFF', 'ink': '#1C1B1F', 'dim': '#49454F', 'act': '#5B3FD0'}
SYS_D = {**D, 'surface': '#141218', 'card': '#2B2930', 'ink': '#E6E0E9', 'dim': '#CAC4D0', 'act': '#CBBBFF', 'text': '#E6E0E9'}


def notice(title, text, actions=(), picture_='', when='now'):
    """One notification as Android 12 and later draw it: the app's small icon and name, a title, a
    line or two, a big picture if there is one, and up to three words to tap."""
    words = ''.join(f'<span style="min-height:48px;display:flex;align-items:center;font-size:14px;font-weight:500;color:{V("act")}">{a}</span>' for a in actions)
    return f'''<div style="border-radius:28px;background:{V("card")};padding:16px 16px {4 if actions else 16}px;margin:0 12px 8px"><div style="display:flex;align-items:center;gap:8px;font-size:12px;color:{V("dim")}"><b class="rnd" style="width:20px;height:20px;background:{V("act")}">{mark(12, V("card"), V("card"))}</b>SyncBridge · {when}</div>
<p style="font-size:15px;line-height:20px;font-weight:500;color:{V("ink")};margin-top:8px">{title}</p><p style="font-size:14px;line-height:20px;color:{V("dim")};overflow-wrap:anywhere">{text}</p>{picture_}<div style="display:flex;gap:24px;margin-top:4px">{words}</div></div>'''


def locked(look, *notices, height=560):
    """The lock screen, with what's waiting on it."""
    return phone(f'''<div style="padding:64px 0 28px;text-align:center;flex:none"><p style="font-size:64px;line-height:68px;font-weight:300;color:{V("ink")}">14:02</p><p style="font-size:15px;color:{V("dim")};margin-top:2px">Sunday, 27 December</p></div>{"".join(notices)}''', look, height=height)


def screenshot(width=296, height=150):
    """A made-up screenshot, as a notification's big picture shows it: the top of a chat."""
    lines = ''.join(f'<rect x="{x}" y="{y}" width="{w}" height="22" rx="11" fill="{c}"/>' for x, y, w, c in ((16, 44, 150, '#D9DDE5'), (130, 76, 150, '#9DB7F5'), (16, 108, 190, '#D9DDE5')))
    return f'<svg width="{width}" height="{height}" viewBox="0 0 296 150" style="display:block;border-radius:16px;margin-top:10px"><rect width="296" height="150" fill="#F2F3F6"/><rect width="296" height="30" fill="#E2E5EB"/><circle cx="22" cy="15" r="8" fill="#B9C0CC"/><rect x="38" y="10" width="70" height="10" rx="5" fill="#B9C0CC"/>{lines}</svg>'


def share_sheet(look):
    """Android's own share sheet, with SyncBridge's two entries among other apps."""
    app = lambda back, drawing, words: f'<div style="width:72px;text-align:center"><b class="rnd" style="width:48px;height:48px;background:{back}">{drawing}</b><p style="font-size:12px;line-height:15px;color:{V("ink")};margin-top:6px">{words}</p></div>'
    ours = lambda words: app(FILL, mark(26, '#F4F6F8', '#CBBBFF'), words)
    row = app('#3B7A57', art('text-aa', 26, '#fff'), 'Messages') + app('#1F6F8B', glyph('send', 22, '#fff'), 'Mail') + ours('Send to my computer') + ours('Open on my computer')
    return f'''<div class="sheet" style="left:0;right:0;bottom:0;border-radius:28px 28px 0 0;background:{V("card")};padding:20px 16px 44px;align-items:stretch"><i style="display:block;width:32px;height:4px;border-radius:2px;background:{V("dim")};opacity:.5;margin:0 auto 16px"></i>
<div style="display:flex;gap:12px;align-items:center;margin:0 8px 20px">{art("link", 28, V("dim"))}<div style="min-width:0"><p style="font-size:15px;color:{V("ink")}">Your tickets</p><p style="font-size:13px;color:{V("dim")};white-space:nowrap;overflow:hidden;text-overflow:ellipsis">{ADDRESS}</p></div></div>
<div style="display:flex;justify-content:space-between">{row}</div></div>'''


# ---- 5. Ring my phone ----

def ringing(look):
    """The whole screen, on the tinted ground that Connect has. The rings are the signal the app
    already draws while it looks for a computer: here they mean "this phone is calling out"."""
    return phone(f'''{rings(((440, .14), (330, .32), (230, .6)), 270, False)}<div style="position:absolute;left:0;right:0;top:192px;display:flex;justify-content:center">{handset(156, V("body"), FILL)}</div>
<div style="position:absolute;left:26px;right:26px;top:448px;text-align:center">{T(f"{NAME} is ringing this phone", 'head')}{T("It stops by itself after a minute", color='soft', extra="margin-top:6px")}</div>
<div style="position:absolute;left:24px;right:24px;bottom:56px;display:flex">{pill("Stop", height=72, role="head", weight=400, extra="flex:1")}</div>''', look, back='ground')


# ---- 6 and 8. Permissions and Settings ----

UP, DOWN = 'Two fingers up move the page up, as on this phone', 'Two fingers up move the page down, as with a mouse wheel'


NOT_CHOSEN = 'Not chosen yet'
FOLDER_WHY = 'So SyncBridge can offer a screenshot you just took. It sees only the folder you choose, and sends nothing without your tap.'


def folder_line(state, folder='Screenshots', note=''):
    """The line for the Screenshots folder, in the house style of the page: its name, one sentence
    of why, how it stands, and what can be done. Chosen, it names the folder and can be changed or
    removed."""
    more = f'<p class="t-small" style="color:{V("soft")};margin-top:6px">{note}</p>' if note else ''
    soft = lambda words: pill(words, V('control'), V('text'), 48, 20)
    if state == 'chosen':
        stands = f'<span style="display:flex;align-items:center;gap:6px">{glyph("check", 20, V("accent"))}{T(f"Chosen: {folder}", "small", weight=500)}</span>'
        does = f'<div style="display:flex;flex-wrap:wrap;gap:8px;margin-top:12px">{soft("Change folder")}{soft("Remove")}</div>'
        row = f'<div style="margin-top:10px;min-height:24px">{stands}</div>{more}{does}'
    else:
        words, button = (NOT_CHOSEN, 'Choose folder') if state == 'none' else ('The folder isn’t there any more', 'Choose again')
        row = f'{more}<div style="display:flex;flex-wrap:wrap;align-items:center;justify-content:space-between;gap:8px 12px;margin-top:10px;min-height:24px">{T(words, "small", weight=500)}{pill(button, height=48, pad=20)}</div>'
    return f'<div style="padding:14px 0">{T("Screenshots folder", weight=500)}{T(FOLDER_WHY, "small", "soft", extra="margin-top:2px")}{row}</div>'


def nice_to_have(look, folder, over=''):
    """The end of the Permissions page as built ("Nice to have"), with the new line last."""
    lines = group('Nice to have') + permission('Questions over your home screen', f'A question from {NAME} can open by itself on your home screen, with big buttons, instead of waiting in a notification. It needs the next line too.', ALLOWED)
    lines += permission('Usage access', 'So SyncBridge knows when your home screen is showing, and can ask there instead of in a notification. It looks at nothing else.', ALLOWED) + folder
    page = phone(f'{SPACE}{back_row(look)}<div style="padding:0 24px 40px">{T("Permissions", "head", extra="padding-top:10px")}{lines}</div>', look, height='auto')
    return page.replace('<div class="gesture">', f'<div style="position:absolute;inset:0;background:{V("shade")};z-index:8"></div>{over}<div class="gesture">', 1) if over else page


def crumbs():
    """Where to go in Android's picker, as a path and not as a paragraph."""
    step = lambda words: f'<span style="display:flex;align-items:center;gap:6px">{art("folder", 22, V("accent"))}{T(words, weight=500)}</span>'
    then = glyph('caret', 14, V('soft'))
    return f'<div style="display:flex;flex-wrap:wrap;align-items:center;gap:8px;margin-top:16px;padding:14px 16px;border-radius:16px;background:{V("control")}">{step("Pictures")}{then}{step("Screenshots")}{then}{T("Use this folder", weight=500)}</div>'


def before_picker(look):
    """What the app says before Android's picker opens: a sheet in the raised colour, one button."""
    return sheet(look, T('Choose your Screenshots folder', 'head') + T('Android’s file picker opens next. In it:', color='soft', extra='margin-top:8px') + crumbs()
                 + T('On some phones “Screenshots” is inside DCIM.', 'small', 'soft', extra='margin-top:10px') + f'<div style="display:flex;margin-top:20px">{pill("Continue", extra="flex:1")}</div>', 'raised')


def wrong_folder(look, folder='Pictures'):
    """The alternative for a folder that isn't called Screenshots: ask before taking it."""
    buttons = f'<div style="display:flex;gap:8px;margin-top:20px">{pill("Use it anyway", V("control"), V("text"), 56, 8, extra="flex:1")}{pill("Choose again", pad=8, extra="flex:1")}</div>'
    return sheet(look, T(f'“{folder}” isn’t a screenshots folder', 'head') + T(f'SyncBridge would offer every new picture in “{folder}”, not only screenshots.', color='soft', extra='margin-top:8px') + buttons, 'raised')


def picker(look):
    """Android's own folder picker with its own question over it, roughly. SyncBridge draws nothing here."""
    is_light = look['text'] == L['text']
    ink = '#00000014' if is_light else '#FFFFFF14'
    tiles = ''.join(f'<i style="display:block;height:150px;border-radius:10px;background:{ink}"></i>' for _ in range(6))
    words = lambda t, size=14, color='dim', extra='': f'<p style="font-size:{size}px;line-height:{size + 6}px;color:{V(color)};{extra}">{t}</p>'
    use = f'<div style="position:absolute;left:0;right:0;bottom:44px;display:flex;justify-content:center"><span style="height:48px;padding:0 28px;border-radius:24px;background:{V("act")};color:{V("card")};font-size:14px;font-weight:500;display:flex;align-items:center;letter-spacing:.04em">USE THIS FOLDER</span></div>'
    ask = f'''<div style="position:absolute;inset:0;background:#00000066;z-index:5"></div><div style="position:absolute;z-index:6;left:28px;right:28px;top:270px;border-radius:28px;background:{V("card")};padding:24px 24px 12px">{words("Allow SyncBridge to access files in Screenshots?", 18, "ink")}
{words("This will let SyncBridge access current and future content stored in Screenshots.", 14, "dim", "margin-top:12px")}<div style="display:flex;justify-content:flex-end;gap:28px;margin-top:12px">{"".join(f'<span style="min-height:48px;display:flex;align-items:center;font-size:14px;font-weight:500;color:{V("act")}">{w}</span>' for w in ("Cancel", "Allow"))}</div></div>'''
    return phone(f'''<div style="padding:44px 16px 0">{words("Screenshots", 20, "ink", "padding:8px 4px 2px")}{words("Internal storage › Pictures › Screenshots", 13, "dim", "padding:0 4px 14px")}<div style="display:grid;grid-template-columns:1fr 1fr 1fr;gap:10px">{tiles}</div></div>{use}{ask}''', look)


def ring_setting(look, on=True):
    """The top of Settings as built, with the new switch after "Take files without asking": both
    are about what the computer may do to this phone."""
    under = 'At the ringer’s volume. A silenced phone stays silent' if on else f'Off. “Ring my phone” on {NAME} does nothing here'
    rows = T('Look', extra='margin-top:14px') + choice(('System', 'Light', 'Dark'), 'System') + line('Take files without asking', f'Only from {NAME}', toggle(False), 76)
    rows += line(f'Let {NAME} ring this phone', under, toggle(on), 76, last=True) + group('For the remote').replace('padding:24px 0 0', 'padding:24px 0 4px') + line('Natural scrolling', UP, toggle(True), last=True)
    return phone(f'{SPACE}{back_row(look)}<div style="padding:0 24px 24px">{rows}</div>', look, height='auto')


def ringing_silent(look):
    """RingScreen.kt as built, with one line more while the phone is on silent."""
    said = T(f'{NAME} is ringing this phone', 'head') + T('On silent, so it makes no sound', weight=500, extra='margin-top:6px') + T('It stops by itself after a minute', color='soft', extra='margin-top:2px')
    return phone(f'''{rings(((440, .14), (330, .32), (230, .6)), 270, False)}<div style="position:absolute;left:0;right:0;top:192px;display:flex;justify-content:center">{handset(156, V("body"), FILL)}</div>
<div style="position:absolute;left:26px;right:26px;top:448px;text-align:center">{said}</div>
<div style="position:absolute;left:24px;right:24px;bottom:56px;display:flex">{pill("Stop", height=72, role="head", weight=400, extra="flex:1")}</div>''', look, back='ground')


def settings(look, follows=True):
    """SettingsPage.kt as built, with a group for the remote after "Take files without asking"."""
    caret = glyph('caret', 18, V('soft'))
    top = f'''<div style="display:flex;align-items:center;gap:16px;padding:10px 0 22px;border-bottom:1px solid {V("line")}"><span style="position:relative"><i style="position:absolute;left:-6%;right:-6%;bottom:-16%;height:34%;background:radial-gradient(ellipse closest-side,{V("shadow")},transparent)"></i>{lap(92, V("body"), FILL, notch=V("notch"))}</span>
<div style="min-width:0">{T(NAME, 'head')}{T("Connected", color='soft')}</div></div>
{T("Connect by itself", extra="margin-top:20px")}{choice(("Every time", "Only while SyncBridge is open"), "Every time")}{T("Look", extra="margin-top:14px")}{choice(("System", "Light", "Dark"), "System")}
{line("Take files without asking", f"Only from {NAME}", toggle(False), 76)}'''
    for_remote = group('For the remote').replace('padding:24px 0 0', 'padding:24px 0 4px') + line('Natural scrolling', UP if follows else DOWN, toggle(follows), last=True)
    for_remote += T('Pointer speed', extra='margin-top:14px') + choice(('Slow', 'Medium', 'Fast'), 'Medium')
    rest = f'<div style="height:16px;border-bottom:1px solid {V("line")}"></div>' + line('Permissions', '5 of 8 allowed', caret, 70) + line('Received files', 'Saved in Download/SyncBridge', height=70) + line('This phone’s name', 'Manish’s Pixel', height=70) + line('About SyncBridge', 'Version 0.1.0, free and open source', height=70, last=True)
    return phone(f'{SPACE}{back_row(look)}<div style="padding:0 24px 40px">{top}{for_remote}{rest}</div>', look, height='auto')


# ---- The page ----

MORE_CSS = '''
figcaption span{font-size:13px}.scroll{overflow-x:auto}.scroll table{min-width:620px}
@media (max-width:520px){body{padding:24px 16px 64px}.wall{gap:28px 16px}}'''


def shot(label, caption, body, source, zoom=.8):
    """One picture, with what it shows and the guidance its choice follows."""
    return f'<figure style="width:{360 * zoom:.0f}px"><div class="fit" style="zoom:{zoom};border-radius:{24 / zoom:.0f}px">{body}</div><figcaption><b>{label}.</b> {caption}<span>{source}</span></figcaption></figure>'


def both(label, caption, make, source):
    """The same screen in light and in dark set B."""
    return shot(label, caption, make(L), source) + shot(label + ', dark', 'The same.', make(D), source)


def both_sys(label, caption, make, source):
    return shot(label, caption, make(SYS_L), source) + shot(label + ', dark', 'The same.', make(SYS_D), source)


BUILT = 'As built'


def remote_section():
    away = reason(away_note(D, 'align-self:stretch'))
    ask = reason(T(f'{NAME} hasn’t said yes to this yet', 'head', extra='text-align:center') + pill(f'Ask {NAME}', extra='margin-top:16px'))
    return section('1. Remote: a third mode, “Media”', p('Redrawn after your answer: tiles in the manner of quick settings, and the volume as a bar you drag. The Remote tab is always in the dark look, so it’s drawn once. “Media” is only there when the computer says it takes media keys.') +
        p('Only the manner is borrowed. The shapes, colours and type are the app’s own: the soft colour for a tile, 24 dp at the corners, violet for what’s on. The tiles aren’t a row of the same card: “Play or pause” is the big one because it’s used most, the two for the track share a row, “Mute” is small beside the long bar, and a bar isn’t a tile at all.'),
        h3('The third mode'),
        wall(shot(BUILT, 'Two modes. This is also what shows when the computer doesn’t take media keys: no third button, nothing dead.', remote('Trackpad', trackpad(), ALL[:2]), 'RemoteScreen.kt. Rule 11: what shows has to work'),
             shot('Proposed', 'Three joined buttons, each 48 dp high and 101 wide.', remote('Trackpad', trackpad()), 'Material 3, segmented buttons: two to five choices of which one holds')),
        h3('Media', 'The computer tells the phone its volume, from 0 to 100, and whether it’s muted. So the bar stands where the volume stands, and dragging it sets a level. It isn’t told whether something is playing, so “Play or pause” doesn’t pretend to know and is never violet.'),
        wall(shot('The tiles and the bar', 'The bar is 64 dp high and all of it can be touched. The light part is how far it’s up, with its number. A screen reader says “Volume, 62 percent, slider”, and its own swipes move it.', remote('Media', media()), 'Material 3, sliders: for a range, with its value. WCAG 4.1.2: name, role and value. Hoober: what’s used most is biggest and central'),
             shot('Without dragging', 'A tap anywhere on the bar puts the volume there. The phone’s own volume keys move the same bar, a step at a time: here two presses up. The line under it says both.', remote('Media', media(72)), 'WCAG 2.5.7: what a drag does, a tap must do too. Rule of the craft: every gesture also has a button'),
             shot('Muted', 'The tile turns violet and its word becomes “Muted”. The bar keeps its place and goes grey, with the crossed speaker.', remote('Media', media(muted=True)), 'WCAG 1.4.1: not by colour alone. Nielsen Norman, visibility of system status')),
        h3('“And such”: one more bar, to take or leave', 'The computer’s screen brightness, in the same manner. It isn’t possible on every computer: a desktop screen often can’t be dimmed from the computer at all. Where it can’t, the bar isn’t there.'),
        wall(shot('With screen brightness', 'A second bar under the first. “Play or pause” gives up the room.', remote('Media', media(bright=True)), 'Rule 11: only shown where it works. Apple, settings: few controls')),
        h3('When the computer doesn’t say its volume', 'An older SyncBridge there, or a Linux desktop that doesn’t tell. No bar, because it couldn’t show where the volume stands. The phone’s volume keys still make it louder and quieter, and “Mute” is a tile without a state.'),
        wall(shot('The keys only', 'The line says what the keys do.', remote('Media', media(knows=False)), 'Rule 11. Nielsen Norman, visibility of system status: never show a state that isn’t known')),
        h3('When there’s nothing to control', 'The same as in the other two modes, in the place of the controls.'),
        wall(shot('Away', 'The grey card, as built.', remote('Media', away, away=True), 'RemoteScreen.kt, AwayNote'), shot('Not allowed yet', 'As built: one button asks the computer.', remote('Media', ask), 'RemoteScreen.kt. Ruling: “Ask (name)”')))


def slides_section():
    teach = f'Hold the circle and turn the phone to point on {NAME}'
    return section('2. Slides: a timer, and pointing with the phone', p('Redrawn after your answer. A round control at the bottom, where a thumb rests. While it’s held, turning and tilting the phone moves the pointer on the computer, like a laser pointer, and the bright spot shows there. Letting go ends both.') +
        p('“Next” keeps the most room, and nothing sits beside it. “Back” shares the bottom row with the circle, 10 dp from it and 40 from “Next”. The circle is the one round thing on a screen of corners, so it isn’t taken for a button that turns a slide. A thumb that’s holding it can’t reach “Next”: the other hand, or the volume keys, turn the slide meanwhile.'),
        h3('The timer', 'As drawn before: it counts from the first slide that was turned.'),
        wall(shot(BUILT, 'The time since the tab was opened, in a thin weight. A tap on it starts it over, which nothing shows.', remote('Slides', slides_today(), ALL[:2]), 'RemoteScreen.kt'),
             shot('Before the first slide', 'It waits at 0:00, in the quiet colour, and says when it starts.', remote('Slides', slides(False)), 'Nielsen Norman, visibility of system status'),
             shot('Running', '44 dp digits of equal width, regular weight: the capitals are about 5 mm high, which reads at arm’s length. “Start over” is a button, 48 dp high.', remote('Slides', slides()), 'DESIGN.md 4.6: regular, not light. WCAG 1.4.3: 12.9 to 1. WCAG 2.5.8: 48 dp')),
        h3('Hold to point'),
        wall(shot('At rest, the first time', 'The circle is 104 dp across, with its words in it. One line teaches it, at the place, and looks like no control. It leaves after the first hold and doesn’t come back. Its room stays, so nothing jumps.', remote('Slides', slides(says=teach)), 'DESIGN.md 4.17: one hint, at the place, once. Nielsen Norman, instructional overlays. Hoober: the thumb rests low'),
             shot('Held', 'The circle turns violet, two rings stand around it as around a finger on the pad, the word is “Pointing”, and the line says what moving the phone does now. One tick in the hand. The rings don’t move, so “Remove animations” changes nothing here.', remote('Slides', slides(state='held', says=f'Turn the phone. The spot is on {NAME}')), 'WCAG 1.4.1: not by colour alone. Nielsen Norman, visibility of system status. Apple, motion: only with a purpose'),
             shot('Just let go', 'Back as it was, with one quiet line that goes after a moment. The spot is gone from the computer.', remote('Slides', slides(says='The spot is off')), 'Nielsen Norman, visibility of system status'),
             shot('Later', 'No line any more.', remote('Slides', slides()), 'DESIGN.md 4.17: never shown twice')),
        h3('A phone without a gyroscope', 'The circle isn’t there, and “Back” has the row.'),
        wall(shot('No circle', '', remote('Slides', slides(has_gyro=False)), 'Rule 11: what shows has to work')),
        h3('The other way: a switch on Trackpad, and a finger', 'For anyone who can’t hold and tilt, and for phones without a gyroscope. “Pointer spot” is a switch under the keyboard button on Trackpad. On, the spot follows the pointer, which one finger moves on the pad. It stays on until it’s switched off.'),
        wall(shot('Off', 'The row is 56 dp high and all of it can be tapped.', remote('Trackpad', trackpad(False)), 'WCAG 2.5.4: what motion does, a control must do too. WCAG 2.5.7. Rule of the craft: every gesture also has a button'),
             shot('On', 'The knob moves, the track turns violet, and the words say so too.', remote('Trackpad', trackpad(True)), 'Material 3, switch. Nielsen Norman, toggle switches. WCAG 1.4.1')))


def clipboard_section():
    here_ = picture(False, 'Just now', '1.2 MB', 'copy')
    waiting = picture(True, 'On this phone, not sent', '1.2 MB', 'send', colours=DUSK)
    going = picture(True, 'On this phone', '0.8 of 1.2 MB', share=66, colours=DUSK)
    big = picture(True, 'On this phone, not sent', '7.4 MB', problem='Too big for the clipboard, which takes pictures up to 5 MB. It can go as a file.', button='Send as a file', colours=DUSK)
    cannot = picture(True, 'On this phone, not sent', '1.2 MB', problem=f'{NAME} can’t take a picture on its clipboard. It can go as a file.', button='Send as a file', colours=DUSK)
    return section('3. Clipboard: pictures', p('A picture is a card like a text: the shade and the small drawing say which device it’s from. In the card are a small preview, the word “Picture” and its size. The icon at the end is the one a text has: copy for the computer’s, send for this phone’s.'),
        h3('A picture from the computer, among texts'),
        wall(both('In the list', 'The preview is 56 dp, enough to tell which picture it is.', lambda look: clips(look, here_ + TEXTS()), 'ClipboardScreen.kt, Card. Material 3, lists: the picture leads, the control ends the row')),
        h3('Sending one from the phone', 'With sync on it goes by itself while the app is in front, as text does. Otherwise it waits on top with the send icon.'),
        wall(both('Waiting', '“On this phone, not sent”, as for text.', lambda look: clips(look, waiting + TEXTS()), 'ClipboardScreen.kt'),
             both('Going', 'A picture takes a moment, so the card says how far it is, as a file does.', lambda look: clips(look, going + TEXTS()), 'Nielsen Norman, response times: past a second, show progress')),
        h3('Too big'),
        wall(both('More than 5 MB', 'What happened, the limit, and the one thing to do next. The send icon is gone, because it can’t go this way.', lambda look: clips(look, big + TEXTS()), 'Rule 9: an error says what happened and what to do. Nielsen Norman, error messages')),
        h3('The computer doesn’t take pictures'),
        wall(both('Can’t take it', 'The same card with the other reason. “Send as a file” goes through Files, and the computer is asked as for any file.', lambda look: clips(look, cannot + TEXTS()), 'Rule 11: nothing dead. GOAL: nothing arrives without a yes')),
        h3('Away'),
        wall(both('Away', 'As built: the grey card on top, and the send icons fade and can’t be pressed.', lambda look: clips(look, waiting.replace('<b class="rnd" style="', FADED) + TEXTS(True), away=True), 'ClipboardScreen.kt, AwayNote')))


def link_section():
    ask = lambda title: lambda look: locked(look, notice(title, ADDRESS, ('No thanks', 'Open')))
    state = lambda words, inner: lambda look: over_app(look, sheet(look, who(words) + inner))
    stop = f'<div style="display:flex;margin-top:14px">{pill("Stop", V("control"), V("text"), 48, extra="flex:1")}</div>'
    return section('4. A link opens on the other device', p('The computer offers a link, and the phone asks before it opens: nothing arrives without a yes. The question is built like the one about alerts, which is the sheet a file’s question uses: the computer’s drawing, the question, what it’s about in the quiet colour, and “No thanks” beside the yes, both 60 dp high. An answer in its first 0.6 seconds doesn’t count.'),
        h3('The question, in the app', 'The question names the site, and the whole address stands under it, never cut. A whole address can be a hundred letters long, and the site is the part that says where it leads.'),
        wall(both('In the app', '“No thanks” and “Open”. “Open” is the word the app already has for a web address on a Clipboard card.', lambda look: in_app(look, link_question(look, 'raised')), 'AlertsQuestion.kt, OfferAnswers. Material 3, bottom sheets')),
        h3('While the app is closed', 'A notification with the same question and the same two words. “Open” needs the phone unlocked, as “Allow” does today. A tap on the notification asks again in the sheet, over whatever is open.'),
        wall(both_sys('The notification', 'Android draws it: the look is the phone’s.', ask(f'Open {HOST} from {NAME}?'), 'Notices.kt, the offers. Android, notifications: actions are short verbs'),
             both('The sheet over another app', 'After a tap on the notification.', lambda look: over_app(look, link_question(look)), 'OfferActivity.kt')),
        h3('From the phone: “Open on my computer”', 'A second entry in every app’s share sheet, beside “Send to my computer”. The entry’s words are fixed when the app is built, so they can’t carry the computer’s name. The sheet that follows does.'),
        wall(both_sys('The share sheet', 'Android’s own. The two entries are SyncBridge’s.', lambda look: over_app(look, share_sheet(look)), 'strings.xml, share_label')),
        h3('Then, in the small sheet', 'The sheet that sending a file uses. The computer asks there, so the phone waits.'),
        wall(both('Waiting', '“Asked. Look at (name)”, as the remote says it. “Stop” takes the question back.', state(f'Asked. Look at {NAME}', link_row() + stop), 'SendSheet.kt. Nielsen Norman, visibility of system status'),
             both('Yes', 'It closes by itself after a moment, as it does for a file.', state(f'It opened on {NAME}', link_row(glyph('check', 20, V('accent')))), 'SendSheet.kt'),
             both('No', 'What happened, and “Close”. No “Ask again”: sharing it once more does that.', state('Connected', lost(f'{NAME} said no thanks', 'The link wasn’t opened.')), 'Android, permissions: after a no, don’t nag'),
             both('Away', 'As built for a file.', state('It’s asleep, or on another network', lost('Nothing was sent', f'{NAME} is away. Nothing is kept for later.', 'Try again')), 'SendSheet.kt')))


def ring_section():
    stop = lambda look: locked(look, notice(f'{NAME} is ringing this phone', 'Tap “Stop” when you’ve found it', ('Stop',)))
    after = lambda look: locked(look, notice(f'{NAME} rang this phone', 'At 14:02, for a minute. Nobody stopped it.', when='14:03'))
    return section('5. Ring my phone', p('The computer asks, and the phone rings until someone stops it. One screen, on the tinted ground that Connect has, with the phone, the rings the app already draws for “looking”, one sentence, and one button. The rings stop when the ringing stops, and with “Remove animations” on they stand still. That it stops by itself after a minute is my proposal, so a phone nobody finds doesn’t ring on.'),
        h3('While it rings'),
        wall(both('Unlocked', '“Stop” is 72 dp high and as wide as the screen allows, low, where the thumb is. Nothing else can be tapped.', ringing, 'Hoober. WCAG 2.5.8. WCAG 2.2.2: what moves can be stopped. Rule 4: the app’s own motifs'),
             both_sys('Locked', 'A notification with “Stop”. From Android 14 only alarm and calling apps may cover the lock screen without being asked, so this is what a locked phone shows.', stop, 'Android, notifications: time-sensitive ones, and full-screen intents')),
        h3('After', '“Stop” puts the screen away and the phone is where it was: nothing more to say, the person did it. If nobody stopped it, one quiet notification says why the phone rang.'),
        wall(both_sys('Nobody stopped it', 'Quiet, once, and it goes with a swipe.', after, 'Nielsen Norman, visibility of system status. Apple, notifications: not several about one thing')))


def screenshot_section():
    offer = lambda look: locked(look, notice(f'Send this screenshot to {NAME}', 'Screenshot_20261227-140212.png, 1.2 MB', ('Send',), screenshot()), height=600)
    name = 'Screenshot_…140212.png'
    row = lambda detail, end='', share=None: f'''<div style="display:flex;align-items:center;gap:14px;min-height:60px;margin-top:14px">{art("image", 32, V("accent"))}<div style="flex:1;min-width:0">{T(name, weight=500, extra="white-space:nowrap;overflow:hidden")}{T(detail, 'small', 'soft')}{f'<i class="thin" style="max-width:none;margin:6px 0 0"><i style="width:{share}%;background:{V("accent")}"></i></i>' if share else ''}</div>{end}</div>'''
    stop = f'<div style="display:flex;margin-top:14px">{pill("Stop", V("control"), V("text"), 48, extra="flex:1")}</div>'
    state = lambda words, inner: lambda look: over_app(look, sheet(look, who(words) + inner), 'chat')
    return section('6. Sending a screenshot that was just taken', p('Redrawn after your ruling: no photos permission. The offer only comes once you’ve chosen your Screenshots folder (section 9), and only while the computer is there, because nothing is kept for later. A tap on the notification, or on “Send”, is the yes. A new screenshot takes the place of the last offer.'),
        h3('The offer'),
        wall(both_sys('The notification', 'With the screenshot as its picture, so it’s plain which one goes.', offer, 'Android, notifications: a big picture, one action. Apple, notifications: not several about one thing')),
        h3('After a tap', 'The small sheet that sending from another app uses, over whatever is open. It closes by itself once the file is there.'),
        wall(both('Going', '', state('Sending 1 file', row('0.8 of 1.2 MB', share=66) + stop), 'SendSheet.kt'),
             both('It arrived', '', state('It arrived', row('It arrived', glyph('check', 20, V('accent')))), 'SendSheet.kt'),
             both('Away', 'If the computer went away in between.', state('It’s asleep, or on another network', lost('Nothing was sent', f'{NAME} is away. Nothing is kept for later.', 'Try again')), 'SendSheet.kt')))


def alerts_section():
    return section('7. Alerts: when the computer closes a notification', p('I’d leave the tab as it is, so there’s no picture. The line under the switch has one job: it proves that alerts arrive, with the time of the last one. Closing a notification on the computer is something the person did themselves and saw happen, and a second fact in that line would weaken the first. The notification simply leaves the phone, as it does when a message is read on another device.') + p('Nielsen Norman, visibility of system status: say what the system did, not what the person just did.'))


def settings_section():
    return section('8. Settings: choices for the remote', p('Settled by your answers: the switch is called “Natural scrolling”, and “Pointer speed” is there in three steps, drawn with the joined buttons the page already has for “Look”. They’re a group, “For the remote”, right after “Take files without asking”, with space and a line before “Permissions”. The group’s heading is a plain line in sentence case, as on the Permissions page.') +
        p('The line under the switch says which way it goes, with the thing people know it from: this phone, or a mouse wheel. “Tap the pad to click” is left out: a tap is how a trackpad works, and the “Click” button is there for anyone who’d rather press.'),
        wall(shot('On', '', settings(L), 'macOS and GNOME: “Natural scrolling”. Material 3, switch. WCAG 2.5.7: three steps need no dragging'), shot('Off', 'The second line turns with it.', settings(L, False), 'Nielsen Norman, toggle switches'),
             shot('On, dark', '', settings(D), 'The same'), shot('Off, dark', '', settings(D, False), 'The same')))


def folder_section():
    saf = 'Android, Storage Access Framework: the person picks a folder, and the app keeps access to it and what’s in it'
    inside = 'Only screenshots in it are offered: pictures in a folder called Screenshots, or whose name begins with “Screenshot”.'
    return section('9. Screenshots: choosing the folder', p('You ruled that there’s no photos permission. The person picks their Screenshots folder once, in Android’s own folder picker, and SyncBridge then notices a new picture in it. It sees that folder and nothing else.'),
        h3('The line on the Permissions page', 'The last line under “Nice to have”, built like the others. Its state is a word, with a tick once a folder is chosen, and the folder’s name.'),
        wall(both('Not chosen yet', 'One button. It doesn’t open the picker at once: first the app says where to look (next row).', lambda look: nice_to_have(look, folder_line('none')), 'PermissionsPage.kt. Android, permissions: one sentence of why, about the person'),
             both('Chosen', 'The folder’s name, and two quiet buttons. “Remove” gives the folder back and switches the offers off, with no question: choosing again undoes it.', lambda look: nice_to_have(look, folder_line('chosen')), saf + '. Nielsen Norman, confirmation: only before what’s serious'),
             both('The folder is gone', 'It was renamed or removed, or Android’s settings took the access away. It says so, and the one button chooses again.', lambda look: nice_to_have(look, folder_line('gone')), 'Rule 9: what happened and what to do. Android, permissions: after access is lost, be specific')),
        h3('Around Android’s picker', 'The app can’t draw inside the picker, so it says where to go just before: a path of three steps, not a paragraph. Where the phone lets it, the picker opens in that folder already, and all that’s left is “Use this folder” and Android’s “Allow”. A tap beside the sheet, or Back, leaves without choosing.'),
        wall(both('Before', 'After “Choose folder”. One sheet, one button.', lambda look: nice_to_have(look, folder_line('none'), before_picker(look)), 'Android, special permissions: explain before sending people to a system screen. Nielsen Norman, instructional overlays: short, at the place'),
             both_sys('Android’s picker', 'Android’s own, drawn roughly: the folder, “Use this folder”, then its question, once.', picker, saf + '. The picker can be opened at a suggested folder'),
             both('After', 'Back on the page, the line has changed and the hand feels one tick, as for any permission.', lambda look: nice_to_have(look, folder_line('chosen')), 'PermissionsPage.kt. Nielsen Norman, visibility of system status')),
        h3('A folder that isn’t “Screenshots”', 'Someone picks the whole of Pictures, or the camera’s folder. Android itself doesn’t let Download or the whole storage be picked. <b>What I’d do: take it,</b> and offer only what is a screenshot, so a photo is never offered by mistake. The line says so. The other way is to ask again, which stops people who chose on purpose.'),
        wall(both('Recommended: take it', 'Picking Pictures works, because Screenshots is inside it.', lambda look: nice_to_have(look, folder_line('chosen', 'Pictures', inside)), 'Nielsen Norman, error prevention: be forgiving. Android, permissions: ask for less'),
             both('The other way: ask', 'A sheet, back from the picker.', lambda look: nice_to_have(look, folder_line('none'), wrong_folder(look)), 'Nielsen Norman, confirmation: name the outcome on the buttons')),
        h3('The offer, and switching it off', 'The offer is the notification in section 6, and it only comes while a folder is chosen. It’s switched off where it was switched on: “Remove” on this line. Android’s own settings for SyncBridge’s notifications can silence it too.'))


def ring_section_more():
    return section('10. Ringing: the switch, and a phone on silent', p('For the record of how things look. Neither is in the phone’s code yet (read on 27 December), so this is where I’d put them.'),
        h3('In Settings', '“Let (name) ring this phone”, on from the start. It sits right after “Take files without asking”: both are about what the computer may do to this phone. The line under it says what on means.'),
        wall(both('On', '', ring_setting, 'Ruling of 27 December. Material 3, switch: the label says what on does'),
             both('Off', 'The second line turns with it.', lambda look: ring_setting(look, False), 'Nielsen Norman, toggle switches')),
        h3('On silent', 'Ringing respects silent, so a silenced phone shows the screen and makes no sound. One line says why, between the heading and the line that’s there today.'),
        wall(both('The ring’s screen on silent', 'In the text colour and a heavier weight, because it explains what the person notices first: no sound.', ringing_silent, 'RingScreen.kt. Nielsen Norman, visibility of system status. WCAG 1.4.1')))


def picked():
    """Contrast of every new pair of colours on this page."""
    d, soft_d = D['surface'], over('#FFFFFF', D['surface'], .11)
    rows = [('Words and icons on a tile, dark: “Play or pause”, “Previous”, “Mute”, “Hold to point”', '#F4F6F8', soft_d, 4.5), ('White on violet: “Muted”, “Pointing”, the chosen mode, “Stop”', '#FFFFFF', FILL, 4.5),
            ('The bar: its filled part against the rest', '#CBBBFF', soft_d, 3), ('The bar: dark words and icon on the filled part', d, '#CBBBFF', 4.5),
            ('The bar while muted: the grey part against the rest', '#9D95C0', soft_d, 3), ('The bar while muted: dark words on the grey part', d, '#9D95C0', 4.5),
            ('The rings around the held circle, and its spot at rest', '#CBBBFF', d, 3), ('The line under the controls, dark', '#CFC9E3', d, 4.5),
            ('The second line under “Pointer spot”, dark', '#CFC9E3', soft_d, 4.5), ('The switch that’s off, on its soft row, dark', '#9D95C0', soft_d, 3),
            ('The timer before it starts, dark', '#CFC9E3', d, 4.5),
            ('“Picture” on the computer’s card, light and dark', '#0B0D10', L['pc'], 4.5), ('', '#F4F6F8', D['pc'], 4.5),
            ('The size and the reason on the phone’s card, light and dark', '#565E6C', L['mine'], 4.5), ('', '#CFC9E3', D['mine'], 4.5),
            ('The size on the computer’s card, light and dark', '#565E6C', L['pc'], 4.5), ('', '#CFC9E3', D['pc'], 4.5),
            ('The address under the question, on the raised sheet, dark', '#CFC9E3', D['raised'], 4.5), ('“No thanks” on its soft button over the raised sheet, dark', '#F4F6F8', over('#FFFFFF', D['raised'], .11), 4.5),
            ('The ringing screen’s sentence on the tinted ground, light and dark', '#565E6C', L['ground'], 4.5), ('', '#CFC9E3', D['ground'], 4.5),
            ('The path in the sheet before the picker: words on its soft ground, light and dark', '#0B0D10', L['control'], 4.5), ('', '#F4F6F8', over('#FFFFFF', D['raised'], .11), 4.5),
            ('“Change folder” and “Remove” on their soft buttons, light and dark', '#0B0D10', L['control'], 4.5), ('', '#F4F6F8', soft_d, 4.5),
            ('The line about silent on the ringing screen, light and dark', '#0B0D10', L['ground'], 4.5), ('', '#F4F6F8', D['ground'], 4.5)]
    return [(what, front, back, contrast(front, back), needs) for what, front, back, needs in rows]


def page():
    sw = lambda c: f'<i class="sw" style="background:{c}"></i>{c}'
    last = section('The colours of what’s new', p('Every pair is from the app’s own two sets. Words need 4.5 to 1, the parts of controls 3 to 1.'),
        '<div class="scroll">' + table(('What', 'Front', 'Behind', 'Contrast', 'Needs'), [(what or 'The same, dark', sw(front), sw(back), ('' if ratio >= needs else '!') + f'{ratio:.1f}', needs) for what, front, back, ratio, needs in picked()]) + '</div>')
    lead = '''<h1>Round thirteen, the phone</h1><p class="lead">Pictures only. The app stays as it is until you say yes. Every phone is 360 dp wide, in light and in dark set B. What’s already built is drawn as it is, and only what you asked for on 27 December is added. Names, addresses and pictures are made up. The text is in this Mac’s own font, a little narrower than the phone’s.</p>
<p class="lead">Under each picture is the code it was drawn from or the published guidance its choice follows. The icons for play, pause, the track, the volume and the sun are Phosphor’s regular ones, typed in for this page: they aren’t in the project yet and have to be added from Phosphor’s own files. Notifications and the share sheet belong to Android, so they’re drawn roughly.</p>
<p class="lead">Sections 1, 2 and 8 were redrawn after your answers on 27 December: the media controls as tiles with a volume bar, pointing by holding a circle and turning the phone, “Natural scrolling”, and pointer speed in three steps. Sections 6 and 9 follow your ruling that a screenshot is noticed in a folder you choose, with no photos permission, and section 10 shows the switch for ringing and the ring’s screen on silent. Still yours to decide: what happens when the folder chosen isn’t “Screenshots” (section 9: I’d take it, and only offer screenshots).</p>'''
    return f'''<!DOCTYPE html><html lang="en"><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><title>SyncBridge on the phone: round thirteen, for approval</title><style>{CSS}{MORE_CSS}</style><body>
{lead}{remote_section()}{slides_section()}{clipboard_section()}{link_section()}{ring_section()}{screenshot_section()}{alerts_section()}{settings_section()}{folder_section()}{ring_section_more()}{last}</body></html>'''


if __name__ == '__main__':
    open(os.path.join(here, 'round13.html'), 'w').write(page())
    for what, front, back, ratio, needs in picked():
        print(f'{ratio:5.1f}  needs {needs}  {what or "  the same, dark"}')
