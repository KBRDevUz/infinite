# INFINITE UI Lab

A standalone Windows GUI application built by INFINITE itself. It contains
the entire canonical 52-group UI Kit catalog with its original INFINITE
state transitions, native widget trees, and event handlers. Choose a category
and component, interact with its controls, navigate previous/next, reset,
or return to the catalog. Each component opens from its original initial state.

Build using INFINITE from the repository root:

```powershell
inf build examples/uilab -o uilab.exe --engine infinite --ui native
.\uilab.exe
```

No browser, external HTML, Python, or rustc is needed to run the executable.
Python is only used to regenerate and validate the checked-in INFINITE source
from the native samples. Run `python tools/uilab.py` after editing native
samples; commit the generated sources and lockfile. Then `inf check
examples/uilab` validates the modular project.

The Windows workflow compares the compiled lab's native tree and real INFINITE
events to every standalone sample, opens each of the 52 groups as a native
window in smoke mode, and emits `uilab.exe`, `uilab-report.json`, and their
SHA-256 files. These four files are mandatory verified release assets.
All sample limitations in `uilibs/native-samples/catalog.json` remain in
effect: a partial native implementation is not claimed to be a full
browser component. UI visual parity still requires separate review.
