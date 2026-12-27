<p align="center">
  <img src="docs/images/menu.jpg" alt="The Last Light menu: a snowboarder stands on a sunset slope, the main menu is on the left" width="100%">
</p>

<h1 align="center">Last Light</h1>

<p align="center">
  Ride from a sunset summit down to a village with its lamps lit, on a snowboard or on skis.<br>
  You can't lose: fall, get up, ride on.
</p>

<p align="center">
  The game speaks English and Russian. In Russian it is called «Последний луч».
</p>

<p align="center">
  <a href="https://github.com/azatkabiden/posledniy-luch/releases/latest"><b>Download for Windows, macOS and Linux</b></a>
  &nbsp;·&nbsp; <a href="#controls">Controls</a>
  &nbsp;·&nbsp; <a href="#build-it-yourself">Build it yourself</a>
</p>

## About the game

The sun sets while you ride. At the top there is still light and the clouds are below you. In the forest the rays come in between the firs, and by the time you reach the valley the windows and fairy lights are on.

It is a quiet game. There are no points, no lives and very few words on the screen. Snow sprays from under the edge, the track stays behind you on the slope, and the lo-fi music only gets nervous when there is a bear at your back.

The game is written in Rust without an engine. The mountain, the trees, the riders, the bear and all the music are made by code: there are no ready-made models, textures or sound recordings in the repository.

| | |
| :---: | :---: |
| ![A snowboarder in the air above the sunset slope](docs/images/summit.jpg)<br>The Summit | ![A skier rides out of a blue ice grotto](docs/images/glacier.jpg)<br>The Glacier |
| ![A bear runs after the snowboarder between the pines](docs/images/bear.jpg)<br>Bear Woods | ![A lantern and a fire show the way through a snowstorm](docs/images/pass.jpg)<br>The Pass |
| ![A snowboarder rides between strings of lamps in the park](docs/images/park.jpg)<br>The Evening Park | ![A skier jumps between cabins with lit windows](docs/images/village.jpg)<br>Village Lights |
| ![Riders with torches go down through a night forest](docs/images/torchlight.jpg)<br>Torchlight | ![Northern lights over a night slope](docs/images/aurora.jpg)<br>Night with the northern lights |

## Eleven levels

The story is one long way down, split into eight levels.

| | Level | What to expect |
| :---: | --- | --- |
| 1 | **The Summit** | clouds below, first jumps |
| 2 | **The Glacier** | crevasses, an ice grotto and a great frozen lake |
| 3 | **Bear Woods** | narrow trails, falling pines, and someone is awake |
| 4 | **Avalanche** | a couloir, drops and a rumble behind you |
| 5 | **The Pass** | a snowstorm, a chain of lanterns and a clear sky at the end |
| 6 | **The Old Sawmill** | dusk, rails, logs and rooftops |
| 7 | **Village Lights** | groomed snow, fairy lights and fireworks at the finish |
| 8 | **Torchlight** | a night ride with ten others, each with a torch, down to a fire |

Three more are outside the story:

- **The Evening Park**: jumps, rails and an easy line side by side. Open from the start.
- **Free Ride**: the whole mountain in one run, with no hurry. Open from the start.
- **The Long Way Down**: from the summit to the village in about ten minutes without a stop. No chase, no goals. It opens after Village Lights.

![The mountain map with all levels](docs/images/map.jpg)

Story levels 1 to 7 and the park have lights to gather and three or four optional goals. If the bear or the avalanche catches you, the screen goes dark for a moment and you are riding again from the last checkpoint.

## What you can do

