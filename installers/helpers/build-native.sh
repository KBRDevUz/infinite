#!/bin/sh
set -eu
[ "$#" = 2 ] || { echo "Usage: build-native.sh input output" >&2; exit 2; }
base=$(CDPATH='' cd -- "$(dirname -- "$0")/.." && pwd)
"$base/inf" check "$1"
"$base/inf" build-native "$1" -o "$2"
