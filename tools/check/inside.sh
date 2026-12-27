#!/bin/bash
# Работает внутри контейнера, запускает его tools/check.sh. Исходники в /src только для чтения, сборка в томе /work.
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
	"$@" || { echo "не вышло: $*"; bad=1; }
	echo "== $((SECONDS - t)) с"
}
# Физика проверяется дольше всего остального, поэтому идёт рядом. Ядер у машины всё равно четыре.
tests() {
	local t="cargo test --locked --no-fail-fast --target $target" ok=0
	$t --workspace --exclude sim >/tmp/rest 2>&1 &
	$t -p sim || ok=1
	wait $! || ok=1
	cat /tmp/rest
	return $ok
}
# Wine не видит видеокарту без экрана.
screen() { xvfb-run -a -s "-screen 0 1280x720x24" "$@"; }

case $1 in
linux)
	target=x86_64-unknown-linux-gnu
	export CARGO_TARGET_X86_64_UNKNOWN_LINUX_GNU_LINKER=x86_64-linux-gnu-gcc
	export PKG_CONFIG_ALLOW_CROSS=1 PKG_CONFIG_LIBDIR=/usr/lib/x86_64-linux-gnu/pkgconfig
	step "Сборка" cargo build --locked --profile "$PROFILE" -p app --target $target
	export LUCH_BIN=target/$target/$PROFILE/luch
	step "Кадры" tools/smoke.sh linux
	if [ "${2:-}" = all ]; then
		step "Все тесты" tests
	else
		step "Короткие тесты" cargo test --locked --workspace --lib --bins --no-fail-fast --target $target
	fi
	;;
windows)
	target=x86_64-pc-windows-msvc
	export RUSTFLAGS="-C target-feature=+crt-static" XWIN_ARCH=x86_64 XWIN_CACHE_DIR=/work/.xwin
	export WINEPREFIX=/work/.wine WINEDEBUG=-all XDG_RUNTIME_DIR=/tmp
	step "Сборка" cargo xwin build --locked --profile "$PROFILE" -p app --target $target
	step "Сборка тестов" cargo xwin test --locked --workspace --no-run --target $target
	# Шейдерам нужен настоящий компилятор, у них своя проверка (shaders).
	# Пропущенный тест одновременно подменяет один файл: Wine так не умеет, на Windows он проходит.
	step "Короткие тесты в Wine" screen cargo xwin test --locked --workspace --lib --bins --no-fail-fast --target $target -- --skip parallel_writers --skip every_shader_compiles
	# Wine превращает DirectX 12 в Vulkan, поэтому здесь проверяется программа, а не видеодрайвер Windows.
	printf '#!/bin/sh\nexec wine /work/target/%s/%s/luch.exe "$@"\n' "$target" "$PROFILE" >/tmp/luch
	chmod +x /tmp/luch
	export LUCH_BIN=/tmp/luch
	step "Кадры в Wine" screen tools/smoke.sh windows
	;;
shaders)
	# Свой компилятор шейдеров у Wine прощает то, на чём падает настоящий, поэтому рядом с тестом кладётся DLL от Microsoft.
	target=x86_64-pc-windows-msvc
	export RUSTFLAGS="-C target-feature=+crt-static" XWIN_ARCH=x86_64 XWIN_CACHE_DIR=/work/.xwin
	export WINEPREFIX=/work/.wine WINEDEBUG=-all XDG_RUNTIME_DIR=/tmp WINEDLLOVERRIDES=d3dcompiler_47=n LUCH_SHADER=${2:-}
	dll=/work/.fxc/d3dcompiler_47.dll
	mkdir -p "${dll%/*}"
	[ -s "$dll" ] || curl -fsSL -o "$dll" https://raw.githubusercontent.com/mozilla/fxc2/master/dll/d3dcompiler_47.dll
	step "Сборка" cargo xwin test --locked -p gpu --features portable --lib --no-run --target $target
	# Windows ищет библиотеку сначала рядом с программой.
	for exe in $(find target/$target/debug -name 'gpu-*.exe'); do cp "$dll" "${exe%/*}"; done
	step "Шейдеры в компиляторе DirectX" screen cargo xwin test --locked -p gpu --features portable --lib --target $target -- --nocapture every_shader_compiles
	exit $bad
	;;
esac
cp shots/ci/*.png /frames/ || bad=1
exit $bad
