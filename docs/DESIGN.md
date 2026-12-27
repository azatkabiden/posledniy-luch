# Last Light

A calm snowboard run from a sunset ridge through a forest to an evening village with lanterns. No engine: Rust. On a Mac with Apple Silicon it draws through Metal, on Windows, Linux and Intel Macs through wgpu ([why](adr/0002-portable-graphics.md)).

## What has to stay true

1. **The picture matches the references** `references/img/0-0.jpg` (ridge), `1-0.jpg` (forest), `2-0.jpg` (village). The formulas for light, snow, sky, needles and the rider are in `references/src/scene.glsl` (`STYLE 0`): take them from there instead of inventing them again. A frame of the game next to its reference has to read as the same game.
2. **Living movement.** The rider moves by edge physics and the body reacts to it: it bends under load, balances with the arms, looks into the turn. Nothing snaps between poses.
3. **Few resources.** A smooth 120 fps on an M5 and a quiet fan. Every effect pays for itself out of the budget below.
4. **No punishment.** There is no game over screen. You fall, get up and ride on; if something catches you, you return gently to a checkpoint and are riding again at once.

## Budgets (MacBook, M5, 3024×1964 display, rendered at ~1800×1170 + MetalFX)

| What | Budget |
| --- | --- |
| GPU per frame | ≤ 5 ms (target 4) |
| CPU per frame, all threads | ≤ 1.5 ms, main thread ≤ 1 ms |
| Process memory | ≤ 700 MB |
| Launch with a ready cache / first launch | ≤ 1.5 s / ≤ 12 s |
| Memory allocations per frame | 0 on hot paths |

Modes: up to 120 fps on mains power, up to 60 on battery. On pause and in a minimised window the renderer does almost nothing.

### Where we are now

Measured on 28 December 2026: `--bench check --size 3024x1964`, M5, median of three or four runs, with other builds running alongside. GPU is median / 99th percentile, ms; CPU is the main thread, median / 99th percentile, ms; memory is the value after the level, MB.

| Level | Metal, `balanced`: GPU | CPU | Memory | Portable graphics, `balanced`: GPU | CPU | Memory |
| --- | --- | --- | --- | --- | --- | --- |
| The Summit | 4.88 / 5.73 | 0.39 / 1.33 | 606 | 5.32 / 5.81 | 0.30 / 0.37 | 770 |
| The Glacier | 4.61 / 6.21 | 0.73 / 1.42 | 588 | 4.95 / 5.42 | 0.31 / 0.41 | 806 |
| Bear Woods | 4.91 / 6.17 | 0.29 / 1.12 | 593 | 5.43 / 5.92 | 0.35 / 0.45 | 820 |
| Avalanche | 5.04 / 5.97 | 0.30 / 1.32 | 600 | 5.51 / 6.02 | 0.32 / 0.40 | 827 |
| The Pass | 3.96 / 6.11 | 0.93 / 1.33 | 588 | 4.38 / 4.97 | 0.32 / 0.47 | 816 |
| The Old Sawmill | 4.13 / 5.88 | 1.06 / 1.65 | 597 | 4.64 / 5.14 | 0.34 / 0.52 | 764 |
| Village Lights | 4.47 / 5.94 | 0.86 / 1.71 | 613 | 4.94 / 5.30 | 0.34 / 0.49 | 784 |
| Torchlight | 4.58 / 5.96 | 0.77 / 1.48 | 600 | 5.11 / 5.61 | 0.39 / 0.55 | 771 |
| The Evening Park | 4.38 / 6.06 | 0.94 / 1.40 | 610 | 4.77 / 5.13 | 0.34 / 0.61 | 777 |
| Free Ride | 4.66 / 6.27 | 0.67 / 1.69 | 641 | 5.11 / 5.80 | 0.38 / 0.61 | 870 |

