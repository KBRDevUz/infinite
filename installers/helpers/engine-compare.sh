#!/bin/sh
set -eu
[ "$#" = 1 ] || { echo "Usage: engine-compare.sh source.infy" >&2; exit 2; }
base=$(CDPATH='' cd -- "$(dirname -- "$0")/.." && pwd)
tmp=$(mktemp -d)
trap 'rm -rf -- "$tmp"' EXIT HUP INT TERM
"$base/inf" run "$1" > "$tmp/ast"
"$base/inf" run-ir "$1" > "$tmp/ir"
"$base/inf" run-opt "$1" > "$tmp/optimized"
"$base/inf" build-native "$1" -o "$tmp/native"
"$tmp/native" > "$tmp/native-output"
cmp "$tmp/ast" "$tmp/ir"
cmp "$tmp/ast" "$tmp/optimized"
cmp "$tmp/ast" "$tmp/native-output"
echo "All four outputs match."
