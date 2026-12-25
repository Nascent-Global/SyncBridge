#!/bin/zsh
# Records the teaser's pictures: make.sh <folder with the film tool> <output.mp4>. Six recorders work at once.
set -e
here=${0:a:h}; work=$here/../../output/reel; tools=$1
for w in 0 1 2 3 4 5; do
  $tools/film $work/reel.html $((w*260)) $((w*260+259)) 540 960 | ffmpeg -y -v error -f rawvideo -pix_fmt rgba -s 1080x1920 -r 60 -i - -c:v libx264 -crf 12 -preset veryfast -pix_fmt yuv420p $work/part$w.mp4 &
done; wait
for w in 0 1 2 3 4 5; do echo "file part$w.mp4"; done > $work/parts.txt
ffmpeg -y -v error -f concat -i $work/parts.txt -c copy $2
