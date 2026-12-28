# Private playtest notes

## What survived

The reference commit is [592cc79](https://github.com/venetanji/Featherman/commit/592cc79c9b77f30835264706b941fbfd6d7a788d). Although the framework directory is ignored, the repository tracks the Cocos2d-JS v3.8 browser engine, its module manifest, CocoStudio, Chipmunk and the TMX loader. The project is from the Cocos2d-x 3.8.1 era. This build still runs that engine with the original 800 × 1280 portrait composition. Canvas rendering and SHOW_ALL keep the whole scene in view. Wider windows add controls and route reminders in the margins.

At the original HTTP entry point, Chromium displayed the Hagao intro. The scene transition stopped at `cc.director.replaceScene`. A missing loading script, a mask path and atlas frame names treated as URLs were additional errors. The obsolete SDKBOX purchase calls were inside the later game UI initialization. The support link used a different, native-only JSB bridge. Neither bridge is required to draw the game.

| Original browser stop | Restored lobby | First wetland |
| --- | --- | --- |
| ![Faded intro](screens/before.png) | ![Tutorial and Arcade](screens/lobby.png) | ![Guide dialogue](screens/wetland.png) |

| Breeding cliffs | Winter store | Chapter complete |
| --- | --- | --- |
| ![Nest](screens/nest.png) | ![Earned-coin exchange](screens/store.png) | ![Five birds home](screens/victory.png) |

These are private in-game screenshots, not footage from a phone release. The baseline image shows the actual failure at the end of the fade.

The extracted Linux launcher at a simulated 1280 × 800 viewport keeps the original portrait playfield between controls and migration hints.

![Linux lobby at 1280 × 800](screens/linux.png)

## Behavioral repairs

- Browser scene and action APIs, velocity accessors, real shape constructors, spring stiffness, polygon coordinates, detached body positions and shape-data preload now match the tracked engine. One unnamed empty body in the PhysicsEditor plist has a harmless name so the HTML5 parser can read it.
- Coins animate independently of their collision bodies. One bird leads the flock. Followers can collect food and sticks without triggering a landing quest. Landing and warming an egg leave the player able to take off. One brood per seasonal cycle keeps the southbound leg meaningful. The store has a visible landing area and opens once per visit.
- The guide, emerging snow, seasonal resets, original island sets, rain, storms, typhoons, shark, planes and spacecraft remain. The goal is checked on landing at the store, including the three previously unwinnable arcade chapters. Running out of feathers no longer opens victory. Aviator’s final continue button replays the last route.
- The existing coin and feather exchange is local. A fresh run resets the ten starting coins, three feathers and per-run stats. Store purchases cannot create a negative balance. The guide switch occupies the original music switch position.

## Asset boundary and history

- The [project retrospective](https://www.giovannilion.link/projects/featherman/) describes the student team's earlier work with WWF Mai Po and the mobile releases. The [2016 IGF student entry](https://igf.com/entry/2016/featherman/) describes the northbound migration and breeding goal. The [2015 pitch](https://www.youtube.com/watch?v=OPN6XgBR8Xc) is historical context, not a capture of the shipped game. No external pitch, retrospective or contest media is bundled. No current affiliation or endorsement is implied.
- The historical About exports in `res/introduction_page.json` and `cocosstudio/introduction_page.csd` are unchanged. The obsolete support control is hidden and disabled at runtime. The coin shop source remains archival and is excluded from the loaded scripts and package. Shared atlases still contain unused button graphics.
- The build stages the transitive engine module list, project scripts, the actual root scene exports and their Studio `UsedResources`, listed map tiles, sprite atlases, particles and project-provided sound effects. Alternate scene exports remain in source. No native projects, signing files, SDK configuration, external music or original font binaries are staged. The project music track is excluded pending clearance. The original effect, artwork and atlas rights need review before any public distribution.
- The optional Steam library layouts use the existing lobby layers in `cocosstudio/spritesheets/nonGameUi/lobby/` and the team's 72 px icon. No external artwork was downloaded. Nunito Latin ExtraBold from `@fontsource/nunito` 6.0.1 is bundled with its [SIL Open Font License](../fonts/OFL.txt). CSS aliases replace the legacy Helvetica and Vanilla faces while retaining the exported strings. Engine notices and the Electron runtime licenses travel with their respective artifacts.
- The workflow uses a sparse checkout in the private repository, read-only contents access and 14-day Actions artifacts. It does not publish to a website, release channel or store. The client is for trusted local content only. The legacy engine has not undergone a security audit.

## Verification scope

The pilot steers a virtual standard controller toward actual map objects and uses the real collision callbacks, menus, pause, stick count, egg animation, seasons, shop and victory screen. It seeds gameplay randomness and advances the Cocos scheduler at 60 Hz. The separate interaction fixtures explicitly place hazards and food to exercise impacts and recovery. No game-state grants or teleports are used in the four route playthroughs.

Automated browser and Linux tests are headless. SteamOS on a physical Steam Deck, real gamepads, mobile Safari and Android devices, audible mixing, long-session performance and human difficulty tuning still need hands-on checks. There is no save for an in-progress migration.
