#!/bin/bash
# Настоящие кадры без окна: игра запускается, уровни строятся, картинка не пустая.
set -euo pipefail
cd "$(dirname "$0")/.."
bin=target/release/luch
[ "$1" = macos ] && bin=target/release/luch-universal
mkdir -p shots/ci
export RUST_BACKTRACE=1
# Процессор вместо видеокарты рисует кадр секундами: разогрев короче обычного.
export LUCH_WARM=0.5
bad=0
run() {
	local name=$1
	shift
	echo "== $name"
	if ! "$bin" --shot "shots/ci/$name.png" --size 960x540 "$@" 2>&1; then
		echo "$name: игра упала"
		bad=1
		return
	fi
	# Однотонный кадр сжимается почти в ноль.
	local size
	size=$(wc -c <"shots/ci/$name.png")
	echo "$name: $size байт"
	[ "$size" -gt 150000 ] || bad=1
}
run title --ui title
run bear --level 2 --at 34s --ui ride
run village --level 5 --at 0.9 --rider ski
exit $bad
