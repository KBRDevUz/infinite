"""Optional trusted local desktop hosts. No embedded guest eval or public URLs."""
import json
import os
import re
import sys
import urllib.error
import urllib.request

MAX_RESPONSE = 262_144


class NoRedirect(urllib.request.HTTPRedirectHandler):
    def redirect_request(self, req, fp, code, msg, headers, newurl):
        return None


def client(port, token):
    if not 1 <= port <= 65535 or not re.fullmatch(r"[A-Za-z0-9_-]{32,128}", token):
        raise ValueError("invalid local UI port or token")
    base = f"http://127.0.0.1:{port}"
    opener = urllib.request.build_opener(urllib.request.ProxyHandler({}), NoRedirect())

    def request(action=None, value=None):
        path = "/state"
        body = None
        if action is not None:
            if not re.fullmatch(r"[A-Za-z0-9_]{1,64}", action):
                raise ValueError("invalid UI event identifier")
            path = "/event/" + action
            body = value.encode("utf-8")
            if len(body) > 4096:
                raise ValueError("event input too long")
        headers = {"Authorization": "Bearer " + token, "Content-Type": "text/plain;charset=UTF-8"}
        with opener.open(urllib.request.Request(base + path, data=body, headers=headers), timeout=4) as res:
            data = res.read(MAX_RESPONSE + 1)
            if len(data) > MAX_RESPONSE:
                raise ValueError("UI response too large")
            text = data.decode("utf-8")
            if res.headers.get_content_type() == "application/json":
                return json.loads(text)
            return {"kind": "text", "text": text, "input": "", "children": []}
    return base, request


def tkinter_window(request):
    import tkinter as tk
    from tkinter import ttk
    root = tk.Tk()
    root.title("INFINITE")
    root.geometry("720x540")
    root.minsize(360, 260)
    main = ttk.Frame(root, padding=16)
    main.pack(fill="both", expand=True)
    status = tk.StringVar(value="Ready")
    ttk.Label(root, textvariable=status).pack(side="bottom", fill="x", padx=16, pady=8)

    def refresh(action=None, value=None):
        try:
            tree = request(action, value)
            for widget in main.winfo_children():
                widget.destroy()
            draw(main, tree, 0).pack(fill="both", expand=True)
            status.set("Ready")
        except Exception as exc:
            status.set(str(exc))

    def draw(parent, node, depth):
        if depth > 8 or not isinstance(node, dict):
            raise ValueError("invalid component")
        kind, text = node["kind"], node.get("text", "")
        if kind in ("row", "column", "grid", "card", "toolbar", "navigation", "list", "panel"):
            frame = ttk.LabelFrame(parent, padding=8) if kind in ("card", "panel", "toolbar", "navigation") else ttk.Frame(parent, padding=4)
            children = node.get("children", [])
            if not isinstance(children, list) or len(children) > 128:
                raise ValueError("invalid children")
            for index, child in enumerate(children):
                widget = draw(frame, child, depth + 1)
                if kind == "grid":
                    frame.columnconfigure(index % 2, weight=1)
                    widget.grid(row=index // 2, column=index % 2, sticky="nsew", padx=4, pady=4)
                else:
                    widget.pack(side="left" if kind in ("row", "toolbar", "navigation") else "top",
                                fill="both" if kind in ("row", "toolbar", "navigation") else "x", expand=kind in ("row", "toolbar", "navigation"), padx=4, pady=4)
            return frame
        if kind in ("heading", "text", "badge", "caption", "callout", "code", "list-item"):
            return ttk.Label(parent, text=text, wraplength=520)
        if kind == "spacer":
            return ttk.Frame(parent, height=16)
        if kind == "divider":
            return ttk.Separator(parent)
        if kind == "progress":
            return ttk.Progressbar(parent, maximum=100, value=int(text), mode="determinate")
        if kind == "button":
            event, _ = node["input"].split(":", 1)
            return ttk.Button(parent, text=text, command=lambda: refresh(event, "true"))
        if kind in ("action","timed-input","input","checkbox","switch","select","slider","number","password","date","time","color"):
            event, typ = node["input"].split(":", 1)
            frame = ttk.Frame(parent)
            ttk.Label(frame, text=text).pack(anchor="w")
            value = tk.StringVar(value=node.get("value") or ("true" if typ == "bool" else ""))
            if kind in ("checkbox", "switch"):
                field = ttk.Checkbutton(frame, variable=value, onvalue="true", offvalue="false")
            elif kind == "select":
                field = ttk.Combobox(frame, state="readonly", values=node["options"], textvariable=value)
            elif kind == "number":
                field = ttk.Spinbox(frame, from_=0, to=100, textvariable=value)
            elif kind == "slider":
                value = tk.IntVar(value=int(value.get()))
                field = tk.Scale(frame, from_=0, to=100, orient="horizontal", variable=value)
            elif typ == "bool":
                field = ttk.Combobox(frame, state="readonly", values=("true", "false"), textvariable=value)
            else:
                field = ttk.Entry(frame, textvariable=value, show="*" if kind=="password" else "")
            field.pack(side="left", fill="x", expand=True)
            import time
            started = time.monotonic()
            def submit():
                prefix = f"{min(99999999, max(1, round((time.monotonic() - started) * 1000))):08d}" if kind == "timed-input" else ""
                refresh(event, prefix + str(value.get()))
            ttk.Button(frame, text="Apply", command=submit).pack(side="right", padx=4)
            return frame
        raise ValueError("unknown component")

    refresh()
    root.mainloop()


def main():
    if len(sys.argv) != 3:
        raise ValueError("expected mode and port")
    mode, port = sys.argv[1], int(sys.argv[2])
    token = os.environ.pop("INFINITE_UI_ACCESS_TOKEN", "")
    base, request = client(port, token)
    if mode == "tk":
        tkinter_window(request)
    elif mode == "webview":
        # Optional explicitly installed pywebview uses the platform webview.
        # No js_api, no privileged Python object, no token embedded in URL.
        import webview
        webview.create_window("INFINITE", base, width=900, height=650, min_size=(360, 260))
        webview.start(debug=False, private_mode=True)
    else:
        raise ValueError("unsupported desktop mode")


if __name__ == "__main__":
    main()
