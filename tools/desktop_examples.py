"""Build, exercise and package the three no-rustc native INFINITE demo apps."""
import argparse
import hashlib
import io
import json
import os
from pathlib import Path
import platform
import stat
import subprocess
import tarfile
import tempfile
import zipfile

ROOT = Path(__file__).resolve().parents[1]
NAMES = ("calculator", "block-shift", "typing-practice")
ASSETS = {
    "Windows": "infinite-desktop-examples-windows-x64.zip",
    "Linux": "infinite-desktop-examples-linux-x64.tar.gz",
    "Darwin": "infinite-desktop-examples-macos-arm64.tar.gz",
}
EVENTS = {
    "calculator": (["--events", "digit7", "true", "plus", "true", "digit5", "true", "equal", "true"], " 12\n"),
    "block-shift": (["--events", "c1", "true", "c2", "true", "c3", "true", "c1", "true", "c2", "true", "c3", "true", "c1", "true"], " 30\n"),
    "typing-practice": (["--event", "type_sentence", "00060000practice makes progress"], "4 WPM | 100% accuracy"),
}
ARCH = {"Windows": "amd64", "Linux": "x86_64", "Darwin": "arm64"}
EXTRA_EVENTS = {
    "calculator": [
        (["--events", "digit7", "true", "divide", "true", "digit0", "true", "equal", "true"], "Error"),
        (["--events", "digit7", "true", "plus", "true", "digit5", "true", "equal", "true", "digit3", "true"], " 3\n"),
    ],
    "typing-practice": [(["--event", "type_sentence", "00060000"], "No attempt yet")],
    "block-shift": [(["--event", "reset", "true"], "Open columns: 4 / 4")],
}
LIMIT = 128 * 1024 * 1024


def check(condition, message):
    if not condition:
        raise RuntimeError(message)


def digest(data):
    return hashlib.sha256(data).hexdigest()


def command(*args, env=None):
    result = subprocess.run([str(a) for a in args], check=True, capture_output=True,
                            timeout=120, env=env)
    return result.stdout.decode("utf-8")


def build(cli, dest):
    os_name = platform.system()
    check(os_name in ASSETS, "Unsupported demo archive platform")
    expected_arch = ARCH[os_name]
    check(platform.machine().lower() == expected_arch, f"Expected {expected_arch} host")
    dest.mkdir(parents=True, exist_ok=True)
    archive = dest / ASSETS[os_name]
    checksum = dest / (archive.name + ".sha256")
    check(not archive.exists() and not checksum.exists(), "Refusing to overwrite demo release artifacts")
    suffix = ".exe" if os_name == "Windows" else ""
    env = dict(os.environ, RUSTC="unavailable-rustc", CARGO="unavailable-cargo", PATH="")
    widget_prefix = ["xvfb-run", "-a"] if os_name == "Linux" else []
    with tempfile.TemporaryDirectory(prefix="inf-desktop-examples-") as tmp:
        root = Path(tmp)
        report = {"version": command(cli, "version").strip(), "commit": os.environ.get("GITHUB_SHA", "local"),
                  "platform": os_name, "architecture": expected_arch, "apps": {}, "sha256": {}}
        for name in NAMES:
            source = ROOT / "examples" / "desktop" / name / "main.infy"
            program = root / (name + suffix)
            # PATH is empty and compiler paths deliberately invalid for the
            # application build. Run the output directly, not through inf.
            result = command(cli, "build", source, "-o", program, "--engine", "infinite", "--ui", "native", env=env)
            check("no rustc" in result and program.is_file(), f"Standalone build failed: {name}")
            check("Native form" in command(program, "--describe", env=env), f"No native form: {name}")
            args, expected = EVENTS[name]
            check(expected in command(program, *args, env=env), f"Behavior test failed: {name}")
            for extra_args, extra_expected in EXTRA_EVENTS[name]:
                check(extra_expected in command(program, *extra_args, env=env), f"Regression test failed: {name}")
            check("Native widget smoke passed" in command(*widget_prefix, program, "--smoke"), f"Widget smoke failed: {name}")
            report["apps"][name] = {"headless": "passed", "behavior": "passed", "widget_creation": "passed"}
            for relative in ("main.infy", "ui/native.conf"):
                target = root / "source" / name / relative
                target.parent.mkdir(parents=True, exist_ok=True)
                target.write_bytes((source.parent / relative).read_bytes())
        (root / "README.md").write_text((ROOT / "examples/desktop/README.md").read_text(encoding="utf-8"), encoding="utf-8")
        (root / "LICENSE").write_bytes((ROOT / "LICENSE").read_bytes())
        report["sha256"] = {p.relative_to(root).as_posix(): digest(p.read_bytes())
                            for p in sorted(root.rglob("*")) if p.is_file()}
        (root / "manifest.json").write_text(json.dumps(report, indent=2) + "\n", encoding="utf-8")
        files = [p for p in sorted(root.rglob("*")) if p.is_file()]
        if suffix:
            with zipfile.ZipFile(archive, "x", compression=zipfile.ZIP_DEFLATED) as output:
                for path in files:
                    output.write(path, path.relative_to(root).as_posix())
        else:
            with tarfile.open(archive, "x:gz") as output:
                for path in files:
                    output.add(path, arcname=path.relative_to(root).as_posix(), recursive=False)
    checksum.write_text(f"{digest(archive.read_bytes())}  {archive.name}\n", encoding="ascii")
    verify(archive, report["version"].removeprefix("inf "), report["commit"], os_name)
    print(f"Verified {archive.name}: three native applications, standalone, SHA-256, real widget smoke")


