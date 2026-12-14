#!/usr/bin/env bash
set -eu
dest=$1
fps=${2:-24}
ffmpeg -loglevel error -y -framerate "$fps" -i "$dest/preview/%04d.png" -c:v libx264 -threads 6 -crf 15 -pix_fmt yuv420p -movflags +faststart "$dest/preview.mp4"
ffmpeg -loglevel error -y -framerate "$fps" -i "$dest/alpha/%04d.png" -c:v prores_ks -threads 6 -profile:v 4 -pix_fmt yuva444p10le -alpha_bits 16 "$dest/alpha.mov"
