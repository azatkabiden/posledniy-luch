# 0002. A second graphics path through wgpu

The game has to run on Windows, Linux and Intel Macs, and stay just as fast on Apple Silicon. So direct Metal from [0001](0001-rust-and-metal.md) is kept, and next to it there is a layer, `crates/gpu/src/portable`, with the same type and method names on top of wgpu. The `gfx`, `fx` and `ui` crates are written once and do not know what they draw through.

- `build.rs` picks the path: the `metal` cfg is on only for macOS on aarch64. The `portable` feature turns the layer on there too, to compare the picture.
- There is one shader source, `.metal`. `tools/shaders.py` translates it to WGSL, and the result is kept in the repository, so a build needs only Rust.
- Reading the tile from a shader is replaced by copying the attachment before the call, memoryless attachments by ordinary ones, MetalFX by our own upscaler.
- The price: on an M5 a frame through wgpu takes the graphics card about 8 ms instead of 4.
