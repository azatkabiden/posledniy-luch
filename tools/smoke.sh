#!/bin/bash
# Настоящие кадры без окна: игра запускается, уровни строятся, картинка не пустая.
set -euo pipefail
cd "$(dirname "$0")/.."
bin=target/release/luch
[ "$1" = macos ] && bin=target/release/luch-universal
bin=${LUCH_BIN:-$bin}
mkdir -p shots/ci
export RUST_BACKTRACE=1
# Процессор вместо видеокарты рисует кадр секундами: разогрев короче обычного.
export LUCH_WARM=0.2
bad=0
run() {
	local name=$1
	shift
	echo "== $name"
	if ! "$bin" --shot "shots/ci/$name.png" "$@" 2>&1; then
		echo "$name: игра упала"
		bad=1
		return
	fi
	# Однотонный кадр сжимается почти в ноль.
	local size
	size=$(wc -c <"shots/ci/$name.png")
	echo "$name: $size байт"
	[ "$size" -gt 60000 ] || bad=1
}
run title --size 960x540 --ui title
run bear --size 480x270 --quality quiet --level bear-forest --at 34s --ui ride
run village --size 480x270 --level village --at 0.9 --rider ski
exit $bad
