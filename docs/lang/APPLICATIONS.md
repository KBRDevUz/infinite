# Application and backend foundation (experimental)

**Hosting status:** adapters for ordinary/shared PHP hosting and Python hosting are under development. The current loopback HTTP backend is separate; compatibility with all shared hosts is not guaranteed, and production multi-user execution remains unsupported.

## Standalone desktop UI

Use `inf build main.infy -o app.exe --ui native` on Windows or an executable filename on Linux. Native build needs no rustc, Cargo or browser and packages verified IR with the installed runtime. The runtime itself remains implemented in Rust. See [Native UI](NATIVE_UI.md), [Build](BUILD.md) and [three desktop examples](../../examples/desktop/README.md).

## Static UI

The native INFINITE UI composition API generates standard HTML text:

```inf
fn main() {
    let heading = ui.element("h1", "Welcome <visitor>", "title");
    let body = ui.group("main", heading, "workspace");
    print(ui.document("My application", body, false));
}
```

Build a local static UI from INFINITE, or an existing HTML entry:
```sh
inf web-build examples/web/main.infy examples/web/app.css -o dist
inf web-build examples/web/main.infy examples/web/app.scss -o dist-scss --sass sass
inf web-build external.html style.css -o dist-external --script app.js
```

Output directory must not already exist. Output asset names are index.html, app.css and optional app.js. The HTML entry must produce a complete document beginning with a doctype. The INFINITE-generated document links local app.css, and links app.js only when the third argument to ui.document is true. External HTML must supply its own links, security policy, and document structure. JavaScript frameworks can be compiled by their existing toolchains and their single HTML/CSS/JS outputs packaged; a full multi-asset bundler, framework runtime, native widget toolkit, and foreign UI-language parser are not implemented. Native application WebView/OS integration is still needed. The default local web UI session embeds the shared INFINITE UI 1.2 stylesheet and token palette, followed by the session layout and explicitly supplied trusted custom styles. Its existing authenticated event transport and strict CSP remain unchanged; native controls act as fallbacks for CSS data-image cursors and selection arrows.

SCSS is delegated to an explicitly chosen installed Sass CLI; the project does not include Sass or automatically install packages. The trusted external compiler can read its imports; do not invoke it on hostile code. HTML/CSS/JS assets are application-author code, not sanitized user input. Inputs and outputs are capped at 1 MiB per file. The build refuses to overwrite existing paths and uses fixed output asset names. The destination parent must be trusted (no adversarial concurrent writes). No external script runs during packaging. Browser scripts run when the resulting page is opened.

Text elements accept allowlisted tags and restricted class tokens; content is escaped. ui.group and ui.document wrap **trusted HTML fragments**, not untrusted content. Never concatenate user HTML into fragments. web.html_escape is for text and quoted attributes only, not JavaScript, CSS, URL schemes or raw HTML contexts. web.json_quote returns a JSON string literal, not script-safe inline JavaScript; web.url_encode encodes one URL component. For trusted generated documents, CSP meta disallows inline scripts/styles and external origins by default; optional app.js is same-origin. Meta CSP is defense in depth, not a substitute for HTTP response headers, frame-ancestors, authentication, CSRF checks, or server policy.

## Backend embedding

A Rust host can compile trusted application logic and expose an explicit, host-selected allowlist of typed functions through the optimized VM:
```rust
use infinite::{backend::Backend, value::Value};

let backend = Backend::compile(
    "fn main(){} fn greet(name:string)->string{return \"Hello \"+name;}",
    &["greet"],
)?;
let invocation = backend.invoke("greet", vec![Value::String("Ada".into())])?;
assert_eq!(invocation.value, Value::String("Hello Ada".into()));
# Ok::<(), infinite::ast::Diagnostic>(())
```

The host boundary supports int, finite float, bool, UTF-8 string, finite float vector, and unit return. Each invocation gets fresh execution frames, aggregate argument cap (1 MiB), checked signatures, bounded output, and VM/built-in work counters. Main does not run automatically when calling an export. Reject unknown or unlisted exports, wrong arity/type and non-finite arguments. This is a library API; the separate trusted loopback HTTP adapter is described below. The application host must choose routes, parse and validate requests, enforce credentials, authorization and transport security, use process isolation and wall-time/memory quotas, and avoid exposing arbitrary function dispatch. Do not execute hostile .infy programs in a production multi-user process. No FFI, persistent data, network/OS permission system, database driver, TLS server, cross-process sandbox or native GUI is claimed.

