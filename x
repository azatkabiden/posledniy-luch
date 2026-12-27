#!/bin/sh
# A cargo wrapper: all dependencies and build output stay in the project folder.
cd "$(dirname "$0")" || exit 1
export CARGO_HOME="$PWD/.cargo-home"
exec cargo "$@"
