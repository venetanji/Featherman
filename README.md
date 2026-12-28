# Featherman

Hagao Studio’s 2015 student migration game, restored for private playtesting. Lead your flock north, rest and feed on stopovers, gather three sticks and land on the breeding cliffs. Hold the egg to hatch, then fly south ahead of the snow. Bring the flock home by landing on the winter store.

Start with **Tutorial** to meet Featherman. **Arcade** opens all three independent routes.

| Route | Map | Birds per hatch | Return with at least |
| --- | --- | ---: | ---: |
| Tutorial | Original 2048 × 4096 TMX route | 1 | 5 |
| Hatching | 4096 × 8192 | 1 | 10 |
| Juvenile | 4096 × 16384 | 2 | 15 |
| Aviator | 8192 × 16384 | 3 | 20 |

## Play on Linux x86_64 or SteamOS

Download the **Featherman-linux-x86_64** artifact from the private playtest run. Unzip the Actions wrapper, then extract the tar archive to a writable, executable Linux filesystem. Keep the directory together.

```sh
mkdir -p "$HOME/Games"
tar -xzf Featherman-linux-x86_64.tar.gz -C "$HOME/Games"
"$HOME/Games/Featherman/Featherman"
```

For Steam, use Desktop Mode to add that last **Featherman** launcher as a non-Steam game. Set **Start In** to the directory containing it. Leave forced compatibility off. Use the standard gamepad layout. The launcher accepts `--fullscreen` and detects SteamGameId. F11 toggles fullscreen. Optional grid, cover, hero, logo and icon files are in `artwork/`. Keep the same install path across updates.

The launcher starts the packaged Electron executable with a local asset protocol. No browser, dev server, account or network is needed. Use a standard Linux desktop with Chromium’s shared libraries and unprivileged user namespaces available. A restrictive container or no-exec mount can prevent startup. Keep the sandbox enabled.

## Controls

| Action | Touch or mouse | Keyboard | Standard controller |
| --- | --- | --- | --- |
| Select | Tap a button | Arrows then Enter | D-pad then A |
| Fly | Slide and hold | WASD or arrows | Left stick or D-pad |
| Glide | Release | Release | Center the stick |
| Land or advance the guide | Tap | Space or Enter | A |
| Hatch | Hold the egg | Hold Space | Hold A |
| Pause or back | Pause or close button | Esc or P | Start or B |
| Restart | Round arrow in pause | R while paused | Select the round arrow |

The compass points to your next objective. Switch **Guide** off for unassisted navigation. **Sound** controls effects. These settings persist locally when storage is available. Each flight starts fresh. A feather refills an exhausted flock. The winter store exchanges 10, 25 or 40 earned coins for 1, 3 or 5 feathers. Stay landed there after hatching to let winter pass quickly. In spring, give the snow time to recede. Wetlands make good rest stops. Rain slows the flock and stronger hazards can scatter it.

## Build and verify

Use Node.js 24 and npm. Set `CHROME` to an installed Chromium or Google Chrome executable if it is outside `/usr/bin/chromium`. Dependency installation and the first Electron binary download need internet access.

```sh
npm ci
npm run build
npm test
npm run linux
mkdir -p dist/test
tar -xzf dist/Featherman-linux-x86_64.tar.gz -C dist/test
node tests/desktop.mjs dist/test/Featherman/Featherman
```

The Linux build requires x86_64 Linux, tar and Chrome for the artwork layouts. The web output is in `dist/web`. Serve **only** that folder, or the extracted **Featherman-web** artifact, over local HTTP. The engine loads JSON, atlases and TMX by request.

```sh
python3 -m http.server 3900 --bind 127.0.0.1 --directory dist/web
```

Open [the local game](http://127.0.0.1:3900/). The output contains all runtime assets. Keep the local server running for reloads. No service worker or hosted deployment is configured.

The browser tests use the real entry point, rendered buttons, keyboard, emulated touch and a virtual standard controller. `node tests/flight.mjs 0` runs the tutorial alone. Use 1, 2 or 3 for the corresponding arcade run, or `checks` for isolated collision, pause, restart and settings tests. The desktop test starts the extracted launcher with a temporary profile, exercises keyboard flight in real time, then runs the full tutorial on fixed scheduler ticks. Screenshots go to `evidence/`.

[Restoration notes and provenance](docs/restoration.md) · [Private playtest runs](https://github.com/venetanji/Featherman/actions/workflows/playtest.yml)
