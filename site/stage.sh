#!/usr/bin/env bash
# Stage the landing page and assets shared with the game.
set -euo pipefail
cd "$(dirname "$0")/.."
out=dist/pages
mkdir -p "$out"
cp site/index.html site/*.webp native/steam/{icon,logo,grid}.png native/horizon.png fonts/{nunito.ttf,OFL.txt} "$out"
cp cocosstudio/spritesheets/nonGameUi/lobby/{bird.png,featherman.png,feathermanbg.jpg} "$out"
