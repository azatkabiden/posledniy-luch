#!/bin/sh
# Обёртка над cargo: все зависимости и сборка остаются в папке проекта.
cd "$(dirname "$0")" || exit 1
export CARGO_HOME="$PWD/.cargo-home"
exec cargo "$@"
