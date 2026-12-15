# Contributing to DevSnap

Thanks for helping developers survive new-laptop day.

## Ground rules

- **Read-only first.** `snapshot` and `diff` never change anything.
  `restore` prints its plan and only runs with `--apply`, echoing
  every command first.
- **No telemetry, no network.** DevSnap reads PATH and runs
  `--version` on tools it finds. Keep it that way.
- **Honest output.** If a version cannot be read, say so; never
  guess.
- **Snapshots are plain JSON** that users may commit to dotfiles.
  Keep the schema stable and documented; additive changes only
  within a major version.

## Development

On Windows, install Rust (stable, MSVC toolchain) plus Visual Studio
Build Tools 2022 with the **Desktop development with C++** workload
first — without its `link.exe` linker, `cargo build`/`cargo test`
fail with `error: linker 'link.exe' not found`. VS Code alone does
not provide the linker.

```powershell
cargo test              # unit tests
cargo clippy --all-targets -- -D warnings
cargo fmt --all
cargo run -- snapshot   # try it on your machine
```

## Pull requests

- One change per PR, with tests for detection/diff logic (parsers
  are pure functions — keep them that way).
- Adding a tool to the catalog: include its version flag and winget
  id, and say what `snapshot` reports for it on a real machine.
- Windows-specific behaviour goes behind `#[cfg(windows)]` with a
  graceful fallback elsewhere, so `cargo test` passes on any OS.

## Reporting detection mistakes

If DevSnap misses a tool you have, invents one you do not, or reads
a version wrong — open an issue with the "Detection got it wrong"
template. Those reports are the most valuable contribution there is.
