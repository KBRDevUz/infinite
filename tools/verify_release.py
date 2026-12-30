"""Verify the three host packages before a pre-release can be published."""
import hashlib
import json
import os
from pathlib import Path, PurePosixPath
import sys
import tarfile
import tomllib
import zipfile

ROOT = Path(__file__).resolve().parents[1]
PLATFORMS = {
    "infinite-engines-windows-amd64.zip": ("Windows", "AMD64", ".exe"),
    "infinite-engines-linux-x86_64.tar.gz": ("Linux", "x86_64", ""),
    "infinite-engines-darwin-arm64.tar.gz": ("Darwin", "arm64", ""),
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
        root = name.removesuffix(".zip").removesuffix(".tar.gz")
        if suffix:
            bundle = zipfile.ZipFile(archive)
            files = {entry.filename for entry in bundle.infolist() if not entry.is_dir()}
            read = bundle.read
        else:
            bundle = tarfile.open(archive, "r:gz")
            files = {entry.name for entry in bundle.getmembers() if entry.isfile()}

            def read(path):
                stream = bundle.extractfile(path)
                require(stream is not None, f"Missing archive file {path}")
                with stream:
                    return stream.read()

        with bundle:
            for path in files:
                parts = PurePosixPath(path).parts
                require(parts and parts[0] == root and ".." not in parts, f"Unsafe archive path {path}")
            report = json.loads(read(f"{root}/ENGINE-REPORT.json"))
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
            scripts = {"setup.cmd", "uninstall.cmd", "setup.ps1", "uninstall.ps1"} if suffix else {"setup.sh", "uninstall.sh"}
            required = {f"payload/inf{suffix}", "tools/generate_registry.py"} | scripts
            required |= {f"packages/{package}/{file}" for package in
                         ("decimalx", "geomx", "mathx", "statsx", "textx", "unitsx", "vectorx")
                         for file in ("inf.toml", "src/lib.inf")}
            binaries = {path for path in files if path.lower().endswith(".exe")}
            require(binaries == ({f"{root}/payload/inf.exe"} if suffix else set()), f"Unexpected executable: {name}")
            require(not any(path.startswith(f"{root}/native/") or path.startswith(f"{root}/web-demo/") for path in files), f"Unexpected smoke build: {name}")
            require(required <= report["sha256"].keys(), f"Missing file hashes: {name}")
            for path, checksum in report["sha256"].items():
                require(digest(read(f"{root}/{path}")) == checksum, f"Binary/asset hash mismatch: {name}:{path}")
            for path in ("LICENSE", "BUILTINS.txt", "START-HERE.txt", "docs/lang/GUIDE_UZ.md",
                         "docs/lang/ERRORS_UZ.md", "docs/lang/REFERENCE.md", "docs/lang/DEVELOPER_TOOLS.md", "docs/lang/BUILD.md", "docs/lang/README.md",
                         "tools/infinite_lsp.py", "editors/vscode/package.json", "editors/vscode/extension.js"):
                require(f"{root}/{path}" in files, f"Missing package documentation: {path}")
            catalog = read(f"{root}/BUILTINS.txt").decode("utf-8").splitlines()
            reference = read(f"{root}/docs/lang/REFERENCE.md").decode("utf-8")
            signatures = {line.split("`")[1] for line in reference.splitlines()
                          if line.startswith("| `")}
            actual = {line.split(" — ", 1)[0] for line in catalog}
            require(actual == signatures and len(catalog) == len(signatures),
                    f"API catalog/reference mismatch: {name}")
        print(f"Verified {name}: exact commit, version, all four engine paths, docs and SHA-256")
    return sorted(directory / path for path in expected)


def cargo_version():
    with (ROOT / "Cargo.toml").open("rb") as stream:
        return tomllib.load(stream)["package"]["version"]


if __name__ == "__main__":
    verify_assets(Path(sys.argv[1]), cargo_version(), os.environ["GITHUB_SHA"])
