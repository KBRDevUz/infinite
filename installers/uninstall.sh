#!/bin/sh
set -eu
root="$HOME/.local/share/infinite"
link="$HOME/.local/bin/inf"
marker="$root/.infinite-managed"
[ ! -L "$root" ] && [ -f "$marker" ] && [ ! -L "$marker" ] &&
    [ "$(cat "$marker")" = "INFINITE user installation v1" ] ||
    { echo "No managed INFINITE installation found" >&2; exit 1; }
if [ -L "$link" ] && [ "$(readlink "$link")" = "$root/inf" ]; then
    rm -- "$link"
fi
rm -f -- "$root/inf" "$root/uninstall.sh" "$marker"
rmdir "$root" 2>/dev/null || true
echo "INFINITE removed. Projects and Rust remain untouched."
