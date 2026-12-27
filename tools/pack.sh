#!/bin/bash
# Release archive: tools/pack.sh windows|linux|macos. Puts it in dist/.
set -euo pipefail
cd "$(dirname "$0")/.."
name="posledniy-luch-$1"
rm -rf "dist/$name"
mkdir -p "dist/$name"
python=$(command -v python3 || command -v python)
CARGO=$([ "$1" = macos ] && echo ./x || echo cargo) "$python" tools/licenses.py "$1" "dist/$name/LICENSES.txt"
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
