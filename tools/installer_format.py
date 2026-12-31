"""Portable, bounded installer payload; no archives exposed to end users."""
import base64
from pathlib import Path
import re
import struct
import zipfile

MAGIC = b"INFINITE-SETUP-1"
MAX_BYTES = 512 * 1024 * 1024
LANGS = ("en", "uz", "ru", "zh", "es", "hi", "ar", "fr", "pt", "de", "ja")


def safe_path(name):
    parts = name.split("/")
    return (0 < len(name) <= 240 and all(
        re.fullmatch(r"[A-Za-z0-9._-]+", part)
        and part not in (".", "..") and not part.endswith(".")
        and not re.fullmatch(r"CON|PRN|AUX|NUL|COM[1-9]|LPT[1-9]", part.split(".")[0], re.I)
        for part in parts) and name.lower() not in (".infinite-install", ".infinite-transaction", ".infinite-path-added"))


def encode(root):
    files = sorted(p for p in root.rglob("*") if p.is_file())
    records = [MAGIC, struct.pack("<I", len(files))]
    seen = set()
    if not 0 < len(files) <= 10000:
        raise ValueError("Invalid payload file count")
    for path in files:
        name = path.relative_to(root).as_posix()
        if not safe_path(name) or name.lower() in seen or path.is_symlink():
            raise ValueError(f"Unsafe payload file: {name}")
        seen.add(name.lower())
        name = name.encode("ascii")
        data = path.read_bytes()
        records.extend((struct.pack("<HI", len(name), len(data)), name, data))
    result = b"".join(records)
    if len(result) > MAX_BYTES:
        raise ValueError("Installer payload exceeds limit")
    return result


def decode(payload):
    if len(payload) > MAX_BYTES or not payload.startswith(MAGIC):
        raise ValueError("Invalid payload magic/size")
    cursor = len(MAGIC)
    count, = struct.unpack_from("<I", payload, cursor)
    cursor += 4
    if not 0 < count <= 10000:
        raise ValueError("Invalid payload file count")
    files = {}
    seen = set()
    for _ in range(count):
        length, size = struct.unpack_from("<HI", payload, cursor)
        cursor += 6
        name = payload[cursor:cursor + length].decode("ascii")
        cursor += length
        if not safe_path(name) or name.lower() in seen or cursor + size > len(payload):
            raise ValueError("Unsafe, duplicate or truncated file")
        seen.add(name.lower())
        files[name] = payload[cursor:cursor + size]
        cursor += size
    if cursor != len(payload):
        raise ValueError("Trailing payload bytes")
    return files


MAC_HEADER = b"""#!/bin/sh
set -eu
umask 077
tmp=$(/usr/bin/mktemp -d)
trap 'rm -rf -- "$tmp"' EXIT HUP INT TERM
/usr/bin/base64 -D > "$tmp/inf-setup" <<'INFINITE_NATIVE_BINARY'
"""
MAC_MIDDLE = b"""INFINITE_NATIVE_BINARY
/usr/bin/base64 -D > "$tmp/payload" <<'INFINITE_PAYLOAD_BYTES'
"""
MAC_FOOTER = b"""INFINITE_PAYLOAD_BYTES
chmod 700 "$tmp/inf-setup"
"$tmp/inf-setup" --payload "$tmp/payload" "$@"
"""


def is_windows_gui(binary):
    """Check the PE32+ subsystem field without executing the image."""
    if len(binary) < 64 or binary[:2] != b"MZ":
        return False
    pe = int.from_bytes(binary[60:64], "little")
    return (64 <= pe <= len(binary) - 94 and binary[pe:pe + 4] == b"PE\0\0"
            and int.from_bytes(binary[pe + 24:pe + 26], "little") == 0x20B
            and int.from_bytes(binary[pe + 92:pe + 94], "little") == 2)


def make_installer(output, executable, payload, system):
    binary = executable.read_bytes()
    if system == "Darwin":
        # Preserve exact Mach-O signature: native installer and payload are separate.
        content = (MAC_HEADER + base64.encodebytes(binary) + MAC_MIDDLE
                   + base64.encodebytes(payload) + MAC_FOOTER)
    else:
        content = binary + payload + struct.pack("<Q", len(payload)) + MAGIC
    with output.open("xb") as stream:
        stream.write(content)
    if system != "Windows":
        output.chmod(0o755)


