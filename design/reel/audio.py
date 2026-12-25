"""The teaser's music and sound effects, made from nothing but sine waves and noise, so there's
no licence to worry about. Run: python3 audio.py <output.wav>
It shares its beat with the cuts in reel.py."""
import math, random, struct, sys, wave

BEAT = .65  # seconds. Calm enough to read along.
RATE, LENGTH = 32000, 40 * BEAT
sound = [0.0] * int(RATE * LENGTH)
random.seed(7)
TAU = 2 * math.pi

def tone(at, long, pitch, loud, fade=None, rise=.005, end_pitch=None, shape='sine'):
    """One note. It fades away by itself (`fade` seconds to a third), or holds and lets go."""
    start, count, phase = int(at * RATE), int(long * RATE), 0.0
    for i in range(count):
        if start + i >= len(sound): break
        t = i / RATE
        now = pitch if end_pitch is None else pitch + (end_pitch - pitch) * (i / count)
        phase += TAU * now / RATE
        wave_ = math.sin(phase) if shape == 'sine' else 2 / math.pi * math.asin(math.sin(phase))
        level = min(1, t / rise) * (math.exp(-t / fade) if fade else min(1, (long - t) / .35))
        sound[start + i] += wave_ * loud * level

def hiss(at, long, loud, low, high, peak=.5):
    """Noise that opens up or closes down, like air moving: a whoosh."""
    start, count, kept = int(at * RATE), int(long * RATE), 0.0
    for i in range(count):
        if start + i >= len(sound): break
        k = i / count
        cutoff = low + (high - low) * k
        kept += (random.uniform(-1, 1) - kept) * min(1, TAU * cutoff / RATE)
        swell = math.sin(math.pi * min(1, k / peak / 2 if k < peak else .5 + (k - peak) / (1 - peak) / 2)) ** 2
        sound[start + i] += kept * loud * swell

A2, C3, E3, F2, G2 = 110.0, 130.81, 164.81, 87.31, 98.0
note = lambda base, steps: base * 2 ** (steps / 12)
# A minor, F, C, G: each lasts four beats. The last two bring it home.
CHORDS = [(A2, (12, 15, 19)), (F2, (12, 16, 19)), (C3, (4, 7, 12)), (G2, (12, 16, 19))] * 2 + [(F2, (12, 16, 19)), (C3, (4, 7, 12))]
SCAN, LINKED, FILES, UP, THERE, DOWN, BACK, NEXT, END = (BEAT * n for n in (6, 10, 14, 16, 17, 19.5, 20.5, 23, 31))

for n, (root, steps) in enumerate(CHORDS):
    at = n * 4 * BEAT
    for step in steps:  # a soft bed under everything, each note doubled slightly off for warmth
        for off in (.997, 1.003):
            tone(at, 4 * BEAT + .3, note(root, step) * off, .03 if at < SCAN else .042, rise=.4)
    for beat in range(4):
        t = at + beat * BEAT
        if SCAN <= t and not END - 2 * BEAT <= t < END:  # one plucked note a beat, walking up the chord
            tone(t, .9, note(root, steps[beat % 3] + 12), .07 if t < END else .05, fade=.26, shape='soft')
        if FILES <= t < END - 2 * BEAT and beat % 2 == 0:  # a soft kick and bass, every other beat
            tone(t, .3, 110, .42, fade=.1, end_pitch=42)
            tone(t, .9, root, .2, fade=.35)
        elif t >= END and beat == 0:
            tone(t, 2.2, root, .16, fade=1.0)

# The opening: a deep hit, then one soft knock for each line of text.
tone(0, 2.6, 55, .5, fade=.8); hiss(0, 1.4, .14, 3000, 200, peak=.05)
for at, pitch in ((BEAT, 147), (2 * BEAT, 131), (3.5 * BEAT, 196)):
    tone(at, .6, pitch, .3, fade=.16, end_pitch=pitch * .7)
# Moving between scenes.
for at, long in ((SCAN - .45, .6), (FILES - .35, .5), (NEXT - .35, .5)):
    hiss(at, long, .26, 300, 4500, peak=.75)
# Scanning: two rising notes when the camera finds the code.
tone(LINKED, 1.0, 659.3, .2, fade=.32); tone(LINKED + .12, 1.3, 987.8, .2, fade=.45)
# A file up and a file down: air, then a soft pop where it lands.
hiss(UP, BEAT, .28, 500, 6000, peak=.6); hiss(DOWN, BEAT, .28, 6000, 500, peak=.4)
for at, pitch in ((THERE, 620), (BACK, 470)):
    tone(at, .16, pitch, .3, fade=.05, end_pitch=pitch * 1.7); tone(at, .6, pitch * 2, .07, fade=.22)
# One soft note for each thing that comes next.
for i in range(4):
    tone(NEXT + i * 2 * BEAT, .9, note(523.25, (0, 4, 7, 12)[i]), .13, fade=.28)
# Rising air into the name, a deep hit under it, and three notes for "Coming soon".
hiss(END - 2 * BEAT, 2 * BEAT, .3, 200, 8000, peak=.97); tone(END - 2 * BEAT, 2 * BEAT, 180, .08, rise=1.2, end_pitch=640)
tone(END, 3.0, 49, .6, fade=1.0); hiss(END, 1.6, .18, 5000, 150, peak=.03)
for i, step in enumerate((0, 4, 7)):
    tone(END + 5 * BEAT + i * .1, 1.8, note(523.25, step), .15, fade=.55)

with wave.open(sys.argv[1], 'wb') as out:
    out.setnchannels(2); out.setsampwidth(2); out.setframerate(RATE)
    frames = bytearray()
    for i, value in enumerate(sound):
        quiet = min(1, (LENGTH - i / RATE) / 1.6)  # the end fades out
        level = int(math.tanh(value * 1.25) * quiet * 30000)  # tanh keeps loud moments from crackling
        frames += struct.pack('<hh', level, level)
    out.writeframes(bytes(frames))