| The whole run | Metal, `balanced` | Metal, `beautiful` (27 December) | Portable, `balanced` | Portable, `beautiful` (27 December) |
| --- | --- | --- | --- | --- |
| Worst level, GPU | 5.05 / 5.97 | 11.78 / 13.29 | 5.51 / 6.02 | 7.91 / 8.67 |
| Peak memory | 666 | 1073 | 973 | 1148 |
| Spread of the peak | 665–666 | 1038–1094 | 965–985 | 1131–1150 |
| Allocations per frame | 0 | 0, rarely 1 | up to 592 | up to 639 |

Launch with a cache takes 0.1–0.5 s, a level change 0.1–0.5 s (the longest are Torchlight and The Old Sawmill), launch without a cache 8.0 s on Metal and 12.0 s on portable graphics (27 December). A level whose world has not been built yet takes 1.1–2.7 s to enter, behind the dark screen; the game builds the missing worlds in the background during the first run.

**Smoothness.** Over the forty levels of these runs one frame was late. The main thread counts 3.9–4.3 million instructions per frame, and what that takes in milliseconds depends on the clock of the core: 0.3 ms on an awake one, 1.0–1.2 ms on one that dozed off between frames, because the frame is short and the system saves power. Both leave over six milliseconds to spare. The 99th percentile of the GPU depends on the pace of the benchmark in the same way: with long sleeps instead of naps the same build shows 5.2–5.8 ms. Captions, trick names and the save at the finish line do not allocate or touch the disk on the main thread.

| Mode (12 s, Metal, `balanced`) | GPU, median / p99 | CPU, median |
| --- | --- | --- |
| Free Ride | 4.63 / 5.69 | 0.90–0.93 |
| with the ghost | 4.70 / 6.06 | 0.81–0.97 |
| rewinding every third second | 4.48 / 5.21 | 0.57–0.97 |
| night and aurora | 4.05 / 5.34 | 0.47–1.37 |
| blizzard | 3.77 / 6.08 | 0.18–0.45 |
| Torchlight | 4.29 / 5.44 | 0.41–1.02 |

**Room for new effects at `balanced`.** On Metal there is none by the median on the heaviest level (0.9 ms at the sawmill), and 30 MB of memory. A new effect has to be paid for with an old one. On portable graphics the 5 ms budget on an M5 is exceeded by half a millisecond on the heaviest level, with 2.8 ms left before a 120 Hz frame. Its memory on a Mac is a third above Metal's: attachments that Metal keeps in tile memory, a snapshot of the colour, uncompressed textures and the driver's reserve.

**`beautiful` on a Mac is over budget.** It does not hold 120 fps on the first three levels, and the MetalFX scaler alone takes about 250 MB and 4.4 ms. Our own upscaler in its place would save that memory, though the total would still be over 800 MB, but magnified it shows grainier silhouettes and shadow edges, so without a decision about the picture the swap has not been made.

The largest items on Metal: three window images 70 MB, frame history 47, shadow map 24, trail 20, driver memory 100–180 (out of our hands).

## The world

Coordinates and types: `crates/core`. Metres, Y up, downhill is +Z, right-handed: looking down the slope, "right" on screen is **−X**. The sun is ahead and to the right (`atmosphere::sun_azimuth`).

A run takes 3–5 minutes at an average of 12–17 m/s: about 3.6 km along Z, a drop of 850–950 m. `z = 0` is the start.

- **0–1100 m, the Sunset Ridge.** Open powder, wind drifts, a crest with drops on both sides, rocks, a panorama and a sharp peak on the left. `tod` 0 → 0.25.
- **1100–2500 m, the Forest.** Trails between snowy firs, sun rays, fog in the hollows, natural jumps, fallen trunks, a stream with a small bridge, 2–3 parallel paths that part and meet again. `tod` 0.25 → 0.65.
- **2500–3600 m, the Village.** Corduroy, lamps with fairy lights, cabins on both sides, smoke from the chimneys, a lift, and a square with a fire pit at the bottom. `tod` 0.65 → 1.0; the lamps come on one by one as you ride up to them.

The rideable width is 300–500 m; the borders are natural (steep banks, dense forest, rocks), with no invisible walls.

## The story: eight levels

