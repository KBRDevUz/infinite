"""Smoke-test real packaged CLI + stdio LSP protocol (no VS Code GUI needed)."""
import io
from pathlib import Path
import subprocess
import sys

from infinite_lsp import read_message, send_message


def check(cli):
    uri = "file:///smoke.infy"
    document = {"uri": uri}
    messages = [
        {"id": 1, "method": "initialize", "params": {}},
        {"method": "textDocument/didOpen", "params": {"textDocument": {"uri": uri, "text": "fn main(){print(unknown);}"}}},
        {"method": "textDocument/didChange", "params": {"textDocument": document, "contentChanges": [{"text": "fn main(){print(math.sqrt(4.0));}"}]}},
        {"id": 2, "method": "textDocument/completion", "params": {"textDocument": document, "position": {"line": 0, "character": 21}}},
        {"method": "textDocument/didOpen", "params": {"textDocument": {"uri": "file:///smoke.infinite", "text": "fn main(){print(42);}"}}},
        {"method": "textDocument/didOpen", "params": {"textDocument": {"uri": "file:///smoke.inf", "text": "fn main(){print(42);}"}}},
        {"id": 4, "method": "textDocument/completion", "params": {"textDocument": {"uri": "file:///smoke.inf"}, "position": {"line": 0, "character": 0}}},
        {"id": 3, "method": "shutdown"},
        {"method": "exit"},
    ]
    data = io.BytesIO()
    for message in messages:
        send_message(data, {"jsonrpc": "2.0", **message})
    result = subprocess.run([sys.executable, str(Path(__file__).with_name("infinite_lsp.py")), "--inf", str(cli)],
                            input=data.getvalue(), capture_output=True, timeout=30, check=True)
    stream = io.BytesIO(result.stdout)
    responses = []
    while (message := read_message(stream)) is not None:
        responses.append(message)
    reports = [r["params"]["diagnostics"] for r in responses if r.get("method") == "textDocument/publishDiagnostics"]
    assert len(reports) == 4 and reports[0] and not reports[1] and not reports[2], responses
    assert reports[3] and ".infinite" in reports[3][0]["message"], responses
    assert next(r["result"] for r in responses if r.get("id") == 4) == []
    completion = next(r["result"] for r in responses if r.get("id") == 2)
    assert any(item["label"] == "math.sqrt" for item in completion), responses
    assert any(r.get("id") == 1 and "capabilities" in r["result"] for r in responses)
    print("LSP initialization, real diagnostics and builtin completions passed")


if __name__ == "__main__":
    check(Path(sys.argv[1]).resolve())
