# Featherman

[![Featherman](native/steam/grid.png)](https://venetanji.github.io/Featherman/)

**[Play in your browser](https://venetanji.github.io/Featherman/play/)** · **[Download Featherman](https://venetanji.github.io/Featherman/)** · [Release notes and checksums](https://github.com/venetanji/Featherman/releases/latest) · [Desktop builds](https://github.com/venetanji/Featherman/actions/workflows/native.yml) · [Mobile builds](https://github.com/venetanji/Featherman/actions/workflows/mobile.yml)

Lead a flock of black-faced spoonbills from Deep Bay to Gyeonggi Bay, hatch chicks and guide them home. Play the Rust edition of Hagao Studio’s 2015 game online or download a native build for offline play.

| Download | Getting started |
| --- | --- |
| [Windows x64](https://github.com/venetanji/Featherman/releases/latest/download/Featherman-Windows-x86_64.zip) | Extract the ZIP and open `Featherman.exe`. |
| [Linux x86_64 and Steam Deck](https://github.com/venetanji/Featherman/releases/latest/download/Featherman-linux-x86_64.tar.xz) | Extract the archive and run `./launch.sh`. |
| [macOS Apple Silicon and Intel](https://github.com/venetanji/Featherman/releases/latest/download/Featherman-macOS-universal.zip) | Extract the ZIP and open `Featherman.app`. |
| [Android ARM64](https://github.com/venetanji/Featherman/releases/latest/download/Featherman-Android-arm64.apk) | Install the signed APK on a compatible 64-bit Android device. |
| [iOS Simulator](https://github.com/venetanji/Featherman/releases/latest/download/Featherman-iOS-simulator.zip) | Extract the ZIP on an Apple Silicon Mac and drag the app into a running Xcode simulator. This build cannot be installed on an iPhone. |

For Steam Deck, use Desktop Mode to add `Featherman/launch.sh` as a non-Steam game. Set **Start In** to the Featherman folder. Leave compatibility tools off and select the Gamepad layout. The launcher starts fullscreen in Steam. The five library images are in `steam/`. Keep the same install path when replacing an older version. The launcher runs offline and never downloads an update.

Use **Tutorial** for the original practice map or **Arcade** for a 2,490 km one-way migration on the East Asian coast. All three Arcade difficulties share the same terrain.

| Route | Birds per hatch | Return with at least |
| --- | ---: | ---: |
| Tutorial | 1 | 5 |
| Hatching | 1 | 10 |
| Juvenile | 2 | 15 |
| Aviator | 3 | 20 |

## Browser edition

[Play Featherman](https://venetanji.github.io/Featherman/play/) with a keyboard, touch or gamepad. Tap or press a key to enable audio. Story checkpoints stay in this browser. Use [WebGL 2 mode](https://venetanji.github.io/Featherman/play/?renderer=webgl) if your WebGPU driver has trouble.

The browser and native games share the Rust simulation, menus and shaders. The browser caps rendering at 1920 × 1080 in landscape and 1080 × 1920 in portrait, lowering resolution during slow flights. The Hagao Studio intro plays first, then the 41-frame hatching animation follows download progress. At 100% the final pose stays visible until the game is ready. Flights start immediately. The game loads individual 1080p story clips on demand. Browsers without a compatible WebCodecs H.264 decoder show the illustrated story. Native releases retain the 4K films.

To reproduce the Pages build, use Rust 1.99.0 with the `wasm32-unknown-unknown` target, wasm-bindgen CLI 0.2.129, FFmpeg with libx264, Python 3 and gzip. Run the following from the repository root and open <http://localhost:8000/play/>.

```sh
site/stage.sh
site/web.sh
python3 -m http.server --bind 127.0.0.1 --directory dist/pages
```

## Native Rust edition

Run a local build from the repository root with `native/target/release/featherman`. It runs offline and embeds the game assets. For fullscreen, add `--fullscreen` or press **F11**.

Use arrows and **Enter**, a controller or the pointer. The title screen offers **Story**, **Arcade** and **Tutorial**. Arcade offers Hatching, Juvenile and Aviator on the same East Asian coastline. The three levels vary flight power, energy use, flock size, winter speed, hazard density and brood goals. Space skips the opening animation.

Tap a direction to flap. Build speed with repeated taps or hold to keep flapping. Release to soar, then tap **X** for another beat along the current heading. WASD, arrows, the left stick and dragging also steer. Tap **Space**, the controller’s **A** or the screen to land. Release the direction before taking off again. In Tutorial, fly over the four marked areas in order. Landing is optional until you’re ready to nest.

The top panel shows the chapter or difficulty, flock size, energy percentage, feathers and coins. In Tutorial and the solo Story journey, sparks travel between the yellow bar and your wings. In Arcade and later chapters, each wingbeat lights the bar and recharging turns the glow mint. Press **G** to turn off the guide and use this quieter display during practice. A green **+** suggests a rest stop when the route is long. Land to recharge. If any bird in your flock lands within a bird-length of a wetland, the whole flock can rest, even over water. Reaching a wetland on your last flap saves every bird and feather. Food gives a small boost. Elsewhere, exhaustion sends a bird toward shore and out of your flock. The last bird can spend a feather to recover. Feathers also absorb energy damage from storms. Birds can stand in the shallows along a beach. Move inland to recharge if the panel says “Wading.” Open water away from wetlands offers no recovery. Sharks approach only in deep water, at least 150 map units offshore and at least 20 metres deep on the geographic routes. The painted tutorial uses only distance from land.

Below 30% energy the bar and screen edges pulse amber with a two-note warning. At 14% the pulse becomes red and faster. During guided practice, loose feathers trail the lead bird. In flock flights, the warning appears beside the bar. With the guide on, the green **+** points to the nearest shore until you recover. A rising chime confirms a safe landing. The **F** toggle mutes these cues without hiding the warnings.

A blue dashed circle marks rain that slows you down. An amber circle marks a lightning storm or typhoon. The circle follows the actual collision radius. Rain and wind pass in front of the flock. Wet feathers darken and shed droplets for about three seconds after leaving a storm. Larger cells throw the flock farther. Lightning pushes you out, while a typhoon also sends you clockwise around its eye. Turn or land before contact to avoid a spin and forced landing. Drifting snow, frost on the peaks and icy water show where the air is cold. The denser the frost, the more energy and speed the flock loses.

Gather three sticks and land on the breeding cliffs. Hold the landing control to warm the nest. Fly south to the store and stay there to advance winter. Each spring brings more sticks. Reach the flock goal and land at the store to win.

On iOS, Android and touch-controlled flights in the browser, the camera starts at **1.3×**. Tap the magnifying glass, press **Z** or use the controller’s top face button to cycle between **1×**, **1.3×** and **1.6×**. You can tap with a second finger while steering. Desktop starts at 1×. The game keeps your choice until you quit.

In Story or Arcade, press **Tab**, use the controller's **Select** button or tap **Map** to pause and view the full route at any zoom level. A gold ring marks your destination. In Arcade, use the map and the distance beside your objective to navigate. Direction arrows appear only in Tutorial and Story. Gold connects 12 landmarks between Deep Bay and Gyeonggi Bay, about 2,490 km along the coast. Cyan tracks your own flight. In Arcade and **The Leader**, the dashed line suggests one possible route. After the solo Story journey, follow the small compass arrow beside the objective and look for a ring at your destination. Choose your own crossings and rest stops. Near Gyeonggi Bay, the ring marks sticks to collect. The distance to your next target and accumulated travel use spherical distances between geographic coordinates. Tutorial retains its original practice scale.

Daylight cycles every 96 seconds of gameplay. Press **F6** during flight to preview the next phase. Dawn, noon, sunset and midnight change the lighting without advancing the seasons or using energy. Pausing freezes the cycle. Each Arcade year opens with warmth moving north from Deep Bay. The thaw crosses the map in about 36 seconds on Hatching, 24 seconds on Juvenile or 20 seconds on Aviator. Summer lasts until the chicks hatch. Winter then moves south and waits just north of the winter store. Rest there after closing the shop to speed up the end of winter and start the next year. The length of a year depends on your flight and stopovers. The tutorial begins in summer so the first lessons are free of cold exposure.

**Esc** or **Start** pauses. **R** restarts while paused. **M** toggles music, **F** effects and **G** the guide. **C** switches between GAG wings and the original articulated Cocos wings. **F2** opens the animation viewer. Use arrows to browse all 34 source entries and F2 to return. Settings last for the session. Use `--silent` to skip audio initialization.

### Story mode

The four chapters use 12 animated watercolors. Each original illustration from page 22 of the 2015 Featherman project report went directly into BFL Studio as an Omni Reference. The offline player shows the full 3840 × 2160 frame at 24 fps and keeps the captions separate. Three scenes return in the final chapter as the little spoonbill takes the guide’s place.

In Story, scenes play until a flight or a decision. Press **Enter**, **Space**, controller **A** or tap the picture to advance. **Esc** returns to the menu. To watch all four chapters without changing your checkpoint, run `native/target/release/featherman --fullscreen --story-reel`.

1. **The Little Spoonbill** — Follow the golden guide from Deep Bay to Gyeonggi Bay. You can skip coastal markers. Land at the cliffs, then fly back and land at Deep Bay. The young bird travels without a flock and skips nest building.
2. **The Gift** — Take the mask. On land the new guide wears the black feather coat. In flight a golden trail follows the leader.
3. **The Leader** — Choose your route north with seven birds, hatch chicks and return with at least six birds. If too few make it, rest at the winter store and try again next spring.
4. **The Legacy** — Accompany one young bird to the Shantou wetland and pass on the mask.

**Continue** restarts the current leg from a local checkpoint. Coins and feathers carry over at checkpoints. Leaving mid-flight loses progress since the last checkpoint. **Replay** starts the story again after the ending. Arcade and Tutorial leave the story save alone.

### Build and check the native game

Use Rust 1.100.1 and Cargo. Linux builds need pkg-config and the ALSA and udev development files. To play, use X11 or XWayland with a working graphics driver. From the repository root run

```sh
cd native
cargo build --locked --release
cargo test --locked --release
cargo clippy --locked --release --all-targets -- -D warnings
./target/release/featherman --benchmark --fullscreen
```

Run `python3 native/package.py` from the repository root to package a desktop build and SHA-256 checksum in `dist/`. The Linux package needs binutils. macOS packaging runs on Apple Silicon with Xcode and the additional `x86_64-apple-darwin` Rust target. Windows uses the x64 MSVC toolchain.

The [desktop workflow](.github/workflows/native.yml) tests all three systems. The [notarization workflow](.github/workflows/notarize.yml) accepts a successful desktop run ID, signs the universal app with Developer ID and checks the stapled Apple ticket. Use the notarized archive for release. The [mobile workflow](.github/workflows/mobile.yml) packages an ARM64 Android APK, checks its signature and page alignment, and builds separate iPhone and simulator apps. Signing credentials belong only in branch-restricted GitHub environments. No store upload runs on push.

The public APK is a separate install signed with its own key. Keep that key for future updates. The simulator and unsigned device builds use a development bundle ID.

### Export an iOS update

After an app transfer, use the bundle ID from the existing App Store Connect app and an App Store distribution profile issued by the receiving team. In the `ios-signing` GitHub environment, set `IOS_BUNDLE_ID` as a variable and store the base64-encoded profile and Apple Distribution PKCS#12 as `IOS_APP_STORE_PROFILE` and `IOS_DIST_CERT_P12`. Store the password in `IOS_DIST_CERT_PASSWORD`. Keep these files outside source control.

Run [Sign iOS and upload to TestFlight](.github/workflows/ios-export.yml) on master with the version and a new numeric build number. CI uses the Xcode 27 runner, verifies the packaged SDK and signing profile, overrides the development bundle ID, signs the app and keeps the IPA for 14 days. The minimum iOS version remains 15. The upload job uses the App Store Connect key in the master-only `mac-signing` environment. It does not submit for review. Uncheck `upload` for an export only. To deliver an existing signed IPA, enter its successful run ID in `build_run` with the same version and build number and leave `upload` enabled. Check App Store Connect for an existing upload before retrying.

Mobile startup adapts Tetrilaunch native-bay at `076b5e7`. The stable Linux launcher and Steam artwork follow the installation layout of Mosslight at `c966562` and FRACTURED at `3f30616`.

The benchmark flies a seeded Aviator run for 60 warmup frames and 720 measured frames. It reports presentation throughput with vertical sync. Add `--uncapped` for a renderer throughput test. The simulation runs at 120 Hz. Rendering interpolates positions and samples animation at 144 poses per second. Tests steer all four migrations across three seeds and check egg and store progression, exhaustion, the guide, the audio bank and every wingbeat silhouette.

### Native implementation and art

The Rust game adapts Tetrilaunch’s native-bay surface, input conventions and sample decoder. The upstream release checked was `a3aa4d1`, with the local native source at `94b1fc1`. The tested desktop stack is locked in [Cargo.lock](native/Cargo.lock). The renderer uses winit, wgpu and a WGSL sprite shader. Rapier supplies collision geometry, gilrs reads controllers, and CPAL mixes Symphonia-decoded audio.

The reference build is the 2015 Cocos game and its earlier desktop restoration. The tutorial uses its TMX polygons and artwork. The three Arcade difficulties use one elevation mesh, with seed-dependent collectibles, weather and hazards. The levels retain the original flock sizes and brood goals. The flight model adapts the impulse, steering, speed limits, 0.7 per-second damping and 130 auto-landing threshold from the original Cocos version. The native version adds a short tap grace period, tighter energy limits, fixed hazard crossings and time for stopovers. The season follows the outbound and return legs of the migration.

The build embeds the original Cocos Studio scene files and their sprites. The Rust timeline reader samples positions, rotations, pivots, scales, visibility, opacity, tint and sprite changes. Particle effects are native recreations. The gallery includes historical actions without a gameplay trigger. The [title scene](native/src/title.rs) places the original wordmark, characters and menu controls independently over a continuous panorama. The cast stands beside the menu on wide displays and between the title and buttons in portrait. The sky uses the center of the painted backdrop. Clouds, distant hills, water, shoreline, flock and trees move independently. The original phone composition remains available in the gallery. All builds embed [Vanilla by Cutie Explosion](https://www.fontsquirrel.com/fonts/vanilla) for gameplay, menus and story text. The credits use Helvetica LT and Helvetica Textbook LT Bold when installed in `fonts/` beside the executable or in `cocosstudio/fonts/` in a source checkout. Otherwise the credits use bundled Nunito. The [controls](native/src/controls.rs) share scalable mint frames, rounded icons and gold focus outlines. Rust lays out the controls and the [shader](native/src/sprite.wgsl) draws the frames at screen resolution. On tall screens the map button moves beside Pause and the route details sit below the chart.

The [pickup shader](native/src/sprite.wgsl) maps both gold illustrations onto a rotating beveled cylinder. Fish, shrimp, insects, crabs and feathers use all 158 source drawings. Their alpha masks give the artwork depth under a curved lens. The shader blends neighboring drawings at the original 25 fps timing and updates the lighting and motion on every rendered frame. The 144 Hz test checks the interpolation across loop boundaries.

The [winter store](native/src/store.rs) is built from low-poly geometry with the original [shop artwork](res/maps/tilesets/STORE.png) on the roof, sign and facade. The [island models](native/src/island.rs) add geometry for buildings, roofs, awnings, glass, striped chimneys, peaks and rocks. The foreground uses oversized symbols so the player can find a landmark even when a pixel represents hundreds of metres. The terrain exaggerates relief vertically. In Tutorial the shoreline shader uses the original landing polygons. In Arcade the shader follows the same elevation grid used for landings, with short wave crests and foam around rock groups. The store pier and nesting ledges extend safe landing zones over nearby tidal water. The tutorial keeps both painted sheets, using the original TMX polygons to protect island colors when masking water. Hand-modeled coastal peaks use the original mint snowcaps, slope markings and spotted trees. Arcade places these peaks on local elevation maxima and drapes the original striped color scheme over the terrain. A five-direction horizon field casts shadows into valleys. Four scales of world-space noise drive the snow cover and the flight penalty, while drifting haze, snowfall and sunlit pollen follow the changing seasons. The water shader combines five directional waves, height-based parallax, surface normals, reflected light and foam. Low and high frequencies in the music drive swell and glints. A shared sun and moon direction drives the surface lighting, cast shadows and water reflections. The atmosphere integrates scattering in 16 depth samples, with narrow shafts projected through moving gaps in the cloud cover. Nearby weather cells shade the ground and lightning illuminates the air. At night the store casts a warm pool of light. The flock, pickups and navigation cues retain their contrast.

Light through ordinary showers can produce a rainbow. Storms and night suppress it. The sun and moon move the soft shadows beneath peaks and buildings.

### Geography and credits

The [playable flyway](native/src/flyway.rs) is an illustrative route connecting real regions, informed by [published black-faced spoonbill research](https://link.springer.com/article/10.1186/s40657-021-00307-z) and the [Hong Kong Bird Watching Society species account](https://avifauna.hkbws.org.hk/species/0160/021900). Its intermediate stops, crossing, seasonal timing and landmark positions are game design choices. The line records the player's journey, not telemetry from an individual bird.

Mapzen [Terrain Tiles](https://registry.opendata.aws/terrain-tiles/) accessed 29 December 2026. [Tilezen source credits](https://github.com/tilezen/joerd/blob/master/docs/attribution.md) apply. Global ETOPO1 terrain data U.S. National Oceanic and Atmospheric Administration. Global GMTED2010 and SRTM terrain data courtesy of the U.S. Geological Survey. The offline file `native/flyway.bin` contains row-major signed little-endian 16-bit elevations in metres. It covers 112.5–128.5°E and 38.5–21°N at 0.01° spacing, resampled bilinearly from Terrarium zoom 8, columns 207–219 and rows 98–112. Gameplay samples every other post, roughly 2 km, with isolated shoreline samples filtered. Small islands, tidal channels and individual structures are approximate.

Rain uses the original raindrop texture and the two Cocos emitter profiles, with fall distances adjusted to the visible weather cell. Each resting bird checks its own position for land. Water uses only the 102 seated drawings from Cocos frames 311–412, with a separate wake at takeoff.

The original flight sprite and a top-down adaptation of the GAG wing rig guided the new flight animation. The 1440 × 1440 source delivered 121 samples over five seconds at 24 fps including the endpoint. The packed [flight atlas](native/flight.png) has 120 distinct poses with a central pivot, in eight columns of 256 px cells. A cycle takes 5/6 of a second. The resting loop uses the original 100 drawings.

Four Suno instrumentals play offline. *Northbound*, the cover of `sunday.mp3`, is the main theme. The flight music fades into *Moonrise* after sunset and *Homeward* on the daytime return trip. Water reacts to the tracks as they crossfade. *Across the Yellow Sea* accompanies the story. The [mixer](native/src/audio/score.rs) keeps the music and the OpenAI Sound effects separate, so **M** and **F** also work during the film. The score plays continuously through cuts and choices. Skipping a scene moves only the sound effects to the new action.

The distribution excludes source recordings, legacy SDKs, signing material and private production files. The [Vanilla distribution notice](fonts/Vanilla.txt) and [Nunito OFL](fonts/OFL.txt) are also available with `--font-license`.