Before the start you choose a rider (snowboarder or skier) and a mode: the Story or Free Ride (the original mountain as a whole). The story is a single descent from the very top to the village, split into seven levels of 1.5–2.5 minutes, and a quiet night ride after it. The end of one level is the start of the next: the same height, the same time of day, the same main peak on the horizon, rising ever higher overhead. The glacier stands on a neighbouring shoulder of the same ridge: it shares its time of day with the seam between the summit and the forest, while the seam in the ground stays between those two. The pass stands the same way between the avalanche and the sawmill. Each level is a separate `World`, and only the current one is in memory.

| Level | `tod` | Character | Challenge |
| --- | --- | --- | --- |
| 1. The Summit | 0–0.20 | open space, clouds below, calm learning | first jumps, a cornice, the first flip; no chase |
| 2. The Glacier | 0.20 | silence, space and speed; the sun shines through the ice | an ice chute, crevasses with bridges and jumps, a grotto, a lake; no chase |
| 3. Bear Woods | 0.20–0.44 | narrow trails, sun rays, speed | a bear bursts out of its den and gives chase; pines fall across the trail |
| 4. Avalanche | 0.44–0.62 | a couloir, drops, pink afterglow | an avalanche follows behind; jumps over crevasses, blocks of ice |
| 5. The Pass | 0.62 | a snowstorm around you, warm light ahead; by the end all is calm | lanterns and marker poles show the way, there is a hut halfway, the last jump is already under a clear sky; no chase |
| 6. The Old Sawmill | 0.62–0.80 | dusk, the first lamps | rails, boxes, logs, roof ridges, a rope bridge, a stack of logs rolling loose |
| 7. Village Lights | 0.80–1.0 | corduroy, fairy lights, a celebration | rails along the stairs and roofs, a snowcat and a sleigh on the trail, a finish under fireworks |
| 8. Torchlight | 1.5 | deep night, a gentle slope, forest and a white clearing | none: you ride along with a line of lights, and everyone is awaited by the fire |

Outside the story, next to Free Ride, is the Evening Park (`tod` 0.86–1.0), open from the start. Three lines run side by side: a calm one with low rollers in the middle, eight jumps from one metre to two and a half on the left, eighteen rails, boxes and logs on the right, with gaps of a second and a half so that a combo does not break. The lines meet in clearings, and that is where you change them. The wood and snow are the same as at the sawmill and in the village; at the bottom there is a fire to sit by.

- The chase is fair and cinematic: the bear and the avalanche adjust their pace to breathe down your neck, but good riding always gets away from them. If they catch you: a hit, a fade to black, a checkpoint, a second's head start.
- Every level except the last has three or four optional goals, and lights that glow on beautiful and daring lines. Progress is kept in `cache/`.
- In the air: spins, front and back flips, barrel rolls left and right, grabs, and all of it combines. Rails can be ridden straight or sideways, with balance and without an instant fall.
- Speed is felt: blur towards the edges of the frame, field of view, streaks of snow, the sound of the wind. It can be switched off in the settings and is off from the start with "reduce motion".

## Modules

Each crate is independent and is checked on its own. Shared types change only in `core` and `gpu`.

| Crate | Responsible for | Entry point for the others |
| --- | --- | --- |
| `core` (`core3d`) | types, grids, noise, skeleton, daylight, the level table, the ride, language | `level::LEVELS`, `ride::Ride`, `lang` |
| `gpu` | device, shaders, `Frame`, `common.metal`, `viewer` | `Gpu`, `Frame::new`, `SceneEffects` |
| `world` | terrain, placement, baked light | `world::load(cache_dir) -> World`, `world::load_level(cache_dir, LevelId) -> Level` |
| `sim` | physics, animation, camera, autopilot | `Sim::new(&World)`, `Sim::update(&World, &Input, dt) -> FrameState`, `Autopilot` |
| `models` | procedural models and atlases | `rider()`, `tree(variant, lod)`, `prop(kind, lod)`, `bulb()`, `needle_atlas()` |
| `gfx` | all scene rendering and post-processing | `Renderer::new`, `Renderer::render` |
| `fx` | trail, spray, snowfall, smoke, fire sparks | `Fx: SceneEffects` |
| `quest` | levels: events, the bear, pines, the avalanche, checkpoints, goals, progress | `Quest::with(&Level, &Ride)`, `Quest::update(..) -> &Actors`, `Progress` |
| `audio` | sound and music synthesis | `Audio::new`, `Audio::update` |
| `ui` | text and menus over the frame | `Ui` |
| `app` (the `luch` binary) | window, input, loop, settings, shot and benchmark modes | |

