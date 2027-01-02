"""Exercise three native INFINITE demos and ship them in one standalone launcher."""
import argparse
import hashlib
import io
import json
import os
from pathlib import Path
import platform
import re
import stat
import subprocess
import tarfile
import tempfile
import zipfile

ROOT = Path(__file__).resolve().parents[1]
NAMES = ("calculator", "block-shift", "typing-practice")
LAUNCHER = "inf-examples"
TITLES = ("Calculator", "Block Shift", "Typing Practice")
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
        (["--events", "digit5", "true", "sign", "true"], " -5\n"),
        (["--events", "digit5", "true", "digit0", "true", "plus", "true", "digit1", "true",
          "digit0", "true", "percent", "true", "equal", "true"], " 55\n"),
        (["--events", "digit7", "true", "divide", "true", "digit0", "true", "equal", "true"], "Error"),
        (["--events", "digit7", "true", "plus", "true", "digit5", "true", "equal", "true", "digit3", "true"], " 3\n"),
    ],
    "typing-practice": [
        (["--event", "type_sentence", "00060000"], "No attempt yet"),
        (["--event", "type_sentence", "00060000practice"], "First mismatch at character 9."),
        (["--event", "skip", "true"], "Exercise 2 / 6"),
    ],
    "block-shift": [
        (["--event", "reset", "true"], "Open columns: 4 / 4"),
        (["--events", "c1", "true", "undo", "true"], "Open columns: 4 / 4"),
    ],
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


def suite_source():
    """Compose the repository's own standalone examples at packaging time.

    Keep stable event IDs and use a one-character route in front of each
    application's private string state. No source parsing at app startup.
    """
    config = ["INFINITE-NATIVE 1", "state\tstring\t0", "view\tview",
              "title\tINFINITE Examples", "width\t600", "theme\tdark",
              "gap\t6", "padding\t12", "radius\t12", "shadow\t4",
              "accent\t#a0ebcf", "on-accent\t#10201e", "heading-size\t22",
              "control-height\t42", "event\thome\thome\tbool\tBack to examples"]
    code = ['fn home(s:string,p:bool)->string { return "0"; }']
    menu = ['INFINITE-UI 1', 'heading\tINFINITE Examples',
            'caption\tChoose an app. Returning here resets its session.']
    views = ['fn view(s:string)->string {', '    let route=text.slice(s,0,1);']
    ids = {"home"}
    for route, (name, title) in enumerate(zip(NAMES, TITLES, strict=True), 1):
        folder = ROOT / "examples/desktop" / name
        source = (folder / "main.infy").read_text(encoding="utf-8").rstrip()
        entry = 'fn main() {}'
        check(source.endswith(entry) and source.count("fn view(") == 1,
              f"Unsupported entry points in {name}")
        # Only rename the public view. The compiler rejects collisions between
        # helpers. Event IDs are checked separately before combining configs.
        code.append(source[:-len(entry)].replace("fn view(", f"fn demo{route}_view("))
        lines = (folder / "ui/native.conf").read_text(encoding="utf-8").splitlines()
        initial = [r.split("\t", 2)[2] for r in lines if r.startswith("state\tstring\t")]
        check(len(initial) == 1 and "view\tview" in lines, f"Unexpected state in {name}")
        state = json.dumps(str(route) + initial[0], ensure_ascii=False)
        menu.append(f"button\topen{route}\tsecondary")
        config.append(f"event\topen{route}\topen{route}\tbool\t{title}")
        code.append(f'fn open{route}(s:string,p:bool)->string {{ return {state}; }}')
        views.append(f'    if route=="{route}" {{ return demo{route}_view(text.slice(s,1,text.len(s))) + '
                     '"\\nbutton\\thome\\tghost"; }')
        for line in lines:
            if not line.startswith("event\t"):
                continue
            _, event, handler, kind, label = line.split("\t")
            check(event not in ids and not event.startswith("open") and
                  all(re.fullmatch(r"[A-Za-z_]\w*", n) for n in (event, handler)) and
                  kind in {"bool", "string"}, f"Unsupported event in {name}: {event}")
            ids.add(event)
            config.append(f"event\t{event}\tsuite_{event}\t{kind}\t{label}")
            code.append(f'fn suite_{event}(s:string,v:{kind})->string {{ '
                        f'if text.slice(s,0,1)!="{route}" {{ return s; }} '
                        f'return "{route}"+{handler}(text.slice(s,1,text.len(s)),v); }}')
    views.append('    return ' + json.dumps("\n".join(menu)) + ';\n}')
    return "\n".join(code + views + ["fn main() {}", ""]), "\n".join(config) + "\n"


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
        work = Path(tmp)
        root = work / "archive"
        root.mkdir()
        separate_bytes = 0
        report = {"version": command(cli, "version").strip(), "commit": os.environ.get("GITHUB_SHA", "local"),
                  "platform": os_name, "architecture": expected_arch, "apps": {}, "sha256": {}}
        for name in NAMES:
            source = ROOT / "examples" / "desktop" / name / "main.infy"
            program = work / (name + suffix)
            # PATH is empty and compiler paths deliberately invalid for the
            # application build. Run the output directly, not through inf.
            result = command(cli, "build", source, "-o", program, "--engine", "infinite", "--ui", "native", env=env)
            check("no rustc" in result and program.is_file(), f"Standalone build failed: {name}")
            verify_binary(program.read_bytes(), os_name, suffix, name)
            separate_bytes += program.stat().st_size
            described = command(program, "--describe", env=env)
            check("Native form" in described, f"No native form: {name}")
            if name == "block-shift":
                restored = command(program, "--events", "c1", "true", "undo", "true", env=env)
                check(restored == described, "Undo did not fully restore board and score")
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
        # Only one copy of the platform runtime goes into the distributable.
        suite, settings = suite_source()
        (work / "ui").mkdir()
        source = work / "main.infy"
        source.write_text(suite, encoding="utf-8")
        (work / "ui/native.conf").write_text(settings, encoding="utf-8")
        launcher = root / (LAUNCHER + suffix)
        result = command(cli, "build", source, "-o", launcher, "--engine", "infinite", "--ui", "native", env=env)
        check("no rustc" in result and launcher.is_file(), "Standalone launcher build failed")
        check("Native widget smoke passed" in command(*widget_prefix, launcher, "--smoke"),
              "Launcher widget smoke failed")
        for route, name in enumerate(NAMES, 1):
            prefix = ["--events", f"open{route}", "true"]
            for args, expected in [EVENTS[name], *EXTRA_EVENTS[name]]:
                check(expected in command(launcher, *prefix, *args[1:], env=env),
                      f"Launcher behavior failed: {name} / {args}")
            check("Choose an app" in command(launcher, *prefix, "home", "true", env=env),
                  f"Cannot return from {name}")
        report["launcher"] = {"name": launcher.name, "bytes": launcher.stat().st_size,
                              "separate_bytes": separate_bytes, "behavior": "passed",
                              "widget_creation": "passed"}
        check(launcher.stat().st_size < separate_bytes, "Shared host did not reduce executable size")
        (root / "README.md").write_bytes((ROOT / "examples/desktop/README.md").read_bytes())
        (root / "LICENSE").write_bytes((ROOT / "LICENSE").read_bytes())
        report["sha256"] = {p.relative_to(root).as_posix(): digest(p.read_bytes())
                            for p in sorted(root.rglob("*")) if p.is_file()}
        (root / "manifest.json").write_text(json.dumps(report, indent=2) + "\n", encoding="utf-8")
        files = [p for p in sorted(root.rglob("*")) if p.is_file()]
        if suffix:
            with zipfile.ZipFile(archive, "x", compression=zipfile.ZIP_DEFLATED, compresslevel=9) as output:
                for path in files:
                    output.write(path, path.relative_to(root).as_posix())
        else:
            with tarfile.open(archive, "x:gz", compresslevel=9) as output:
                for path in files:
                    output.add(path, arcname=path.relative_to(root).as_posix(), recursive=False)
    checksum.write_text(f"{digest(archive.read_bytes())}  {archive.name}\n", encoding="ascii")
    verify(archive, report["version"].removeprefix("inf "), report["commit"], os_name)
    print(f"Verified {archive.name}: three native apps, one standalone launcher, SHA-256, widget smoke. "
          f"Executables {separate_bytes} -> {report['launcher']['bytes']} bytes. "
          f"Archive {archive.stat().st_size} bytes.")


