# Fallout: Minnesota — Prototype (Milestone 12)

A first-person cold-survival prototype made with **Rust + Bevy 0.16**. It is based on the *Fallout: Minnesota* design doc.

You are the Thawborn, just out of **Vault 143** on the shore of Lake Mille Lacs. The Long Winter is still on. Stay warm, avoid the glow, and survive the Frostfang packs that hunt in rad-blizzards.

## Running it (Windows)

1. Install Rust from <https://rustup.rs> (use the default MSVC toolchain). If it asks for the Visual Studio C++ Build Tools, install them too.
2. Open a terminal in this folder and run:

   ```
   cargo run
   ```

   The first build compiles the Bevy engine, which takes a few minutes. Later builds take seconds.
3. To run the game-rule unit tests: `cargo test`.

### Running the downloaded build

1. Download `fallout-minnesota-windows` from the GitHub Actions run.
2. **Unzip the whole thing first** (right-click → *Extract All…*). Don't double-click the `.exe` inside the zip: Windows then copies only the `.exe` to a temp folder, without its `assets`.
3. Run `FalloutMinnesota.exe` from the extracted folder. The `assets` folder must stay next to it.

The game looks for `assets` next to the `.exe`, one or two folders above it (so `target\release\fallout_minnesota.exe` finds the project's folder), in the current folder, and in the project folder when started with `cargo run`. If it still can't find its files it says so on screen and falls back to plain colours instead of drawing an invisible world.

If the build reports an error, copy the error text back to Claude and it will fix it.

### Performance on your machine

- **Settings > Graphics** has the costly switches: volumetric fog and ambient occlusion cost the most, then shadow quality and view distance. **Show Frame Rate** puts the frame rate, frame time and its 95th/99th percentiles in the top right.
- **Benchmark**: run `Benchmark.bat` (or `FalloutMinnesota.exe --benchmark`). The camera flies the same 60-second loop over the map with your current settings, then the game quits and writes `benchmark.txt` (GPU, settings, average fps, 1% lows, frame-time percentiles) to `%APPDATA%\FalloutMinnesota`. Run it again after changing a setting to compare.
- **Profile while playing**: `PlayWithProfile.bat` (or `--profile`) writes a line every five seconds to `profile.csv` in the same folder.
- Small props, and the fine detail on people (fur, frost, faces), stop being drawn at a distance (props follow the view distance setting).
- The release build is link-time optimised and stripped, and on Windows it opens without a console window.

## Controls

The game opens on a title screen (Continue picks up your most recent save; New Game starts at the vault door). Settings has three pages: **Graphics** (shadows, view distance, volumetric fog, ambient occlusion, frame-rate display, UI size), **Sound** (four volume sliders) and **Controls** (mouse sensitivity, invert mouse, field of view, and **key bindings**: choose an action, press Enter, then press the new key; a key that's already in use swaps over). The keys below are the defaults.

| Key | Action |
| --- | --- |
| WASD / Mouse | Move / look |
| Shift | Sprint (keeps you warmer, but cracks nuclear ice) |
| Space | Jump |
| Left mouse | Fire (hold for the rifle; click for the shotgun and revolver) / swing the ice axe |
| Right mouse | Aim down the sights |
| 1 2 3 4 / mouse wheel | Pipe rifle / scrap shotgun / revolver / ice axe (once found) |
| R | Reload, or clear a cold-weather jam. When dead, respawn |
| B | At a shelter workbench: fit the next upgrade to your weapon (costs scrap) |
| Tab or M | Raise the Pip-Boy (pauses the game) |
| In the Pip-Boy: 1 2 3 | STATS / ITEMS / DATA (or click the buttons under the screen) |
| In the Pip-Boy: Q / E | Previous / next page along the bottom (or click them) |
| In the Pip-Boy: W S / arrows | Move through a list; on the map, pan (also drag; wheel zooms, C centres) |
| In the Pip-Boy: Enter | Use the selected aid item |
| F4 | Quicksave (also: pause menu, or the Pip-Boy's SAVES page: ENTER saves, L loads) |
| H / X / F | Stimpak / RadAway / Vault 143 Hotdish |
| C | Craft a Frostfang coat (3 pelts, at a fish-house shelter; pelts are also spent on the pump seals) |
| Esc | Pause menu: Resume, Save, Load, Settings, Quit. Esc also closes the Pip-Boy |
| E | Use a door, bunk, stove, terminal or quest object (a prompt shows what's in reach). Looking at a container opens its loot list: Up/Down or the wheel to choose, E takes the highlighted entry, T takes all |
| F3 | God mode on / off (a cheat: nothing hurts you; set `FMN_GOD=1` to start with it on) |
| G | Geiger counter on / off |
| F9 | Mute / unmute all sound |
| F10 / F11 | Master volume down / up |
| F5 / F6 | Effects volume down / up |
| F7 / F8 | Music volume down / up |

## Look and sound (Milestone 7)

- **One winter palette** (`src/theme.rs`): ice blue ink, cyan for what's selected, frost white for emphasis, deep navy panels, used by the HUD, Pip-Boy, pause menu, dialogue, loot list and XP bar. The Pip-Boy keeps its scanlines, static and flicker, now in frosty cyan, and its map is recoloured through an ice ramp.
- **The sky** is painted from one palette keyed on the sun's height: deep clean blue overhead, pale at the horizon, a glare round the sun, gold then orange as it sinks, a rose belt opposite the sunset, a violet dusk and a moonlit night. Cumulus and high cirrus drift across it on the wind, lit by the sun (see Milestone 12). It also sets the fog colour and the ambient light, so they always agree. It's midwinter at 46 degrees north, so the noon sun only reaches 24 degrees and shadows are long all day.
- **Atmosphere effects** (both toggles in the pause menu's settings): volumetric fog and light shafts (ground-hugging banks that thicken and drift in blizzards, a faint haze at other times) and ambient occlusion (darkens creases, drifts and tree bases; SMAA replaces MSAA while it's on). Fog toward the sun glows with its light.
- **Weapons** get a normal-mapped steel texture, scanned painted-steel pipes, and hoar frost that builds on barrels, receivers and stocks in the cold (and melts indoors). Every shot throws a tongue of flame, sparks, powder smoke and condensing vapour.
- **People** (survivors and raiders) wear a shared winter kit: quilted fleece parka, belt, fur-trimmed hood, cuffs and hem, beanies, trapper hats, balaclavas and goggles, mittens, boots, packs, bandoliers, scarves and frost, in scanned CC0 cloth, fur, wool and leather.
- **Sound.** Positioned sounds fade with distance and get a muffled version when trees, walls or a doorway are in the way. Gunshots have a sub-bass boom and leave an echo that depends on where you are: a long rolling answer off the treeline outdoors, a short bright slap in a room. The pipe rifle's bolt and the revolver's hammer click after a shot. Wind is five layers (breeze, rumble, rush, hiss and a blizzard howl) and goes dull behind walls. Boots crunch harder when you run and squeak in deep cold; raiders' footsteps carry. Rooms murmur: a stove crackling and timber creaking in the fish houses, machinery hum in the vault, drips in the stockroom.
- **Loot and XP.** Look at a container and corner brackets close round the reticle while a list opens beside it: a title, tagged entries ([Ammo] Pipe rounds (12)) with the highlight lit solid, and the buttons below. Picked-up things stack up in a feed at the left. Earning XP slides up a level bar with the amount and what it was for; a new level gets a LEVEL UP banner, then the perk choice.

## Interiors

Walk up to a door and press E: the screen fades, you step inside, and the weather and daylight are swapped for the room's own light.

- **Fish houses** (four): a bunk (sleep eight hours: full health, warmed through, the storm blows over, frostbite eases, and the game autosaves), a stove (heat a hotdish for +60 Heat and +10 HP) and a stash. Entering one autosaves too.
- **Vault 143 lobby**: the heavy cog door, the Overseer's terminal desk and a locker. A hazard-striped stair door in the north-west corner leads down to the reactor level.
- **Vault 143 reactor level**: a warm room lit by the glowing core, with a maintenance locker by the stair, a workbench where pump seals are cut and the coolant pump's housing. Its gauge, lamps and light change once the pump runs. It's deep underground: the wind is all but silent and the reactor's hum is the loudest of any room.
- **Bullseye-Mart stockroom**: reach it by the loading-dock door in the ruin's north wall. Shelving, caches, a crate with a pump impeller in it (see the second quest), and the military footlocker with the scrap shotgun, which used to sit out in the open.

Wolves and the moose stay out of the rooms and are frozen while you're inside. Saving inside a room puts you back inside when you load.

## More things that want you dead

- **Rad-crows** wheel in flocks over four roosts. A gunshot scatters the flock, and if you were close, the birds regroup over you and come down one at a time to peck, climb away, circle and dive again for about half a minute. They're fragile (one hit) and fall out of the sky. Crows don't count towards your kills or XP.
- **Frozen Raiders** hold the two old camps and the wrecked convoy, three or two to a fire, each with a hunting rifle, a revolver or a scrap shotgun. They shoot only what they can see: trees, walls and cars between you and them block their aim, a blizzard cuts their sight to 18 m (35 m at night), their guns jam in the cold like yours, they miss more at range and more when you run, and a badly hurt one falls back to the fire (and shoots from there). A shot from you within about 90 m brings them to look, and one raider spotting you alerts his friends. They take hits, flinch, die and leave boot prints like the other enemies, and their pockets have ammo for their gun and scrap.
- Enemies aren't saved; they return when you load. Both are paused while you're indoors.

## The quests

### Why Did the Overseer Open the Door?

Play the Overseer's recording on the terminal in the Vault 143 lobby (E). It sends you to do three things, in any order (and any you've already done count):

1. **Investigate the missing supply convoy** on the old US-169 highway, west of the lake road. Search the wreck (E). Lundgren, in the first fish house, saw the trucks go by.
2. **Restore power at Golden Atomic Mills.** Rewire the breaker panel by the silos (3 scrap, E). The beacon on the tallest silo lights up. Olson has the details.
3. **Defeat the territorial Glowmoose** east of Sven's Shanty (a bigger, tougher bull than the ones that wander). Sven will tell you how.

Then report back to the Overseer, and choose what to tell the vault: the truth, or a cover story. Ole reacts to your choice. The NOTES page of the Pip-Boy (DATA tab) keeps the log and says what to do next.

Conversations are keyboard-driven: Up/Down (or W/S) to move, Enter or 1-4 to choose, Esc to leave. Survivors give a gift once.

**XP and perks.** XP comes from kills, places found, weapon mods, the coat and the quests. Each level after the first earns a perk pick, offered when nothing dangerous is near (Esc puts it off for a minute): Frost Hardy (lose heat 20% slower), Rad Resistant (30% less radiation), Quick Hands (reload 25% faster), Scrounger (+1 scrap on every scrap find), Field Medic (Stimpaks, hotdish and the stove heal 50% more).

### The Last Pump

Once you've reported the first quest, talk to the Overseer again and choose "Is there anything else?": the convoy's coolant pump is wrecked, so build a replacement for the reactor. Parts you gather before agreeing still count. Three parts, in any order:

1. **Impeller**: in the crate at the back of the Bullseye-Mart stockroom (60 XP). Lundgren hints at it.
2. **Power coupling**: pull it from the transformer at Golden Atomic Mills, but only once the breaker power is back on (80 XP). Olson explains.
3. **Seals**: cut at the workbench on the reactor level from 3 Frostfang pelts, which are used up (60 XP). Sven explains.

Then install the pump at the reactor housing (200 XP) and tell the Overseer (300 XP; his answer depends on whether you told the vault the truth or the cover story, and Ole has something to say afterwards). The quest is worth 700 XP; the NOTES page keeps the log and hints.

## Saving

Five slots: Autosave, Quicksave (F4) and three manual slots, kept as `save_<n>.json` in `%APPDATA%\FalloutMinnesota` on Windows (`~/.local/share/fallout-minnesota` elsewhere; set `FMN_DATA_DIR` to change it). A save remembers where you are, your health, heat, rads, inventory, weapons and upgrades, the map you've seen, the crates you've opened and items you've taken, the time and weather, and your quest progress. Wolves and moose aren't saved: they repopulate when you load. The world itself is the same every game. Saves carry a format version; a file from a newer version of the game is refused with a message instead of being misread.

## What's new in Milestone 12

A pass on how the world looks from a distance: the sky, the air, and everything past the edge of the map.

- **Clouds.** The sky dome has its own shader (`src/shaders/sky.wgsl`): drifting cumulus with bright sunlit sides, grey bases and a silver lining when the sun is behind them, streaks of high cirrus, the sun's disc and glare, the moon, and the stars (which the clouds hide). The deck builds and thins through the days, closes right over ahead of a storm, turns orange and rose at sunset and goes dark against the stars at night.
- **A new palette for the sky.** The old scattering maths gave an olive horizon under a dull teal sky. The colours now come from a table of looks by the sun's height (`src/sim/atmosphere.rs`, unit-tested): clean blue days, gold round a low sun, orange sunsets with a rose belt opposite, an ember dusk. The aurora and the stars wait for real dark.
- **Clear air.** On a calm day you can see for a kilometre, and far woods and hills stand in layers, each paler than the last. A storm still closes in to a whiteout.
- **The land beyond the map.** Past the map's edge the snowfield now rolls on into wooded hills to the west, south and east, and to the north the shore of Lake Mille Lacs: wind-scoured ice with two wooded islands, out to the horizon. Beyond that, three ranges of far hills are painted into the sky. The highway runs on through a cut in the trees. The woods out there are flat pictures of whole trees (some 7,400 of them, two or four triangles each), with real trees in the first metres past the edge where a picture would show. View Distance thins the far belts. You still can't walk there.
- **Thicker woods.** About 400 more trees on the map, in close-grown groves of fir and spruce with saplings round their edges, thickest toward the rim where they run into the woods beyond. They are planted from their own seed after everything else, so nothing that was already on the map moved (the world fingerprint's other parts are unchanged). White and red pines carry fuller crowns with real needle boughs.
- **Light on snow.** The camera stops down for sunlit snow, so it keeps its warm light and blue shadows instead of burning out to white, and the sky stands bright over it. Snow in shade shows its ripples and pits (it was one flat sheet), and ripples too fine to draw fade out instead of shimmering. Falling snow takes the light of the sky it falls through: it no longer glows at dusk and at night.
- **The Frostfangs and the Glowmoose, after the concept art.** Frostfangs now have branching green veins glowing through their translucent fur (a generated vein texture on a core inside the body, drawn additively), dark scabbed patches where the fur has rotted off, icicles frozen into their belly fur and jaw, and green eyes and breath. The Glowmoose has near-black, frost-matted fur, a rotting flank on each side with its ribs showing, bone bursting from its knees, glowing green tines and patches on its antlers, green eyes, and glowing breath from its nostrils that comes faster in a charge.
- **Weapons from photographs.** The guns' steel and wood were noise; they are now worn blued steel (brushing marks, bright wear, rust in the pits, its roughness and metalness read from the picture) and oiled walnut with real grain, from two pictures generated with Higgsfield. Their parts are reshaped too: receivers, frames, magazines, breech block, hammers, sights and butt pads have rounded, machined edges instead of sharp box corners, the triggers are curved blades, and the revolver has a real frame (a recoil shield, the hump behind the hammer sweeping down into a plow-handle grip, and a window the cylinder turns in).
- **Hands and arms.** The first-person hands were a ball with tubes for fingers on a plain blue cylinder. They are now a leather winter glove (a shaped palm, jointed tapering fingers with side seams, a thumb growing out of its mound, knuckles that stand up as the fist closes, stitching down the back, a wrist strap) and a sleeved forearm (an arm's shape, a cuff, the cloth in folds, the vault's gold band sewn on, a stitched seam), in scanned leather and woven cloth. The forearm follows the way the hand points instead of hanging straight down from a bent wrist.
- **Snow from a photograph.** The ground is textured from a top-down picture of wind-packed snow: its lumps, crust and grain are in the colour and the relief, and the grains that flash in the picture glint in the game. (Before, the colour was plain noise.)
- **Pictures made for the game.** The tree pictures, the pine bough, the snow and the guns' steel and walnut were generated with Higgsfield for this project and cut out, flattened and made to tile by `tools/gen_textures.py`; the originals are in `tools/source_art/` (see `assets/CREDITS.md`).

## What's new in Milestone 10

- **Colour grade.** The picture is graded from the light (clear day, golden hour, night, storm, rad-blizzard), the room you're in, and how you are: freezing drains colour towards blue, rads tint it green, low health bleeds it out, and hits fringe the lens.
- **Furnished interiors.** The vault lobby, reactor level, Bullseye-Mart stockroom and fish houses use CC0 scanned furniture and surfaces from Poly Haven and ambientCG.
- **Outdoor set dressing.** Glacial boulders, fallen logs, stumps and deadfall, rock outcrops by the vault portal, propane tanks and generators at the shelters, and jersey barriers round the raider camps.
- **Sky lighting.** The world is lit by image-based lighting baked from CC0 Poly Haven winter HDRIs (`assets/environment/*.ktx2`, made by `tools/bake_ibl.py`): an overcast/night map and a clear-sky map, with a fade between them, which gives real reflections on ice, metal and the gun. The colour grade is applied once, on the last camera.
- **Lighter models.** The heavy scanned models are cut to game budgets by `tools/decimate_models.py` (meshoptimizer's gltfpack); outdoors that's about 0.8M triangles instead of 4.8M.
- **Recorded sounds.** Clips in `assets/sounds/` (`<sound>_<n>.ogg`, plus `_muffled` copies) replace the synthesised versions. The three music moods are CC0 loops from OpenGameArt. Any sound without a file, such as the Geiger counter and the Pip-Boy, stays synthesised. They are built by `tools/fetch_sounds.py` and credited in `assets/CREDITS.md`.
- **Developer variable.** `FMN_DUMP_SYNTH=<folder>` writes every synthesised clip there as a WAV and quits; it is used to match the loudness of the recordings. More developer variables are under "Developer notes" below.

## What's in Milestone 1

- **Body Heat**: drains with air temperature and wind chill. Shelters, fire barrels, hotdish, sprinting and insulation warm you up. At 0 Heat you get frostbite and start losing health.
- **Radiation**: comes from the glowing snow during blizzards, the nuclear-ice lakes, a crater with a dud warhead, and the leaking Golden Atomic Mills silos. Rads lower your max HP, as in mainline Fallout.
- **Rad-blizzard cycle**: calm, then a 20-second siren warning, then the blizzard, which brings green whiteout fog, heavy snow, -35°F air, radiation and wolf hunts.
- **Nuclear ice**: lakes are fast shortcuts, but sprinting on them for about 2 seconds cracks the ice. You fall in and lose Heat and gain rads.
- **Pipe rifle**: hitscan with tracers, recoil and reloads. Below -20°F each shot has a chance to jam.
- **Frostfang wolves**: translucent fur and glowing eyes. In calm weather they wander. In blizzards they stalk and chase. Each blizzard brings a new pack. Killing them drops pelts, which craft the Frostfang coat (+0.35 insulation).
- **World**: the Vault 143 door, four fish-house shelters, pines, the Bullseye-Mart ruin, rusted cars, and loot (Stimpaks, RadAway, ammo, hotdish).

## What's new in Milestone 2

- **Collision**: you and the wolves now slide around trees, walls, fish houses, cars, silos and the vault hillside instead of walking through them.
- **Sound**: every sound was synthesised in code (since Milestone 10, recordings in `assets/sounds/` replace most of them). You'll hear calm wind, a howling blizzard gale, the air-raid siren before a storm, footsteps crunching in snow, gunshots, jams, reloads, wolf howls, snarls and yelps, cracking ice, and Pip-Boy pickup blips.
- **Day/night cycle**: a full day lasts 12 real minutes. The sun moves and casts moving shadows, sunrise and sunset glow orange, and nights are dark blue with moonlight. Nights are up to 12°F colder, and distant howls carry across the ice. The HUD shows the day and clock.
- **Animated wolves**: Frostfangs trot with swinging legs (diagonal pairs, like a real trot). Their stride speeds up when they chase, and their tails wag harder on the hunt.

## What's new in Milestone 5

- **Fixes.** Sign lettering always fits inside its border (with a test in CI), and sign posts stand behind the boards. The HUD's status and weapon panels can no longer overlap at any window size. Messages and the HUD hide while the Pip-Boy is up. Cars and snowmobiles no longer float.
- **Vehicles.** The sedans are rebuilt in detail: real wheel arches, fins, roof and pillars, frosted or smashed glass, chrome bumpers, grille, headlights, door seams and handles, a licence plate, bench seats and a steering wheel, an underbody, and tyres with tread. Faded paint and rust have their own texture, normal and roughness maps. Each wreck is different: flat tyres, bare rims, a missing wheel, doors hanging open, one on its roof. Snowmobiles are one machine with a seat, cowl, windshield, a lugged track on its wheels, and skis on proper suspension. Every vehicle is fitted to the ground under its wheels, skis or track, then sunk a little into the snow.
- **Snow with depth.** A custom snow shader adds powder, wind-packed and icy-crust areas, wind ripples, scattered pits, sun glints, and hides texture tiling. The twig streaks in the old snow texture are gone. Drifts grow out of the ground behind trees, rocks and fish houses and along the highway. You leave boot prints (wolves and moose leave theirs), old animal trails cross the map, and fresh snow fills prints in. Soft contact shadows sit under trees, rocks, vehicles and buildings, plain props have grime, and calm days are clearer with stronger sunlight.
- **A Minnesota forest.** White pine, red pine, balsam fir, white spruce, paper birch, quaking aspen and tamarack, built from needle and twig cards with snow on the branches. Conifers grow in groves, birch and aspen in stands, tamarack and spruce by the lakes. Underneath: red osier dogwood, staghorn sumac, juniper, prairie grass, and cattails and reeds round every lake.
- **The Pip-Boy, New Vegas style.** A physical Pip-Boy on your wrist that raises into view, an ice-blue CRT that powers on with scanlines, curved glass, flicker and static. The pages are STATS (STATUS, S.P.E.C.I.A.L.), ITEMS (WEAPONS, APPAREL, AID) and DATA (WORLD MAP, NOTES), and the header shows level, HP, heat, rads, XP and the date. An original Vault 143 mascot shivers when you're cold, wears a bandage when you're hurt and glows when you're irradiated. It has its own sounds, and the HUD is the same cold blue to match.
- **Hands and reloads you can see.** Gloved hands and sleeves hold every weapon. The left hand pulls the rifle's magazine and seats a fresh one, then works the bolt. It loads shells into the open shotgun one at a time, and swings out and loads the revolver's cylinder. Sounds are timed to the hands. The rifle reload takes 2.2 s (was 1.6 s).
- **Fire that looks like fire.** Animated flame tongues that flicker and lean in the wind, sparks and showers, embers, smoke, and a warm glow on the snow, all pulsing with the light. One camp's fire is still burning.

## What's new in Milestone 4

- **Sound, rebuilt.** Before changing anything I measured every sound. The worst offenders were the Geiger counter (it clicked 15 times a second through a whole blizzard), footsteps (three near-identical clips in a fixed 1-2-3 order), wolf howls (every wolf on its own timer, so packs stacked), and wind and fire (short, obvious loops). Now: every frequent sound has 3-6 variants and is never repeated back to back, with random pitch and volume; footsteps differ on snow, ice, road, concrete and wooden decks; wind is three loops of 23, 29 and 37 seconds plus random gusts, muffled in shelters; fires crackle from their own barrels; wolves, fires and brass are positioned in 3D (they pan and fade); howls share one 18-second cooldown and quick repeats get quieter; the Geiger counter is gentle (about 2 clicks a second in a blizzard) and G turns it off; music has calm, tense and danger moods that crossfade and leaves long silences. Volume keys are in the controls table.
- **Three new weapons, found not given.** The scrap shotgun (7 pellets, breaks open to reload) is in a military footlocker inside the Bullseye-Mart ruin; the frontier revolver (heavy, rarely jams in the cold) is in an armoury crate at the Golden Atomic Mills; the ice axe (melee) is in a tackle box at a fish house. Each has its own model, aim point, recoil, reload animation and sounds. Spent revolver and shotgun brass is dumped when you reload.
- **Scrap and upgrades.** Containers and creatures hold scrap. At a workbench beside any fish house, press B to fit an insulated action (never jams), extended magazine, choke or heavy loads. Fitted upgrades show on the models.
- **More props.** Shelter workbenches and stashes, supply caches, two abandoned camps with tents and cold fire pits, snowmobiles, sleds, shopping carts, flickering Frost Cola vending machines, mailboxes, street lamps, chain-link fences, ice-fishing sets on the lakes, more road signs.
- **Enemies with variety and life.** Frostfangs come in four fur patterns (plain, scarred, dark-masked, mangy), three coats and different ears and proportions; they gallop when they chase, lunge as they bite, flinch when hit, breathe glowing vapour and fall over when killed. New: the Glowmoose, a van-sized mutated moose with glowing antlers that paws the snow, bellows and charges at where you *were*. You can't outrun it, but you can dodge it, or lead it into a tree to stun it.
- **The Pip-Boy.** Tab or M pauses the game and opens a map drawn from the real terrain (contours, nuclear ice, highway, radiation zones, buildings, forest), fogged until you explore. Your position and heading, named places once found, zoom and pan, plus Stats and Inventory tabs.

## What's new in Milestone 3

The prototype now looks, sounds and feels like a game instead of a box test.

- **Real 3D art**: low-poly CC0 models from [Poly Haven](https://polyhaven.com) (barrel stoves, oil drums, tyres, crates, jerrycans, ammo boxes, medical kits, rocks, stumps, a tarp-covered car) and tiled PBR textures (snow, bark, rust, corrugated iron, planks, concrete, rock, diamond plate, snowy asphalt). Every texture gets mipmaps so it doesn't shimmer in the distance.
- **Procedural models**: snow-laden Northwoods pines and dead snags, Frostfang wolves with real bodies, heads, ears and bushy tails, rusted 1950s sedans, gabled fish houses, the Vault 143 gear door, Golden Atomic Mills silos, boulders, snowdrifts and the pipe rifle are all generated in code (`src/sim/meshgen.rs`, unit-tested).
- **A fuller map**: the old US-169 highway with plough banks, power lines with sagging wires, road signs, the Bullseye-Mart ruin with a collapsed roof and rubble, the silo complex with a catwalk, elevator tower and leaking glowing drums, scorched craters, cracked nuclear ice whose cracks pulse green, junk and boulders everywhere.
- **Sky and light**: a sky that follows the day/night clock and the weather, stars, the northern lights on clear nights, sun and moon, HDR bloom and filmic tonemapping, flickering firelight, a floodlit vault door.
- **Effects**: breath vapour, snow kicked up by footsteps, chimney smoke, fire flames and embers, radioactive motes, muzzle flashes and smoke, ejected brass, fur and blood on hits (blood stains the snow), shattering ice.
- **Pip-Boy HUD**: retro monospace font, icon bars (radiation eats a red slice off your max HP), a compass marking the vault (V) and the nearest shelter (H), scanlines, vignette, frost creeping in as you freeze.
- **Audio**: an ambient "Long Winter" music loop, a Geiger counter that clicks faster the more rads you take, fire crackle near the barrels, growling and a second howl voice for the wolves, groaning ice, tinkling shell casings.

Asset sources and licenses are listed in [assets/CREDITS.md](assets/CREDITS.md). To re-download or regenerate the assets:

```
python3 tools/fetch_assets.py     # CC0 models and textures from Poly Haven and ambientCG
python3 tools/fetch_sounds.py     # recorded sounds (CC0 / CC BY) into assets/sounds/
python3 tools/decimate_models.py  # cuts the heavy scanned models to game budgets (needs gltfpack or npx)
python3 tools/bake_ibl.py         # bakes the winter sky lighting maps into assets/environment/
python3 tools/compress_textures.py --out DIR --all  # optional, not used by the release yet: GPU-compressed .ktx2 copies of the textures (a quarter of the video memory; the game prefers a .ktx2 next to a .jpg). Known issue: the reactor's ceiling pipes vanish with the converted rusty_metal_02 colour map, so it is not in CI.
pip install numpy pillow
python3 tools/gen_textures.py     # generated textures, signs and HUD images (and the tree cards cut from tools/source_art/)
```

## Code layout

```
src/
  main.rs        App setup
  theme.rs       The shared winter palette
  menu.rs        Title and pause menus and the settings pages
  keybind.rs     Key names to key codes; reading keys through the bindings
  saves.rs       Save and load slots
  storage.rs     The settings and save folder, safe file writes
  perf.rs        Frame-rate display, --profile, --benchmark, level of detail
  window_icon.rs The window and taskbar icon
  characters.rs  Winter clothing for survivors and raiders
  crows.rs       Rad-crow flocks
  raiders.rs     Frozen Raiders
  fo4ui.rs       Loot list, pickup feed, XP bar and level-up banner
  interiors.rs   Enterable rooms (fish houses, vault lobby, stockroom, reactor level), doors, fades
  quest.rs       Quest screens: dialogue panel, quest spots, perk choice
  grade.rs       The colour grade and lens fringe on the last camera
  envlight.rs    Sky lighting maps on the cameras
  library.rs     The CC0 furniture and set-dressing library (kits, recolouring, settled snow)
  dressing.rs    Outdoor set dressing: boulders, logs, outcrops, camp and shelter props
  sim/           Pure game rules, no Bevy (unit-tested)
    collision.rs Circles and rectangles that push movers out
    meshgen/     Procedural geometry (wolves, moose, gloves, drifts, sheds, gear door...): primitives, hands, wolf, moose, scenery
    vehicles/    Sedans and snowmobiles, and fitting a vehicle to the ground (sedan, snowmobile, settle)
    flora.rs     Minnesota trees and undergrowth, where each grows, and the thickets
    progress.rs  XP and level
    sfx.rs       Sound rules: variants, cooldowns, mixer, music director, Geiger
    loot.rs      What containers hold; weapon finds
    moose.rs     Glowmoose behaviour: graze, stare, wind up, charge, crash
    viewmodel.rs First-person weapon and hand poses (hold, aim, recoil, reloads)
    mapdata.rs   Pip-Boy map picture, landmarks and fog of war
    mipmaps.rs   Mipmap chains for loaded textures
    daynight.rs  Clock, sun/moon position, night chill
    synth/       Procedural sound effects and WAV encoding; `mod.rs` has the `Sound` list and its profiles, the rest are generators by kind (steps, weapons, creatures, world, music, ui) plus the DSP helpers
    recorded.rs  Recorded clips in assets/sounds/ that replace synthesised ones
    grade.rs     Colour grade from light, room and the player's state
    envlight.rs  Which sky lighting map to use and how bright, from weather and time
    survival.rs  Body Heat, rads, health, inventory, crafting
    weather.rs   Calm / siren / blizzard cycle and conditions
    terrain.rs   Height field, lakes, shelters, radiation zones, highway
    interiors.rs Rooms (incl. the reactor level down a stair): layout, sleeping, cooking, door fade timing
    keys.rs      Key bindings data
    settings.rs  Settings data and JSON
    save/        Save format, validation and old-save upgrades
    menu.rs      Menu rules
    pipnav.rs    Pip-Boy navigation
    lod.rs       Level-of-detail rules
    perf.rs      Frame-time statistics
    mathx.rs     Small maths helpers
    atmosphere.rs  The sky's palette, sunlight colour, haze, cloud cover, fog density field
    backdrop.rs  Beyond the map: heights, the big lake, where the woods stand, the skirt and card meshes
    soundscape.rs  Occlusion, echoes, footsteps, wind layers, room murmurs
    outfit.rs    Winter clothing meshes for people
    lootmenu.rs  Loot list entries, highlight and scrolling
    quest/       Two quests (Why Did the Overseer Open the Door?, The Last Pump): stages, flags, XP, perks
    dialogue/    Conversation graphs and the replies you can pick
    compass.rs   HUD compass strip: bearings to places
    placement.rs Where scatter and loot may go (draw counts are part of the map)
    pipboy_text.rs The words on the Pip-Boy pages and header
    combat.rs    Pipe rifle, jams, ray-sphere hits
    wolf.rs      Frostfang behaviour decisions
    crow.rs      Rad-crow flocks: circling, scattering, diving
    raider.rs    Frozen Raider guns, sight, jams and fighting
    rng.rs       Small deterministic RNG
  changed.rs     Writes to materials and UI that only happen when a value changed
  worldhash.rs   FMN_WORLD_HASH=1: a fingerprint of the generated world
  state.rs       Shared resources (Game, weather, messages, effect queue)
  assets.rs      Loads models, textures, font; builds materials and mipmaps
  meshes.rs      Turns sim::meshgen geometry into Bevy meshes
  world.rs       Terrain, ice, craters, loot, lights, drifts, contact shadows
  landmarks.rs   Vault 143, fish houses, silos, Bullseye-Mart, road, power lines
  vehicles.rs    The wrecked cars and snowmobiles
  nature.rs      Snags, rocks, drifts, junk
  flora.rs       Plants the forest, undergrowth and lake shores
  snow.rs        The snow ground material (shaders/snow.wgsl)
  tracks.rs      Footprints and old animal trails
  sky.rs         Sky dome (shaders/sky.wgsl: clouds, sun, moon, stars, far hills) and the aurora
  backdrop.rs    The land beyond the map: hills, the big lake's ice, and the woods as tree cards
  particles.rs   Billboard particle effects
  devshot.rs     Screenshot mode for automated previews (FMN_SHOT)
  player.rs      First-person controller, survival tick, items, respawn
  weather_fx.rs  Fog, light and snow particles
  wolves.rs      Wolf spawning, AI and bites
  combat.rs      Shooting, tracers, gun animation
  audio.rs       Plays sound effects and weather ambience
  gun.rs         First-person weapon models and animation (own camera)
  enemy.rs       Shared enemy Body (health, hit sphere) and death animation
  moose.rs       The Glowmoose
  interact.rs    Containers (E) and workbenches (B), prompts
  props.rs       Camps, vehicles, vending machines, fences, lamps, caches
  pipboy.rs      The Pip-Boy (STATS / ITEMS / DATA)
  hud.rs         HUD and overlays
assets/          Models, textures, font, HUD images (see assets/CREDITS.md)
tools/           Scripts that download and generate the assets
```

## Developer notes

Environment variables for testing (not needed to play):

- `FMN_WORLD_HASH=1` logs one `world-hash:` line at start-up: the random-number state and a count and hash for the colliders, trees, pickups, containers, wolves, moose, crows, raiders and snowflakes, plus the entity total. The world is built from one seed, so this line must be identical before and after a refactor; if a part changes, the part named in the line is where the world moved. It does nothing unless set (`src/worldhash.rs`).
- `FMN_DUMP_SYNTH=<folder>` writes every synthesised clip as a WAV and quits (`src/audio.rs`).
- `FMN_SHOT="x,z,yaw,pitch,hour[,...]"` takes one headless screenshot (`src/devshot.rs`). Yaw and pitch are in degrees: yaw 0 looks north (-z), 90 west, 180 south, 270 east.
- `FMN_SHADOWS=off|low|medium|high` sets shadow quality in shot mode only (anything else means high). Software rendering draws shadow maps very slowly, so use `off` unless testing shadows. `FMN_AO=on`, `FMN_VOL=on` or `FMN_FX=on` (both) turn ambient occlusion and volumetric fog back on in shot mode.
- `FMN_NOHUD=1` hides the whole UI in shot mode, to look at the world alone.
- `FMN_GOD=1` starts with god mode; `FMN_DATA_DIR` moves the save and settings folder; `FMN_PROFILE=1` and `FMN_BENCH=<seconds>` are the same as `--profile` and `--benchmark`.

## Possible next milestones

- More of the vault (the lower levels)
- The first faction (the Skyfolk or the Lockkeepers' Compact)
- False-thaw events
- Raider camps to clear for loot, and follow-up quests from what the survivors said
- Crows that roost on the dead trees and leave when it snows
