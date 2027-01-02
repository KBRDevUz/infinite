"""Generate and test the standalone, native INFINITE UI Lab.

The catalog remains the source of truth: no inert gallery slots, browser,
Python or Rust compiler is needed by the resulting executable.
"""
import argparse
from collections import deque
import hashlib
import json
import os
from pathlib import Path
import re
import subprocess
import tempfile

ROOT = Path(__file__).resolve().parents[1]
SAMPLES = ROOT / "uilibs/native-samples"
APP = ROOT / "examples/uilab"
ASSET = "uilab.exe"
REPORT = "uilab-report.json"
CONTROLS = "action|button|checkbox|switch|select|slider|password|timed-input|date|color|time|number|input"


def require(value, message):
    if not value:
        raise RuntimeError(message)


def quote(value):
    return json.dumps(value, ensure_ascii=False)


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def tree(*nodes):
    return "\n".join(("INFINITE-UI 1", *nodes))


def button(id, style="secondary"):
    return f"button\t{id}\t{style}"


def categories():
    # The canonical website inventory determines order, not a duplicate list.
    source = (ROOT / "tools/portal-catalog.mjs").read_text(encoding="utf-8")
    groups = re.findall(r"\{slug:'([^']+)',icon:'[^']+',keys:\[([^]]*)\]\}", source)
    return [(slug.replace("-", " ").title(), re.findall(r"'([^']+)'", keys))
            for slug, keys in groups if keys]


def samples():
    catalog = json.loads((SAMPLES / "catalog.json").read_text(encoding="utf-8"))
    groups = categories()
    require([key for _, keys in groups for key in keys] == list(catalog),
            "UI Lab must include each canonical catalog entry exactly once")
    require(len(catalog) == 52, "Expected 52 catalog entries; update acceptance coverage on change")
    result = []
    for category, keys in groups:
        for key in keys:
            entry = catalog[key]
            require(entry.get("path") == key, f"No native implementation: {key}")
            folder = SAMPLES / key
            source = (folder / "main.infy").read_text(encoding="utf-8")
            lines = (folder / "ui/native.conf").read_text(encoding="utf-8").splitlines()
            config = [line.split("\t") for line in lines]
            state = [line[1:] for line in config if line[0] == "state"]
            title = [line[1] for line in config if line[0] == "title"]
            events = [line[1:] for line in config if line[0] == "event"]
            require(len(state) == len(title) == 1 and len(state[0]) == 2
                    and state[0][0] in ("string", "int")
                    and ["view", "view"] in config, f"Unsupported sample config: {key}")
            require(len({row[0] for row in events}) == len(events)
                    and all(len(row) == 4 for row in events), f"Invalid events: {key}")
            result.append({"key": key, "category": category, "title": title[0],
                           "route": f"p{len(result)+1:02d}", "type": state[0][0],
                           "initial": state[0][1], "events": events, "source": source,
                           "note": entry.get("note", ""), "support": entry["support"]})
    require(len({(s["category"], s["title"]) for s in result}) == len(result),
            "Duplicate component titles within a category")
    return result


def namespace(sample):
    prefix = sample["route"] + "_"
    source, count = re.subn(r"(?m)^fn main\s*\(\s*\)\s*\{\s*\}\s*$", "", sample["source"])
    require(count == 1, f"Expected exactly one empty main: {sample['key']}")
    names = set(re.findall(r"\bfn\s+([A-Za-z_]\w*)\s*\(", source))
    event_ids = {event[0] for event in sample["events"]}
    require("view" in names and all(event[1] in names for event in sample["events"]),
            f"Missing event implementation: {sample['key']}")
    # Only rewrite function identifiers (not qualified builtins or strings)
    # and event IDs in declarative UI string literals. This keeps sample logic
    # intact, including field IDs used as ordinary program state.
    pattern = re.compile(r'//[^\r\n]*|"(?:[^"\\\n]|\\.)*"|(?<![.\w])([A-Za-z_]\w*)(?=\s*\()')
    actions = re.compile(rf"(^|\n)({CONTROLS})\t([A-Za-z_]\w*)(?=\t|\n|$)")
    def replace(match):
        token = match.group()
        if token.startswith("//"):
            return token
        if token.startswith('"'):
            value = json.loads(token)
            def action(item):
                require(item[3] in event_ids, f"Undeclared {sample['key']} UI action {item[3]}")
                return item[1] + item[2] + "\t" + prefix + item[3]
            new = actions.sub(action, value)
            return quote(new) if new != value else token
        return prefix + token if token in names else token
    return pattern.sub(replace, source).strip()


