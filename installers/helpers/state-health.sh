#!/bin/sh
set -eu
base=$(CDPATH='' cd -- "$(dirname -- "$0")/.." && pwd)
"$base/inf" paths --init
"$base/inf" cache status
"$base/inf" cache verify
"$base/inf" diagnostics status
"$base/inf" diagnostics report
