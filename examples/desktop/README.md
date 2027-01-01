# INFINITE desktop demo apps

These original source applications run in native INFINITE UI on Windows x64
Linux x64, and Apple Silicon macOS. Build with the installed `inf` only; rustc, Cargo, Python,
browser, server and source files are not required to run the resulting image.
The image contains the dedicated compact INFINITE GUI runtime (implemented in Rust) and the
verified optimized INFINITE IR – not machine code for the GUI handlers.
Linux requires a system GTK 3 library and a desktop session; macOS uses local ad-hoc signing, not notarization.

| App | Behavior |
|---|---|
| Calculator | Digits, decimal point, arithmetic, clear, backspace, divide-by-zero handling |
| Block Shift | Original 4×6 turn-based drop-and-match puzzle: match three identical shapes; score and cascades |
| Typing Practice | Three sentences, measured elapsed time, WPM and positional accuracy |

Windows example: `inf build calculator/main.infy -o calculator.exe --engine infinite --ui native`.
Linux/macOS: `inf build calculator/main.infy -o calculator --engine infinite --ui native`.
Keep each source's `ui/native.conf` relative to its main file; in release
archives the source is under `source/<app>/`. Run the standalone executable
directly. Rebuild older Windows apps to get a GUI executable without an extra console window. The native Win32, GTK and AppKit renderers now keep the same window open and patch compatible widgets instead of reopening the application after each event. On Linux and macOS preserve executable permissions when extracting. Calculator handles incomplete negative input and arithmetic errors, Block Shift shows open columns, and Typing Practice ignores empty or zero-time attempts.

The demo archive contains all three executables, source, license and a
per-file SHA-256 manifest, and has a separate archive SHA-256 file. Use
`--describe` or `--events ID VALUE ...` for headless smoke and state tests.
Native application state is in-memory; the block puzzle is intentionally
turn-based rather than a real-time game engine. The typing timer starts when
the form is presented and includes reading time; WPM is correct characters
divided by 5 per minute. These are unsigned experimental applications.
