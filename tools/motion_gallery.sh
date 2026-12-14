#!/usr/bin/env bash
# Read bakes produced by docs/production.md. Keep the large video intermediates local.
set -euo pipefail
cache=${1:-output}
work="$cache/gallery"
mkdir -p "$work" docs/motion
python tools/keyboard.py "$cache/typing" "$work/typing.mp4" --views
python tools/compare.py "$cache" "$work/anatomy.mp4" --height 720 --span 282
python tools/clay.py "$cache/live" "$work/pen.mp4" --size 720 --fps 40 --span 235
python tools/film.py "$cache" "$work" writing phone piano
ffmpeg -v error -y -i "$work/writing-v9.mp4" -i "$work/phone-v9.mp4" -i "$work/piano-v9.mp4" \
    -filter_complex '[0:v]crop=720:720:216:0[a];[1:v]crop=720:720:216:0[b];[2:v]crop=720:720:216:0[c];[a][b][c]hstack=3,scale=1440:480' \
    -threads 2 -c:v libx264 -crf 15 -pix_fmt yuv420p "$work/tasks.mp4"

motion_webp() {
    ffmpeg -v error -y -threads 2 -i "$work/$1.mp4" -t "$2" -vf "fps=$3,scale=$4:-2:flags=lanczos" \
        -threads 2 -c:v libwebp_anim -loop 0 -quality "$5" -compression_level 4 "docs/motion/$1.webp"
}
motion_webp typing 5 16 880 67
motion_webp tasks 4 12 888 66
motion_webp pen 4.725 15 704 71
motion_webp anatomy 6 12 704 65
cargo build --release --locked --offline --features native
python tools/showcase.py "$work/styles.mp4"
motion_webp styles 4 12 864 70
