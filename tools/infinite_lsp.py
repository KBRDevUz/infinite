#!/usr/bin/env python3
"""Small stdio Language Server Protocol implementation for INFINITE.

Single-file semantic diagnostics come from inf check-stdin; completions come
from the live builtin catalog and lexical function/binding names. No code runs.
"""
import argparse
import json
import re
import subprocess
import sys
from urllib.parse import unquote, urlsplit

MAX = 2 * 1024 * 1024
IDENT = re.compile(r"\b(?:fn|class|record|let(?:\s+mut)?)\s+([A-Za-z_][A-Za-z_0-9]*)")
KEYWORDS = "fn let mut move return if else while print class record try catch throw true false int float bool string floats bigint decimal matrix rational complex array".split()


def read_message(stream):
    length = None
    while True:
        line = stream.readline(8192)
        if not line:
            return None
        if line in (b"\r\n", b"\n"):
            break
        if line.lower().startswith(b"content-length:"):
            length = int(line.split(b":", 1)[1].strip())
    if length is None or not 0 < length <= MAX:
        raise ValueError("invalid LSP message length")
    raw = stream.read(length)
    if len(raw) != length:
        raise EOFError("incomplete LSP message")
    return json.loads(raw)


def send_message(stream, message):
    data = json.dumps(message, ensure_ascii=False, separators=(",", ":")).encode("utf-8")
    stream.write(f"Content-Length: {len(data)}\r\n\r\n".encode("ascii") + data)
    stream.flush()


def utf16(text):
    return len(text.encode("utf-16-le")) // 2


def catalog_from(output):
    result = {}
    for line in output.splitlines():
        signature, _, description = line.partition(" — ")
        name = signature.split("(", 1)[0]
        if "(" in signature and name:
            result[name] = (signature, description)
    return result


def diagnostics(compiler, source):
    if len(source.encode("utf-8")) > 1_048_576:
        return [{"range": {"start": {"line": 0, "character": 0}, "end": {"line": 0, "character": 0}},
                 "severity": 1, "source": "infinite", "message": "Source exceeds 1 MiB"}]
    try:
        result = subprocess.run([compiler, "check-stdin"], input=source, text=True, encoding="utf-8",
                                capture_output=True, timeout=5, check=False)
    except (OSError, subprocess.TimeoutExpired) as error:
        return [{"range": {"start": {"line": 0, "character": 0}, "end": {"line": 0, "character": 0}},
                 "severity": 1, "source": "infinite", "message": str(error)}]
    if result.returncode == 0:
        return []
    match = re.search(r"error: (\d+):(\d+): (.*)", result.stderr)
    lines = source.splitlines()
    line = max(0, min(int(match[1]) - 1, len(lines) - 1)) if match and lines else 0
    text = lines[line] if lines else ""
    index = min(max(0, int(match[2]) - 1), len(text)) if match else 0
    return [{"range": {"start": {"line": line, "character": utf16(text[:index])},
                        "end": {"line": line, "character": utf16(text[:index + 1])}},
             "severity": 1, "source": "infinite",
             "message": match[3] if match else result.stderr.strip()[:4096]}]


def completions(source, position, catalog):
    lines = source.split("\n")
    line = max(0, min(position["line"], len(lines) - 1))
    text = lines[line]
    # Convert UTF-16 client character offset to a Python scalar offset.
    offset = units = 0
    for char in text:
        if units >= position["character"]:
            break
        units += 2 if ord(char) > 0xffff else 1
        offset += 1
    prefix = re.search(r"[A-Za-z_0-9.]*$", text[:offset])[0]
    span = {"start": {"line": line, "character": utf16(text[:offset - len(prefix)])},
            "end": {"line": line, "character": utf16(text[:offset])}}
    items = []
    names = dict(catalog)
    names.update({name: (name, "Local declaration (lexical)") for name in IDENT.findall(source)})
    names.update({name: (name, "INFINITE keyword or type") for name in KEYWORDS})
    for name, (signature, description) in sorted(names.items()):
        if name.startswith(prefix):
            items.append({"label": name, "detail": signature, "documentation": description,
                          "kind": 3 if "(" in signature else 6,
                          "textEdit": {"range": span, "newText": name}})
    return items


def supported_document(uri):
    parsed = urlsplit(uri)
    return parsed.scheme != "file" or unquote(parsed.path).endswith((".infy", ".infinite"))


def serve(compiler, inp, out):
    docs = {}
    try:
        catalog = catalog_from(subprocess.run([compiler, "builtins"], text=True, encoding="utf-8",
                                capture_output=True, timeout=5, check=True).stdout)
    except (OSError, subprocess.SubprocessError):
        catalog = {}
    shutdown = False
    while True:
        msg = read_message(inp)
        if msg is None:
            return
        method = msg.get("method", "")
        params = msg.get("params") or {}
        ident = msg.get("id")
        result = None
        if method == "initialize":
            result = {"capabilities": {"positionEncoding": "utf-16", "textDocumentSync": 1,
                      "completionProvider": {"triggerCharacters": ["."]}, "hoverProvider": True},
                      "serverInfo": {"name": "INFINITE Language Server", "version": "0.1"}}
        elif method == "shutdown":
            shutdown = True
        elif method == "exit":
            return
        elif not shutdown and method in ("textDocument/didOpen", "textDocument/didChange"):
            doc = params["textDocument"]
            uri = doc["uri"]
            source = doc["text"] if method.endswith("didOpen") else params["contentChanges"][-1]["text"]
            if supported_document(uri):
                docs[uri] = source
                reports = diagnostics(compiler, source)
            else:
                docs.pop(uri, None)
                reports = [{"range": {"start": {"line": 0, "character": 0},
                                      "end": {"line": 0, "character": 0}},
                            "severity": 1, "source": "infinite",
                            "message": "Source must use .infy or .infinite"}]
            send_message(out, {"jsonrpc": "2.0", "method": "textDocument/publishDiagnostics",
                               "params": {"uri": uri, "diagnostics": reports}})
        elif method == "textDocument/didClose":
            uri = params["textDocument"]["uri"]
            docs.pop(uri, None)
            send_message(out, {"jsonrpc": "2.0", "method": "textDocument/publishDiagnostics",
                               "params": {"uri": uri, "diagnostics": []}})
        elif method == "textDocument/completion":
            uri = params["textDocument"]["uri"]
            result = completions(docs[uri], params["position"], catalog) if uri in docs else []
        elif method == "textDocument/hover":
            source = docs.get(params["textDocument"]["uri"], "")
            lines = source.split("\n")
            pos = params["position"]
            if pos["line"] < len(lines):
                text = lines[pos["line"]]
                for match in re.finditer(r"[A-Za-z_][A-Za-z_0-9.]*", text):
                    if utf16(text[:match.start()]) <= pos["character"] <= utf16(text[:match.end()]):
                        info = catalog.get(match[0])
                        if info:
                            result = {"contents": {"kind": "plaintext", "value": "\n".join(info)}}
                        break
        elif "id" in msg and method not in ("initialized",):
            send_message(out, {"jsonrpc": "2.0", "id": ident,
                               "error": {"code": -32601, "message": "Method not implemented"}})
            continue
        if "id" in msg:
            send_message(out, {"jsonrpc": "2.0", "id": ident, "result": result})


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--inf", default="inf")
    args = parser.parse_args()
    serve(args.inf, sys.stdin.buffer, sys.stdout.buffer)
