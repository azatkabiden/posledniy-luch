#!/bin/bash
# A quick check of the other systems on a Mac, before pushing to GitHub: tools/check.sh linux|windows|shaders|clean.
# tools/check.sh linux all runs the long tests as well.
# tools/check.sh shaders puts all shaders through the real DirectX compiler, which is quick.
# Everything lives in its own virtual machine inside cache/cross, which is shut down after the check. Details in docs/TOOLS.md.
set -euo pipefail
cd "$(dirname "$0")/.."
root=$PWD
# Separate git worktrees share one machine: it lives in the main one.
main=$(dirname "$(git rev-parse --path-format=absolute --git-common-dir 2>/dev/null || echo "$root/.git")")
cross="$main/cache/cross"
machine=(colima --profile luch)
export HOME="$cross/home" # colima, lima and docker keep their files here, not in the home folder
export DOCKER_HOST="unix://$HOME/.colima/luch/docker.sock"
export DOCKER_BUILDKIT=0

case ${1:-} in
linux | windows | shaders) ;;
clean)
	if [ -d "$cross" ]; then
		"${machine[@]}" delete --force --data || true
		rm -rf "$cross"
	fi
	rm -rf shots/check-linux shots/check-windows
	echo "Deleted: $cross"
	exit
	;;
*)
	echo "tools/check.sh linux [all]|windows|shaders [name]|clean"
	exit 2
	;;
esac

command -v colima >/dev/null && command -v docker >/dev/null || { echo "colima and docker are needed: brew install colima docker"; exit 1; }
mkdir -p "$HOME/.colima"
if "${machine[@]}" status >/dev/null 2>&1; then
	echo "A check is already running. If not: HOME='$HOME' colima stop --profile luch"
	exit 1
fi
trap '"${machine[@]}" stop >/dev/null 2>&1 || true' EXIT
"${machine[@]}" start --vm-type vz --vz-rosetta --cpus 4 --memory 5 --root-disk 10 --disk 30 \
	--mount "$root" --ssh-config=false --activate=false >"$cross/machine.log" 2>&1 || { tail "$cross/machine.log"; exit 1; }

# The image is rebuilt only when the Dockerfile changes. The old one is deleted then.
image=luch:$(shasum tools/check/Dockerfile | cut -c1-12)
docker rm -f luch >/dev/null 2>&1 || true
docker image inspect "$image" >/dev/null 2>&1 || { docker system prune -af >/dev/null; docker build -t "$image" tools/check; }
code=0
docker run --name luch -e "PROFILE=${PROFILE:-fast}" -v "$root:/src:ro" -v luch:/work "$image" bash /src/tools/check/inside.sh "$@" || code=$?
if [ "$1" = shaders ]; then
	docker rm luch >/dev/null
	exit $code
fi
rm -rf "shots/check-$1"
mkdir -p "shots/check-$1"
docker cp -q luch:/frames/. "shots/check-$1" || code=1
docker rm luch >/dev/null
[ $code = 0 ] && echo "Done, frames are in shots/check-$1" || echo "The check failed, code $code"
exit $code
