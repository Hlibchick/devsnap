//! DevSnap — snapshot your dev machine, restore it on a new one.
//!
//! Commands:
//!   devsnap snapshot [-o file] [--json]   capture installed dev tools
//!   devsnap diff <old.json> <new.json>    compare two snapshots
//!   devsnap restore <file> [--apply]      install what's missing (winget)

mod diff;
mod snapshot;

use snapshot::{Snapshot, CATALOG};
use std::path::PathBuf;
use std::process::ExitCode;

const HELP: &str = "\
DevSnap — snapshot your dev machine, restore it on a new one.

Usage:
  devsnap snapshot [-o <file>] [--json]
      Capture installed dev tools, VS Code extensions and PATH
      entries into a JSON snapshot. Default file: devsnap.json.
      With --json, print the snapshot instead of writing a file.

  devsnap diff <old.json> <new.json> [--json]
      Show what changed between two snapshots: tools added,
      removed or updated, extensions, PATH entries.

  devsnap restore <file> [--apply]
      Compare a snapshot with this machine and print the winget
      commands that would install the missing tools and VS Code
      extensions. Nothing runs unless you pass --apply (Windows).

  devsnap --help | --version

Snapshots contain tool paths, which may include your username.
Review a snapshot before sharing it.
";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let result = run(&args);
    match result {
        Ok(code) => ExitCode::from(code),
        Err(message) => {
            eprintln!("error: {message}");
            ExitCode::from(2)
        }
    }
}

fn run(args: &[String]) -> Result<u8, String> {
    match args.first().map(|s| s.as_str()) {
        None | Some("--help") | Some("-h") | Some("help") => {
            print!("{HELP}");
            Ok(0)
        }
        Some("--version") | Some("-V") => {
            println!("devsnap {}", env!("CARGO_PKG_VERSION"));
            Ok(0)
        }
        Some("snapshot") => cmd_snapshot(&args[1..]),
        Some("diff") => cmd_diff(&args[1..]),
        Some("restore") => cmd_restore(&args[1..]),
        Some(other) => Err(format!("unknown command '{other}'. Try `devsnap --help`.")),
    }
}

fn cmd_snapshot(args: &[String]) -> Result<u8, String> {
    let mut output = "devsnap.json".to_string();
    let mut json = false;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "-o" | "--output" => {
                i += 1;
                output = args.get(i).ok_or("-o needs a file path")?.clone();
            }
            "--json" => json = true,
            other => return Err(format!("unknown option '{other}' for snapshot")),
        }
        i += 1;
    }
    let snap = snapshot::capture();
    let text = serde_json::to_string_pretty(&snap).map_err(|e| e.to_string())?;
    if json {
        println!("{text}");
        return Ok(0);
    }
    std::fs::write(&output, format!("{text}\n"))
        .map_err(|e| format!("cannot write {output}: {e}"))?;
    println!(
        "Snapshot written to {output}: {} tools, {} VS Code extensions, {} PATH entries.",
        snap.tools.len(),
        snap.vscode_extensions.len(),
        snap.path_entries.len()
    );
    for tool in &snap.tools {
        println!(
            "  {:<10} {}",
            tool.name,
            tool.version.as_deref().unwrap_or("(version unknown)")
        );
    }
    Ok(0)
}

fn load_snapshot(path: &str) -> Result<Snapshot, String> {
    let text = std::fs::read_to_string(path).map_err(|e| format!("cannot read {path}: {e}"))?;
    serde_json::from_str(&text).map_err(|e| format!("{path} is not a DevSnap snapshot: {e}"))
}

fn cmd_diff(args: &[String]) -> Result<u8, String> {
    let json = args.iter().any(|a| a == "--json");
    let files: Vec<&String> = args.iter().filter(|a| !a.starts_with("--")).collect();
    if files.len() != 2 {
        return Err("usage: devsnap diff <old.json> <new.json> [--json]".into());
    }
    let old = load_snapshot(files[0])?;
    let new = load_snapshot(files[1])?;
    let d = diff::diff(&old, &new);
    if json {
        println!(
            "{}",
            serde_json::to_string_pretty(&d).map_err(|e| e.to_string())?
        );
    } else {
        diff::print_human(&d);
    }
    // Exit 1 when snapshots differ, like diff(1) — handy in scripts.
    Ok(if d.is_empty() { 0 } else { 1 })
}