`gfx` does not depend on `fx`, `sim` or `ui`: everything arrives through `FrameState`, `World` and `SceneEffects`.

### Levels

Everything about a level before it is loaded is in one table, `LEVELS` (`core/src/levels.rs`): the name for files and the `--level` option, titles and captions, time of day, goals, what finishing it opens, music, special features. The order of the rows is the order of the story and of the map. The other crates read `id.info()`; they keep no level numbers or lists of their own.

- `story`: stands as a lantern on the slope of the map, and its finish leads to the next such level. `course`: has checkpoints, a finish and a record of completion; without it this is an open mountain.
- The world is built by a generator in `world`: a section of the shared mountain (`story/plan.rs`, `SITES`), the open mountain, or a module of its own from the `OWN` list (`world/src/levels.rs`). A module of its own has a separate cache file and fingerprint, so a new level does not force the others to be rebuilt. A test checks that every row of the table has a generator.
- A cache file is valid until the generator's sources change. If an edit did not change the worlds, a pair of fingerprints in `world/src/compat.rs` keeps the old files; the `twins` test checks it. Level texts (`story/words.rs`, `places.rs`) are not part of the fingerprint.
- A level with its own mountain is assembled by the kit `world/src/levels/course.rs`: the course is a `Sketch` (axis, slope, jumps, rails, props, lights, checkpoints), the shape of the mountain and its decoration are the `Mountain` trait. Example: `levels/glacier.rs`.
- A new level in the middle of the story does not lock those already open: `Progress::current` picks where old saves continue.

### The ride

`Ride` in `core` is a level, a rider, a mode and conditions. `app` puts it together, and from there it goes through `set_ride` to `sim`, `fx`, `gfx` and `audio`, and through `Quest::with` to `quest`. With default values the picture and the physics do not change.

- `Conditions`: a fixed time of day (or empty, and then the level drives it), weather with a strength of 0..1 and an aurora of 0..1. Effects ask `amount(Weather::Fog)`; `snowfall()` says whether the snowfall is denser. The time of day is already in `FrameState::tod`.
- Time and weather are chosen in the "How we ride" menu; finishing the village opens the night. Anything named by a launch option takes priority. The aurora is decided by lot: one night in four (`Session::draw_lots`).
- Weather in the frame: `atmosphere::Air` turns the conditions into fog, blizzard and gusts, `Renderer::weather` adds the moon, the aurora and the cloud layer, and `Frame::air` and `Frame::beam` pass them to the shaders. Fog is never denser than `THICKEST`: a pine forty metres away, a second and a half at full speed, must be readable, and a test watches over it. Beyond the limit of visibility (`Air::sight`) terrain, forest and lights are not drawn, and that is what pays for the blizzard. The moon and the glow of the aurora live in the ambient light and cast no shadows.
- A level's own storm: `LevelInfo::storm` is a list of keys (share of the route, strength). `Ride::storm` works out the strength for the frame and puts it in `FrameState::storm`, so rewinding brings the weather back too. The frame, particles, wind and sound take the conditions through `Ride::now`. On such a level the storm overrides the weather from the menu: on the pass it is the ride itself, like the bear in the forest. The time of day and the aurora from the menu work there too, and on the other levels everything is as before.
- On the pass, the next lantern is never more than 32 m away from any point, and in the strongest gust it keeps more than half of its contrast. The test `the_next_light_is_always_in_sight` watches over this.
- The cloud layer lies at a height found along the level's route (`gfx::level::bank`): you enter it at 0.42–0.64 of the route and stay inside for about eight seconds. The haze inside is warm and brighter where the sun is (`Atmosphere::inside`). Terrain and courses do not change.
- Modes are described by the rows of `MODES`: whether there are goals, a chase and captions. Behaviour checks these flags, not the mode itself. Zen keeps the lights, the machines on the trail and the fireworks; finishing opens the next level, and records are not written.

