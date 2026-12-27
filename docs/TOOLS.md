# Checks without a window

The autopilot steers the rider, and the same run repeats frame for frame.

```sh
./play --shot shots/forest.png --at 0.5 --size 1920x1080  # a frame halfway down the route
./play --shot shots/forest.png --at 42s --tod 0.7         # second 42, another time of day
./play --shot shots/menu.png --ui pause --at 0.3 --scale 2 --size 3024x1964
./play --film shots/film --from 0.20 --to 0.24 --fps 30   # a sequence of frames
./play --film shots/film --ui ride --level bear-forest --from 20s --to 40s   # the whole game: captions, chase, camera
./play --shot shots/ghost.png --at 0.45 --ghost 0.5       # a ghost of the same run alongside, half a second ahead
./play --bench 30 --size 3024x1964                        # frame time and memory over the whole route
./play --bench all --size 3024x1964                       # a table of all levels
./play --bench check --size 3024x1964                     # a one-minute check for regressions
```

`--at` takes a share of the route (0..1) or a second of the run (`42s`). Without `--level` it checks Free Ride. `--ui` draws a screen over the frame: `title`, `hero`, `levels`, `modes`, `ride`, `pause`, `settings`, `controls`, `photo` or `finish`. Quality is set by `--quality quiet|balanced|beautiful`.

Shots and measurements are in Russian unless you add `--lang en`.

Ride conditions: `--weather clear|snow|clouds|fog|storm` (strength after a colon, `snow:0.5`), `--aurora 0..1`, `--tod 0..1.5` (1.5 is night), `--mode usual|zen`. They work in the ordinary game too. A level can be given by number or by name: `--level sawmill`.

`--exit-after 20` closes the ordinary game after 20 seconds and prints frame times, and `--script "1:enter 4:+right 5:-right 8:esc"` presses keys on a schedule. The same report shows where the main thread's time goes, how evenly the frames reached the screen, and how much CPU and GPU the pause and the menu take. `LUCH_ROOT=/another/folder` keeps the cache, settings and photos apart: this is how to check the very first launch.

`--bench check` goes through all levels in one process and ends with an error if a frame allocated memory, a pipeline was built in the middle of a run, or peak memory went over the limit. The limits are in `headless.rs`: 0 allocations and 700 MB on Metal, 1500 allocations and 1050 MB on portable graphics (part of the memory and allocations there belongs to wgpu and the driver). It is meant for `balanced` quality: `beautiful` does not fit into 700 MB yet. Run it after any change to rendering, effects or loading.

The benchmark submits frames at 120 Hz and keeps three images, like the window's layer. It prints the intervals between finished frames, the five longest frames with their culprit, the number of allocations and pipeline builds, and the memory of the process. "Video" is the graphics resources within that memory; on portable graphics it is zero because wgpu does not report it. On a busy machine the medians are reliable, while the 99th percentile and the maximum are worth repeating. Late frames come with their reason: the benchmark itself was woken late, the main thread, the GPU, or the system queue; the first and the last are the machine, not the game. A long frame also shows how much of it the thread really ran, so being pushed aside by another program is not mistaken for work. The autopilot is listed separately and is not part of the frame.

Every mode is measured on its own: `--bench 12 --ghost 1`, `--bench 12 --rewind` (every third second runs backwards), `--bench 12 --aurora 1 --tod 1.5`, `--bench 12 --weather storm`, `--bench 12 --level torchlight`.

Cargo commands go through `./x`: `./x test --workspace`.

## Portable graphics on a Mac

On a Mac with Apple Silicon the game runs through Metal. To see it the way it will look on Windows and Linux:

```sh
CARGO_TARGET_DIR=target-wgpu ./x run --release -p app --features portable
```

- `LUCH_GPU=vulkan` or `LUCH_GPU=nvidia` picks a graphics card by name or by driver;
- `LUCH_DEBUG=1` turns on driver validation;
- `tools/shaders.py` translates `.metal` to WGSL for the other systems and needs the [Slang](https://shader-slang.org) compiler. The result is in `crates/gpu/wgsl`, so an ordinary build does not need to run anything;
- `tools/variants.py` updates the list of pipelines that are built on loading.

## Release archives

`tools/pack.sh windows|macos|linux` puts an archive in `dist/`. A `v*` tag in git starts a build for all systems and publishes a release.

## Windows and Linux on a Mac

A quick look before pushing to GitHub, which has the last word.

```sh
brew install colima docker     # once; Rosetta is needed too
tools/check.sh linux           # build, three frames, short tests
tools/check.sh linux all       # the long tests as well, about fifteen minutes
tools/check.sh windows         # build of the game and tests, short tests and three frames in Wine
tools/check.sh shaders         # all shaders through the real DirectX compiler, half a minute
tools/check.sh clean           # delete the machine and everything downloaded
```

Frames go to `shots/check-linux` and `shots/check-windows`. `PROFILE=release` builds exactly as for release, but takes longer.

A colima virtual machine named `luch` does the work: 4 cores and 5 GB of memory, and it is shut down after the check. The machine, its image and its settings are in `cache/cross` of the main working copy, and nothing ends up in the home folder. The build is x86_64, as for players, and Rosetta executes it.

`shaders` downloads Microsoft's `d3dcompiler_47.dll` and runs every shader through it: Wine's own compiler forgives things that the real one fails on. Run it after every shader change. A name as the second word keeps only the matching ones: `tools/check.sh shaders tile_ice`.

What this check does not prove:

- DirectX 12: Wine draws through Vulkan on the CPU, and there are no Windows drivers here;
- real graphics cards, speed, the window, sound and gamepad: the game runs without a window;
- running on old Linux systems: the one in the image is newer than the one on GitHub;
- the long tests are only built for Windows, the short ones run in Wine.

For Windows, Microsoft's libraries are downloaded through [cargo-xwin](https://github.com/rust-cross/cargo-xwin): by using it you accept [their licence](https://go.microsoft.com/fwlink/?LinkId=2086102).
