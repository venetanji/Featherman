#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")/.."
out=${RUNNER_TEMP:-"$PWD/target"}/ios-simulator
mkdir -p "$out/smoke"
# Device-specific runtime IDs can include suffixes like iPhone19,1.
# Read the runtime version from simctl instead of parsing its identifier.
udid=$(xcrun simctl list -j | python3 -c '
import json, sys
inventory = json.load(sys.stdin)
phones = []
for runtime in inventory["runtimes"]:
    if not runtime["isAvailable"] or not runtime["name"].startswith("iOS "):
        continue
    version = tuple(map(int, runtime["version"].split(".")))
    if version[0] < 27:
        continue
    for device in inventory["devices"].get(runtime["identifier"], []):
        if device["isAvailable"] and device["name"].startswith("iPhone"):
            phones.append((version, device["name"] == "iPhone 17", device["udid"]))
if not phones:
    sys.exit("No iOS 27 or newer iPhone simulator installed")
print(max(phones)[-1])')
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