## Planned compatibility layers and security acceptance

- **Native UI:** a distinct typed UI tree and renderer with layout, text, input, accessibility, event dispatch, focus and native window lifecycle. CSS can style a WebView-hosted web UI; native widgets will require their own explicit style mapping. SCSS compiles to CSS, not machine code.
- **External interfaces:** compile supported frontend languages with their existing compilers; connect through versioned message schemas and typed capability-limited adapters. Arbitrary foreign source cannot be treated as INFINITE code. No automatic execution of third-party UI code or import of arbitrary native libraries.
- **Web/backend:** add bounded route mapping, strict HTTP parsing through a mature host, explicit resource capabilities, authentication/authorization middleware, secure response headers, request deadlines and process isolation. Persistent storage and database integration should use parameterized operations and permission-scoped handles.
- **Security validation:** fuzz parser and IR verifier, test malformed payloads and resource exhaustion, test permissions across all backends, isolate untrusted execution in a separate OS process or stronger boundary, and perform external review before production deployment.

The static build and typed embedding tests are regression coverage, not evidence of a complete production security audit.

## Local development HTTP adapter

```sh
inf serve examples/backend/main.infy 8080 --route GET /health health text --route GET / page html
```

The adapter binds **only** to IPv4 127.0.0.1. HTTP/1.1 GET and POST routes are explicit exact paths. Every route handler must have two string parameters (raw query without the question mark, UTF-8 body) and a string return. No request can choose a function name. Formats text, html and json determine a fixed Content-Type; JSON handlers are responsible for encoded JSON output. HTML is trusted markup; escape request data with UI text or web.html_escape. Response CSP blocks scripts and other active content; static asset hosting and interactive UI bridging are not implemented by this adapter.

POST requires a bearer secret supplied via an explicitly chosen environment variable. When configured, every route requires it; use a randomly generated secret (32–128 ASCII letters/digits/hyphen/underscore). No token is logged or sent to the handler. Set the variable in a trusted shell, then use:

```sh
inf serve examples/backend/main.infy 8080 --route POST /echo echo json --token-env INFINITE_HTTP_TOKEN
```

Use the matching Authorization: Bearer header from a local client. The default maximum is 10,000 accepted connections; use --max-requests to change it (1..1,000,000). A port of 0 selects an OS-assigned ephemeral port; the actual listening address is printed to stderr. Ctrl+C stops the server.

The sequential adapter validates exact Host and origin/fetch-site when supplied to limit cross-site and DNS-rebinding access. It rejects duplicate headers, transfer encoding, upgrade and expect, noncanonical paths, non-UTF-8 body, oversize headers/body, and unsupported methods. Read deadline 3 seconds, header 16 KiB, body 64 KiB, response 1 MiB. It closes every connection and does not support pipelining, chunking, multipart, WebSocket, compression, HTTP/2, TLS, cookies, sessions, file serving, proxying, or public listening. Errors do not expose runtime diagnostics. Response status codes are adapter-controlled; application-controlled statuses/headers are not supported yet.

Trusted local development only. Do not put this adapter behind a public reverse proxy or expose hostile .infy programs. VM counters are not OS process isolation, hard memory limits or a wall-clock deadline for handler execution. GET handlers must not perform application state changes. This is not hardened production authentication or a production HTTP implementation.

## Small application distribution

Use [INFINITE build](BUILD.md) to package a checked program or locked source project with its trusted local UI, or a monochrome output viewer. It is a browser-based viewer, not a general native GUI toolkit or game engine.

## Live typed reactive UI (experimental)

`inf ui-serve` hosts explicit typed state transitions and fixed responsive browser controls using an authenticated loopback bridge. See [DIRECT_UI](DIRECT_UI.md) for usage and restrictions. It does not expose arbitrary untrusted source or native widgets.

See [direct native targets and declarative UI](DIRECT_UI.md) for the experimental machine-code, component, asset, and desktop adapter commands.

See [runtime-assisted AOT and Python-independent native UI](DIRECT_UI.md) for `build-native` and `ui-native`. The former supports all concrete language types via a checked value ABI; the latter uses native OS widgets without Python.