def generate():
    pages = samples()
    groups = list(dict.fromkeys(page["category"] for page in pages))
    config = ["INFINITE-NATIVE 1", "state\tstring\t000" + groups[0], "view\tview",
              "title\tINFINITE UI Lab", "width\t780", "theme\tdark", "padding\t12",
              "gap\t8", "radius\t8", "font-size\t15", "heading-size\t20", "control-height\t44",
              "event\tlab_category\tlab_category\tstring\tCategory",
              "event\tlab_open\tlab_open\tstring\tComponent",
              "event\tlab_home\tlab_home\tbool\tCatalog",
              "event\tlab_prev\tlab_prev\tbool\tPrevious",
              "event\tlab_next\tlab_next\tbool\tNext",
              "event\tlab_reset\tlab_reset\tbool\tReset"]
    code = ["// Generated from the canonical UI Kit by tools/uilab.py. Do not edit.",
            "// The application and all component state transitions run in INFINITE.",
            'fn lab_route(s: string) -> string { return text.slice(s, 0, 3); }',
            'fn lab_payload(s: string) -> string { return text.slice(s, 3, text.len(s)); }']
    initial, home, nav, opens, views = [], [], [], [], []
    modules = {f"components{i}": [] for i in range(1, 5)}
    for category in groups:
        options = [p["title"] for p in pages if p["category"] == category]
        require(len(options) <= 19 and len(groups) <= 20, "Native selector option limit")
        page = tree("heading\tINFINITE UI Lab", "caption\t52 native component groups · UI Kit",
                    "\t".join(("select", "lab_category", category, *groups)),
                    "\t".join(("select", "lab_open", "Choose component", "Choose component", *options)),
                    "callout\tSelect a component to exercise its real native controls.",
                    "caption\tEach component resets when you leave it.")
        views.append(f"    if s == {quote('000'+category)} {{ return {quote(page)}; }}")
        nav.append(f"    if v == {quote(category)} {{ return {quote('000'+category)}; }}")
    for index, page in enumerate(pages):
        r, p = page["route"], page["route"] + "_"
        module = f"components{index // 13 + 1}"
        modules[module].append(namespace(page))
        initial.append(f"    if r == {quote(r)} {{ return {quote(r+page['initial'])}; }}")
        home.append(f"    if r == {quote(r)} {{ return {quote('000'+page['category'])}; }}")
        opens.append(f"    if s == {quote('000'+page['category'])} {{ if v == {quote(page['title'])} {{ return lab_initial({quote(r)}); }} }}")
        state = "lab_payload(s)" if page["type"] == "string" else "convert.parse_int(lab_payload(s))"
        header = tree("toolbar", button("lab_home", "ghost"), button("lab_prev", "outline"),
                      button("lab_next", "outline"), button("lab_reset", "ghost"), "end",
                      f"caption\t{index+1} / {len(pages)} · {page['category']} · {page['title']}") + "\n"
        # Keep the original validated tree exactly, including controls and state.
        views.append(f"    if r == {quote(r)} {{ let body = {module}.{p}view({state}); return {quote(header)} + text.slice(body, {len('INFINITE-UI 1'+chr(10))}, text.len(body)); }}")
        for event, handler, kind, label in page["events"]:
            wrapper = p + "dispatch_" + event
            config.append("\t".join(("event", p+event, wrapper, kind, label)))
            call = f"{module}.{p}{handler}({state}, v)"
            value = call if page["type"] == "string" else f"convert.int_string({call})"
            code.append(f"fn {wrapper}(s: string, v: {kind}) -> string {{ if lab_route(s) == {quote(r)} {{ return {quote(r)} + {value}; }} return s; }}")
    code.extend(["fn lab_initial(r: string) -> string {", *initial, f"    return {quote('000'+groups[0])};", "}",
                 "fn lab_category(s: string, v: string) -> string { if lab_route(s) == \"000\" {", *nav, "    } return s; }",
                 "fn lab_open(s: string, v: string) -> string {", *opens, "    return s;", "}",
                 "fn lab_home(s: string, v: bool) -> string { let r = lab_route(s);", *home, "    return s;", "}",
                 "fn lab_prev(s: string, v: bool) -> string { let r = lab_route(s);",
                 *(f"    if r == {quote(page['route'])} {{ return lab_initial({quote(pages[(i-1)%len(pages)]['route'])}); }}" for i,page in enumerate(pages)), "    return s;", "}",
                 "fn lab_next(s: string, v: bool) -> string { let r = lab_route(s);",
                 *(f"    if r == {quote(page['route'])} {{ return lab_initial({quote(pages[(i+1)%len(pages)]['route'])}); }}" for i,page in enumerate(pages)), "    return s;", "}",
                 "fn lab_reset(s: string, v: bool) -> string { if lab_route(s) == \"000\" { return s; } return lab_initial(lab_route(s)); }",
                 "fn view(s: string) -> string { let r = lab_route(s);", *views,
                 f"    return {quote(tree('heading'+chr(9)+'INFINITE UI Lab','text'+chr(9)+'Open the catalog.'))};", "}", "fn main() {}", ""])
    conf = "\n".join(config) + "\n"
    require(len(config) < 256 and len(conf.encode("utf-8")) <= 32768, "Native manifest budget")
    def manifest(name, kind, entry, deps=()):
        return (f'[package]\nname = "{name}"\nversion = "0.1.0"\nkind = "{kind}"\n'
                f'entry = "{entry}"\n\n[dependencies]\n' +
                "".join(f'{dep} = "modules/{dep}"\n' for dep in deps))
    result = {"main.infinite": "\n".join(code), "ui/native.conf": conf,
              "inf.toml": manifest("uilab", "bin", "main.infinite", modules)}
    for module, functions in modules.items():
        result[f"modules/{module}/inf.toml"] = manifest(module, "lib", "lib.infinite")
        result[f"modules/{module}/lib.infinite"] = "\n\n".join(functions) + "\n"
    def hash_text(value):
        return hashlib.sha256(value.encode("utf-8")).hexdigest()
    lines = ["INFINITE-LOCK 1", f"root uilab 0.1.0 {hash_text(result['inf.toml'])}"]
    for module in modules:
        conf = result[f"modules/{module}/inf.toml"]
        source = result[f"modules/{module}/lib.infinite"]
        lines.append(f"package {module} {module} 0.1.0 {hash_text(conf)} {hash_text(source)}")
    result["inf.lock"] = "\n".join(lines) + "\n"
    return result


