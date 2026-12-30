#!/usr/bin/env bash
# Stage the landing page and assets shared with the game.
set -euo pipefail
cd "$(dirname "$0")/.."
out=dist/pages
mkdir -p "$out"
cp -R site/{marketing,support,privacy,site.css,info.css} "$out/"
cp site/index.html site/*.webp native/steam/{icon,logo,grid}.png native/horizon.png fonts/{nunito.ttf,OFL.txt,Vanilla.txt} cocosstudio/fonts/Vanilla.ttf "$out"
cp cocosstudio/spritesheets/nonGameUi/lobby/{bird.png,featherman.png,feathermanbg.jpg} "$out"
# Pack loading.csd into a static sheet. The downloaded byte count selects
# frames 0 through 40, including the original second layer from frame 20.
art=cocosstudio/spritesheets/loading
ffmpeg -nostdin -loglevel error -y -i "$art/loading_%05d.png" \
  -i "$art/loading_000201.png" -filter_complex \
  "[0:v][1:v]overlay=format=auto:enable='gte(n,20)',format=bgra,tile=5x9:nb_frames=41:color=black@0" \
  -frames:v 1 -c:v libwebp -lossless 1 "$out/hatching.webp"