### The Long Way Down

One ride from the summit to the village, about ten minutes, with no menus and no loading. It has no world of its own: in the level table `LevelInfo::parts` lists sections of the story, and `Ride::trip` remembers that this is the ride in progress. `Ride::level` is the current section.

- Sections of one mountain stand in shared coordinates, and at their borders the snow, the surface and the forest match bit for bit. So the level is swapped on the move: at 0.70 of the route the next one is assembled in a background thread, and at the gate `Game::cross` changes everything within one frame. Motion, pose, camera, trail, particles, music and the anti-aliasing history carry over as they are. The old section is released off to the side as well.
- The glacier is not in the list: it is a neighbouring shoulder with its own coordinates, and you cannot ride into it without a splice.
- There are no chases: the bear, the avalanche, falling pines and logs hurry you, and this ride is about moving and watching the sun go down. Hints are silent too, and there are no goals. Lights, jumps, rails, snowcats, the sleigh and the fireworks stay.
- Three forks: a left and a right loop in the forest (a little over four hundred metres each among the pines, seventy metres from the trail) and the far side of the rock in the couloir. All these paths are built into the levels themselves, but here their entrance can be seen in advance: two fires stand like an open gate. `app/src/forks.rs` places the fires after loading, so the level worlds and their cache do not change. A loop takes about four seconds longer than the trail, and there is no penalty for choosing it.
- The tally (`quest::Carry`: time, lights, falls, records) goes through the gates. On entry it is written to `progress.txt` as a `trip` line, one for each rider: an interrupted ride continues from the start of the last section. "Start over" and the finish erase it.
- Rewind reaches back to the gate but not beyond it: the past stayed in another world.
- If the next section is not ready in time, you ride on over the old one: past the gate there are another two hundred metres of shared snow.

### Torchlight

Ten companions snake down to the village, each with a torch in hand. There is nothing to collect, overtake or prove: no lights, no goals, no jumps, one line at the start and one by the fire. `LevelInfo::mates` says how many companions a level has.

- `quest::crew` decides who rides where: places along the line of the course every 13 m, with three starting behind the player. The pace follows the player: fall behind and the line takes its time, ride ahead and it speeds up, but it never stops for them. You cannot collide: a companion sees more than a second ahead that someone is catching up, and gives way. 46 m before the finish each turns off to their own place by the fire and waits, facing the flames.
- Their movement is recorded from the real physics (`sim::crew`): a cycle of 48 poses for one weave and a matching cycle of the stance for each rider, half a second when the level loads. In a frame a companion costs a few pose blends, in a rewind snapshot a few numbers.
- `gfx::crew` draws them: the same rider models, an outfit is a table of dyes, and beyond fifteen metres a simplified model is used. `fx` draws the flame with the same tongues as the fire, at size 0.3.
- Light: this level has eight moving lamps instead of three. The range limit is set by the ninth nearest torch: the others fade out smoothly towards it, so the patches on the snow do not flash when you overtake.
- A time record is written as everywhere, but the finish does not argue about it: there is no hurry.

### Rewind
Holding `Tab` or B takes the ride back, up to nine and a half seconds, at any moment and as many times as you like. It lives in `app/src/rewind.rs`.

