#!/bin/sh
set -eu
[ "$#" = 1 ] || { echo "Usage: offline-project.sh project" >&2; exit 2; }
base=$(CDPATH='' cd -- "$(dirname -- "$0")/.." && pwd)
INFINITE_CACHE_MODE=offline "$base/inf" check "$1"
INFINITE_CACHE_MODE=offline "$base/inf" run-opt "$1"
