# Install INFINITE

Download and verify the matching release archive and SHA-256 checksum. Extract
it to a regular directory. The CLI payload is under payload/; native and web
smoke-test outputs are verified but not distributed.

## Windows
Run setup.cmd. It installs the CLI for the current user in
%LOCALAPPDATA%\Infinite and adds that directory to the user's PATH. Open a new
terminal and run inf doctor. The launcher uses process-local PowerShell policy
override; verify the archive first. No administrator rights are requested.
Run uninstall.cmd from the archive or installed directory to remove it.
Optional: run setup.cmd -InstallRust to explicitly request Rustup installation
through winget (or stable Rust through existing rustup). Native builds also need
the host linker/toolchain, including MSVC Build Tools on Windows.

## Linux and macOS
Run sh setup.sh. It installs to ~/.local/share/infinite and links
~/.local/bin/inf; add ~/.local/bin to PATH if it is absent. Remove via
sh uninstall.sh. No sudo, no automatic remote shell script execution.
Install Rust explicitly via https://rustup.rs/ if native build is needed.

## Commands
- inf doctor diagnoses rustc and curl availability.
- inf run file.inf works without Rust.
- inf check-native file.inf runs rustc metadata-only type/borrow checking
  on generated Rust without a linked executable; it is not a full INFINITE
  reference/lifetime checker.
- inf build file.inf -o app checks rustc before attempting native compilation.
- inf pkg install ... installs source-only HTTPS packages with required hashes.
- inf sandbox file.inf requires Linux bubblewrap, util-linux prlimit and
  coreutils timeout; it is opt-in and fails closed. It provides mount,
  network and process namespaces, a 512 MiB address-space limit, 10 CPU
  seconds, and 15 second wall-clock limit. Read-only system libraries and the
  selected source are visible, no home/project directory is mounted. Native
  programs, HTTP serving, projects and other platforms are not isolated by it.
  This is not an audited public multi-tenant service.

## Application bundles

The installed INFINITE runtime can build and run a `*.infapp` bundle without a separate Rust installation. For standalone native executables or `--engine rust`, install Rust first. See [BUILD](BUILD.md).
