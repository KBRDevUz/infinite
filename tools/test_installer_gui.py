"""Exercise the packaged graphical installer control API without opening an OS browser."""
import json
from pathlib import Path
import queue
import subprocess
import threading
import time
from urllib.error import HTTPError
from urllib.request import Request, urlopen


def wizard(executable, root, env, expected_mode, language):
    proc = subprocess.Popen(
        [str(executable), "--gui", "--no-open", "--lang", language, "--dir", str(root)],
        env=env, stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True,
        encoding="utf-8", errors="replace",
    )
    lines = queue.Queue()
    threading.Thread(target=lambda: lines.put(proc.stdout.readline()), daemon=True).start()
    origin = token = None
    try:
        line = lines.get(timeout=35).strip()
        if not line.startswith("http://127.0.0.1:") or "#" not in line:
            detail = proc.stderr.read(4096) if proc.poll() is not None else "process has not exited"
            raise RuntimeError(f"Graphical installer failed to open its local control endpoint ({proc.poll()}): {detail}")
        origin, token = line.split("#", 1)
        if len(token) != 64:
            raise RuntimeError("Invalid graphical installer capability")

        def request(path, body=None, authorized=True):
            headers = {"Authorization": "Bearer " + token} if authorized else {}
            data = body.encode("utf-8") if body is not None else None
            with urlopen(Request(origin.rstrip("/") + path, data=data, headers=headers), timeout=15) as res:
                return res.read()

        try:
            request("/config", authorized=False)
            raise RuntimeError("Unauthenticated graphical setup state was exposed")
        except HTTPError as exc:
            if exc.code != 401:
                raise
        if b'INFINITE Setup' not in request("/", authorized=False):
            raise RuntimeError("Graphical setup HTML was not served")
        if request("/infinite.css", authorized=False) != (Path(__file__).resolve().parents[1] / "uilibs/infinite.css").read_bytes():
            raise RuntimeError("Setup does not embed the exact INFINITE UI stylesheet")
        assets = Path(__file__).resolve().parents[1] / "page/assets/brands"
        for brand in ("vscode", "cursor", "vscodium", "sublimetext", "vim", "neovim", "emacs", "notepadplusplus"):
            if request(f"/brand/{brand}.svg", authorized=False) != (assets / f"editor-{brand}.svg").read_bytes():
                raise RuntimeError(f"Incorrect bundled editor logo: {brand}")
        if b"Devicon" not in request("/brand/licenses", authorized=False):
            raise RuntimeError("Editor logo attribution missing")
        config = json.loads(request("/config"))
        if config["lang"] != language or config["mode"] != expected_mode:
            raise RuntimeError(f"Unexpected graphical setup state: {config}")
        if len(config["languages"]) != 11:
            raise RuntimeError("Incomplete graphical installer language list")
        status = json.loads(request("/status"))
        if status["status"] != "idle":
            raise RuntimeError("Setup ran without user confirmation")
        config = json.loads(request("/inspect", language + "\n" + config["root"]))
        # A wrong operation must be rejected without mutating disk.
        try:
            request("/start", "\n".join([language, "blocked", config["root"], ""]))
            raise RuntimeError("Graphical wizard accepted an invalid action")
        except HTTPError as exc:
            if exc.code != 400:
                raise
        request("/start", "\n".join([language, expected_mode, config["root"], ""]))
        deadline = time.monotonic() + 150
        while time.monotonic() < deadline:
            status = json.loads(request("/status"))
            if status["status"] == "success":
                request("/close", "")
                origin = None
                proc.wait(timeout=20)
                return
            if status["status"] == "error":
                raise RuntimeError(f"Graphical setup failed: {status['log']}")
            time.sleep(.25)
        raise TimeoutError("Graphical installer transaction timed out")
    finally:
        if origin and token:
            try:
                urlopen(Request(origin.rstrip("/") + "/close", data=b"", headers={"Authorization": "Bearer " + token}), timeout=2).close()
            except Exception:
                pass
        if proc.poll() is None:
            proc.kill()
            proc.wait(timeout=10)
        proc.stdout.close()
        proc.stderr.close()


def check(setup, root, env, suffix):
    root = Path(root)
    wizard(setup, root, env, "install", "uz")
    if {p.name for p in (root / "docs").iterdir()} != {"uz"}:
        raise RuntimeError("Graphical setup installed incorrect documentation locales")
    user = root / "personal.txt"
    user.write_text("preserve", encoding="utf-8")
    wizard(setup, root, env, "upgrade", "ru")
    if {p.name for p in (root / "docs").iterdir()} != {"ru"} or user.read_text() != "preserve":
        raise RuntimeError("Graphical upgrade did not preserve personal files or locale")
    wizard(root / f"uninstall{suffix}", root, env, "remove", "ru")
    if (root / ".infinite-install").exists() or (root / f"inf{suffix}").exists() or user.read_text() != "preserve":
        raise RuntimeError("Graphical uninstall did not preserve personal files")
    user.unlink()
    root.rmdir()