def verify(archive, version, commit, os_name):
    check(archive.name == ASSETS[os_name], "Wrong demo archive name")
    check(archive.stat().st_size < LIMIT, "Demo archive exceeds limit")
    suffix = ".exe" if os_name == "Windows" else ""
    expected = {name + suffix for name in NAMES} | {
        f"source/{name}/{file}" for name in NAMES for file in ("main.infy", "ui/native.conf")
    } | {"README.md", "LICENSE", "manifest.json"}
    data = archive.read_bytes()
    check((archive.parent / (archive.name + ".sha256")).read_text(encoding="ascii").split() ==
          [digest(data), archive.name], "Demo checksum mismatch")
    if suffix:
        with zipfile.ZipFile(io.BytesIO(data)) as z:
            records = z.infolist()
            check({r.filename for r in records} == expected and len(records) == len(expected), "Unexpected ZIP entries")
            check(sum(r.file_size for r in records) < LIMIT and all(not r.is_dir() and not stat.S_ISLNK(r.external_attr >> 16) for r in records), "Invalid ZIP file records")
            contents = {r.filename: z.read(r) for r in records}
    else:
        with tarfile.open(fileobj=io.BytesIO(data), mode="r:gz") as t:
            records = t.getmembers()
            check({r.name for r in records} == expected and len(records) == len(expected), "Unexpected TAR entries")
            check(sum(r.size for r in records) < LIMIT and all(r.isfile() for r in records), "Invalid TAR file records")
            check(all(t.getmember(n).mode & 0o111 for n in NAMES), "Unix executable bit missing")
            contents = {r.name: t.extractfile(r).read() for r in records}
    manifest = json.loads(contents.pop("manifest.json"))
    check(manifest["version"] == "inf " + version and manifest["commit"] == commit
          and manifest["platform"] == os_name, "Demo archive version/commit/OS mismatch")
    check(manifest["architecture"] == ARCH[os_name], "Demo archive architecture mismatch")
    check(manifest["sha256"] == {name: digest(value) for name, value in contents.items()}, "Incorrect demo manifest hashes")
    check(manifest["apps"] == {n: {"headless": "passed", "behavior": "passed", "widget_creation": "passed"} for n in NAMES}, "Incomplete demo smoke tests")
    for name in NAMES:
        binary = contents[name + suffix]
        magic = {"Windows": b"MZ", "Linux": b"\x7fELF", "Darwin": b"\xcf\xfa\xed\xfe"}[os_name]
        check(binary.startswith(magic), f"Wrong executable format: {name}")
        if os_name == "Darwin":
            check(binary[4:8] == b"\x0c\x00\x00\x01", f"Expected Apple Silicon image: {name}")
            marker = b"INF_MAC_GUI_PAYLOAD_SLOT_V2!"
            matches, offset = 0, 0
            while (position := binary.find(marker, offset)) >= 0:
                offset = position + len(marker)
                size = int.from_bytes(binary[offset:offset+8], "little")
                if 4 <= size <= 2_130_000 and offset + 72 + size <= len(binary):
                    if digest(binary[offset+72:offset+72+size]).encode("ascii") == binary[offset+8:offset+72]:
                        matches += 1
            check(matches == 1, f"Expected one verified Mach-O application slot: {name}")
            continue
        if suffix:
            pe = int.from_bytes(binary[60:64], "little")
            check(64 <= pe <= len(binary) - 94 and binary[pe:pe+4] == b"PE\0\0"
                  and int.from_bytes(binary[pe+92:pe+94], "little") == 2,
                  f"Desktop image must use the Windows GUI subsystem: {name}")
        footer = binary[-88:]
        check(footer[:16] == b"INF_APP_IMAGE_V1", f"Missing standalone INFINITE IR: {name}")
        size = int.from_bytes(footer[16:24], "little")
        check(4 <= size <= 2_130_000 and len(binary) > size + 88, f"Invalid app payload size: {name}")
        check(digest(binary[-88-size:-88]).encode("ascii") == footer[24:], f"Invalid embedded app checksum: {name}")
    return manifest


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("--cli", required=True, type=Path)
    parser.add_argument("--dist", default=ROOT / "dist", type=Path)
    args = parser.parse_args()
    build(args.cli.resolve(), args.dist.resolve())
