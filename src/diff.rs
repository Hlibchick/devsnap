//! Comparing two snapshots: what appeared, disappeared, or changed.

use crate::snapshot::Snapshot;
use serde::Serialize;
use std::collections::BTreeSet;

#[derive(Debug, Default, PartialEq, Serialize)]
pub struct Diff {
    pub tools_added: Vec<String>,
    pub tools_removed: Vec<String>,
    /// (name, old version, new version)
    pub tools_changed: Vec<(String, Option<String>, Option<String>)>,
    pub extensions_added: Vec<String>,
    pub extensions_removed: Vec<String>,
    pub path_added: Vec<String>,
    pub path_removed: Vec<String>,
    /// Entries present in both snapshots resolve in a different order.
    pub path_reordered: bool,
}

impl Diff {
    pub fn is_empty(&self) -> bool {
        self.tools_added.is_empty()
            && self.tools_removed.is_empty()
            && self.tools_changed.is_empty()
            && self.extensions_added.is_empty()
            && self.extensions_removed.is_empty()
            && self.path_added.is_empty()
            && self.path_removed.is_empty()
            && !self.path_reordered
    }
}

fn set_diff(a: &[String], b: &[String]) -> (Vec<String>, Vec<String>) {
    let set_a: BTreeSet<&String> = a.iter().collect();
    let set_b: BTreeSet<&String> = b.iter().collect();
    let added = set_b.difference(&set_a).map(|s| (*s).clone()).collect();
    let removed = set_a.difference(&set_b).map(|s| (*s).clone()).collect();
    (added, removed)
}

/// Entries of `a` that are also in `b`, in order, first occurrence only.
fn common_in_order<'a>(a: &'a [String], b: &[String]) -> Vec<&'a String> {
    let mut seen = BTreeSet::new();
    a.iter()
        .filter(|e| b.contains(e) && seen.insert(*e))
        .collect()
}

/// Diff `new` against `old`: added means present in `new`, absent in `old`.
pub fn diff(old: &Snapshot, new: &Snapshot) -> Diff {
    let mut result = Diff::default();
    for tool in &new.tools {
        match old.tool(&tool.name) {
            None => result.tools_added.push(tool.name.clone()),
            Some(prev) if prev.version != tool.version => {
                result.tools_changed.push((
                    tool.name.clone(),
                    prev.version.clone(),
                    tool.version.clone(),
                ));
            }
            _ => {}
        }
    }
    for tool in &old.tools {
        if new.tool(&tool.name).is_none() {
            result.tools_removed.push(tool.name.clone());
        }
    }
    let (ext_added, ext_removed) = set_diff(&old.vscode_extensions, &new.vscode_extensions);
    result.extensions_added = ext_added;
    result.extensions_removed = ext_removed;
    let (path_added, path_removed) = set_diff(&old.path_entries, &new.path_entries);
    result.path_added = path_added;
    result.path_removed = path_removed;
    result.path_reordered = common_in_order(&old.path_entries, &new.path_entries)
        != common_in_order(&new.path_entries, &old.path_entries);
    result
}

pub fn print_human(d: &Diff) {
    if d.is_empty() {
        println!("No differences. The two snapshots match.");
        return;
    }
    let section = |title: &str, items: &[String], sign: &str| {
        if !items.is_empty() {
            println!("{title}");
            for item in items {
                println!("  {sign} {item}");
            }
        }
    };
    section("Tools added:", &d.tools_added, "+");
    section("Tools removed:", &d.tools_removed, "-");
    if !d.tools_changed.is_empty() {
        println!("Tools changed:");
        for (name, old_v, new_v) in &d.tools_changed {
            println!(
                "  ~ {name}: {} -> {}",
                old_v.as_deref().unwrap_or("unknown"),
                new_v.as_deref().unwrap_or("unknown")
            );
        }
    }
    section("VS Code extensions added:", &d.extensions_added, "+");
    section("VS Code extensions removed:", &d.extensions_removed, "-");
    section("PATH entries added:", &d.path_added, "+");
    section("PATH entries removed:", &d.path_removed, "-");
    if d.path_reordered {
        println!("PATH order changed: a different copy of a tool may win.");
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::snapshot::ToolState;

    fn snap(tools: Vec<(&str, Option<&str>)>, exts: Vec<&str>, path: Vec<&str>) -> Snapshot {
        Snapshot {
            devsnap_version: "0.1.0".into(),
            created_at_unix: 0,
            os: "windows".into(),
            arch: "x86_64".into(),
            tools: tools
                .into_iter()
                .map(|(name, version)| ToolState {
                    name: name.into(),
                    path: format!("C:\\tools\\{name}.exe"),
                    version: version.map(|v| v.into()),
                })
                .collect(),
            vscode_extensions: exts.into_iter().map(|s| s.into()).collect(),
            path_entries: path.into_iter().map(|s| s.into()).collect(),
        }
    }

    #[test]
    fn identical_snapshots_have_empty_diff() {
        let a = snap(vec![("git", Some("2.47"))], vec!["a.b"], vec!["C:\\x"]);
        assert!(diff(&a, &a).is_empty());
    }

    #[test]
    fn detects_path_reorder_but_not_plain_additions() {
        let old = snap(vec![], vec![], vec!["C:\\a", "C:\\b"]);
        let swapped = snap(vec![], vec![], vec!["C:\\b", "C:\\a"]);
        let added = snap(vec![], vec![], vec!["C:\\new", "C:\\a", "C:\\b", "C:\\a"]);
        assert!(diff(&old, &swapped).path_reordered);
        assert!(!diff(&old, &swapped).is_empty());
        assert!(!diff(&old, &added).path_reordered);
    }

    #[test]
    fn detects_added_removed_and_changed() {
        let old = snap(
            vec![("git", Some("2.47")), ("node", Some("v20"))],
            vec!["a.b"],
            vec!["C:\\x"],
        );
        let new = snap(
            vec![("git", Some("2.48")), ("cargo", Some("1.84"))],
            vec!["a.b", "c.d"],
            vec!["C:\\x", "C:\\y"],
        );
        let d = diff(&old, &new);
        assert_eq!(d.tools_added, vec!["cargo"]);
        assert_eq!(d.tools_removed, vec!["node"]);
        assert_eq!(
            d.tools_changed,
            vec![("git".into(), Some("2.47".into()), Some("2.48".into()))]
        );
        assert_eq!(d.extensions_added, vec!["c.d"]);
        assert!(d.extensions_removed.is_empty());
        assert_eq!(d.path_added, vec!["C:\\y"]);
        assert!(d.path_removed.is_empty());
    }
}
