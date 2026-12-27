LAST LIGHT

A ride from a sunset summit down to an evening village, on a snowboard
or on skis. The game speaks English and Russian (Settings, Language).


HOW TO START

Windows 10 and 11
  Unpack the whole archive and open "Posledniy Luch.exe".
  If a blue window says "Windows protected your PC",
  click "More info", then "Run anyway":
  the game has no paid developer signature.

macOS 14 and later (Apple Silicon and Intel)
  Unpack the archive and drag "Последний луч" (Last Light)
  to Applications.
  macOS will stop an unsigned game the first time you open it.
  Open System Settings > Privacy & Security
  and click "Open Anyway".

Linux (x86_64, glibc 2.35 or later)
  tar -xzf posledniy-luch-linux.tar.gz
  cd posledniy-luch-linux
  ./posledniy-luch
  You need a Vulkan driver (mesa-vulkan-drivers or the NVIDIA driver),
  ALSA (libasound2) and libudev. Usually they are already installed.


CONTROLS

  A D or arrows       turn, spin in the air
  W S or arrows       faster and slower, flips in the air
  Space               jump: hold and release
  Q E                 barrel roll in the air
  Shift               grab in the air
  Tab                 rewind: hold
  R                   back to the trail
  F                   photo mode
  Esc                 pause
  F11 (⌃⌘F on a Mac)  full screen

A gamepad works right away, see "Controls" in the menu.


IF SOMETHING IS WRONG

  The picture stutters: "Settings", quality "Quiet".
  The game did not find a graphics card: update its driver.
  Two graphics cards: the LUCH_GPU environment variable picks one
  by name, for example LUCH_GPU=nvidia.
