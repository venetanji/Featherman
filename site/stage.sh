#!/usr/bin/env bash
# Stage the landing page and assets shared with the game.
set -euo pipefail
cd "$(dirname "$0")/.."
out=dist/pages
mkdir -p "$out"
cp site/index.html site/*.webp native/steam/{icon,logo,grid}.png native/horizon.png fonts/{nunito.ttf,OFL.txt,Vanilla.txt} cocosstudio/fonts/Vanilla.ttf "$out"
cp cocosstudio/spritesheets/nonGameUi/lobby/{bird.png,featherman.png,feathermanbg.jpg} "$out"
# Play loading.csd once at 60 Hz, including its frame-20 overlay.
art=cocosstudio/spritesheets/loading
ffmpeg -nostdin -loglevel error -y -framerate 60 -i "$art/loading_%05d.png" \
  -i "$art/loading_000201.png" -filter_complex \
  "[0:v][1:v]overlay=format=auto:enable='gte(n,20)',format=bgra" \
  -c:v libwebp_anim -lossless 1 -loop 1 "$out/loading.webp"
# Check the encoded WebP loop count, including on the Pages runner.
python3 - "$out/loading.webp" <<'PY'
from pathlib import Path
import sys
data = Path(sys.argv[1]).read_bytes()
loop = data.index(b'ANIM') + 12
if data[loop:loop+2] != b'\x01\x00' or data.count(b'ANMF') != 41:
    raise SystemExit('Expected a single play of the 41-frame loading animation')
PY
