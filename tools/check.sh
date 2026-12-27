#!/bin/bash
# Быстрая проверка чужих систем на Mac, до отправки на GitHub: tools/check.sh linux|windows|shaders|clean.
# tools/check.sh linux all гоняет ещё и долгие тесты.
# tools/check.sh shaders прогоняет все шейдеры через настоящий компилятор DirectX, это быстро.
# Всё живёт в своей виртуальной машине внутри cache/cross и после проверки выключается. Подробности в docs/TOOLS.md.
set -euo pipefail
cd "$(dirname "$0")/.."
root=$PWD
# Отдельные рабочие копии git делят одну машину: она лежит в главной.
main=$(dirname "$(git rev-parse --path-format=absolute --git-common-dir 2>/dev/null || echo "$root/.git")")
cross="$main/cache/cross"
machine=(colima --profile luch)
export HOME="$cross/home" # здесь colima, lima и docker хранят свои файлы, а не в домашней папке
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
	echo "Удалено: $cross"
	exit
	;;
*)
	echo "tools/check.sh linux [all]|windows|shaders [имя]|clean"
	exit 2
	;;
esac

command -v colima >/dev/null && command -v docker >/dev/null || { echo "Нужны colima и docker: brew install colima docker"; exit 1; }
mkdir -p "$HOME/.colima"
if "${machine[@]}" status >/dev/null 2>&1; then
	echo "Проверка уже идёт. Если нет: HOME='$HOME' colima stop --profile luch"
	exit 1
fi
trap '"${machine[@]}" stop >/dev/null 2>&1 || true' EXIT
"${machine[@]}" start --vm-type vz --vz-rosetta --cpus 4 --memory 5 --root-disk 10 --disk 30 \
	--mount "$root" --ssh-config=false --activate=false >"$cross/machine.log" 2>&1 || { tail "$cross/machine.log"; exit 1; }

# Образ собирается заново, только если изменился Dockerfile. Старый при этом удаляется.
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
[ $code = 0 ] && echo "Готово, кадры в shots/check-$1" || echo "Проверка не прошла, код $code"
exit $code
