#!/bin/sh
set -eu
[ "$#" = 1 ] || { echo "Usage: verify-project.sh source-or-project" >&2; exit 2; }
base=$(CDPATH='' cd -- "$(dirname -- "$0")/.." && pwd)
"$base/inf" inspect "$1"
"$base/inf" verify "$1" --native
