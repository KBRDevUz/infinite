#!/bin/sh
set -eu
base=$(CDPATH='' cd -- "$(dirname -- "$0")" && pwd)
cd "$HOME"
exec "$base/inf" shell
