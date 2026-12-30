"""Package and smoke-test an existing host release build (Python stdlib only)."""
import hashlib
import json
import os
from pathlib import Path
import platform
import shutil
import subprocess
import sys
import tempfile
from test_editor import check as check_editor
from test_registry_https import check as check_https

ROOT = Path(__file__).resolve().parents[1]
SUFFIX = ".exe" if os.name == "nt" else ""
DIST = ROOT / "dist"
FIXTURES = ("hello", "generics", "ode_general")


def run(cwd, *args):
    command = [str(arg) for arg in args]
    try:
        return subprocess.run(
            command, cwd=cwd, check=True, capture_output=True, timeout=240
        ).stdout
    except subprocess.CalledProcessError as error:
        raise RuntimeError(
            f"{command!r} failed ({error.returncode}): "
            f"{error.stderr.decode('utf-8', errors='replace')}"
        ) from error


def sha256(path):
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def main():
    source = ROOT / "target" / "release" / f"inf{SUFFIX}"
    if not source.is_file():
        raise SystemExit("Run cargo build --release first.")
    DIST.mkdir(exist_ok=True)
    package = f"infinite-engines-{platform.system().lower()}-{platform.machine().lower()}"
    extension = ".zip" if os.name == "nt" else ".tar.gz"
    archive_path = DIST / (package + extension)
    checksum_path = DIST / (archive_path.name + ".sha256")
    for path in (archive_path, checksum_path):
        if path.exists():
            raise SystemExit(f"Refusing to overwrite {path}")
    with tempfile.TemporaryDirectory(prefix="infinite-package-", dir=DIST) as temp:
        stage = Path(temp) / package
        stage.mkdir()
        payload = stage / "payload"
        payload.mkdir()
        cli = payload / source.name
        shutil.copy2(source, cli)
        for name in ("README.md", "LICENSE", "ARCHITECTURE.md"):
            shutil.copy2(ROOT / name, stage / name)
        for name in ("docs", "examples", "editors", "packages"):
            shutil.copytree(ROOT / name, stage / name)
        (stage / "tools").mkdir()
        for name in ("infinite_lsp.py", "generate_registry.py"):
            shutil.copy2(ROOT / "tools" / name, stage / "tools" / name)
        native = Path(temp) / "native-smoke"
        native.mkdir()
        scripts = ("setup.cmd", "uninstall.cmd", "setup.ps1", "uninstall.ps1") if os.name == "nt" else ("setup.sh", "uninstall.sh")
        for name in scripts:
            shutil.copy2(ROOT / "installers" / name, stage / name)
        report = {
            "version": run(stage, cli, "--version").decode("utf-8").strip(),
            "commit": os.environ.get("GITHUB_SHA", "local"),
            "platform": platform.system(),
            "architecture": platform.machine(),
            "rustc": run(stage, "rustc", "--version").decode("utf-8").strip(),
            "engine_smoke_tests": [],
        }
        (stage / "BUILTINS.txt").write_bytes(run(stage, cli, "builtins"))
        for fixture in FIXTURES:
            program = stage / "examples" / f"{fixture}.inf"
            outputs = {
                mode: run(stage, cli, mode, program)
                for mode in ("run", "run-ir", "run-opt")
            }
            executable = native / (fixture + SUFFIX)
            run(stage, cli, "build", program, "-o", executable)
            outputs["native"] = run(stage, executable)
            if any(output != outputs["run"] for output in outputs.values()):
                raise RuntimeError(f"Engine output mismatch for {fixture}")
            report["engine_smoke_tests"].append(
                {"fixture": fixture, "passed": list(outputs), "stdout_sha256": hashlib.sha256(outputs["run"]).hexdigest()}
            )
            print(f"{fixture}: AST, IR, optimized IR and standalone native outputs match")
        full = stage / "examples" / "native_full.inf"
        standalone = native / ("full-runtime-assisted" + SUFFIX)
        expected = run(stage, cli, "run-opt", full)
        run(stage, cli, "build-native", full, "-o", standalone)
        if run(stage, standalone) != expected:
            raise RuntimeError("Runtime-assisted native image output mismatch")
        report["native_runtime_image_smoke_test"] = "passed"
        ui_args = ["ui-native", stage / "examples" / "ui_tree.inf", "int", "0", "view",
                   "--event", "increment", "add", "int", "Change counter"]
        if b"Button(0)" not in run(stage, cli, *ui_args, "--describe"):
            raise RuntimeError("Native UI tree layout missing action")
        report["native_ui_layout_smoke_test"] = "passed"
        prefix = ["xvfb-run", "-a"] if platform.system() == "Linux" else []
        if b"Native widget smoke passed" not in run(stage, *prefix, cli, *ui_args, "--smoke"):
            raise RuntimeError("Native UI widget smoke failed")
        report["native_ui_widget_smoke_test"] = "passed"
        run(stage, cli, "check", stage / "examples" / "backend" / "main.inf")
        web = Path(temp) / "web-smoke"
        run(stage, cli, "web-build", stage / "examples" / "web" / "main.inf",
            stage / "examples" / "web" / "app.css", "-o", web)
        for asset in ("index.html", "app.css"):
            if not (web / asset).is_file():
                raise RuntimeError(f"Missing web asset {asset}")
        report["application_smoke_tests"] = {
            "backend_static_check": "passed", "static_css_web_build": "passed"
        }
        # Install and uninstall in an isolated user directory; no host PATH edits.
        home = Path(temp) / "installer-test"
        home.mkdir()
        env = dict(os.environ, HOME=str(home), LOCALAPPDATA=str(home))
        if os.name == "nt":
            setup = ["powershell.exe", "-NoProfile", "-ExecutionPolicy", "Bypass", "-File", str(stage / "setup.ps1"), "-NoPath"]
            uninstall = ["powershell.exe", "-NoProfile", "-ExecutionPolicy", "Bypass", "-File", str(stage / "uninstall.ps1"), "-NoPath"]
            installed = home / "Infinite" / "inf.exe"
        else:
            setup = ["sh", str(stage / "setup.sh")]
            uninstall = ["sh", str(stage / "uninstall.sh")]
            installed = home / ".local" / "bin" / "inf"
        subprocess.run(setup, env=env, check=True, timeout=120)
        if run(stage, installed, "--version") != run(stage, cli, "--version"):
            raise RuntimeError("Installed version mismatch")
        subprocess.run(uninstall, env=env, check=True, timeout=120)
        if installed.exists() or installed.is_symlink():
            raise RuntimeError("Uninstaller left the executable behind")
        report["installer_smoke_test"] = "passed"
        check_editor(cli)
        report["editor_smoke_test"] = "passed"
        # Exercise the packaged CLI, including a generated offline snapshot.
        pkgroot = Path(temp) / "pkg_smoke"
        run(stage, cli, "new", pkgroot)
        run(stage, cli, "pkg", "builtin", pkgroot, "geomx")
        before = run(stage, cli, "pkg", "installed", pkgroot)
        if b"geomx\tgeomx\t1.0.0" not in before:
            raise RuntimeError("Missing installed package")
        run(stage, cli, "pkg", "update-local", pkgroot, "geomx", stage / "packages" / "geomx")
        run(stage, cli, "pkg", "remove", pkgroot, "geomx")
        if run(stage, cli, "pkg", "installed", pkgroot).strip():
            raise RuntimeError("Package was not detached")
        index = Path(temp) / "registry.tsv"
        digest = run(stage, sys.executable, stage / "tools" / "generate_registry.py",
                     "https://example.org/packages", index).decode("ascii").strip()
        listed = run(stage, cli, "pkg", "registry", index, digest).decode("utf-8").splitlines()
        if len(listed) != 7 or "geomx\t1.0.0" not in listed:
            raise RuntimeError("Registry catalog does not match bundled libraries")
        report["package_manager_smoke_test"] = "passed"
        app = Path(temp) / "hello.infapp"
        run(stage, cli, "build", stage / "examples" / "hello.inf", "-o", app, "--engine", "infinite")
        app_runtime = app / "runtime" / cli.name
        if run(stage, app_runtime, "app-run", app, "--no-open") != run(stage, cli, "run-opt", stage / "examples" / "hello.inf"):
            raise RuntimeError("INFINITE VM app output mismatch")
        if not (app / "ui" / "infinite-result.html").is_file():
            raise RuntimeError("Monochrome UI output missing")
        report["app_build_smoke_test"] = "passed"

        if platform.system() == "Linux":
            check_https(cli)
            report["https_registry_smoke_test"] = "passed"
        else:
            report["https_registry_smoke_test"] = "linux-only"
        report["sha256"] = {
            path.relative_to(stage).as_posix(): sha256(path)
            for path in (cli, *(stage / name for name in scripts), *(p for p in (stage / "packages").rglob("*") if p.is_file()), stage / "tools" / "generate_registry.py")
        }
        (stage / "ENGINE-REPORT.json").write_text(
            json.dumps(report, indent=2) + "\n", encoding="utf-8"
        )
        (stage / "START-HERE.txt").write_text(
            "Experimental INFINITE host toolchain (not a stable release).\n"
            "Run inf --help; all engines are included in the same inf executable.\n"
            "Windows: run setup.cmd; uninstall.cmd removes INFINITE.\n"
            "Linux/macOS: sh setup.sh; sh uninstall.sh removes INFINITE.\n"
            "Run inf run examples/hello.inf, inf run-ir or inf run-opt.\n"
            "Compiled smoke-test examples are not distributed.\n"
            "Build small .infapp bundles without rustc; native builds require host Rust.\n"
            "Source examples are included; build them yourself.\n"
            "See ENGINE-REPORT.json for verified smoke tests and file hashes.\n",
            encoding="utf-8",
        )
        archive = Path(shutil.make_archive(
            str(DIST / package),
            "zip" if os.name == "nt" else "gztar",
            root_dir=temp,
            base_dir=package,
        ))
        checksum_path.write_text(f"{sha256(archive)}  {archive.name}\n", encoding="ascii")
        print(f"Packaged {archive.name}: {archive.stat().st_size} bytes")


if __name__ == "__main__":
    main()
