#!/bin/bash
# Архив для раздачи: tools/pack.sh windows|linux|macos. Кладёт его в dist/.
set -euo pipefail
cd "$(dirname "$0")/.."
name="posledniy-luch-$1"
rm -rf "dist/$name"
mkdir -p "dist/$name"
case $1 in
windows)
	cargo build --release -p app
	cp target/release/luch.exe "dist/$name/Posledniy Luch.exe"
	cp docs/release/README.txt "dist/$name/README.txt"
	(cd dist && 7z a -bso0 "$name.zip" "$name")
	;;
linux)
	cargo build --release -p app
	cp target/release/luch "dist/$name/posledniy-luch"
	cp docs/release/README.txt "dist/$name/README.txt"
	target/release/luch --icon "dist/$name/posledniy-luch.png"
	tar -C dist -czf "dist/$name.tar.gz" "$name"
	;;
macos)
	./bundle --universal
	mv "Последний луч.app" "dist/$name/"
	cp docs/release/README.txt "dist/$name/README.txt"
	ditto -c -k --keepParent "dist/$name" "dist/$name.zip"
	;;
esac
rm -rf "dist/$name"
ls -la dist
