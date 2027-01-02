"""Verify the three host packages before a pre-release can be published."""
import hashlib
import json
import os
from pathlib import Path
import sys
import tomllib
from installer_format import LANGS, read_installer, is_windows_gui
from package_extensions import verify as verify_extensions
from desktop_examples import ASSETS as DESKTOP_ASSETS, verify as verify_desktop
from uilab import ASSET as UILAB_ASSET, REPORT as UILAB_REPORT, verify as verify_uilab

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


def verify_assets(directory, version, commit, extensions=None):
    names = set(PLATFORMS) | set(DESKTOP_ASSETS.values()) | {UILAB_ASSET, UILAB_REPORT}
    expected = names | {name + ".sha256" for name in names}
    require({p.name for p in directory.iterdir()} == expected, "Missing or unexpected release assets")
    require(extensions is not None, "External extension artifact directory required")
    first_pins = None
    for name, (system, architecture, suffix) in PLATFORMS.items():
        archive = directory / name
        checksum = (directory / (name + ".sha256")).read_text(encoding="ascii").split()
        require(checksum == [digest(archive.read_bytes()), name], f"Archive checksum mismatch: {name}")
        content = read_installer(archive, system)
        if system == "Windows":
            require(is_windows_gui(archive.read_bytes()) and is_windows_gui(content["uninstall.exe"]),
                    "Windows setup/uninstall must be GUI subsystem executables")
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
        require(report["native_setup_widget_smoke_test"] == "passed", f"Native setup widget smoke missing: {name}")
        require(report["installer_smoke_test"] == "passed", f"Installer smoke missing: {name}")
        require(report["editor_smoke_test"] == "passed", f"LSP smoke missing: {name}")
        require(report["package_manager_smoke_test"] == "passed", f"Package manager smoke missing: {name}")
        require(report["app_build_smoke_test"] == "passed", f"Application build smoke missing: {name}")
        require(report["native_runtime_image_smoke_test"] == "passed", f"Full native image smoke missing: {name}")
        require(report["native_ui_layout_smoke_test"] == "passed", f"Native UI layout smoke missing: {name}")
        require(report["native_ui_widget_smoke_test"] == "passed", f"Native widget smoke missing: {name}")
        require(report["https_registry_smoke_test"] == ("passed" if system == "Linux" else "linux-only"),
                f"HTTPS registry smoke missing: {name}")
        for key in ("terminal_smoke_test", "locale_smoke_test", "new_library_smoke_test", "editor_consent_smoke_test", "toolchain_verify_smoke_test", "state_cache_smoke_test", "diagnostic_smoke_test", "installer_upgrade_smoke_test", "installer_i18n_smoke_test", "editor_assets_smoke_test", "external_extension_smoke_test", "custom_destination_smoke_test", "project_build_smoke_test", "alpha1_examples_smoke_test", "project_direct_debug_smoke_test"):
            require(report[key] == "passed", f"Missing {key}: {name}")
        require(report["windows_minidump_smoke_test"] == ("passed" if suffix else "windows-only"), "Windows minidump smoke missing")
        require(report["installer_format"] == "INFINITE-SETUP-1", "Unexpected installer format")
        required = {f"inf{suffix}", f"inf-app-host{suffix}", f"uninstall{suffix}", "tools/generate_registry.py",
                    "LICENSE", "scripts/BUILTINS.txt", "Extension/REGISTRY.tsv",
                    "docs/en/REFERENCE.md", "Extension/README.md"}
        required |= {f"docs/{language}/START.md" for language in LANGS}
        required |= {f"docs/{language}/{name}" for language in LANGS if language != "ja"
                     for name in ("README.md", "GUIDE.md", "NEW.md", "SYSTEMS.md")}
        require(report.get("detached_library_store") == "passed", f"Detached library smoke missing: {name}")
        require(not any(p.startswith(("packages/", "stdlib/", "uilibs/native-kit/", "examples/desktop/"))
                        for p in files), f"Unexpected optional library or desktop sample in {name}")
        for tool in (f"inf{suffix}", f"inf-app-host{suffix}", f"uninstall{suffix}"):
            binary = read(tool)
            for src in list((ROOT / "packages").glob("*/src/lib.infy")) + list((ROOT / "stdlib").glob("*.infy")) + [ROOT / "uilibs/native-kit/src/lib.infy"]:
                require(src.read_bytes().replace(b"\r\n", b"\n") not in binary, f"Embedded optional library {src} in {name}")
        require(required <= files, f"Missing installed content: {name}")
        require({path.split("/")[1] for path in files if path.startswith("docs/")} == set(LANGS),
                f"Locale payload mismatch: {name}")
        require({path for path in files if path.lower().endswith(".exe")} ==
                ({"inf.exe", "inf-app-host.exe", "uninstall.exe"} if suffix else set()), f"Unexpected executable: {name}")
        require(set(report["sha256"]) == files - {"scripts/ENGINE-REPORT.json"},
                f"Incomplete payload hash manifest: {name}")
        for path, checksum in report["sha256"].items():
            require(digest(read(path)) == checksum, f"Binary/asset hash mismatch: {name}:{path}")
        require("README.md" not in files and "START-HERE.txt" not in files, "Unexpected root documentation")
        require(not any(p.startswith("editors/") or p.lower().endswith((".vsix",".sublime-package",".el",".vim")) for p in files), "Editor extension bytes unexpectedly bundled")
        pins = read("Extension/REGISTRY.tsv")
        if first_pins is None:
            first_pins = pins
        require(pins == first_pins, "Host extension pins differ")
        try:
            verify_extensions(extensions, pins, read("scripts/BUILTINS.txt"))
        except ValueError as exc:
            raise ValueError(f"{name}: {exc}") from exc
        catalog = read("scripts/BUILTINS.txt").decode("utf-8").splitlines()
        reference = read("docs/en/REFERENCE.md").decode("utf-8")
        signatures = {line.split("`")[1] for line in reference.splitlines()
                      if line.startswith("| `")}
        actual = {line.split(" — ", 1)[0] for line in catalog}
        require(actual == signatures and len(catalog) == len(signatures),
                f"API catalog/reference mismatch: {name}")
        print(f"Verified {name}: exact commit, version, engine/install/locale/terminal checks, docs and SHA-256")
    for system, name in DESKTOP_ASSETS.items():
        verify_desktop(directory / name, version, commit, system)
    verify_uilab(directory, version, commit)
    return sorted(directory / path for path in expected)


def cargo_version():
    with (ROOT / "Cargo.toml").open("rb") as stream:
        return tomllib.load(stream)["package"]["version"]


if __name__ == "__main__":
    verify_assets(Path(sys.argv[1]), cargo_version(), os.environ["GITHUB_SHA"], Path(sys.argv[2]))
