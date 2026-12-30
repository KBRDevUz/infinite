# Application and backend foundation (experimental)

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
inf web-build examples/web/main.inf examples/web/app.css -o dist
inf web-build examples/web/main.inf examples/web/app.scss -o dist-scss --sass sass
inf web-build external.html style.css -o dist-external --script app.js
```

Output directory must not already exist. Output asset names are index.html, app.css and optional app.js. The HTML entry must produce a complete document beginning with a doctype. The INFINITE-generated document links local app.css, and links app.js only when the third argument to ui.document is true. External HTML must supply its own links, security policy, and document structure. JavaScript frameworks can be compiled by their existing toolchains and their single HTML/CSS/JS outputs packaged; a full multi-asset bundler, framework runtime, native widget toolkit, and foreign UI-language parser are not implemented. Native application WebView/OS integration is still needed.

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

The host boundary supports int, finite float, bool, UTF-8 string, finite float vector, and unit return. Each invocation gets fresh execution frames, aggregate argument cap (1 MiB), checked signatures, bounded output, and VM/built-in work counters. Main does not run automatically when calling an export. Reject unknown or unlisted exports, wrong arity/type and non-finite arguments. This is a library API, not an HTTP server. The application host must choose routes, parse and validate requests, enforce credentials, authorization and transport security, use process isolation and wall-time/memory quotas, and avoid exposing arbitrary function dispatch. Do not execute hostile .inf programs in a production multi-user process. No FFI, persistent data, network/OS permission system, database driver, TLS server, cross-process sandbox or native GUI is claimed.

## Planned compatibility layers and security acceptance

- **Native UI:** a distinct typed UI tree and renderer with layout, text, input, accessibility, event dispatch, focus and native window lifecycle. CSS can style a WebView-hosted web UI; native widgets will require their own explicit style mapping. SCSS compiles to CSS, not machine code.
- **External interfaces:** compile supported frontend languages with their existing compilers; connect through versioned message schemas and typed capability-limited adapters. Arbitrary foreign source cannot be treated as INFINITE code. No automatic execution of third-party UI code or import of arbitrary native libraries.
- **Web/backend:** add bounded route mapping, strict HTTP parsing through a mature host, explicit resource capabilities, authentication/authorization middleware, secure response headers, request deadlines and process isolation. Persistent storage and database integration should use parameterized operations and permission-scoped handles.
- **Security validation:** fuzz parser and IR verifier, test malformed payloads and resource exhaustion, test permissions across all backends, isolate untrusted execution in a separate OS process or stronger boundary, and perform external review before production deployment.

The static build and typed embedding tests are regression coverage, not evidence of a complete production security audit.
