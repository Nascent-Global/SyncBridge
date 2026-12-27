"""Round thirteen of the phone, as pictures to approve before the app changes: what the owner asked
for on 2026-12-27. Each screen is drawn as the app has it today (the code on the branch
windows-and-more, read on 2026-12-27), and only what's new is added to it. Light and dark set B,
360 dp wide. Where two ways are reasonable both are drawn, and the page says what the choice is.
Writes round13.html, and only that. Run: python3 round13.py"""
import os
import sys

sys.dont_write_bytecode = True  # Reading round 12's parts must leave no file behind.
from round12 import (ALLOWED, CSS, D_NEW as D, DOTS, FILL, L_NEW as L, NAME, NOT_YET, SPACE, T, V, art, away_note, back_row, bar, card, chip,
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


def trackpad():
    """As built: the pad, "Click" and "Right click" 76 high, and "Keyboard" 56 high under them."""
    return pad('Move one finger to move the pointer') + f'<div style="display:flex;gap:10px;flex:none">{soft_key("Click")}{soft_key("Right click")}</div><div style="display:flex;flex:none">{soft_key("Keyboard", glyph("keyboard", 24, V("text")), 56)}</div>'


def nexts(grow=2, row=False):
    volume = T('The volume keys work too', 'small', '#FFFFFFD9', extra='margin-top:4px;text-align:center')
    return block(glyph('caret', 44 if row else 64, '#fff') + T('Next', 'head', '#FFFFFF') + ('' if row else volume), grow, FILL)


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
    """One switch in the house style: its line says what on means, and the second line how it stands."""
    under = f'On. A bright spot follows the pointer on {NAME}' if on else 'Off'
    return f'''<div style="display:flex;align-items:center;gap:14px;min-height:56px;padding:8px 14px 8px 18px;border-radius:24px;background:{V("control")};flex:none"><div style="flex:1;min-width:0">{T("Pointer spot", weight=500)}{T(under, 'small', 'soft')}</div>{toggle(on)}</div>'''


def slides(started=True, spot_on=False, with_pad=False):
    if with_pad:
        return timer(started) + spot(True) + pad('Move one finger to point', 1) + f'<div style="display:flex;gap:10px;height:112px;flex:none">{backs(1)}{nexts(2, True)}</div>'
    return timer(started) + spot(spot_on) + nexts() + backs()


def media_key(name, words, size=32, flip=False):
    return block(icon(name, size, V('text'), flip) + T(words, 'btn', weight=500, extra='margin-top:6px'), 1, V('control'))


def media(keys_only=False):
    """Play or pause biggest, as "Next" is on Slides. Then the two that change the track, then the volume."""
    play = block(f'<span style="display:flex;gap:6px">{icon("play", 52, "#fff")}{icon("pause", 52, "#fff")}</span>' + T('Play or pause', 'head', '#FFFFFF', extra='margin-top:6px'), 2, FILL)
    tracks = f'<div style="flex:1;min-height:0;display:flex;gap:10px">{media_key("skip", "Previous", flip=True)}{media_key("skip", "Next")}</div>'
    small = lambda name, words: block(icon(name, 28, V('text')) + T(words, 'small', weight=500, extra='margin-top:4px'), 1, V('control'), 24)
    if keys_only:
        volume = f'<div style="display:flex;gap:10px;height:84px;flex:none">{small("mute", "Mute")}</div>' + T(f'This phone’s volume keys make {NAME} louder and quieter', 'small', 'soft', extra='text-align:center;flex:none;padding:0 12px')
    else:
        volume = f'<div style="display:flex;gap:10px;height:84px;flex:none">{small("quieter", "Quieter")}{small("mute", "Mute")}{small("louder", "Louder")}</div>' + T('The volume keys work too', 'small', 'soft', extra='text-align:center;flex:none')
    return play + tracks + volume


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

def permissions(look, state, extra_why='', button='Continue'):
    """The end of the Permissions page as built, with one new group."""
    why = 'To offer a screenshot right after you take it, Android has to let SyncBridge see this phone’s pictures. It only looks for new screenshots, and nothing is sent without your tap.'
    if extra_why:
        why += f'</p><p class="t-small" style="color:{V("soft")};margin-top:6px">{extra_why}'
    lines = group('For scanning a code') + permission('Camera', 'The camera reads the code on your computer’s screen. Nothing is recorded.', ALLOWED, last=True)
    lines += group('For screenshots') + permission('Photos and videos', why, state, None if state == ALLOWED else button, True)
    lines += group('Nice to have') + permission('A file’s question over other apps', 'A file’s question can come up with big buttons over what you’re doing, instead of waiting in a notification.', NOT_YET, 'Open settings', True)
    return phone(f'{SPACE}{back_row(look)}<div style="padding:0 24px 40px">{T("Permissions", "head", extra="padding-top:10px")}{lines}</div>', look, height='auto')


def slider(share=50):
    """A slider as Material draws it, in the app's colours: a track that fills, and a knob with 48 dp to touch."""
    return f'''<div style="display:flex;align-items:center;gap:12px;min-height:48px;margin:6px 0 8px">{T("Slow", 'small', 'soft')}<div style="flex:1;position:relative;height:48px"><i style="position:absolute;left:0;right:0;top:22px;height:4px;border-radius:2px;background:{V("control")}"></i><i style="position:absolute;left:0;width:{share}%;top:22px;height:4px;border-radius:2px;background:{V("accent")}"></i><i style="position:absolute;left:calc({share}% - 10px);top:14px;width:20px;height:20px;border-radius:10px;background:{V("accent")}"></i></div>{T("Fast", 'small', 'soft')}</div>'''


FOLLOW = 'Scrolling follows your fingers'
UP, DOWN = 'Two fingers up move the page up, as on this phone', 'Two fingers up move the page down, as with a mouse wheel'


def settings(look, follows=True, speed=None, taps=False, title=FOLLOW):
    """SettingsPage.kt as built, with a group for the remote after "Take files without asking"."""
    caret = glyph('caret', 18, V('soft'))
    top = f'''<div style="display:flex;align-items:center;gap:16px;padding:10px 0 22px;border-bottom:1px solid {V("line")}"><span style="position:relative"><i style="position:absolute;left:-6%;right:-6%;bottom:-16%;height:34%;background:radial-gradient(ellipse closest-side,{V("shadow")},transparent)"></i>{lap(92, V("body"), FILL, notch=V("notch"))}</span>
<div style="min-width:0">{T(NAME, 'head')}{T("Connected", color='soft')}</div></div>
{T("Connect by itself", extra="margin-top:20px")}{choice(("Every time", "Only while SyncBridge is open"), "Every time")}{T("Look", extra="margin-top:14px")}{choice(("System", "Light", "Dark"), "System")}
{line("Take files without asking", f"Only from {NAME}", toggle(False), 76)}'''
    more = ''
    if speed == 'choice':
        more = T('Pointer speed', extra='margin-top:14px') + choice(('Slow', 'Medium', 'Fast'), 'Medium')
    elif speed == 'slider':
        more = T('Pointer speed', extra='margin-top:14px') + slider()
    if taps:
        more += line('Tap the pad to click', 'A tap anywhere on the pad is a click', toggle(True), last=True)
    for_remote = group('For the remote').replace('padding:24px 0 0', 'padding:24px 0 4px') + line(title, UP if follows else DOWN, toggle(follows), last=bool(more) or True) + more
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
    return section('1. Remote: a third mode, “Media”', p('The Remote tab is always in the dark look, so it’s drawn once. “Media” joins “Trackpad” and “Slides” in the joined buttons on top, and only when the computer says it takes media keys. Each press ticks in the hand, as on Slides. The phone isn’t told whether something is playing or muted, so no button pretends to know.'),
        h3('The third mode'),
        wall(shot(BUILT, 'Two modes. This is also what shows when the computer doesn’t take media keys: no third button, nothing dead.', remote('Trackpad', trackpad(), ALL[:2]), 'RemoteScreen.kt. Rule 11: what shows has to work'),
             shot('Proposed', 'Three joined buttons, each 48 dp high and 101 wide.', remote('Trackpad', trackpad()), 'Material 3, segmented buttons: two to five choices of which one holds')),
        h3('Media, and the phone’s volume keys', 'What I’d do is A. The phone’s own volume keys change the computer’s volume while Media is open, because that’s what those keys already mean and they’re found without looking. The three buttons stay as well, so the screen shows everything it can do. On Slides the same keys turn the slide, and the screen says so there too.'),
        wall(shot('A, recommended', '“Play or pause” is the biggest, where “Next” is on Slides. Then the two for the track, 10 dp apart, then the volume, 84 dp high. Every button has its word.', remote('Media', media()), 'Hoober: the thumb reaches the lower middle. Nielsen Norman: an icon needs its word. WCAG 2.5.8 and Android: 48 dp at least'),
             shot('B', 'Volume only on the phone’s keys. More room for the rest, but nothing on the screen can be pressed for louder or quieter.', remote('Media', media(True)), 'Nielsen Norman, visibility of system status: what can be done should be seen')),
        h3('When there’s nothing to control', 'The same as in the other two modes, in the place of the controls.'),
        wall(shot('Away', 'The grey card, as built.', remote('Media', away, away=True), 'RemoteScreen.kt, AwayNote'), shot('Not allowed yet', 'As built: one button asks the computer.', remote('Media', ask), 'RemoteScreen.kt. Ruling: “Ask (name)”')))


def slides_section():
    return section('2. Slides: a timer and a pointer spot', p('Two things join “Next” and “Back” without taking their place: each has a row of its own on top, 56 dp high, and the two big buttons keep the rest in the same two thirds and one third.'),
        h3('The timer'),
        wall(shot(BUILT, 'The time since the tab was opened, in a thin weight. A tap on it starts it over, which nothing shows.', remote('Slides', slides_today(), ALL[:2]), 'RemoteScreen.kt'),
             shot('Before the first slide', 'It waits at 0:00, in the quiet colour, and says when it starts.', remote('Slides', slides(False)), 'Nielsen Norman, visibility of system status'),
             shot('Running', '44 dp digits of equal width, regular weight: the capitals are about 5 mm high, which reads at arm’s length. “Start over” is a button, 48 dp high.', remote('Slides', slides()), 'DESIGN.md 4.6: regular, not light. WCAG 1.4.3: 12.9 to 1. WCAG 2.5.8: 48 dp')),
        h3('The pointer spot', 'A switch, because it works at once and has two states. Its line says what on means, and the line under it how it stands.'),
        wall(shot('Off', '', remote('Slides', slides()), 'Material 3, switch. Nielsen Norman, toggle switches'),
             shot('On', 'The knob moves, the track turns violet, and the words say so too.', remote('Slides', slides(spot_on=True)), 'WCAG 1.4.1: not by colour alone')),
        h3('Where does the spot go? A choice', 'A spot that’s on has to be moved. Either that’s done on Trackpad, one tap away, and the spot stays on (the picture “On” above). Or, while the spot is on, Slides gets a pad of its own and “Back” and “Next” move side by side under it.'),
        wall(shot('With a pad while the spot is on', '“Next” keeps two thirds, now of the width, 112 dp high. The pad takes what the big buttons give up.', remote('Slides', slides(with_pad=True)), 'Hoober: what’s used most stays low. Nielsen Norman, proximity: unlike things apart')))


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
    partial = 'Android shows SyncBridge only the pictures you pick. New screenshots aren’t among them.'
    return section('6. Sending a screenshot that was just taken', p('Right after a screenshot, a notification offers to send it. A tap on it, or on “Send”, is the yes. It’s only offered while the computer is there, because nothing is kept for later, and a new screenshot takes the place of the last offer.'),
        h3('The offer'),
        wall(both_sys('The notification', 'With the screenshot as its picture, so it’s plain which one goes.', offer, 'Android, notifications: a big picture, one action. Apple, notifications: not several about one thing')),
        h3('After a tap', 'The small sheet that sending from another app uses, over whatever is open. It closes by itself once the file is there.'),
        wall(both('Going', '', state('Sending 1 file', row('0.8 of 1.2 MB', share=66) + stop), 'SendSheet.kt'),
             both('It arrived', '', state('It arrived', row('It arrived', glyph('check', 20, V('accent')))), 'SendSheet.kt'),
             both('Away', 'If the computer went away in between.', state('It’s asleep, or on another network', lost('Nothing was sent', f'{NAME} is away. Nothing is kept for later.', 'Try again')), 'SendSheet.kt')),
        h3('The permission', 'To notice a new screenshot while the app is closed, it has to be allowed to see the phone’s pictures: Android’s “Photos and videos” (READ_MEDIA_IMAGES, from Android 13). The line has Android’s own name for it, so it’s the same word as in Android’s question. It gets a group of its own, “For screenshots”, like “For alerts” and “For scanning a code”. Google Play only lets apps ask for all pictures when that’s what the app is for, so this has to be looked at before the Play Store.'),
        wall(both('Not allowed yet', '“Continue” brings Android’s own question.', lambda look: permissions(look, NOT_YET), 'PermissionsPage.kt. Android, permissions: say why first, in one sentence about the person'),
             both('Allowed', '', lambda look: permissions(look, ALLOWED), 'Ruling: a line says “Allowed” when it is'),
             both('Only some pictures', 'Android 14 can allow chosen pictures only. That isn’t enough here, and the line says so. “Open settings” opens the app’s page in Android’s settings.', lambda look: permissions(look, NOT_YET, partial, 'Open settings'), 'Android, permissions: after a refusal be specific. Rule 10: the exact page')))


def alerts_section():
    return section('7. Alerts: when the computer closes a notification', p('I’d leave the tab as it is, so there’s no picture. The line under the switch has one job: it proves that alerts arrive, with the time of the last one. Closing a notification on the computer is something the person did themselves and saw happen, and a second fact in that line would weaken the first. The notification simply leaves the phone, as it does when a message is read on another device.') + p('Nielsen Norman, visibility of system status: say what the system did, not what the person just did.'))


def settings_section():
    return section('8. Settings: choices for the remote', p('A group, “For the remote”, right after “Take files without asking”, with space and a line before “Permissions”. Its heading is a plain line in sentence case, as the groups on the Permissions page have.') +
        p('The name. macOS and GNOME call it “Natural scrolling”, and both add a sentence because the word alone doesn’t say which way. Android calls the same thing “Reverse scrolling”, Windows “Scrolling direction”. So no one word is known to everyone. The switch says what on does, “Scrolling follows your fingers”, and the line under it says which way that is, with the thing people know it from: this phone, or a mouse wheel.'),
        h3('The switch, both states'),
        wall(shot('On', '', settings(L), 'Material 3, switch: the label says what on does. Nielsen Norman, toggle switches. Rule 9: plain words'), shot('Off', 'The second line turns with it.', settings(L, False), 'The same'),
             shot('On, dark', '', settings(D), 'The same'), shot('Off, dark', '', settings(D, False), 'The same')),
        h3('The other name, if you’d rather have the known word'),
        wall(shot('“Natural scrolling”', 'What Mac and Linux people have seen. The second line still explains it.', settings(L, title='Natural scrolling'), 'macOS, Trackpad settings. GNOME, Mouse and Touchpad')),
        h3('“And such”: two more, to take or leave', '<b>Pointer speed: I’d include it.</b> Every trackpad setting has it (macOS “Tracking speed”, Android “Pointer speed”, Windows “Cursor speed”), and hands and screens differ. Two ways to draw it. A reuses the joined buttons the page already has for “Look”, and needs no dragging. B is a slider, finer, and what the systems use. <b>“Tap the pad to click”: I’d leave it out</b> until someone clicks by accident. A tap is how a trackpad works, the “Click” button is there for anyone who’d rather press, and it’s one more thing to read.'),
        wall(shot('A, recommended: three steps', '', settings(L, speed='choice'), 'CLAUDE.md: reuse what the app has. WCAG 2.5.7: no dragging needed'),
             shot('B: a slider', 'With 48 dp to touch, and a tap on the track moves the knob there.', settings(L, speed='slider'), 'Material 3, sliders: for a range. WCAG 2.5.7: a tap must do what a drag does'),
             shot('A, dark', '', settings(D, speed='choice'), 'The same'),
             shot('With “Tap the pad to click” too', 'To leave out, I’d say.', settings(L, speed='choice', taps=True), 'Apple, settings: few settings, good defaults')))


def picked():
    """Contrast of every new pair of colours on this page."""
    d, soft_d = D['surface'], over('#FFFFFF', D['surface'], .11)
    rows = [('White words on violet: “Play or pause”, “Stop”, the chosen mode', '#FFFFFF', FILL, 4.5), ('Words on a soft button, dark: “Previous”, “Quieter”, “Start over”', '#F4F6F8', soft_d, 4.5),
            ('The second line under “Pointer spot”, dark', '#CFC9E3', soft_d, 4.5), ('The switch that’s off, on its soft row, dark', '#9D95C0', soft_d, 3),
            ('The switch that’s on, on its soft row, dark', '#CBBBFF', soft_d, 3), ('The timer before it starts, dark', '#CFC9E3', d, 4.5),
            ('“Picture” on the computer’s card, light and dark', '#0B0D10', L['pc'], 4.5), ('', '#F4F6F8', D['pc'], 4.5),
            ('The size and the reason on the phone’s card, light and dark', '#565E6C', L['mine'], 4.5), ('', '#CFC9E3', D['mine'], 4.5),
            ('The size on the computer’s card, light and dark', '#565E6C', L['pc'], 4.5), ('', '#CFC9E3', D['pc'], 4.5),
            ('The address under the question, on the raised sheet, dark', '#CFC9E3', D['raised'], 4.5), ('“No thanks” on its soft button over the raised sheet, dark', '#F4F6F8', over('#FFFFFF', D['raised'], .11), 4.5),
            ('The ringing screen’s sentence on the tinted ground, light and dark', '#565E6C', L['ground'], 4.5), ('', '#CFC9E3', D['ground'], 4.5),
            ('The slider’s knob and filled track, light and dark', FILL, '#FFFFFF', 3), ('', '#CBBBFF', d, 3)]
    return [(what, front, back, contrast(front, back), needs) for what, front, back, needs in rows]


def page():
    sw = lambda c: f'<i class="sw" style="background:{c}"></i>{c}'
    last = section('The colours of what’s new', p('Every pair is from the app’s own two sets. Words need 4.5 to 1, the parts of controls 3 to 1.'),
        '<div class="scroll">' + table(('What', 'Front', 'Behind', 'Contrast', 'Needs'), [(what or 'The same, dark', sw(front), sw(back), ('' if ratio >= needs else '!') + f'{ratio:.1f}', needs) for what, front, back, ratio, needs in picked()]) + '</div>')
    lead = '''<h1>Round thirteen, the phone</h1><p class="lead">Pictures only. The app stays as it is until you say yes. Every phone is 360 dp wide, in light and in dark set B. What’s already built is drawn as it is, and only what you asked for on 27 December is added. Names, addresses and pictures are made up. The text is in this Mac’s own font, a little narrower than the phone’s.</p>
<p class="lead">Under each picture is the code it was drawn from or the published guidance its choice follows. The icons for play, pause, the track and the volume are Phosphor’s regular ones, typed in for this page: they aren’t in the project yet and have to be added from Phosphor’s own files. Notifications and the share sheet belong to Android, so they’re drawn roughly.</p>
<p class="lead">Yours to decide: the volume (section 1), where the pointer spot is moved (2), the name of the scrolling switch and the two extra choices (8), and whether offering screenshots is on from the start (6: I’d leave it off until it’s allowed on the Permissions page, because it needs to see all pictures).</p>'''
    return f'''<!DOCTYPE html><html lang="en"><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><title>SyncBridge on the phone: round thirteen, for approval</title><style>{CSS}{MORE_CSS}</style><body>
{lead}{remote_section()}{slides_section()}{clipboard_section()}{link_section()}{ring_section()}{screenshot_section()}{alerts_section()}{settings_section()}{last}</body></html>'''


if __name__ == '__main__':
    open(os.path.join(here, 'round13.html'), 'w').write(page())
    for what, front, back, ratio, needs in picked():
        print(f'{ratio:5.1f}  needs {needs}  {what or "  the same, dark"}')
