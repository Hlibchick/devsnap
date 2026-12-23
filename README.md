<div align="center">

# DevSnap

**Your dev machine, in one file.**

Snapshot the tools on your Windows dev machine — versions, paths,
VS Code extensions, PATH — then restore them on a new laptop with
one command, or diff two machines to see what drifted.

[![CI](https://github.com/Hlibchick/devsnap/actions/workflows/ci.yml/badge.svg)](https://github.com/Hlibchick/devsnap/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)
[![Rust](https://img.shields.io/badge/Rust-1.75%2B-orange.svg)](https://www.rust-lang.org)

</div>

---

New laptop day is the worst day. Half a day of "wait, what did I
have installed?" — Python versions, Node, Git, Docker, the VS Code
extensions you actually use, the PATH entries you added two years
ago and forgot.

DevSnap turns that into three commands:

```powershell
# on the old machine
devsnap snapshot            # writes devsnap.json

# on the new machine
devsnap restore devsnap.json          # shows the install plan
devsnap restore devsnap.json --apply  # runs it via winget

# any time: what changed between two machines or two moments?
devsnap diff old.json new.json
```

## What it captures

- **34 dev tools** detected in `main` (the v0.1.1 zip detects 32) in PATH with their versions: Git,
  Python, Node, npm, Deno, Bun, Cargo, rustc, Go, Java, .NET,
  Ruby, PHP, Docker, kubectl, GitHub CLI, VS Code, CMake, Ninja,
  FFmpeg, Ollama, PowerShell, winget, pnpm, Yarn, uv, pipx, Poetry,
  Terraform, AWS CLI, Azure CLI, Google Cloud SDK, Gradle, Maven.
  Gradle and Maven have no winget package, so restore captures
  and diffs them but does not auto-install them.
- **VS Code extensions**, so your editor feels like home again.
- **PATH entries**, in order — the silent source of half of all
  "works on my machine" mysteries.

The snapshot is plain JSON. Read it, diff it, commit it to your
dotfiles repo. Tool paths may contain your username, so review a
snapshot before sharing it publicly.

## Install

Download the latest Windows binary from
[Releases](https://github.com/Hlibchick/devsnap/releases) — no Rust
or compiler needed:

1. Download `devsnap-v0.1.1-windows-x64.zip` and unzip it anywhere.
2. Run `.\devsnap.exe snapshot` from that folder.

PowerShell notes: run the exe with the `.\` prefix (PowerShell does
not run programs from the current folder by bare name, so the bare
`devsnap ...` commands below assume it is on your PATH), and if
Windows SmartScreen warns about the unsigned binary, choose
**More info -> Run anyway**. No admin rights are needed.

### Build from source (developers)

Building needs more than Rust. On Windows the MSVC target links with
`link.exe`, which ships with the Visual Studio Build Tools — VS Code
alone is not enough, and without the linker the build fails with
`error: linker 'link.exe' not found`.

Prerequisites:

- [Rust](https://rustup.rs/) (stable, MSVC toolchain)
- Visual Studio Build Tools 2022 with the **Desktop development with
  C++** workload (MSVC compiler + Windows SDK). Install it with winget:

  ```powershell
  winget install Microsoft.VisualStudio.2022.BuildTools --override "--passive --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended"
  ```

Then:

```powershell
git clone https://github.com/Hlibchick/devsnap.git
cd devsnap
cargo build --release
.\target\release\devsnap.exe snapshot
```

## Usage

```powershell
devsnap snapshot [-o <file>] [--json]   # capture this machine
devsnap diff <old.json> <new.json>      # what changed (exit 1 if different)
devsnap restore <file>                  # print the install plan
devsnap restore <file> --apply          # run it (winget + VS Code)
```

`restore` never installs anything without `--apply`, and the plan
is printed first either way. Tools without a winget package are
reported in the snapshot and diff, just not auto-installed.

## Safety rules

1. **Snapshot and diff are read-only.** They never change anything.
2. **Restore is explicit.** A plan first, `--apply` to run it,
   every command echoed before it executes.
3. **No telemetry, no network.** DevSnap reads your PATH and runs
   `--version` on tools it finds. That is all.
4. **Honest output.** If a version cannot be read, the snapshot
   says so instead of guessing.

## Roadmap

- **v0.1** — snapshot, diff, restore plan + winget apply (this release)
- **v0.2** — global packages (npm/pip/cargo), git config, Windows
  Terminal profiles
- **v0.3** — version pinning in restore, Scoop/Chocolatey support
- **Later** — scheduled snapshots, drift alerts, team baselines

## Contributing

Issues and pull requests are welcome. Start with
[CONTRIBUTING.md](CONTRIBUTING.md). A tool DevSnap misdetects is an
especially valuable report.

## License

MIT — free for personal and commercial use.

---

<div align="center">

Companion to [Unchoke](https://github.com/Hlibchick/unchoke), the
read-only doctor for your Windows dev machine.

</div>
