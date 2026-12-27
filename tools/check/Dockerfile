# One image for both checks. The compiler is native to the Mac (arm64); the build output and Wine are x86_64 and run through Rosetta.
FROM debian:trixie-slim
RUN dpkg --add-architecture amd64 && apt-get update -q && apt-get install -qy --no-install-recommends \
	ca-certificates curl rsync pkg-config gcc libc6-dev gcc-x86-64-linux-gnu libc6-dev-amd64-cross clang lld llvm \
	libasound2-dev:amd64 libudev-dev:amd64 mesa-vulkan-drivers:amd64 wine64:amd64 wine:amd64 xvfb xauth \
	&& rm -rf /var/lib/apt/lists/*
ENV PATH=/root/.cargo/bin:$PATH
RUN curl -fsSL https://sh.rustup.rs | sh -s -- -qy --profile minimal -t x86_64-unknown-linux-gnu -t x86_64-pc-windows-msvc
RUN curl -fsSL https://github.com/rust-cross/cargo-xwin/releases/download/v0.25.0/cargo-xwin-v0.25.0.aarch64-unknown-linux-musl.tar.gz | tar -xzC /usr/local/bin
