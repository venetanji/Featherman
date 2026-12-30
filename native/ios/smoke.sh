#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")/.."
out=${RUNNER_TEMP:-"$PWD/target"}/ios-simulator
mkdir -p "$out/smoke"
udid=$(xcrun simctl list devices available -j | python3 -c '
import json,re,sys
devices = json.load(sys.stdin)["devices"]
# Xcode 27 may append a device family such as iPhone19 to the runtime.
phones = [(tuple(map(int, version[1].split("-"))), d["udid"])
          for runtime, group in devices.items()
          if (version := re.search(r"iOS-([0-9]+(?:-[0-9]+)*)", runtime))
          if int(version[1].split("-")[0]) >= 27
          for d in group if d["name"].startswith("iPhone")]
if not phones:
    sys.exit("No iOS 27 or newer iPhone simulator installed")
print(max(phones)[1])')
xcrun simctl bootstatus "$udid" -b
xcrun simctl install "$udid" "$out/products/Featherman.app"
log="$out/smoke/console.log"
xcrun simctl launch --console "$udid" com.hagaostudio.featherman.flight >"$log" 2>&1 &
console=$!
trap 'xcrun simctl terminate "$udid" com.hagaostudio.featherman.flight || true' EXIT
for ((i=0; i<90; i++)); do
    if grep -Fq 'Featherman window attached to UIKit scene' "$log" &&
       grep -Fq 'Featherman presented first frame' "$log"; then
        sleep 3
        kill -0 "$console"
        xcrun simctl io "$udid" screenshot "$out/smoke/first-frame.png"
        test -s "$out/smoke/first-frame.png"
        exit 0
    fi
    kill -0 "$console" 2>/dev/null || break
    sleep 1
done
cat "$log" >&2
echo "::error::The simulator failed to present the Rust game." >&2
exit 1
