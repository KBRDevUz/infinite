# uilibx — INFINITE native UI source kit

A local INFINITE library, generated from the shared INFINITE UI token contract.
No Rust compiler is required to use the installed library on supported native hosts.
The runtime still uses host system widgets; the native kit does not interpret CSS.

```sh
inf new counter
inf pkg add counter uilibx path/to/uilibs/native-kit
```

Replace `counter/src/main.infy`:

```infinite
fn view(state: int) -> string {
    return uilibx.start() + uilibx.card(
        uilibx.heading("Counter")
        + uilibx.text(convert.int_string(state))
        + uilibx.button("increment", "primary")
    );
}
fn increment(state: int, clicked: bool) -> int {
    if clicked { return state+1; }
    return state;
}
fn main(){}
```

Create `counter/ui/native.conf` using literal tabs between fields:

```text
INFINITE-NATIVE 1
state	int	0
view	view
event	increment	increment	bool	Increase
title	INFINITE Counter
width	460
theme	dark
```

Build from the parent directory with `inf build counter -o counter.exe --engine infinite --ui native` on Windows or use `-o counter-app` on Linux.
CLI mode remains available for checks; opening a rebuilt Windows GUI executable does not create an extra terminal.
All 22 theme colors, spacing, motion duration and control roles come from the shared token source.
See `src/lib.infy` for the tree composition functions. The native renderer validates event bindings, types, options and layout before display.
