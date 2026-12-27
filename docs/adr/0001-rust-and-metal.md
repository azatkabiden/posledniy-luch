# 0001. Rust and Metal directly

The game ships only on the Mac, and the main requirements are beauty and a minimal load. So the renderer is written on Metal through `objc2-metal`, without wgpu or an engine.

- Memoryless attachments, reading the tile in the fragment shader and MetalFX are available. Through a portable layer they are missing or limited.
- The price: a port to Windows will need a second renderer. The world, physics, animation, models and sound do not depend on Metal.
