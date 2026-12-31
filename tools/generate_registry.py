#!/usr/bin/env python3
"""Generate a hash-pinned, exact-version index for a static HTTPS package host."""
import argparse
import hashlib
from pathlib import Path
import re
import tomllib
from urllib.parse import urlsplit

ROOT = Path(__file__).resolve().parents[1]


def generate(directory, base_url):
    parsed = urlsplit(base_url)
    if (parsed.scheme != "https" or not parsed.hostname or parsed.username
            or parsed.password or parsed.query or parsed.fragment
            or any(c.isspace() or c == "\\" for c in base_url)):
        raise ValueError("base URL must be a clean HTTPS directory URL")
    rows = []
    for folder in sorted(directory.iterdir()):
        if not folder.is_dir():
            continue
        manifest = folder / "inf.toml"
        raw = manifest.read_bytes()
        data = tomllib.loads(raw.decode("utf-8"))
        package = data["package"]
        name, version = package["name"], package["version"]
        entry = package.get("entry", "src/lib.infy")
        if (package.get("kind") != "lib" or data.get("dependencies")
                or name != folder.name or not re.fullmatch(r"[A-Za-z_][A-Za-z_0-9]{0,63}", name)
                or not re.fullmatch(r"(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)", version)
                or not re.fullmatch(r"[A-Za-z0-9_.-]+(?:/[A-Za-z0-9_.-]+)*\.(?:infy|infinite)", entry)
                or any(part in (".", "..") for part in entry.split("/"))):
            raise ValueError(f"not a portable leaf package: {folder}")
        source = (folder / entry).read_bytes()
        if len(raw) > 64 * 1024 or len(source) > 1_048_576:
            raise ValueError(f"package exceeds size limits: {folder}")
        rows.append("\t".join((name, version, f"{base_url.rstrip('/')}/{folder.name}",
                              hashlib.sha256(raw).hexdigest(), hashlib.sha256(source).hexdigest())))
    if len(rows) > 512:
        raise ValueError("registry entry limit exceeded")
    index = ("INFINITE-REGISTRY 1\n" + "".join(row + "\n" for row in rows)).encode("utf-8")
    if len(index) > 256 * 1024:
        raise ValueError("registry size limit exceeded")
    return index


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("base_url")
    parser.add_argument("output", type=Path)
    parser.add_argument("--packages", type=Path, default=ROOT / "packages")
    args = parser.parse_args()
    data = generate(args.packages, args.base_url)
    with args.output.open("xb") as stream:
        stream.write(data)
    print(hashlib.sha256(data).hexdigest())


if __name__ == "__main__":
    main()