def read_installer(path, system):
    raw = path.read_bytes()
    if system == "Darwin":
        if not raw.startswith(MAC_HEADER) or not raw.endswith(MAC_FOOTER):
            raise ValueError("Unexpected macOS installer launcher")
        binary, encoded = raw[len(MAC_HEADER):-len(MAC_FOOTER)].split(MAC_MIDDLE)
        binary, payload = (base64.b64decode(data.replace(b"\n", b""), validate=True)
                           for data in (binary, encoded))
        if binary[:4] not in (b"\xcf\xfa\xed\xfe", b"\xfe\xed\xfa\xcf"):
            raise ValueError("Missing Mach-O installer")
    else:
        if not raw.endswith(MAGIC):
            raise ValueError("Missing installer footer")
        end = len(raw) - len(MAGIC) - 8
        size, = struct.unpack_from("<Q", raw, end)
        if not 0 < size <= min(MAX_BYTES, end):
            raise ValueError("Invalid payload bounds")
        binary, payload = raw[:end-size], raw[end-size:end]
        if not binary.startswith(b"MZ" if system == "Windows" else b"\x7fELF"):
            raise ValueError("Missing native installer")
    files = decode(payload)
    expected = "uninstall.exe" if system == "Windows" else "uninstall"
    if files.get(expected) != binary:
        raise ValueError("Installed native uninstaller does not match installer runtime")
    return files


def deterministic_entry(archive, name, data):
    info = zipfile.ZipInfo(name, (1980, 1, 1, 0, 0, 0))
    info.create_system = 3
    info.external_attr = 0o100644 << 16
    info.compress_type = zipfile.ZIP_STORED
    archive.writestr(info, data)


def normalized_asset(path):
    data = path.read_bytes()
    return data if path.suffix == ".png" else data.decode("utf-8").replace("\r\n", "\n").encode("utf-8")


def make_vsix(source, output):
    """Package a local extension as an offline VSIX (no npm/network at install)."""
    import json
    from xml.sax.saxutils import escape
    manifest = json.loads((source / "package.json").read_text(encoding="utf-8"))
    identity = escape(manifest["name"])
    publisher = escape(manifest["publisher"])
    version = escape(manifest["version"])
    messages = json.loads((source / "package.nls.json").read_text(encoding="utf-8"))
    def resolve(value):
        return messages[value[1:-1]] if value.startswith("%") and value.endswith("%") else value
    display = escape(resolve(manifest["displayName"]))
    description = escape(resolve(manifest["description"]))
    text = f"""<?xml version="1.0" encoding="utf-8"?>
<PackageManifest Version="2.0.0" xmlns="http://schemas.microsoft.com/developer/vsx-schema/2011">
<Metadata><Identity Language="en-US" Id="{identity}" Version="{version}" Publisher="{publisher}"/>
<DisplayName>{display}</DisplayName><Description xml:space="preserve">{description}</Description>
<Properties><Property Id="Microsoft.VisualStudio.Code.Engine" Value="{escape(manifest['engines']['vscode'])}"/></Properties></Metadata>
<Installation><InstallationTarget Id="Microsoft.VisualStudio.Code"/></Installation>
<Dependencies/><Assets><Asset Type="Microsoft.VisualStudio.Code.Manifest" Path="extension/package.json" Addressable="true"/><Asset Type="Microsoft.VisualStudio.Services.Icons.Default" Path="extension/icons/infinite-128.png" Addressable="true"/></Assets>
</PackageManifest>"""
    types = """<?xml version="1.0" encoding="utf-8"?>
<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types">
<Default Extension="json" ContentType="application/json"/><Default Extension="js" ContentType="application/javascript"/>
<Default Extension="png" ContentType="image/png"/><Default Extension="txt" ContentType="text/plain"/><Default Extension="vsixmanifest" ContentType="text/xml"/></Types>"""
    with zipfile.ZipFile(output, "x", zipfile.ZIP_STORED) as archive:
        deterministic_entry(archive, "extension.vsixmanifest", text.encode("utf-8"))
        deterministic_entry(archive, "[Content_Types].xml", types.encode("utf-8"))
        names = ["package.json", "extension.js", "editor-tools.js", "language-configuration.json",
                 "syntax.json", "catalog.txt", "package.nls.json",
                 "icons/infinite-128.png", "icons/infinite-32.png", "snippets/infinite.json",
                 "themes/infinite-dark.json", "themes/infinite-light.json"]
        names.extend(f"package.nls.{lang}.json" for lang in LANGS if lang != "en")
        for name in names:
            asset = source / name
            if not asset.is_file() or asset.is_symlink():
                raise ValueError(f"Missing or unsafe VSIX asset: {name}")
            deterministic_entry(archive, f"extension/{name}", normalized_asset(asset))
