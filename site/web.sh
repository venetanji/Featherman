#!/usr/bin/env bash
# Build the same Rust game as the desktop release. Only the web encodes go to Pages.
set -euo pipefail
cd "$(dirname "$0")/../native"
web=../dist/pages/play
mkdir -p "$web/story"
if [[ ${1:-} != --movies ]]; then
  cargo build --locked --release --target wasm32-unknown-unknown --bin featherman
  target=${CARGO_TARGET_DIR:-target}
  wasm-bindgen --target web --no-typescript --out-dir "$web" "$target/wasm32-unknown-unknown/release/featherman.wasm"
  gzip -nf -6 "$web/featherman_bg.wasm"
  mv "$web/featherman_bg.wasm.gz" "$web/featherman.pack"
  cp ../site/play/* "$web/"
  python3 ../site/intro.py "$web/index.html"
  # Keep cached JS bindings and game data paired across Pages deployments.
  revision=$(sha256sum "$web/featherman.pack" "$web"/*.js | sha256sum | cut -c1-12)
  # Keep progress measurable when a proxy omits Content-Length.
  bytes=$(wc -c < "$web/featherman.pack")
  sed -i "s/play.js/play.js?v=$revision/;s/data-pack-bytes=\"0\"/data-pack-bytes=\"$bytes\"/" "$web/index.html"
  sed -i -E "s/(featherman.pack|featherman.js|film.js|sound.js)'/\1?v=$revision'/g" "$web/play.js"
  cp northbound.mp3 moonrise.mp3 homeward.mp3 story/{crossing,foley}.mp3 "$web/"
  python3 -B - "$web" <<'PY'
from package import notices
import json, sys, subprocess
from pathlib import Path
packages = json.loads(subprocess.check_output([
    "cargo", "metadata", "--locked", "--format-version", "1", "--filter-platform", "wasm32-unknown-unknown"
]))["packages"]
(Path(sys.argv[1]) / "THIRD-PARTY.txt").write_text(notices(packages), encoding="utf-8")
PY
fi
for n in {01..12}; do
  f=story/$n.h264
  out=$web/story/$n.h264
  if [[ ! -s $out || $f -nt $out || ../site/web.sh -nt $out ]]; then
    # The story clock plays 121 frames at 24 fps regardless of raw H.264 timing metadata.
    ffmpeg -nostdin -v error -y -r 24 -i "$f" -an -vf scale=1920:1080:flags=lanczos \
      -c:v libx264 -preset fast -crf 20 -pix_fmt yuv420p -profile:v high -level 4.0 \
      -x264-params aud=1:bframes=0:scenecut=0:keyint=240 -f h264 "$out.part"
    test "$(ffprobe -v error -select_streams v:0 -count_packets -show_entries stream=width,height,nb_read_packets -of csv=p=0 "$out.part")" = 1920,1080,121
    mv "$out.part" "$out"
  fi
done
