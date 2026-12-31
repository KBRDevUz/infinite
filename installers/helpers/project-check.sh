#!/bin/sh
set -eu
[ "$#" = 1 ] || { echo "Usage: project-check.sh project-folder" >&2; exit 2; }
base=$(CDPATH='' cd -- "$(dirname -- "$0")/.." && pwd)
"$base/inf" check "$1"
"$base/inf" lock "$1"
"$base/inf" run-opt "$1"
