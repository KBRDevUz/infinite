"""Verify the three host packages before a pre-release can be published."""
import hashlib
import json
import os
from pathlib import Path
import sys
import tomllib
import zipfile
import io
from installer_format import LANGS, read_installer

ROOT = Path(__file__).resolve().parents[1]
PLATFORMS = {
    "infinite-windows-x64-setup.exe": ("Windows", "AMD64", ".exe"),
    "infinite-linux-x64.run": ("Linux", "x86_64", ""),
    "infinite-macos-arm64.command": ("Darwin", "arm64", ""),
}
FIXTURES = {"hello", "generics", "ode_general"}
MODES = {"run", "run-ir", "run-opt", "native"}


def require(condition, message):
    if not condition:
        raise RuntimeError(message)


def digest(data):
    return hashlib.sha256(data).hexdigest()


def verify_assets(directory, version, commit):
    expected = set(PLATFORMS) | {name + ".sha256" for name in PLATFORMS}
    require({p.name for p in directory.iterdir()} == expected, "Missing or unexpected release assets")
    for name, (system, architecture, suffix) in PLATFORMS.items():
        archive = directory / name
        checksum = (directory / (name + ".sha256")).read_text(encoding="ascii").split()
        require(checksum == [digest(archive.read_bytes()), name], f"Archive checksum mismatch: {name}")
        content = read_installer(archive, system)
        files = set(content)
        read = content.__getitem__
        report = json.loads(read("scripts/ENGINE-REPORT.json"))
        require(report["version"] == f"inf {version}", f"CLI version mismatch: {name}")
        require(report["commit"] == commit, f"Build commit mismatch: {name}")
        require(report["platform"] == system, f"Platform mismatch: {name}")
        require(report["architecture"].lower() == architecture.lower(), f"Architecture mismatch: {name}")
        smokes = report["engine_smoke_tests"]
        require({s["fixture"] for s in smokes} == FIXTURES and len(smokes) == 3, f"Missing fixtures: {name}")
        for smoke in smokes:
            require(set(smoke["passed"]) == MODES, f"Incomplete engine smoke test: {name}")
        require(report["application_smoke_tests"] == {
            "backend_static_check": "passed", "static_css_web_build": "passed"
        }, f"Missing application smoke tests: {name}")
        require(report["installer_smoke_test"] == "passed", f"Installer smoke missing: {name}")
        require(report["editor_smoke_test"] == "passed", f"LSP smoke missing: {name}")
        require(report["package_manager_smoke_test"] == "passed", f"Package manager smoke missing: {name}")
        require(report["app_build_smoke_test"] == "passed", f"Application build smoke missing: {name}")
        require(report["native_runtime_image_smoke_test"] == "passed", f"Full native image smoke missing: {name}")
        require(report["native_ui_layout_smoke_test"] == "passed", f"Native UI layout smoke missing: {name}")
        require(report["native_ui_widget_smoke_test"] == "passed", f"Native widget smoke missing: {name}")
        require(report["https_registry_smoke_test"] == ("passed" if system == "Linux" else "linux-only"),
                f"HTTPS registry smoke missing: {name}")
        for key in ("terminal_smoke_test", "locale_smoke_test", "new_library_smoke_test", "editor_consent_smoke_test", "toolchain_verify_smoke_test", "state_cache_smoke_test", "diagnostic_smoke_test", "installer_upgrade_smoke_test", "installer_i18n_smoke_test", "editor_assets_smoke_test"):
            require(report[key] == "passed", f"Missing {key}: {name}")
        require(report["windows_minidump_smoke_test"] == ("passed" if suffix else "windows-only"), "Windows minidump smoke missing")
        require(report["installer_format"] == "INFINITE-SETUP-1", "Unexpected installer format")
        required = {f"inf{suffix}", f"uninstall{suffix}", "tools/generate_registry.py",
                    "LICENSE", "scripts/BUILTINS.txt", "editors/infinite-language.vsix",
                    "docs/en/REFERENCE.md", "editors/vscode/extension.js"}
        required |= {f"docs/{language}/START.md" for language in LANGS}
        required |= {f"docs/{language}/{name}" for language in LANGS if language != "ja"
                     for name in ("README.md", "GUIDE.md", "NEW.md", "SYSTEMS.md")}
        required |= {f"packages/{package}/{file}" for package in
                     ("anglesx", "colorx", "combinx", "decimalx", "geomx", "integerx", "interpx",
                      "mathx", "metricx", "motionx", "physicsx", "probx", "rangesx", "scalex",
                      "seriesx", "statsx", "textx", "unitsx", "vec2x", "vectorx")
                     for file in ("inf.toml", "src/lib.inf")}
        require(required <= files, f"Missing installed content: {name}")
        require({path.split("/")[1] for path in files if path.startswith("docs/")} == set(LANGS),
                f"Locale payload mismatch: {name}")
        require({path for path in files if path.lower().endswith(".exe")} ==
                ({"inf.exe", "uninstall.exe"} if suffix else set()), f"Unexpected executable: {name}")
        require(set(report["sha256"]) == files - {"scripts/ENGINE-REPORT.json"},
                f"Incomplete payload hash manifest: {name}")
        for path, checksum in report["sha256"].items():
            require(digest(read(path)) == checksum, f"Binary/asset hash mismatch: {name}:{path}")
        require("README.md" not in files and "START-HERE.txt" not in files, "Unexpected root documentation")
        with zipfile.ZipFile(io.BytesIO(read("editors/infinite-language.vsix"))) as vsix:
            require(vsix.testzip() is None and "extension.vsixmanifest" in vsix.namelist()
                    and vsix.read("extension/package.json") == read("editors/vscode/package.json"),
                    "Bundled editor extension invalid")
            assets = {"extension/" + path.removeprefix("editors/vscode/") for path in files if path.startswith("editors/vscode/")}
            bundled = {path for path in vsix.namelist() if path.startswith("extension/")}
            require(bundled == assets, "VSIX assets do not match installed editor directory")
            for asset in bundled:
                require(vsix.read(asset) == read("editors/vscode/" + asset.removeprefix("extension/")), f"VSIX asset mismatch: {asset}")
            require(vsix.read("extension/catalog.txt") == read("scripts/BUILTINS.txt"), "Stale extension API catalog")
            for size in (32, 128):
                png = vsix.read(f"extension/icons/infinite-{size}.png")
                require(png.startswith(b"\x89PNG\r\n\x1a\n") and int.from_bytes(png[16:20], "big") == size
                        and int.from_bytes(png[20:24], "big") == size, "Invalid extension icon")
            require(all(f"extension/package.nls.{lang}.json" in bundled for lang in LANGS if lang != "en"), "Missing VSIX locale")
        catalog = read("scripts/BUILTINS.txt").decode("utf-8").splitlines()
        reference = read("docs/en/REFERENCE.md").decode("utf-8")
        signatures = {line.split("`")[1] for line in reference.splitlines()
                      if line.startswith("| `")}
        actual = {line.split(" — ", 1)[0] for line in catalog}
        require(actual == signatures and len(catalog) == len(signatures),
                f"API catalog/reference mismatch: {name}")
        print(f"Verified {name}: exact commit, version, engine/install/locale/terminal checks, docs and SHA-256")
    return sorted(directory / path for path in expected)


def cargo_version():
    with (ROOT / "Cargo.toml").open("rb") as stream:
        return tomllib.load(stream)["package"]["version"]


if __name__ == "__main__":
    verify_assets(Path(sys.argv[1]), cargo_version(), os.environ["GITHUB_SHA"])