def verify(archive, version, commit, os_name):
    check(archive.name == ASSETS[os_name], "Wrong demo archive name")
    check(archive.stat().st_size < LIMIT, "Demo archive exceeds limit")
    suffix = ".exe" if os_name == "Windows" else ""
    expected = {LAUNCHER + suffix} | {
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
            check(t.getmember(LAUNCHER).mode & 0o111, "Unix executable bit missing")
            contents = {r.name: t.extractfile(r).read() for r in records}
    manifest = json.loads(contents.pop("manifest.json"))
    check(manifest["version"] == "inf " + version and manifest["commit"] == commit
          and manifest["platform"] == os_name, "Demo archive version/commit/OS mismatch")
    check(manifest["architecture"] == ARCH[os_name], "Demo archive architecture mismatch")
    check(manifest["sha256"] == {name: digest(value) for name, value in contents.items()}, "Incorrect demo manifest hashes")
    check(manifest["apps"] == {n: {"headless": "passed", "behavior": "passed", "widget_creation": "passed"} for n in NAMES}, "Incomplete demo smoke tests")
    for name in NAMES:
        for file in ("main.infy", "ui/native.conf"):
            reference = (ROOT / "examples/desktop" / name / file).read_bytes()
            check(contents[f"source/{name}/{file}"].replace(b"\r\n", b"\n") == reference.replace(b"\r\n", b"\n"),
                  f"Demo source mismatch: {name}/{file}")
    binary = contents[LAUNCHER + suffix]
    launcher = manifest["launcher"]
    check(launcher["name"] == LAUNCHER + suffix and launcher["bytes"] == len(binary)
          and len(binary) < launcher["separate_bytes"] and launcher["behavior"] == "passed"
          and launcher["widget_creation"] == "passed", "Incomplete launcher report")
    verify_binary(binary, os_name, suffix, LAUNCHER)
    return manifest


def verify_binary(binary, os_name, suffix, name):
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
        return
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


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("--cli", required=True, type=Path)
    parser.add_argument("--dist", default=ROOT / "dist", type=Path)
    args = parser.parse_args()
    build(args.cli.resolve(), args.dist.resolve())
