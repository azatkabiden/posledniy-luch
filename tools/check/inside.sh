#!/bin/bash
# Runs inside the container, started by tools/check.sh. The sources in /src are read-only, the build is in the /work volume.
set -euo pipefail
mkdir -p /frames
rsync -a --delete --exclude={/.git,/.cargo-home,/.xwin,/.wine,/.fxc,/target,'/target-*',/cache,/shots,/dist} /src/ /work/
cd /work
rm -rf shots/ci
export CARGO_HOME=/work/.cargo-home CARGO_TERM_COLOR=never CI=1
bad=0
step() {
	echo "== $1"
	shift
	local t=$SECONDS
	"$@" || { echo "failed: $*"; bad=1; }
	echo "== $((SECONDS - t)) s"
}
# Physics tests take longer than everything else, so they run alongside. The machine has four cores anyway.
tests() {
	local t="cargo test --locked --no-fail-fast --target $target" ok=0
	$t --workspace --exclude sim >/tmp/rest 2>&1 &
	$t -p sim || ok=1
	wait $! || ok=1
	cat /tmp/rest
	return $ok
}
# Wine does not see a graphics card without a display.
screen() { xvfb-run -a -s "-screen 0 1280x720x24" "$@"; }

case $1 in
linux)
	target=x86_64-unknown-linux-gnu
	export CARGO_TARGET_X86_64_UNKNOWN_LINUX_GNU_LINKER=x86_64-linux-gnu-gcc
	export PKG_CONFIG_ALLOW_CROSS=1 PKG_CONFIG_LIBDIR=/usr/lib/x86_64-linux-gnu/pkgconfig
	step "Build" cargo build --locked --profile "$PROFILE" -p app --target $target
	export LUCH_BIN=target/$target/$PROFILE/luch
	step "Frames" tools/smoke.sh linux
	if [ "${2:-}" = all ]; then
		step "All tests" tests
	else
		step "Short tests" cargo test --locked --workspace --lib --bins --no-fail-fast --target $target
	fi
	;;
windows)
	target=x86_64-pc-windows-msvc
	export RUSTFLAGS="-C target-feature=+crt-static" XWIN_ARCH=x86_64 XWIN_CACHE_DIR=/work/.xwin
	export WINEPREFIX=/work/.wine WINEDEBUG=-all XDG_RUNTIME_DIR=/tmp
	step "Build" cargo xwin build --locked --profile "$PROFILE" -p app --target $target
	step "Build the tests" cargo xwin test --locked --workspace --no-run --target $target
	# Shaders need the real compiler and have a check of their own (shaders).
	# The other skipped test replaces one file from several threads at once: Wine cannot do that, on Windows it passes.
	step "Short tests in Wine" screen cargo xwin test --locked --workspace --lib --bins --no-fail-fast --target $target -- --skip parallel_writers --skip every_shader_compiles
	# Wine turns DirectX 12 into Vulkan, so this checks the program, not the Windows graphics driver.
	printf '#!/bin/sh\nexec wine /work/target/%s/%s/luch.exe "$@"\n' "$target" "$PROFILE" >/tmp/luch
	chmod +x /tmp/luch
	export LUCH_BIN=/tmp/luch
	step "Frames in Wine" screen tools/smoke.sh windows
	;;
shaders)
	# Wine's own shader compiler forgives things the real one fails on, so Microsoft's DLL is put next to the test.
	target=x86_64-pc-windows-msvc
	export RUSTFLAGS="-C target-feature=+crt-static" XWIN_ARCH=x86_64 XWIN_CACHE_DIR=/work/.xwin
	export WINEPREFIX=/work/.wine WINEDEBUG=-all XDG_RUNTIME_DIR=/tmp WINEDLLOVERRIDES=d3dcompiler_47=n LUCH_SHADER=${2:-}
	dll=/work/.fxc/d3dcompiler_47.dll
	mkdir -p "${dll%/*}"
	[ -s "$dll" ] || curl -fsSL -o "$dll" https://raw.githubusercontent.com/mozilla/fxc2/master/dll/d3dcompiler_47.dll
	step "Build" cargo xwin test --locked -p gpu --features portable --lib --no-run --target $target
	# Windows looks for a library next to the program first.
	for exe in $(find target/$target/debug -name 'gpu-*.exe'); do cp "$dll" "${exe%/*}"; done
	step "Shaders in the DirectX compiler" screen cargo xwin test --locked -p gpu --features portable --lib --target $target -- --nocapture every_shader_compiles
	exit $bad
	;;
esac
cp shots/ci/*.png /frames/ || bad=1
exit $bad
