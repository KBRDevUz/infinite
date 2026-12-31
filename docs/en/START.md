# INFINITE — Installation and first steps

Open the INFINITE terminal, or run inf from a terminal with the installation directory on PATH. Windows installs only in C:\infinite. Linux/macOS install in your home directory.

Choose only the documentation language you want. Editor extensions are optional; setup asks before installing a compatible VSIX.

## Create and test a project

```sh
inf version
inf new demo
inf check demo
inf run demo
inf run-ir demo
inf run-opt demo
inf build-native demo -o demo-native
inf pkg list
inf pkg builtin demo geomx
inf lock demo
```

A failed command does not close the interactive shell. Type exit to leave. The native image backend does not require rustc; the old Rust AOT mode does.

```sh
inf shell
inf doctor
inf help
inf builtins
```

Windows: `infinite.cmd`, `uninstall.exe`. Linux/macOS: `infinite.sh`, `uninstall`.

This prerelease is experimental. Run only trusted local source. Resource limits are not a security sandbox.

```sh
inf paths --init
inf cache status
inf diagnostics status
inf verify demo --native
inf inspect demo
```

[STATE](STATE.md)
