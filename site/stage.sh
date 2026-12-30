#!/usr/bin/env bash
# Stage the landing page and assets shared with the game.
set -euo pipefail
cd "$(dirname "$0")/.."
out=dist/pages
mkdir -p "$out"
cp site/index.html site/*.webp native/steam/{icon,logo,grid}.png native/horizon.png fonts/{nunito.ttf,OFL.txt,Vanilla.txt} cocosstudio/fonts/Vanilla.ttf "$out"
cp cocosstudio/spritesheets/nonGameUi/lobby/{bird.png,featherman.png,feathermanbg.jpg} "$out"
# The Rust renderer replays loading.csd in-game. Before WebAssembly is
# available, use the same 60 Hz sequence and frame-20 overlay as a WebP.
art=cocosstudio/spritesheets/loading
ffmpeg -nostdin -loglevel error -y -framerate 60 -i "$art/loading_%05d.png" \
  -i "$art/loading_000201.png" -filter_complex \
  "[0:v][1:v]overlay=format=auto:enable='gte(n,20)',format=bgra,tpad=stop_mode=clone:stop=42" \
  -c:v libwebp_anim -lossless 1 -loop 0 "$out/loading.webp"