- **Two riders.** The snowboarder and the skier each have their own stance, turns and grabs.
- **Tricks.** Front and back flips, spins, barrel rolls and grabs can be combined in one jump. Rails and logs can be ridden straight or sideways.
- **Rewind.** Hold a button to take back up to nine and a half seconds, as often as you like. The clock keeps the time you spent.
- **How we ride.** Play as usual, or in zen, with no chase, goals or words. Choose clear sky, snow, clouds, fog or a storm. Night opens once you reach the village, and some nights have northern lights.
- **Today.** Every date has its own level, sky and small goal, the same on every computer. It works offline, you can go back to past days, and missing one costs nothing.
- **Ghost.** Your best run of a level rides beside you. It is off until you turn it on in "How we ride".
- **Journal.** 43 places, 15 tricks and 8 encounters to find.
- **Outfits.** Six for each rider. Goals, journal finds and an evening by the village fire open them.
- **Photo mode.** The world stops and the camera flies freely.

## Download and play

Open the [latest release](https://github.com/azatkabiden/posledniy-luch/releases/latest) and take the archive for your system. There is nothing to install.

The game is not signed with a paid developer certificate, so Windows and macOS will ask you to confirm the first launch.

### Windows 10 and 11

1. Download `posledniy-luch-windows.zip` and unpack all of it.
2. Open `Posledniy Luch.exe`.
3. If you see "Windows protected your PC", click **More info**, then **Run anyway**.

### macOS 14 and later

One archive works on both Apple Silicon and Intel.

1. Download `posledniy-luch-macos.zip`, unpack it and drag «Последний луч» to Applications.
2. Open the game. macOS will say it cannot check it: close that window.
3. Go to **System Settings** → **Privacy & Security**, scroll down and click **Open Anyway**. After that the game starts as usual.

### Linux

```sh
tar -xzf posledniy-luch-linux.tar.gz
cd posledniy-luch-linux
./posledniy-luch
```

You need a 64-bit x86 system with glibc 2.35 or later (Ubuntu 22.04, Debian 12, Fedora 36 and newer) and a Vulkan driver. If the game does not find your graphics card:

```sh
sudo apt install mesa-vulkan-drivers libasound2 libudev1   # Ubuntu, Debian
sudo dnf install mesa-vulkan-drivers alsa-lib systemd-libs # Fedora
sudo pacman -S vulkan-icd-loader vulkan-radeon alsa-lib    # Arch
```

On Arch, `vulkan-radeon` is for AMD. Take `vulkan-intel` for Intel or `nvidia-utils` for NVIDIA.

### What your computer needs

A graphics card with Vulkan or DirectX 12 (Metal on a Mac) and about 1 GB of free memory. On integrated graphics the game starts at "Quiet" quality, and you can change that in the settings. The first launch takes longer than the rest, from a few seconds to a minute, because the game is building the mountain.

## Controls

| | Keyboard and mouse | Gamepad |
| --- | --- | --- |
| Turn | <kbd>A</kbd> <kbd>D</kbd> or <kbd>←</kbd> <kbd>→</kbd> | left stick |
| Faster, slower | <kbd>W</kbd> <kbd>S</kbd> or <kbd>↑</kbd> <kbd>↓</kbd> | triggers |
| Jump, hop off a rail | <kbd>Space</kbd>: hold and release | A |
| Flip in the air | <kbd>W</kbd> <kbd>S</kbd> or <kbd>↑</kbd> <kbd>↓</kbd> | left stick |
| Spin in the air, balance on a rail | <kbd>A</kbd> <kbd>D</kbd> or <kbd>←</kbd> <kbd>→</kbd> | left stick |
| Barrel roll in the air | <kbd>Q</kbd> <kbd>E</kbd> | LB RB |
| Grab in the air | <kbd>Shift</kbd> | X |
| Look around | mouse or two fingers on a trackpad | right stick |
| Rewind | <kbd>Tab</kbd>: hold | B: hold |
| Back to the trail | <kbd>R</kbd> | Y |
| Photo mode | <kbd>F</kbd> | D-pad up |
| Pause | <kbd>Esc</kbd> | Menu |
| Full screen | <kbd>F11</kbd>, on a Mac <kbd>⌃</kbd><kbd>⌘</kbd><kbd>F</kbd> | |

In photo mode, fly with <kbd>W</kbd> <kbd>A</kbd> <kbd>S</kbd> <kbd>D</kbd> (<kbd>Q</kbd> down, <kbd>E</kbd> up) and take the picture with <kbd>Space</kbd>, or with A on a gamepad. It goes to the "Last Light" folder in your Pictures.

If you get motion sick, turn on "Reduce motion" in the settings. Camera distance, field of view and shake are there too, under "Camera".

## Build it yourself

You need [Git](https://git-scm.com) and a recent stable [Rust](https://rustup.rs). The first build takes a few minutes. The game and all its files stay in the project folder.

```sh
git clone --depth 1 https://github.com/azatkabiden/posledniy-luch.git
cd posledniy-luch
```

| System | Install first | Run |
| --- | --- | --- |
| Windows | [Build Tools for C++](https://visualstudio.microsoft.com/visual-cpp-build-tools/), which the Rust installer offers | `play.cmd` |
| macOS | `xcode-select --install` | `./play` |
| Ubuntu, Debian | `sudo apt install build-essential pkg-config libasound2-dev libudev-dev mesa-vulkan-drivers` | `./play` |
| Fedora | `sudo dnf install gcc pkgconf alsa-lib-devel systemd-devel mesa-vulkan-drivers` | `./play` |
| Arch | `sudo pacman -S base-devel alsa-lib systemd-libs vulkan-icd-loader` | `./play` |

You can add options:

```sh
./play --windowed 1440x900    # in a window
./play --level 4 --rider ski  # straight to level four, on skis
./play --auto                 # the autopilot rides, just watch
./play --mode zen             # no chase, goals or words
./play --lang en              # English, or ru for Russian
./play --mute                 # no sound
```

A level is a number from `1` to `8` or a name such as `park`, `free` or `long-descent`. `./play --help` lists everything.

On a Mac, `./bundle` builds «Последний луч.app» in this folder.

## If something goes wrong

| What you see | What to do |
| --- | --- |
| The picture stutters | Settings → Quality → Quiet |
| "No graphics card with Vulkan or DirectX 12 was found" | Update your graphics driver; on Linux, install the Vulkan package from the list above |
| A laptop with two graphics cards, and the game took the wrong one | Start it with the `LUCH_GPU` variable, for example `LUCH_GPU=nvidia ./posledniy-luch` |
| You want a clean start | Delete the game data folder. This also deletes your progress |

Settings, progress and the built mountain are kept here:

- Windows: `%LOCALAPPDATA%\Последний луч`
- macOS: `~/Library/Application Support/Последний луч`
- Linux: `~/.local/share/Последний луч`
- built from source: `cache/` in the project folder

## How it works

On a Mac with Apple Silicon the game draws directly through Metal, on other systems through [wgpu](https://wgpu.rs) on top of Vulkan and DirectX 12. The shaders are shared.

| Crate | What it does |
| --- | --- |
| `core` | shared types, the level table, languages |
| `world` | terrain, forests, the village and the levels |
| `sim` | edge physics, jumps, rails, body animation |
| `quest` | the bear, the avalanche, falling pines, goals, checkpoints and the journal |
| `models` | every model, built by code |
| `gfx`, `fx`, `gpu` | light, snow, fog, particles and the graphics card |
| `audio` | music and sound |
| `ui` | menus and captions |
| `app` | window, input, gamepad and saves |

The design is described in [docs/DESIGN.md](docs/DESIGN.md), the interface in [docs/UI.md](docs/UI.md), and frames, measurements and checks without a window in [docs/TOOLS.md](docs/TOOLS.md).

## Third-party work

- The fonts [Inter](https://github.com/rsms/inter) and [Source Serif 4](https://github.com/adobe-fonts/source-serif) are under the SIL Open Font License 1.1. The licence texts are next to the fonts in [crates/ui/fonts](crates/ui/fonts).
- Rust libraries are listed in [Cargo.lock](Cargo.lock). They come under their own open licences, mostly MIT and Apache 2.0. Every release archive has all the texts in `LICENSES.txt`.
