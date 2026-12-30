#!/bin/sh
set -eu
base=$(CDPATH='' cd -- "$(dirname -- "$0")" && pwd)
root="$HOME/.local/share/infinite"
link="$HOME/.local/bin/inf"
marker="$root/.infinite-managed"
[ -f "$base/payload/inf" ] || { echo "Missing installer payload" >&2; exit 1; }
if [ -e "$root" ] || [ -L "$root" ]; then
    [ ! -L "$root" ] && [ -f "$marker" ] && [ ! -L "$marker" ] &&
        [ "$(cat "$marker")" = "INFINITE user installation v1" ] ||
        { echo "Refusing unmanaged installation directory: $root" >&2; exit 1; }
fi
if [ -e "$link" ] || [ -L "$link" ]; then
    [ -L "$link" ] && [ "$(readlink "$link")" = "$root/inf" ] ||
        { echo "Refusing to overwrite $link" >&2; exit 1; }
fi
mkdir -p "$root" "$HOME/.local/bin"
for file in inf uninstall.sh; do
    [ ! -L "$root/$file" ] || { echo "Refusing symlink: $root/$file" >&2; exit 1; }
done
printf '%s\n' 'INFINITE user installation v1' > "$marker"
install -m 755 "$base/payload/inf" "$root/inf"
install -m 755 "$base/uninstall.sh" "$root/uninstall.sh"
[ -L "$link" ] || ln -s "$root/inf" "$link"
"$root/inf" doctor
echo "Installed: $link"
echo "If needed, add $HOME/.local/bin to PATH. Uninstall: $root/uninstall.sh"
if ! command -v rustc >/dev/null 2>&1 || ! rustc --version >/dev/null 2>&1; then
    echo "Optional native build requires Rust: https://rustup.rs/"
fi
