//! Snapshot types and capture: which dev tools are installed,
//! where they live, and what versions they report.

use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

/// A dev tool DevSnap knows how to detect and restore.
pub struct ToolSpec {
    pub name: &'static str,
    /// Command names to look for in PATH, in order.
    pub commands: &'static [&'static str],
    /// Arguments that print the version.
    pub version_args: &'static [&'static str],
    /// winget package id used by `restore`, if one exists.
    pub winget_id: Option<&'static str>,
}

pub const CATALOG: &[ToolSpec] = &[
    ToolSpec {
        name: "git",
        commands: &["git"],
        version_args: &["--version"],
        winget_id: Some("Git.Git"),
    },
    ToolSpec {
        name: "python",
        commands: &["python", "python3", "py"],
        version_args: &["--version"],
        winget_id: Some("Python.Python.3.12"),
    },
    ToolSpec {
        name: "node",
        commands: &["node"],
        version_args: &["--version"],
        winget_id: Some("OpenJS.NodeJS.LTS"),
    },
    ToolSpec {
        name: "npm",
        commands: &["npm"],
        version_args: &["--version"],
        winget_id: None,
    },
    ToolSpec {
        name: "deno",
        commands: &["deno"],
        version_args: &["--version"],
        winget_id: Some("DenoLand.Deno"),
    },
    ToolSpec {
        name: "bun",
        commands: &["bun"],
        version_args: &["--version"],
        winget_id: Some("Oven-sh.Bun"),
    },
    ToolSpec {
        name: "cargo",
        commands: &["cargo"],
        version_args: &["--version"],
        winget_id: Some("Rustlang.Rustup"),
    },
    ToolSpec {
        name: "rustc",
        commands: &["rustc"],
        version_args: &["--version"],
        winget_id: None,
    },
    ToolSpec {
        name: "go",
        commands: &["go"],
        version_args: &["version"],
        winget_id: Some("GoLang.Go"),
    },
    ToolSpec {
        name: "java",
        commands: &["java"],
        version_args: &["-version"],
        winget_id: Some("Microsoft.OpenJDK.21"),
    },
    ToolSpec {
        name: "dotnet",
        commands: &["dotnet"],
        version_args: &["--version"],
        winget_id: Some("Microsoft.DotNet.SDK.8"),
    },
    ToolSpec {
        name: "ruby",
        commands: &["ruby"],
        version_args: &["--version"],
        winget_id: Some("RubyInstallerTeam.RubyWithDevKit.3.2"),
    },
    ToolSpec {
        name: "php",
        commands: &["php"],
        version_args: &["--version"],
        winget_id: Some("PHP.PHP.8.3"),
    },
    ToolSpec {
        name: "docker",
        commands: &["docker"],
        version_args: &["--version"],
        winget_id: Some("Docker.DockerDesktop"),
    },
    ToolSpec {
        name: "kubectl",
        commands: &["kubectl"],
        version_args: &["version", "--client"],
        winget_id: Some("Kubernetes.kubectl"),
    },
    ToolSpec {
        name: "gh",
        commands: &["gh"],
        version_args: &["--version"],
        winget_id: Some("GitHub.cli"),
    },
    ToolSpec {
        name: "code",
        commands: &["code"],
        version_args: &["--version"],
        winget_id: Some("Microsoft.VisualStudioCode"),
    },
    ToolSpec {
        name: "cmake",
        commands: &["cmake"],
        version_args: &["--version"],
        winget_id: Some("Kitware.CMake"),
    },
    ToolSpec {
        name: "ninja",
        commands: &["ninja"],
        version_args: &["--version"],
        winget_id: Some("Ninja-build.Ninja"),
    },
    ToolSpec {
        name: "ffmpeg",
        commands: &["ffmpeg"],
        version_args: &["-version"],
        winget_id: Some("Gyan.FFmpeg"),
    },
    ToolSpec {
        name: "ollama",
        commands: &["ollama"],
        version_args: &["--version"],
        winget_id: Some("Ollama.Ollama"),
    },
    ToolSpec {
        name: "pwsh",
        commands: &["pwsh"],
        version_args: &["--version"],
        winget_id: Some("Microsoft.PowerShell"),
    },
    ToolSpec {
        name: "winget",
        commands: &["winget"],
        version_args: &["--version"],
        winget_id: None,
    },
    ToolSpec {
        name: "pnpm",
        commands: &["pnpm"],
        version_args: &["--version"],
        winget_id: Some("pnpm.pnpm"),
    },
    ToolSpec {
        name: "yarn",
        commands: &["yarn"],
        version_args: &["--version"],
        winget_id: Some("Yarn.Yarn"),
    },
    ToolSpec {
        name: "uv",
        commands: &["uv"],
        version_args: &["--version"],
        winget_id: Some("astral-sh.uv"),
    },
    ToolSpec {
        name: "pipx",
        commands: &["pipx"],
        version_args: &["--version"],
        winget_id: None,
    },
    ToolSpec {
        name: "poetry",
        commands: &["poetry"],
        version_args: &["--version"],
        winget_id: None,
    },
    ToolSpec {
        name: "terraform",
        commands: &["terraform"],
        version_args: &["--version"],
        winget_id: Some("Hashicorp.Terraform"),
    },
    ToolSpec {
        name: "aws",
        commands: &["aws"],
        version_args: &["--version"],
        winget_id: Some("Amazon.AWSCLI"),
    },
    ToolSpec {
        name: "az",
        commands: &["az"],
        version_args: &["--version"],
        winget_id: Some("Microsoft.AzureCLI"),
    },
    ToolSpec {
        name: "gradle",
        commands: &["gradle"],
        version_args: &["--version"],
        // No winget package (checked winget-pkgs, Dec 2026):
        // captured and diffed, not auto-installed by restore.
        winget_id: None,
    },
    ToolSpec {
        name: "maven",
        commands: &["mvn"],
        version_args: &["--version"],
        winget_id: None,
    },
    ToolSpec {
        name: "gcloud",
        commands: &["gcloud"],
        version_args: &["--version"],
        winget_id: Some("Google.CloudSDK"),
    },
];

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ToolState {
    pub name: String,
    pub path: String,
    pub version: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Snapshot {
    pub devsnap_version: String,
    pub created_at_unix: u64,
    pub os: String,
    pub arch: String,
    pub tools: Vec<ToolState>,
    pub vscode_extensions: Vec<String>,
    pub path_entries: Vec<String>,
}

impl Snapshot {
    pub fn tool(&self, name: &str) -> Option<&ToolState> {
        self.tools.iter().find(|t| t.name == name)
    }
}

/// Find a command in PATH, honouring PATHEXT on Windows.
pub fn which(command: &str) -> Option<PathBuf> {
    let path_var = std::env::var_os("PATH")?;
    let exts: Vec<String> = if cfg!(windows) {
        std::env::var("PATHEXT")
            .unwrap_or_else(|_| ".EXE;.CMD;.BAT;.COM".to_string())
            .split(';')
            .map(|e| e.to_lowercase())
            .collect()
    } else {
        vec![String::new()]
    };
    for dir in std::env::split_paths(&path_var) {
        for ext in &exts {
            let candidate = dir.join(format!("{command}{ext}"));
            if candidate.is_file() {
                return Some(candidate);
            }
        }
        // Also try the bare name (covers .exe already in the name, Unix).
        let candidate = dir.join(command);
        if candidate.is_file() {
            return Some(candidate);
        }
    }
    None
}

/// First non-empty line of a tool's version output.
pub fn parse_version(output: &str) -> Option<String> {
    output
        .lines()
        .map(|l| l.trim())
        .find(|l| !l.is_empty())
        .map(|l| l.chars().take(120).collect())
}

fn probe_version(path: &PathBuf, args: &[&str]) -> Option<String> {
    let output = Command::new(path).args(args).output().ok()?;
    if !output.status.success() {
        // e.g. `dotnet --version` with only the runtime installed:
        // the tool exists, but there is no honest version to report.
        return None;
    }
    let stdout = String::from_utf8_lossy(&output.stdout);
    if let Some(v) = parse_version(&stdout) {
        return Some(v);
    }
    // Some tools (java) print the version to stderr.
    let stderr = String::from_utf8_lossy(&output.stderr);
    parse_version(&stderr)
}

/// Windows ships `python.exe` stubs in WindowsApps that only open the
/// Store. Real Store apps there (winget, pwsh) do report a version.
fn is_store_stub(path: &Path, version: Option<&str>) -> bool {
    version.is_none()
        && path
            .to_string_lossy()
            .to_lowercase()
            .contains(r"\microsoft\windowsapps\")
}

fn vscode_extensions() -> Vec<String> {
    let Some(code) = which("code") else {
        return Vec::new();
    };
    let Ok(output) = Command::new(code).arg("--list-extensions").output() else {
        return Vec::new();
    };
    let mut exts: Vec<String> = String::from_utf8_lossy(&output.stdout)
        .lines()
        .map(|l| l.trim().to_lowercase())
        .filter(|l| !l.is_empty())
        .collect();
    exts.sort();
    exts.dedup();
    exts
}

pub fn capture() -> Snapshot {
    let mut tools = Vec::new();
    for spec in CATALOG {
        for command in spec.commands {
            if let Some(path) = which(command) {
                let version = probe_version(&path, spec.version_args);
                if is_store_stub(&path, version.as_deref()) {
                    continue;
                }
                tools.push(ToolState {
                    name: spec.name.to_string(),
                    path: path.display().to_string(),
                    version,
                });
                break;
            }
        }
    }
    let path_entries = std::env::var_os("PATH")
        .map(|p| {
            std::env::split_paths(&p)
                .map(|d| d.display().to_string())
                .collect()
        })
        .unwrap_or_default();
    Snapshot {
        devsnap_version: env!("CARGO_PKG_VERSION").to_string(),
        created_at_unix: SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0),
        os: std::env::consts::OS.to_string(),
        arch: std::env::consts::ARCH.to_string(),
        tools,
        vscode_extensions: vscode_extensions(),
        path_entries,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_version_takes_first_line() {
        assert_eq!(
            parse_version("git version 2.47.1\nsecond line"),
            Some("git version 2.47.1".to_string())
        );
        assert_eq!(
            parse_version("\n\n  v20.11.0  \n"),
            Some("v20.11.0".to_string())
        );
        assert_eq!(parse_version(""), None);
    }

    #[test]
    fn store_stub_is_not_an_installed_tool() {
        let stub = Path::new(r"C:\Users\x\AppData\Local\Microsoft\WindowsApps\python.exe");
        assert!(is_store_stub(stub, None));
        assert!(!is_store_stub(stub, Some("Python 3.12.10")));
        assert!(!is_store_stub(Path::new(r"C:\dotnet\dotnet.exe"), None));
    }

    #[test]
    fn catalog_has_no_duplicates() {
        let mut names: Vec<&str> = CATALOG.iter().map(|t| t.name).collect();
        names.sort_unstable();
        let total = names.len();
        names.dedup();
        assert_eq!(names.len(), total, "duplicate tool name in catalog");

        let mut commands: Vec<&str> = CATALOG
            .iter()
            .flat_map(|t| t.commands.iter().copied())
            .collect();
        let total = commands.len();
        commands.sort_unstable();
        commands.dedup();
        assert_eq!(commands.len(), total, "duplicate command in catalog");

        let mut ids: Vec<&str> = CATALOG.iter().filter_map(|t| t.winget_id).collect();
        let total = ids.len();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), total, "duplicate winget id in catalog");

        for tool in CATALOG {
            assert!(!tool.commands.is_empty(), "{} has no command", tool.name);
            assert!(
                !tool.version_args.is_empty(),
                "{} has no version args",
                tool.name
            );
        }
    }

    #[test]
    fn snapshot_roundtrips_through_json() {
        let snap = Snapshot {
            devsnap_version: "0.1.0".into(),
            created_at_unix: 1_700_000_000,
            os: "windows".into(),
            arch: "x86_64".into(),
            tools: vec![ToolState {
                name: "git".into(),
                path: "C:\\Program Files\\Git\\cmd\\git.exe".into(),
                version: Some("git version 2.47.1".into()),
            }],
            vscode_extensions: vec!["rust-lang.rust-analyzer".into()],
            path_entries: vec!["C:\\Windows\\system32".into()],
        };
        let json = serde_json::to_string(&snap).unwrap();
        let back: Snapshot = serde_json::from_str(&json).unwrap();
        assert_eq!(snap, back);
    }
}