- Twenty times a second an exact snapshot goes into a ring of 190 slots: physics with cloth and tumbling (`sim::Moment`), level events (`quest::Moment`), the autopilot, tricks, the camera. The ring is allocated on loading, 8 MB.
- The screen shows a blend of two neighbouring snapshots. Let go, and the tape runs on to the nearest earlier snapshot, and everything after that is computed from it bit for bit. The same key presses give the same ride.
- A new field in `Sim`, `Quest` or `Autopilot` has to be added to the `moment!` list: whether it is saved or not. Otherwise the code does not build.
- Ride time is not rewound, or a record could be put together from lucky pieces. Falls, lights, goals and returns are: the ride is clean again.
- Snowfall, smoke and rockets go backwards with the world. Spray never does: it settles quickly. The trail ahead is covered with snow, and the trail behind is drawn again from the snapshots.
- "Start over" goes dark and light again in a quarter of a second and loads nothing. Hints that have already been given stay silent.

### Goals, combos and the journal

- `Quest::aims` gives the progress of each goal: `have` out of `of`. Halfway, the last step and completion arrive as `Order` requests; halfway and the last step come once per run each, even if they were rewound.
- A combo lives in `app/src/moves.rs`: a trick or a rail right after the previous ones, with a pause on the snow of up to 1.8 s. A plain jump keeps it going but does not count as a link, and a fall ends it silently. It is mentioned from the third link on. There are no points.
- The journal: `quest::journal::ENTRIES`, places, tricks and encounters with permanent names. The words about places are in `core/src/places.rs`, and the world takes them from there too. A new entry is a row in the table and a condition in `Watch::look` or `moves::kinds`. Finds are written to disk when no ride is in progress.
- Everything a ride can mention is listed in `app/src/notice.rs`. Only `notice::show` turns news into captions.
- "Continue" after the whole story leads to the level closest to having all its goals done, then to where the journal is incomplete, then to the open mountain (`Progress::current`).

### Run of the day

The "Today" item in the main menu: a level, a sky and a small goal made from the date alone, with no network and no randomness (`core::daily`). The arithmetic is integer, so one date gives the same thing on every system. Left and right leaf through past days; the future is closed. There are no streaks and no rewards: a finished day glows quietly, a missed one costs nothing.

- The level and the sky each draw a number for the day, and the largest wins. A new level takes only its own days. Levels with a finish are picked from those already open; night, if the village has opened it.
- The sky comes from the `SKIES` table, and each has been looked at on every level. `Sky::suits`: clouds only where there is a sea of clouds below, an evening level only with its lights on.
- The goal is half of a level goal or a single trick. Only this one is mentioned; the level's own goals are counted silently. "How we ride" applies here too: in zen there is no goal.
- A finished day is stored in the progress (`day 2026-12-24 village evening-snow`) and never changes after that. The date is taken at the start, so midnight in the middle of a run shifts nothing.

### The ghost

The "Ghost" row in "How do we ride?", "Off" by default. The best run of this level by this rider goes alongside. It lives in `app/src/ghost.rs`, and the `ghost_*` shaders in `mesh.metal` draw it.

- The ghost and the run share one clock, `Quest::time()`. Rewinding does not give time back, so the ghost stands still and fades during it, then continues from the same place. At the finish it is ahead by exactly the difference in times: a rewind costs the rider seconds and is not a gift to the ghost.
- Eight times a second the board, the pelvis, the skis and the bone rotations go into the recording, with a smooth curve between them. That is about 40 KB per minute of riding. Space for the recording is taken on loading, so there are no allocations in the frame.
- The file is `cache/ghost-<level>-<rider>.bin` with its own version and checksum. A separate thread writes it at the finish if the run is faster than the recorded one, even when the display is off. A damaged, foreign or old file is silently not shown.
- The file holds the features of the mountain. If the level was rebuilt, the recording no longer fits, and there is no ghost until the level is ridden again.
- It fades as a whole near the camera, near the rider and on the line between them, so it never covers the way. At 2.4 m to the side it is fully visible.
- It is drawn after the effects: depth alone first, then colour, so only the nearest layer is seen. The light is denser towards the edge of the silhouette, and the middle is transparent. It writes its own motion vector, otherwise the upscaler smears the figure. A faint glow falls on the snow. Its brightness is divided by the exposure: it is equally quiet at night and in the sun. On sunlit snow the figure is denser and redder (`GHOST_DAY`), otherwise light on light gets lost. It has no shadow, trail or sound.
- There is no ghost in zen, and zen records nothing.
- `--ghost N` puts a ghost of the same autopilot alongside, N seconds ahead: for shots and measurements.

