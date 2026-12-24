# Changelog

All notable changes to DevSnap are documented here.
The format follows [Keep a Changelog](https://keepachangelog.com/),
and versions follow [Semantic Versioning](https://semver.org/).

## [Unreleased]

## [0.1.2] - 2026-12-24

### Added
- Gradle and Maven in the catalog (34 total). Neither has a
  winget package, so they are captured and diffed but not
  auto-installed by restore.
- `diff` reports when PATH entries are the same but their order
  changed (`path_reordered` in `--json`).

### Fixed
- `restore --apply` could not install VS Code extensions on Windows:
  it looked for `code.exe`, but the CLI is `code.cmd`. It also finds
  a VS Code that winget installed earlier in the same run.
- The Microsoft Store `python.exe` stub is no longer reported as an
  installed Python, so restore does not skip Python on a new machine.

## [0.1.1] - 2026-12-22

### Added
- Nine more tools in the catalog (32 total): pnpm, Yarn, uv,
  pipx, Poetry, Terraform, AWS CLI, Azure CLI and Google
  Cloud SDK. pipx and Poetry have no winget package, so they
  are captured and diffed but not auto-installed by restore.

### Fixed
- A tool whose version command fails (for example a runtime-only
  .NET install) is now reported without a version instead of
  capturing the error text as one.

## [0.1.0] - 2026-12-15

### Added
- `devsnap snapshot` — capture 23 dev tools with versions and paths,
  VS Code extensions and PATH entries into a JSON snapshot.
- `devsnap diff` — compare two snapshots (tools, extensions, PATH),
  human or `--json` output, exit code 1 when they differ.
- `devsnap restore` — print the winget + VS Code install plan for a
  snapshot; `--apply` runs it on Windows, echoing every command.
- CI (fmt, clippy, tests on Windows) and a release workflow that
  publishes a Windows x64 zip with a SHA-256 checksum.

[Unreleased]: https://github.com/Hlibchick/devsnap/compare/v0.1.2...HEAD
[0.1.2]: https://github.com/Hlibchick/devsnap/releases/tag/v0.1.2
[0.1.1]: https://github.com/Hlibchick/devsnap/releases/tag/v0.1.1
[0.1.0]: https://github.com/Hlibchick/devsnap/releases/tag/v0.1.0
