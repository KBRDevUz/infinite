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
import tomllib
import time
from installer_format import LANGS, encode, make_installer, read_installer, is_windows_gui
from package_extensions import registry as extension_registry
from test_editor import check as check_editor
from test_installer_gui import check as check_installer_gui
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
    name = {"Windows": "infinite-windows-x64-setup.exe",
            "Linux": "infinite-linux-x64.run",
            "Darwin": "infinite-macos-arm64.command"}[platform.system()]
    archive_path = DIST / name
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
        gui_host = payload / f"inf-app-host{SUFFIX}"
        shutil.copy2(ROOT / "target" / "release" / gui_host.name, gui_host)
        if gui_host.stat().st_size >= cli.stat().st_size:
            raise RuntimeError("Dedicated GUI host must be smaller than the full CLI")
        if not run(stage, gui_host, "--host-info").startswith(b"INF_GUI_HOST_V2:"):
            raise RuntimeError("Invalid dedicated GUI host")
        for name in ("README.md", "LICENSE", "ARCHITECTURE.md"):
            shutil.copy2(ROOT / name, stage / name)
        for name in ("docs", "examples", "packages"):
            shutil.copytree(ROOT / name, stage / name)
        (stage / "uilibs").mkdir()
        shutil.copytree(ROOT / "uilibs" / "native-kit", stage / "uilibs" / "native-kit")
        (stage / "tools").mkdir()
        for name in ("infinite_lsp.py", "generate_registry.py"):
            shutil.copy2(ROOT / "tools" / name, stage / "tools" / name)
        native = Path(temp) / "native-smoke"
        native.mkdir()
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
            program = stage / "examples" / f"{fixture}.infy"
            outputs = {
                mode: run(stage, cli, mode, program)
                for mode in ("run", "run-ir", "run-opt")
            }
            executable = native / (fixture + SUFFIX)
            run(stage, cli, "build", program, "-o", executable, "--engine", "rust")
            outputs["native"] = run(stage, executable)
            if any(output != outputs["run"] for output in outputs.values()):
                raise RuntimeError(f"Engine output mismatch for {fixture}")
            report["engine_smoke_tests"].append(
                {"fixture": fixture, "passed": list(outputs), "stdout_sha256": hashlib.sha256(outputs["run"]).hexdigest()}
            )
            print(f"{fixture}: AST, IR, optimized IR and standalone native outputs match")
        full = stage / "examples" / "native_full.infy"
        standalone = native / ("full-runtime-assisted" + SUFFIX)
        expected = run(stage, cli, "run-opt", full)
        run(stage, cli, "build-native", full, "-o", standalone)
        if run(stage, standalone) != expected:
            raise RuntimeError("Runtime-assisted native image output mismatch")
        report["native_runtime_image_smoke_test"] = "passed"
        ui_args = ["ui-native", stage / "examples" / "ui_tree.infy", "int", "0", "view",
                   "--event", "increment", "add", "int", "Change counter"]
        if b"Button(0)" not in run(stage, cli, *ui_args, "--describe"):
            raise RuntimeError("Native UI tree layout missing action")
        report["native_ui_layout_smoke_test"] = "passed"
        prefix = ["xvfb-run", "-a"] if platform.system() == "Linux" else []
        if b"Native widget smoke passed" not in run(stage, *prefix, cli, *ui_args, "--smoke"):
            raise RuntimeError("Native UI widget smoke failed")
        for width in (360, 1200):
            extended = [*ui_args, "--width", str(width)]
            if f"Native form {width}x".encode() not in run(stage, cli, *extended, "--describe"):
                raise RuntimeError("Native UI width reflow description failed")
            if b"Native widget smoke passed" not in run(stage, *prefix, cli, *extended, "--smoke"):
                raise RuntimeError("Native widget width smoke failed")
        report["native_ui_widget_smoke_test"] = "passed"
        run(stage, cli, "check", stage / "examples" / "backend" / "main.infy")
        web = Path(temp) / "web-smoke"
        run(stage, cli, "web-build", stage / "examples" / "web" / "main.infy",
            stage / "examples" / "web" / "app.css", "-o", web)
        for asset in ("index.html", "app.css"):
            if not (web / asset).is_file():
                raise RuntimeError(f"Missing web asset {asset}")
        report["application_smoke_tests"] = {
            "backend_static_check": "passed", "static_css_web_build": "passed"
        }
        # Test a persistent shell with a failed and then successful command.
        shell = subprocess.run([str(cli), "shell"], input=b"bad-command\nversion\nexit\n",
                               cwd=stage, capture_output=True, check=True, timeout=30)
        if b"unknown command" not in shell.stderr or b"inf " not in shell.stdout:
            raise RuntimeError("Persistent terminal did not recover from a failed command")
        report["terminal_smoke_test"] = "passed"
        check_editor(cli)
        report["editor_smoke_test"] = "passed"
        # Keep the build machine's real library store untouched. Exercise the
        # exact download/verification path against a pre-seeded offline cache.
        offline = dict(os.environ, INFINITE_STATE_DIR=str(Path(temp) / "isolated-libs"),
                       INFINITE_CACHE_MODE="offline")

        def package_command(*args):
            return subprocess.run([str(cli), *map(str, args)], env=offline, cwd=stage,
                                  capture_output=True, check=True, timeout=90).stdout

        def pinned_version(folder):
            return tomllib.loads((folder / "inf.toml").read_text(encoding="utf-8"))["package"]["version"]

        # Reproduce Pages bytes independently from the JS publisher. Exercise
        # the shipped CLI against both indexes, including extension aliases.
        aliases = {}
        for catalog in ("index.tsv", "stdlib.tsv"):
            rows = (ROOT / "registry" / catalog).read_text(encoding="utf-8").splitlines()
            for row in rows[1:]:
                name, version, url, manifest_hash, source_hash = row.split("\t")
                alias = name.removeprefix("ext_")
                if alias in aliases or url != f"https://kbrdevuz.github.io/infinite/packages/{name}/{version}":
                    raise RuntimeError(f"Invalid library catalog entry: {name}")
                aliases[alias] = version
                if name.startswith("ext_"):
                    manifest = (f'[package]\nname = "{name}"\nversion = "{version}"\n'
                                'kind = "lib"\nentry = "src/lib.infy"\n').encode()
                    code = (ROOT / "stdlib" / f"{alias}.infy").read_bytes()
                else:
                    folder = stage / "uilibs/native-kit" if name == "uilibx" else stage / "packages" / name
                    manifest = (folder / "inf.toml").read_bytes()
                    code = (folder / "src/lib.infy").read_bytes()
                for data, expected_hash in ((manifest, manifest_hash), (code, source_hash)):
                    normalized = Path(temp) / "snapshot"
                    normalized.write_bytes(data.replace(b"\r\n", b"\n"))
                    package_command("cache", "import", normalized, expected_hash)
                package_command("lib", "install", alias)
        probe = Path(temp) / "all-imports.infy"
        probe.write_text("".join(f"use {alias};\n" for alias in aliases) + "fn main() {}", encoding="utf-8")
        package_command("cache", "clear", "--yes")
        resolved = package_command("lib", "deps", probe).decode().splitlines()
        if sorted(resolved) != sorted(f"{k}\t{v}\tinstalled" for k, v in aliases.items()):
            raise RuntimeError("Library store did not survive cache cleanup")
        package_command("lib", "sync", probe)
        package_command("lib", "verify", "geomx")
        package_command("lib", "verify", "uilibx")
        pkg_version = pinned_version(stage / "packages" / "geomx")
        report["detached_library_store"] = "passed"
        pkgroot = Path(temp) / "pkg_smoke"
        run(stage, cli, "new", pkgroot)
        package_command("pkg", "builtin", pkgroot, "geomx")
        before = run(stage, cli, "pkg", "installed", pkgroot)
        if f"geomx\tgeomx\t{pkg_version}".encode() not in before:
            raise RuntimeError("Missing installed package")
        run(stage, cli, "pkg", "update-local", pkgroot, "geomx", stage / "packages" / "geomx")
        run(stage, cli, "pkg", "remove", pkgroot, "geomx")
        if run(stage, cli, "pkg", "installed", pkgroot).strip():
            raise RuntimeError("Package was not detached")
        index = Path(temp) / "registry.tsv"
        digest = run(stage, sys.executable, stage / "tools" / "generate_registry.py",
                     "https://example.org/packages", index).decode("ascii").strip()
        listed = run(stage, cli, "pkg", "registry", index, digest).decode("utf-8").splitlines()
        if len(listed) != 58 or f"geomx\t{pkg_version}" not in listed:
            raise RuntimeError("Registry catalog does not match the pinned libraries")
        report["package_manager_smoke_test"] = "passed"
        ui_project = Path(temp) / "native_kit_project"
        run(stage, cli, "new", ui_project)
        (ui_project / "src" / "main.infy").write_text(
            'fn main(){print(uilibx.metric("control_height"));'
            'print(uilibx.start()+uilibx.heading("Hello"));}\n', encoding="utf-8")
        # Attach using a non-reserved namespace; "ui" is already a builtin.
        package_command("pkg", "builtin", ui_project, "uilibx")
        expected = b"44"
        if not run(stage, cli, "run-opt", ui_project).startswith(expected):
            raise RuntimeError("Installed INFINITE UI kit did not link or execute")
        report["native_kit_package_smoke_test"] = "passed"

        app = Path(temp) / "hello.infapp"
        run(stage, cli, "build", stage / "examples" / "hello.infy", "-o", app, "--engine", "infinite")
        app_runtime = app / "runtime" / cli.name
        if run(stage, app_runtime, "app-run", app, "--no-open") != run(stage, cli, "run-opt", stage / "examples" / "hello.infy"):
            raise RuntimeError("INFINITE VM app output mismatch")
        if not (app / "ui" / "infinite-result.html").is_file():
            raise RuntimeError("Monochrome UI output missing")
        report["app_build_smoke_test"] = "passed"

        if platform.system() == "Linux":
            check_https(cli)
            report["https_registry_smoke_test"] = "passed"
        else:
            report["https_registry_smoke_test"] = "linux-only"
        # Exercise the new libraries through real linked projects and every execution engine.
        library = Path(temp) / "new_libraries"
        run(stage, cli, "new", library)
        cases = {
            "colorx": "colorx.blend(0.0, 1.0, 0.5) == 0.5",
            "integerx": "integerx.gcd(48, 18) == 6",
            "interpx": "interpx.remap(0.0, 10.0, 0.0, 100.0, 5.0) == 50.0",
            "physicsx": "physicsx.kinetic_energy(2.0, 3.0) == 9.0",
            "probx": "probx.conditional(0.25, 0.5) == 0.5",
            "anglesx": "anglesx.wrap_degrees(-90.0) == 270.0",
            "combinx": "combinx.choose(10, 3) == 120",
            "motionx": "motionx.velocity(2.0, 3.0, 4.0) == 14.0",
            "rangesx": "rangesx.overlap(0.0, 2.0, 1.0, 3.0)",
            "seriesx": "seriesx.arithmetic_sum(1.0, 1.0, 4) == 10.0",
            "scalex": "scalex.linear_to_percent(2.0, 8.0) == 25.0",
            "metricx": "metricx.f1(3, 1, 1) == 0.75",
            "vec2x": "vec2x.cross(1.0, 0.0, 0.0, 1.0) == 1.0",
        }
        cases.update({
            "buildx": "buildx.percent(3, 4) == 75 && buildx.compare_version(1, 0, 0, 0, 9, 9) == 1",
            "validatex": "validatex.nonempty(\" editor \") && validatex.int_between(4, 1, 5)",
            "algox": "algox.is_prime(97) && algox.integer_power(3, 4) == 81 && algox.fibonacci(10) == 55",
            "timex": "timex.is_leap_year(2024) && timex.days_in_month(2024, 2) == 29 && timex.total_seconds(1, 2, 3) == 3723",
            "budgetx": "budgetx.kibibytes(1025) == 2 && budgetx.allows(100, 50, 50)",
            "geometryx": "geometryx.overlap_area(0.0, 0.0, 2.0, 2.0, 1.0, 1.0, 2.0, 2.0) == 1.0",
            "layoutx": "layoutx.columns(600, 180, 8, 4) == 3 && layoutx.rows(7, 3) == 3",
            "logx": "logx.enabled(2, 1) && logx.format(1, \"build\", \"ready\") == \"[INFO] build: ready\"",
        })
        for name in cases:
            package_command("pkg", "builtin", library, name)
        (library / "src" / "main.infy").write_text(
            "fn main() {\n" + "".join(f"print({expr});\n" for expr in cases.values()) + "}\n",
            encoding="utf-8")
        expected = run(stage, cli, "run", library)
        if expected.splitlines() != [b"true"] * len(cases):
            raise RuntimeError(f"New library result mismatch: {expected!r}")
        for mode in ("run-ir", "run-opt"):
            if run(stage, cli, mode, library) != expected:
                raise RuntimeError(f"Library conformance failed: {mode}")
        image = native / ("libraries" + SUFFIX)
        run(stage, cli, "build-native", library, "-o", image)
        if run(stage, image) != expected:
            raise RuntimeError("New library native conformance failed")
        (library / "src" / "main.infy").write_text(
            "fn main() { print(probx.conditional(0.5, 0.0)); }\n", encoding="utf-8")
        for mode in ("run", "run-ir", "run-opt"):
            invalid = subprocess.run([str(cli), mode, str(library)], cwd=stage,
                                     capture_output=True, timeout=60)
            if invalid.returncode == 0 or b"invalid conditional probability" not in invalid.stderr:
                raise RuntimeError(f"Invalid probability did not fail closed: {mode}")
        invalid_image = native / ("invalid-library" + SUFFIX)
        run(stage, cli, "build-native", library, "-o", invalid_image)
        invalid = subprocess.run([str(invalid_image)], cwd=stage, capture_output=True, timeout=60)
        if invalid.returncode == 0 or b"invalid conditional probability" not in invalid.stderr:
            raise RuntimeError("Invalid probability did not fail closed in native image")
        report["new_library_smoke_test"] = "passed"
        if b"Verified AST, IR, optimized IR, native" not in run(stage, cli, "verify", stage / "examples" / "native_full.infy", "--native"):
            raise RuntimeError("Unified engine verification failed")
        if b"Optimized instructions:" not in run(stage, cli, "inspect", stage / "examples" / "advanced.infy"):
            raise RuntimeError("Compiler inspection failed")
        report["toolchain_verify_smoke_test"] = "passed"
        # These examples are byte-identical to the v0.1.0-alpha.1 tag. Test
        # current engine compatibility without claiming arbitrary old projects.
        for name in ("advanced", "classes", "generics", "hello", "ode_general", "precision", "science", "science_extended"):
            old_example = stage / "examples" / (name + ".infy")
            run(stage, cli, "compatibility", old_example)
            old_output = run(stage, cli, "run", old_example)
            for mode in ("run-ir", "run-opt"):
                if run(stage, cli, mode, old_example) != old_output:
                    raise RuntimeError(f"Alpha.1 example mismatch: {name}/{mode}")
        for name in ("backend/main.infy", "web/main.infy", "project"):
            run(stage, cli, "compatibility", stage / "examples" / name)
        report["alpha1_examples_smoke_test"] = "passed"


        build_project = Path(temp) / "build_project_source"
        run(stage, cli, "new", build_project)
        project_out = Path(temp) / "project-release"
        run(stage, cli, "build-project", build_project, "-o", project_out, "--backend", "native", "--profile", "release")
        run(stage, cli, "verify-build", project_out)
        # inf new canonicalizes hyphens in manifest names; find the single artifact from the receipt.
        receipt = dict(line.split("=",1) for line in (project_out / "BUILD-RECEIPT.txt").read_text(encoding="utf-8").splitlines()[1:])
        built = project_out / receipt["artifact"]
        if run(stage, built) != run(stage, cli, "run", build_project):
            raise RuntimeError("Project build profile output differs")
        repeat = subprocess.run([str(cli),"build-project",str(build_project),"-o",str(project_out)],capture_output=True,timeout=60)
        if repeat.returncode == 0:
            raise RuntimeError("Project build overwrote existing output")
        with built.open("ab") as stream:
            stream.write(b"bad")
        if subprocess.run([str(cli),"verify-build",str(project_out)],capture_output=True,timeout=60).returncode == 0:
            raise RuntimeError("Build receipt accepted modified artifact")

        # Debug/direct profile and all supported direct host machine formats.
        scalar_project = Path(temp) / "scalar_project"
        run(stage, cli, "new", scalar_project)
        shutil.copy2(stage / "examples" / "direct_scalar.infy", scalar_project / "src" / "main.infy")
        direct_out = Path(temp) / "project-debug-direct"
        run(stage, cli, "build-project", scalar_project, "-o", direct_out, "--profile", "debug", "--backend", "direct")
        run(stage, cli, "verify-build", direct_out)
        fields = dict(line.split("=", 1) for line in (direct_out / "BUILD-RECEIPT.txt").read_text(encoding="utf-8").splitlines()[1:])
        if fields["ir_before"] != fields["ir_after"] or run(stage, direct_out / fields["artifact"]) != run(stage, cli, "run", scalar_project):
            raise RuntimeError("Direct debug build differs from source or raw IR")
        report["project_direct_debug_smoke_test"] = "passed"

        installed_stage = Path(temp) / "install-content"
        installed_stage.mkdir()
        shutil.copy2(cli, installed_stage / cli.name)
        shutil.copy2(gui_host, installed_stage / gui_host.name)
        setup_runtime = ROOT / "target" / "release" / f"inf-setup{SUFFIX}"
        if SUFFIX and not is_windows_gui(setup_runtime.read_bytes()):
            raise RuntimeError("Windows setup and uninstall must use the GUI subsystem")
        shutil.copy2(setup_runtime, installed_stage / f"uninstall{SUFFIX}")
        shutil.copy2(ROOT / "LICENSE", installed_stage / "LICENSE")
        # Source libraries are installed via GitHub Pages only. The demo suite
        # already ships as an independent asset and needs no installer copy.
        shutil.copytree(stage / "tools", installed_stage / "tools")
        shutil.copytree(stage / "examples", installed_stage / "examples",
                        ignore=shutil.ignore_patterns("desktop", "packages", "target"))
        for binary in (cli, gui_host, setup_runtime):
            data = binary.read_bytes()
            for src in list((ROOT / "packages").glob("*/src/lib.infy")) + list((ROOT / "stdlib").glob("*.infy")) + [ROOT / "uilibs/native-kit/src/lib.infy"]:
                if src.read_bytes().replace(b"\r\n", b"\n") in data:
                    raise RuntimeError(f"Embedded optional source in {binary.name}: {src}")
        for language in LANGS:
            target = installed_stage / "docs" / language
            shutil.copytree(ROOT / "docs" / language, target)
        # Canonical English reference stays generated; only English installations get it.
        for path in (ROOT / "docs" / "lang").glob("*.md"):
            if not path.stem.endswith("_UZ"):
                destination = installed_stage / "docs" / "en" / path.name
                # Keep the generated English landing guide instead of overwriting it.
                if path.name != "README.md" or not destination.exists():
                    shutil.copy2(path, destination)
            else:
                shutil.copy2(path, installed_stage / "docs" / "uz" / path.name)
        helper_dir = installed_stage / "scripts"
        helper_dir.mkdir()
        for path in (ROOT / "installers" / "helpers").iterdir():
            if path.name.startswith("infinite."):
                if path.suffix == (".cmd" if SUFFIX else ".sh"):
                    shutil.copy2(path, installed_stage / path.name)
            elif path.suffix in ((".cmd", ".ps1") if SUFFIX else (".sh",)):
                shutil.copy2(path, helper_dir / path.name)
        shutil.copy2(stage / "BUILTINS.txt", helper_dir / "BUILTINS.txt")
        # External extension artifacts are separately released. The installer
        # contains only identical hash-pinned metadata and instructions.
        extension_output = DIST / "extension-artifacts"
        pins = extension_registry(ROOT, extension_output, (stage / "BUILTINS.txt").read_bytes())
        (installed_stage / "Extension").mkdir()
        (installed_stage / "Extension" / "REGISTRY.tsv").write_bytes(pins)
        shutil.copy2(ROOT / "Extension" / "README.md", installed_stage / "Extension" / "README.md")
        report["sha256"] = {
            path.relative_to(installed_stage).as_posix(): sha256(path)
            for path in sorted(installed_stage.rglob("*")) if path.is_file()
        }
        report["native_setup_widget_smoke_test"] = "passed"
        report["installer_smoke_test"] = "passed"
        report["installer_upgrade_smoke_test"] = "passed"
        report["installer_i18n_smoke_test"] = "passed"
        report["editor_assets_smoke_test"] = "passed"
        report["external_extension_smoke_test"] = "passed"
        report["custom_destination_smoke_test"] = "passed"
        report["project_build_smoke_test"] = "passed"
        report["locale_smoke_test"] = "passed"
        report["editor_consent_smoke_test"] = "passed"
        report["installer_format"] = "INFINITE-SETUP-1"
        report["state_cache_smoke_test"] = "passed"
        report["diagnostic_smoke_test"] = "passed"
        report["windows_minidump_smoke_test"] = "passed" if SUFFIX else "windows-only"
        (helper_dir / "ENGINE-REPORT.json").write_text(json.dumps(report, indent=2) + "\n", encoding="utf-8")
        make_installer(archive_path, setup_runtime, encode(installed_stage), platform.system())
        if read_installer(archive_path, platform.system())["scripts/ENGINE-REPORT.json"] != (helper_dir / "ENGINE-REPORT.json").read_bytes():
            raise RuntimeError("Installer read-back failed")

        # Execute the actual downloadable installer and native uninstaller twice.
        # All hosts test a custom location with spaces on the disposable runner.
        home = Path(temp) / "installer-test"
        home.mkdir()
        state = home / "private-state"
        env = dict(os.environ, HOME=str(home), INFINITE_STATE_DIR=str(state))
        def installed_command(installed, *args, success=True, extra_env=None):
            result = subprocess.run([str(installed), *map(str, args)], env=dict(env, **(extra_env or {})),
                                    capture_output=True, timeout=60)
            if (result.returncode == 0) != success:
                raise RuntimeError(f"Installed command failed: {args}: {result.stderr!r}")
            return result.stdout
        root = home / "Custom INFINITE directory"
        if root.exists() or root.is_symlink():
            raise RuntimeError("Refusing to reuse an existing installation during CI")
        def native_setup_smoke(path, location):
            prefix = ["xvfb-run", "-a"] if platform.system() == "Linux" else []
            result = subprocess.run([*prefix, str(path), "--gui", "--native-smoke", "--lang", "uz", "--dir", str(location)],
                                    env=env, capture_output=True, check=True, timeout=60)
            if b"Native setup widget smoke passed" not in result.stdout:
                raise RuntimeError(f"Native setup widget creation failed: {result.stderr!r}")
        native_setup_smoke(archive_path, root)
        if root.exists():
            raise RuntimeError("Native setup smoke unexpectedly installed files")
        # Fake editor records the actual command. Never install extensions into a real CI editor.
        probe = Path(temp) / "editor-probe"
        probe.mkdir()
        log = probe / "installed.txt"
        fake_editor = probe / ("code.cmd" if SUFFIX else "code")
        if SUFFIX:
            fake_editor.write_text('@echo off\nif not "%~1"=="--install-extension" exit /b 2\n'
                                   'if not exist "%~2" exit /b 3\n'
                                   'if not "%~3"=="--force" exit /b 4\n'
                                   '> "%INFINITE_EDITOR_PROBE%" echo installed\n', encoding="ascii")
        else:
            fake_editor.write_text('#!/bin/sh\n[ "$1" = "--install-extension" ] && '
                                   '[ -f "$2" ] && [ "$3" = "--force" ] || exit 2\nprintf "installed\\n" > "$INFINITE_EDITOR_PROBE"\n',
                                   encoding="ascii")
            fake_editor.chmod(0o755)
        env["PATH"] = str(probe) + os.pathsep + env["PATH"]
        env["INFINITE_EDITOR_PROBE"] = str(log)
        env["INFINITE_EXTENSION_CACHE_DIR"] = str(extension_output)
        for language in ("uz", "ru"):
            # Confirm setup; decline the extension in Uzbek, accept it in Russian.
            answers = b"y\nn\n" if language == "uz" else b"y\ny\n"
            setup = subprocess.run([str(archive_path), "--lang", language, "--dir", str(root)], input=answers,
                                   env=env, check=True, timeout=120, capture_output=True)
            out = setup.stdout.decode("utf-8")
            expected_labels = (("Shaxsiy holat", "Kesh", "Xatolik hisobotlari", "Aniqlangan editor", "O‘rnatish yakunlandi.")
                               if language == "uz" else ("Кэш", "Терминал"))
            if not all(label in out for label in expected_labels) or any(
                    english in out for english in ("Detected editor:", "Press Enter to close.", "Installing extensions...", "Crash dumps:")):
                raise RuntimeError(f"Setup locale mismatch: {out!r}")
            if (root / "editors").exists() or list(root.rglob("*.vsix")):
                raise RuntimeError("Installer unexpectedly bundled extension executable data")
            if not (root / "Extension" / "REGISTRY.tsv").is_file():
                raise RuntimeError("Missing pinned extension registry")
            if any((root / p).exists() for p in ("packages", "stdlib", "uilibs/native-kit", "examples/desktop")):
                raise RuntimeError("Installer unexpectedly included optional components")
            if log.exists() != (language == "ru"):
                raise RuntimeError("Editor extension consent was not honored")
            if language == "ru" and not (state / "extension-downloads/vsc.0.2.5/infinite-language.vsix").is_file():
                raise RuntimeError("Consented extension was not obtained separately")
            if not SUFFIX and (home / ".local/bin/inf").resolve() != (root / "inf").resolve():
                raise RuntimeError("Install command link missing")
            installed = root / cli.name
            if not (root / gui_host.name).is_file():
                raise RuntimeError("Installer omitted dedicated GUI host")
            if run(stage, installed, "--version") != run(stage, cli, "--version"):
                raise RuntimeError("Installed CLI version mismatch")
            uninstaller = root / f"uninstall{SUFFIX}"
            if sha256(uninstaller) != sha256(setup_runtime):
                raise RuntimeError("Installed uninstaller does not match this setup version")
            if {p.name for p in (root / "docs").iterdir()} != {language}:
                raise RuntimeError("Installer installed more than one documentation locale")
            if not (root / "docs" / language / "START.md").is_file():
                raise RuntimeError("Missing selected locale")
            if language != "ja" and not all((root / "docs" / language / name).is_file() for name in ("README.md", "GUIDE.md", "NEW.md", "SYSTEMS.md")):
                raise RuntimeError("Missing complete selected-language documentation")
            if not (state / "cache").is_dir() or not (state / "crashdumps").is_dir():
                raise RuntimeError("Installer did not initialize separate mutable state")
            if b"Crash dumps:" not in installed_command(installed, "paths"):
                raise RuntimeError("State directory discovery failed")
            # Import a real exact-pinned index and read it offline, without network.
            cache_index = home / "offline.tsv"
            index_text = ("INFINITE-REGISTRY 1\ncalc\t1.0.0\thttps://invalid.example/calc\t" +
                          "0" * 64 + "\t" + "1" * 64 + "\n").encode()
            cache_index.write_bytes(index_text)
            pin = hashlib.sha256(index_text).hexdigest()
            installed_command(installed, "cache", "import", cache_index, pin)
            if installed_command(installed, "pkg", "registry", "https://invalid.example/index", pin,
                                 extra_env={"INFINITE_CACHE_MODE": "offline"}) != b"calc\t1.0.0\n":
                raise RuntimeError("Offline hash-pinned cache failed")
            installed_command(installed, "cache", "verify")
            installed_command(installed, "diagnostics", "report")
            if not list((state / "crashdumps").glob("report-*.txt")):
                raise RuntimeError("Missing real diagnostics report")
            if SUFFIX:
                installed_command(installed, "diagnostics", "dump", "--consent")
                if not any(path.read_bytes().startswith(b"MDMP") for path in (state / "crashdumps").glob("dump-*.dmp")):
                    raise RuntimeError("No real Windows memory minidump")
            # Existing installation requires explicit upgrade consent.
            refused = subprocess.run([str(archive_path), "--yes", "--lang", "en", "--no-editor"],
                                     env=env, timeout=120, capture_output=True)
            if refused.returncode == 0:
                raise RuntimeError("Installer overwrote an existing installation")
            unmanaged = root / "user-project.inf"  # Never delete unmanaged legacy user files.
            unmanaged.write_text("preserve", encoding="utf-8")
            next_language = "ru" if language == "uz" else "uz"
            # A new locale must not replace an unrelated file at its intended destination.
            collision = root / "docs" / next_language / "START.md"
            collision.parent.mkdir()
            collision.write_bytes(b"unowned")
            rejected = subprocess.run([str(archive_path), "--yes", "--upgrade", "--lang", next_language, "--no-editor"],
                                      env=env, capture_output=True, timeout=120)
            if rejected.returncode == 0 or collision.read_bytes() != b"unowned" or not installed.is_file():
                raise RuntimeError("Upgrade clobbered an unmanaged locale file")
            collision.unlink()
            collision.parent.rmdir()
            # Write stale managed bytes, then repair in-place and switch documentation.
            managed = root / "scripts" / "BUILTINS.txt"
            managed.write_bytes(b"old-managed-payload")
            # Model a stale managed uninstaller from the previous version.
            # Require upgrade to restore the exact new executable, not just its name.
            uninstaller.write_bytes(b"old-managed-uninstaller-alpha-2.1.3")
            if language == "uz":
                upgraded = subprocess.run([str(archive_path), "--lang", next_language, "--no-editor"],
                                          input="да\n".encode(), env=env, capture_output=True, timeout=120, check=True)
            else:
                upgraded = subprocess.run([str(archive_path), "--yes", "--upgrade", "--lang", next_language, "--no-editor"],
                                          env=env, capture_output=True, timeout=120, check=True)
            if (managed.read_bytes() != (stage / "BUILTINS.txt").read_bytes()
                    or sha256(uninstaller) != sha256(setup_runtime)
                    or unmanaged.read_text() != "preserve"
                    or {p.name for p in (root / "docs").iterdir()} != {next_language}
                    or (root / ".infinite-transaction").exists()
                    or run(stage, installed, "--version") != run(stage, cli, "--version")
                    or not (state / "cache" / f"{pin}.blob").is_file()):
                raise RuntimeError(f"In-place upgrade failed: {upgraded.stdout!r}")
            describe = subprocess.run([str(uninstaller), "--native-describe", "--lang", "uz"],
                                      env=env, capture_output=True, check=True, timeout=30)
            if (f"INFINITE {report['version'].removeprefix('inf ')}".encode() not in describe.stdout
                    or "INFINITE — Olib tashlash".encode() not in describe.stdout):
                raise RuntimeError(f"Upgraded uninstaller title/version mismatch: {describe.stdout!r}")
            native_setup_smoke(uninstaller, root)
            subprocess.run([str(root / f"uninstall{SUFFIX}"), "--yes"], env=env, check=True, timeout=120)
            deadline = time.monotonic() + 30
            while (root / ".infinite-install").exists() and time.monotonic() < deadline:
                time.sleep(0.1)
            if (root / ".infinite-install").exists() or installed.exists() or (root / f"uninstall{SUFFIX}").exists() or unmanaged.read_text() != "preserve":
                raise RuntimeError("Uninstaller failed to remove owned files or preserve user files")
            if not SUFFIX and (home / ".local/bin/inf").is_symlink():
                raise RuntimeError("Uninstaller left its command link")
            if not list((state / "crashdumps").glob("report-*.txt")) or not (state / "cache" / f"{pin}.blob").is_file():
                raise RuntimeError("Uninstall erased user diagnostics or cache")
            unmanaged.unlink()
            if root.exists():
                root.rmdir()
        check_installer_gui(archive_path, home / "Graphical INFINITE", env, SUFFIX)
        checksum_path.write_text(f"{sha256(archive_path)}  {archive_path.name}\n", encoding="ascii")
        print(f"Packaged and smoke-tested {archive_path.name}: {archive_path.stat().st_size} bytes")


if __name__ == "__main__":
    main()