### Outfits

Six outfits per rider, with the table in `core::outfits`. There is one model: each vertex holds the number of its dye (`Dye`) in `wind[1]`, and the shader multiplies the colour by a row of a table of 32 multipliers. For the usual outfit these are exactly ones, so it does not change by a single bit. The board design changes by recolouring its parts, and a part can be merged with its neighbour.

What is open is not written to the file: `Progress::closet` works it out from the journal and the goals, so old finds count at once. A locked outfit can be tried on at the rider screen, where it shows as a silhouette and is not saved. The finish tells you about a new one.

### Language

Every line for the player is written in two languages at once: `t("по-русски", "in English")` is a `Text` that can be stored; `tr(..)` returns the finished string, and `both!(format!, "…{x}", "…{x}")` fills in values. There is one language per process, it changes on the fly and asks for no memory in the frame. The `ui/tests/words.rs` test finds an untranslated line and also measures the width of the text on every screen.

There are no words on the slope: signposts, the cable car and the sawmill are explained by drawings (`Drawing` in `models/src/props.rs`), and numbers are the same in both languages.

### Saves

`cache/progress.txt` and `cache/settings.txt`: plain text, with levels, modes and riders by name. Names do not change after a release. Unknown lines, keys and fields survive a write, so a file from a newer version can be opened by an older one. Besides completion, the progress holds each rider's records (`record_of`: time, lights, flight, slide, combo), the journal of finds (`find`, `found`) and outfits (`wear`, `outfit`). The time from a first-version file is shared by both: a rider is compared with it until they have ridden the level themselves (`rival`).

Ghosts lie next to them in separate `ghost-*.bin` files: they can be deleted without changing the progress.

### The frame

1. `fx.compute`: particles, trail maps.
2. Sun shadows: cascade 0 every frame, cascades 1–2 are cached. Mountains and distant forest are shaded by the baked `sun_horizon`.
3. The main pass (a single one, tile memory): rider, props, trees, terrain, sky, `fx.draw`. Colour RG11B10, motion RG16F, linear depth R32F (memoryless), reversed depth.
4. MetalFX (temporal upscaling, which is also the anti-aliasing); on other systems our own temporal upscaler in `upscale.rs`.
5. Bloom, exposure, `grade()`, vignette, grain, interface. One pass into the drawable.

### Techniques the budget rests on

- Light that does not change is baked: sun visibility, AO, the lamp map, lamp light on trees and houses.
- Material lives in vertices, not in textures. Noise in the shaders is replaced with tiling textures made in advance, with mips.
- Tree LOD: full model, simplified, impostor, forest on the terrain. The transitions do not pop (dithering).
- Frustum culling on the CPU by cells, instancing, zero allocations in a frame.
- Ice reflects the aurora and the moon without a second sky: `ice_aurora` in `terrain.metal` takes two noise samples, and by day the branch does not run.
- Ice takes no memory: in the four bytes of `Surface` it is written as a combination impossible for snow, "solid rock and loose snow" (`core/src/ice.rs`). Where ice can occur, `rock` and `powder` may only be read through `split()`. Depth and cracks are drawn by a single tile of distances to cracks, and only the sky is reflected, by formula. A shader constant switches the ice code on, so the other levels do not execute it.
- 16-bit `half` in the shaders wherever the precision is enough.

## Working rules

- Build only through `./x` (a cargo wrapper, everything stays in the project folder). Long-lived caches go in `cache/`, shots for checking in `shots/`. They are not in git; pictures for the README are in `docs/images/`.
- New dependencies only if they are small and necessary. No engines, physics libraries or audio libraries.
- Comments, documents and identifiers are in English. A comment explains the "why".
- `unsafe` only at the border with Metal and the system.
- Generation is deterministic: the same seed gives the same world.
- Beauty is checked by eye: a shot next to the reference. Speed is checked by measuring, not by reasoning.