/// Install commands that would bring this machine closer to `snap`.
fn restore_plan(snap: &Snapshot, current: &Snapshot) -> Vec<Vec<String>> {
    let mut commands = Vec::new();
    for tool in &snap.tools {
        if current.tool(&tool.name).is_some() {
            continue;
        }
        if let Some(spec) = CATALOG.iter().find(|s| s.name == tool.name) {
            if let Some(id) = spec.winget_id {
                commands.push(vec![
                    "winget".into(),
                    "install".into(),
                    "--id".into(),
                    id.into(),
                    "--exact".into(),
                    "--accept-source-agreements".into(),
                    "--accept-package-agreements".into(),
                ]);
            }
        }
    }
    for ext in &snap.vscode_extensions {
        if !current.vscode_extensions.contains(ext) {
            commands.push(vec![
                "code".into(),
                "--install-extension".into(),
                ext.clone(),
            ]);
        }
    }
    commands
}

/// Full path of a program to run. `Command` only finds `.exe` files by
/// bare name, and VS Code's CLI is `code.cmd`.
fn resolve_program(name: &str) -> PathBuf {
    if let Some(path) = snapshot::which(name) {
        return path;
    }
    if name == "code" {
        // winget may have installed VS Code moments ago; this process
        // still has the old PATH, so check the default locations.
        for (var, dir) in [
            ("LOCALAPPDATA", r"Programs\Microsoft VS Code\bin\code.cmd"),
            ("ProgramFiles", r"Microsoft VS Code\bin\code.cmd"),
        ] {
            if let Some(root) = std::env::var_os(var) {
                let path = PathBuf::from(root).join(dir);
                if path.is_file() {
                    return path;
                }
            }
        }
    }
    PathBuf::from(name)
}

fn cmd_restore(args: &[String]) -> Result<u8, String> {
    let apply = args.iter().any(|a| a == "--apply");
    let files: Vec<&String> = args.iter().filter(|a| !a.starts_with("--")).collect();
    if files.len() != 1 {
        return Err("usage: devsnap restore <file> [--apply]".into());
    }
    let snap = load_snapshot(files[0])?;
    let current = snapshot::capture();
    let plan = restore_plan(&snap, &current);
    if plan.is_empty() {
        println!("Nothing to restore: every tool and extension from the snapshot is already here.");
        return Ok(0);
    }
    if !apply {
        println!(
            "Restore plan ({} commands). Nothing will run without --apply:\n",
            plan.len()
        );
        for cmd in &plan {
            println!("  {}", cmd.join(" "));
        }
        return Ok(0);
    }
    if !cfg!(windows) {
        return Err(
            "--apply uses winget and only works on Windows. Run without --apply to see the plan."
                .into(),
        );
    }
    let mut failures = 0;
    for cmd in &plan {
        println!("> {}", cmd.join(" "));
        match std::process::Command::new(resolve_program(&cmd[0]))
            .args(&cmd[1..])
            .status()
        {
            Ok(status) if status.success() => {}
            Ok(status) => {
                failures += 1;
                eprintln!("  exited with {status}");
            }
            Err(e) => {
                failures += 1;
                eprintln!("  failed to start: {e}");
            }
        }
    }
    if failures > 0 {
        eprintln!("{failures} of {} commands failed.", plan.len());
        return Ok(1);
    }
    println!("Restore complete.");
    Ok(0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use snapshot::ToolState;

    fn snap_with(tools: Vec<&str>, exts: Vec<&str>) -> Snapshot {
        Snapshot {
            devsnap_version: "0.1.0".into(),
            created_at_unix: 0,
            os: "windows".into(),
            arch: "x86_64".into(),
            tools: tools
                .into_iter()
                .map(|name| ToolState {
                    name: name.into(),
                    path: format!("C:\\tools\\{name}.exe"),
                    version: None,
                })
                .collect(),
            vscode_extensions: exts.into_iter().map(|s| s.into()).collect(),
            path_entries: vec![],
        }
    }

    #[test]
    fn restore_plan_only_includes_missing() {
        let snap = snap_with(vec!["git", "node", "npm"], vec!["a.b", "c.d"]);
        let current = snap_with(vec!["git"], vec!["a.b"]);
        let plan = restore_plan(&snap, &current);
        // node via winget, c.d via code; npm has no winget id and is skipped.
        assert_eq!(plan.len(), 2);
        assert_eq!(plan[0][0], "winget");
        assert!(plan[0].contains(&"OpenJS.NodeJS.LTS".to_string()));
        assert_eq!(plan[1], vec!["code", "--install-extension", "c.d"]);
    }
}
