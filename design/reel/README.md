# The teaser video

A 26-second vertical video (1080 by 1920, 60 frames a second) for TikTok, Reels and Shorts.
The result is `output/syncbridge-teaser.mp4`.

It's made from the design drawings, not from recordings of the apps, so remake it when the look changes:

1. `python3 stills.py <QR squares file>` writes the screens as web pages into `output/reel/`. They then have to be turned into pictures of the same name, phone screens at 824 by 1830 and desktop ones at 1800 by 1200
2. `python3 reel.py` writes `output/reel/reel.html`, where `render(seconds)` draws any moment
3. `swiftc -O film.swift -o film`, then `./make.sh <folder with film> output/reel/silent.mp4` records the frames
4. `python3 audio.py output/reel/audio.wav` makes the music and the sound effects
5. `ffmpeg` joins the two

The cuts and the music share one beat of 0.65 seconds, slow enough to read along. The times are at the top of `reel.py` and `audio.py`, and must stay the same in both.

The sound is made in code from sine waves and noise, so nobody else holds rights to it.
