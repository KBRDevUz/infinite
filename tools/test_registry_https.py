"""Controlled Linux integration test: real TLS, registry and package bytes.

No remote Internet service or third-party publisher is needed.
"""
from functools import partial
import hashlib
from http.server import SimpleHTTPRequestHandler, ThreadingHTTPServer
import os
from pathlib import Path
import ssl
import subprocess
import tempfile
import threading


def sha(data):
    return hashlib.sha256(data).hexdigest()


class QuietHandler(SimpleHTTPRequestHandler):
    def log_message(self, *_args):
        pass


def check(cli):
    cli = Path(cli).resolve()
    with tempfile.TemporaryDirectory(prefix="inf-https-registry-") as directory:
        root = Path(directory)
        web = root / "web"
        web.mkdir()
        cert = root / "cert.pem"
        key = root / "key.pem"
        subprocess.run(["openssl", "req", "-x509", "-newkey", "rsa:2048", "-nodes",
                        "-keyout", str(key), "-out", str(cert), "-days", "1",
                        "-subj", "/CN=localhost", "-addext", "subjectAltName=IP:127.0.0.1"],
                       capture_output=True, check=True, timeout=30)
        server = ThreadingHTTPServer(("127.0.0.1", 0), partial(QuietHandler, directory=str(web)))
        context = ssl.SSLContext(ssl.PROTOCOL_TLS_SERVER)
        context.load_cert_chain(cert, key)
        server.socket = context.wrap_socket(server.socket, server_side=True)
        base = f"https://127.0.0.1:{server.server_port}"
        rows = []
        for version, value in [("1.0.0", 7), ("2.0.0", 9)]:
            package = web / version
            (package / "src").mkdir(parents=True)
            manifest = (f'[package]\nname = "calc"\nversion = "{version}"\nkind = "lib"\nentry = "src/lib.infinite"\n').encode()
            source = f"fn value() -> int {{ return {value}; }}\n".encode()
            (package / "inf.toml").write_bytes(manifest)
            (package / "src" / "lib.infinite").write_bytes(source)
            rows.append("\t".join(["calc", version, f"{base}/{version}", sha(manifest), sha(source)]))
        index = ("INFINITE-REGISTRY 1\n" + "\n".join(rows) + "\n").encode()
        (web / "registry.tsv").write_bytes(index)
        catalog_args = [f"{base}/registry.tsv", sha(index)]
        env = dict(os.environ, SSL_CERT_FILE=str(cert), CURL_CA_BUNDLE=str(cert),
                   NO_PROXY="127.0.0.1", no_proxy="127.0.0.1",
                   INFINITE_STATE_DIR=str(root / "private-state"), INFINITE_CACHE_MODE="refresh")
        # A deliberately mismatched pin must fail even though TLS succeeds.
        app = root / "app"

        def invoke(*args, success=True):
            result = subprocess.run([str(cli), *map(str, args)], env=env, capture_output=True, timeout=60)
            if (result.returncode == 0) != success:
                raise RuntimeError(f"Unexpected CLI result: {args!r}: {result.stderr.decode(errors='replace')}")
            return result.stdout

        thread = threading.Thread(target=server.serve_forever, daemon=True)
        thread.start()
        try:
            invoke("pkg", "registry", catalog_args[0], "0" * 64, success=False)
            assert invoke("pkg", "registry", *catalog_args) == b"calc\t1.0.0\ncalc\t2.0.0\n"
            invoke("new", app)
            invoke("pkg", "fetch", app, "calc", *catalog_args, "calc", "1.0.0")
            (app / "src" / "main.infy").write_text("fn main(){print(calc.value());}\n", encoding="utf-8")
            assert invoke("run-opt", app) == b"7\n"
            manifest = (app / "inf.toml").read_bytes()
            lock = (app / "inf.lock").read_bytes()
            second = web / "2.0.0" / "src" / "lib.infinite"
            original = second.read_bytes()
            second.write_bytes(b"fn value()->int {return 99;}\n")
            invoke("pkg", "fetch-update", app, "calc", *catalog_args, "calc", "2.0.0", success=False)
            assert (app / "inf.toml").read_bytes() == manifest and (app / "inf.lock").read_bytes() == lock
            assert invoke("run-opt", app) == b"7\n"
            second.write_bytes(original)
            invoke("pkg", "fetch-update", app, "calc", *catalog_args, "calc", "2.0.0")
            assert invoke("run-opt", app) == b"9\n"
        finally:
            server.shutdown()
            server.server_close()
            thread.join(timeout=5)
        # Real transport is now gone. All three bytes must come from matching pins.
        env["INFINITE_CACHE_MODE"] = "offline"
        offline = root / "offline"
        invoke("new", offline)
        invoke("pkg", "fetch", offline, "calc", *catalog_args, "calc", "2.0.0")
        (offline / "src" / "main.infy").write_text("fn main(){print(calc.value());}\n", encoding="utf-8")
        assert invoke("run-opt", offline) == b"9\n"
        (root / "private-state" / "cache" / f"{sha(index)}.blob").write_bytes(b"tampered")
        invoke("pkg", "registry", *catalog_args, success=False)
    print("Real HTTPS registry pin, package installation, tamper rejection, update, offline cache and corrupt-cache rejection passed")


if __name__ == "__main__":
    import sys
    check(sys.argv[1])