def write_generated(check):
    for filename, content in generate().items():
        path = APP / filename
        if check:
            require(path.read_text(encoding="utf-8") == content, f"Stale generated source: {path}")
        else:
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(content, encoding="utf-8", newline="\n")


def run(*args, env=None):
    result = subprocess.run([str(a) for a in args], capture_output=True, timeout=180, env=env)
    require(result.returncode == 0, f"{args}: {result.stderr.decode('utf-8', errors='replace')}")
    return result.stdout.decode("utf-8")


def get_tree(app, pairs=()):
    return json.loads(run(app, "--events-tree", *pairs) if pairs else run(app, "--tree"))


def controls(node):
    if node.get("input"):
        yield node
    for child in node.get("children", []):
        yield from controls(child)


def input_for(node):
    kind, value = node["kind"], node["value"]
    ty = node["input"].split(":", 1)[1]
    if kind == "select":
        return next((option for option in node["options"] if option != value), value)
    if kind in ("checkbox", "switch"):
        return "false" if value == "true" else "true"
    if kind == "date":
        return "2027-01-02"
    if kind == "time":
        return "13:45"
    if kind == "color":
        return "#4488cc"
    if kind == "timed-input":
        return "00060000UILab"
    if ty == "bool":
        return "true"
    if ty in ("int", "float"):
        return "75" if value != "75" else "25"
    return "CSS" if value != "CSS" else "UILab"


def compare(actual, expected, page):
    # First two children are the real lab toolbar and catalog breadcrumb.
    require(actual["children"][0]["kind"] == "toolbar" and
            page["title"] in actual["children"][1]["text"], f"Navigation mismatch: {page['key']}")
    def normalize(node):
        out = dict(node)
        if out["input"]:
            require(out["input"].startswith(page["route"]+"_"), "Non-isolated sample event")
            out["input"] = out["input"][len(page["route"])+1:]
        out["children"] = [normalize(child) for child in out["children"]]
        return out
    require([normalize(child) for child in actual["children"][2:]] == expected["children"],
            f"Native tree or event result differs from standalone sample: {page['key']}")


def build(cli, dist):
    from desktop_examples import verify_binary
    require(os.name == "nt", "The downloadable uilab.exe must be built on Windows")
    require(os.environ.get("GITHUB_SHA"), "Build on an exact GitHub candidate")
    write_generated(True)
    dist.mkdir(parents=True, exist_ok=True)
    lab = dist / ASSET
    require(not lab.exists(), "Refusing to overwrite an existing uilab.exe")
    env = dict(os.environ, PATH="", CARGO="unavailable-cargo", RUSTC="unavailable-rustc")
    result = run(cli, "build", APP, "-o", lab, "--engine", "infinite", "--ui", "native", env=env)
    require("no rustc" in result and lab.is_file(), "Expected INFINITE standalone build")
    verify_binary(lab.read_bytes(), "Windows", ".exe", ASSET)
    require("Native widget smoke passed" in run(lab, "--smoke"), "Catalog window did not open")
    report = {"version": run(cli, "--version").strip(), "commit": os.environ["GITHUB_SHA"],
              "engine": "infinite", "ui": "native", "asset": ASSET, "sha256": digest(lab), "pages": {}}
    with tempfile.TemporaryDirectory(prefix="infinite-uilab-") as work:
        for page in samples():
            name = page["key"]
            standalone = Path(work) / (name+".exe")
            require("no rustc" in run(cli, "build", SAMPLES/name/"main.infy", "-o", standalone,
                                       "--engine", "infinite", "--ui", "native", env=env), name)
            route = ("lab_category", page["category"], "lab_open", page["title"])
            expected = get_tree(standalone)
            compare(get_tree(lab, route), expected, page)
            seen, queue = set(), deque([((), expected)])
            # Test every initially visible action, then newly revealed actions
            # (e.g. modal confirm, expanded menus) one level deeper.
            while queue:
                pairs, current = queue.popleft()
                for node in controls(current):
                    event = node["input"].split(":", 1)[0]
                    if event in seen:
                        continue
                    seen.add(event)
                    value = input_for(node)
                    sequence = (*pairs, event, value)
                    reference = get_tree(standalone, sequence)
                    namespaced = tuple(page["route"]+"_"+x if i%2 == 0 else x for i,x in enumerate(sequence))
                    compare(get_tree(lab, (*route, *namespaced)), reference, page)
                    if len(pairs) == 0:
                        queue.append((sequence, reference))
            compare(get_tree(lab, (*route, "lab_reset", "true")), expected, page)
            require("Native widget smoke passed" in run(lab, "--smoke-events", *route),
                    f"Real Windows widget smoke failed: {name}")
            report["pages"][name] = {"tree": "passed", "events": sorted(seen), "widget": "passed",
                                     "support": page["support"]}
            print(f"Verified {name}: {len(seen)} actions, source parity, native widget", flush=True)
            standalone.unlink()
    require(len(report["pages"]) == 52, "Incomplete application QA")
    (dist/REPORT).write_text(json.dumps(report, indent=2)+"\n", encoding="utf-8")
    for name in (ASSET, REPORT):
        (dist/(name+".sha256")).write_text(f"{digest(dist/name)}  {name}\n", encoding="ascii")
    verify(dist, report["version"].removeprefix("inf "), report["commit"])


def verify(directory, version, commit):
    from desktop_examples import verify_binary
    report = json.loads((directory/REPORT).read_text(encoding="utf-8"))
    require(report["version"] == f"inf {version}" and report["commit"] == commit and
            report["engine"] == "infinite" and report["ui"] == "native" and report["asset"] == ASSET,
            "UI Lab not built from exact release candidate")
    require(report["sha256"] == digest(directory/ASSET), "UI Lab executable hash mismatch")
    verify_binary((directory/ASSET).read_bytes(), "Windows", ".exe", ASSET)
    require(set(report["pages"]) == {p["key"] for p in samples()}, "Incomplete UI Lab coverage")
    require(all(p["tree"] == "passed" and p["widget"] == "passed" for p in report["pages"].values()),
            "Incomplete UI Lab platform smoke coverage")
    for name in (ASSET, REPORT):
        require((directory/(name+".sha256")).read_text(encoding="ascii").split()
                == [digest(directory/name), name], f"UI Lab hash mismatch: {name}")
    print("Verified exact Windows uilab.exe, 52 component groups and SHA-256")


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("--check", action="store_true")
    parser.add_argument("--cli", type=Path)
    parser.add_argument("--dist", type=Path, default=ROOT/"dist")
    args = parser.parse_args()
    if args.cli:
        build(args.cli.resolve(), args.dist.resolve())
    else:
        write_generated(args.check)
        print("UI Lab source: 52 canonical native samples")
