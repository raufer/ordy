// SPDX-License-Identifier: MIT OR Apache-2.0
//! What the workspace declares, as the map lint reads it: each member, the
//! dependencies its manifest declares and in which section, and its examples
//! and benches, from `cargo metadata --no-deps`; the entries of `members` in
//! the root `Cargo.toml`; and every crate on disk under `crates/` and `tools/`.

use std::path::Path;

use serde_json::Value;
use toml::de::{DeTable, DeValue};

use crate::context::{self, Context, text_at};
use crate::finding::{ToolFailure, relative};
use crate::map::table::line_of;
use crate::system::System;

/// The folders under which every crate of the repository sits.
pub const CRATE_FOLDERS: [&str; 2] = ["crates", "tools"];

/// What the name of a crate of the product opens with, as a manifest states it.
pub const PUBLISHED: &str = "importa-";

/// Returns a crate's word, the name its folder, the map and the code give it:
/// the name its manifest states less [`PUBLISHED`], such as `formats` for
/// `importa-formats`.
#[must_use]
pub fn word(name: &str) -> &str {
    name.strip_prefix(PUBLISHED).unwrap_or(name)
}

/// Returns the name that the manifest of a crate of the product states, for
/// a folder named `leaf`: `importa-<leaf>`, save the program, the one crate
/// whose folder is the prefix's own word, `importa`, which is named by that
/// word alone, so that `cargo install importa` builds it.
#[must_use]
pub fn published(leaf: &str) -> String {
    if PUBLISHED.strip_suffix('-') == Some(leaf) {
        leaf.to_owned()
    } else {
        format!("{PUBLISHED}{leaf}")
    }
}

/// Names the section of a manifest that declares a dependency.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Section {
    /// `[dependencies]`: the crate's own code uses it.
    Normal,
    /// `[dev-dependencies]`: its tests, benches and examples use it.
    Tests,
    /// `[build-dependencies]`: its build script uses it.
    Build,
}

impl Section {
    /// Returns the section's table, as a manifest spells it.
    #[must_use]
    pub const fn table(self) -> &'static str {
        match self {
            Self::Normal => "dependencies",
            Self::Tests => "dev-dependencies",
            Self::Build => "build-dependencies",
        }
    }
}

/// Holds one dependency that a member's manifest declares.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Dependency {
    /// The crate depended on, by the name its manifest states.
    pub name: String,
    /// The key that declares it, which differs from the name when renamed.
    pub key: String,
    /// The section that declares it.
    pub section: Section,
    /// Its folder from the root, for a dependency by path.
    pub folder: Option<String>,
    /// The target it is declared for, such as `cfg(unix)`, when its section
    /// sits under a `[target.<target>]` table.
    pub target: Option<String>,
}

/// Holds one member of the workspace.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Member {
    /// The crate's name, as its manifest states it.
    pub name: String,
    /// Its word, the name the map and the code give it ([`word`]).
    pub word: String,
    /// Its folder, from the root.
    pub folder: String,
    /// Its manifest, from the root.
    pub manifest: String,
    /// The dependencies its manifest declares.
    pub dependencies: Vec<Dependency>,
    /// Its examples and benches, each as a reader names it, such as
    /// ``example `serve` ``.
    pub examples_and_benches: Vec<String>,
}

/// Reads the members of the workspace from cargo's own description of it.
///
/// # Errors
///
/// Returns cargo's failure when the description cannot be had or read.
pub fn read(context: &Context, system: &dyn System) -> Result<Vec<Member>, ToolFailure> {
    let text = context::described(system, &context.cargo, &context.root)?;
    members(&text, &context.root).map_err(|why| context::unread(&why))
}

/// Reads the members from what `cargo metadata --no-deps` printed.
///
/// # Errors
///
/// Returns what is missing when the text is not cargo's description of a
/// workspace.
pub fn members(text: &str, root: &Path) -> Result<Vec<Member>, String> {
    let metadata: Value =
        serde_json::from_str(text).map_err(|error| format!("no JSON: {error}"))?;
    let packages = metadata
        .get("packages")
        .and_then(Value::as_array)
        .ok_or("no `packages`")?;
    packages
        .iter()
        .map(|package| member(package, root))
        .collect()
}

fn member(package: &Value, root: &Path) -> Result<Member, String> {
    let name = text_at(package, "name")?;
    let manifest = relative(&text_at(package, "manifest_path")?, root);
    let folder = manifest
        .trim_end_matches("Cargo.toml")
        .trim_end_matches('/')
        .to_owned();
    let dependencies = list_at(package, "dependencies")?
        .iter()
        .map(|dependency| declared(dependency, root))
        .collect::<Result<_, _>>()?;
    let mut examples_and_benches = Vec::new();
    for target in list_at(package, "targets")? {
        let kinds = list_at(target, "kind")?;
        for kind in ["example", "bench"] {
            if kinds.iter().any(|found| found.as_str() == Some(kind)) {
                examples_and_benches.push(format!("{kind} `{}`", text_at(target, "name")?));
            }
        }
    }
    Ok(Member {
        word: word(&name).to_owned(),
        name,
        folder,
        manifest,
        dependencies,
        examples_and_benches,
    })
}

fn declared(dependency: &Value, root: &Path) -> Result<Dependency, String> {
    let name = text_at(dependency, "name")?;
    let section = match dependency.get("kind").and_then(Value::as_str) {
        None | Some("normal") => Section::Normal,
        Some("dev") => Section::Tests,
        Some("build") => Section::Build,
        Some(other) => return Err(format!("a dependency of the unknown kind `{other}`")),
    };
    let key = dependency
        .get("rename")
        .and_then(Value::as_str)
        .map_or_else(|| name.clone(), str::to_owned);
    let folder = dependency
        .get("path")
        .and_then(Value::as_str)
        .map(|path| relative(path, root));
    let target = dependency
        .get("target")
        .and_then(Value::as_str)
        .map(str::to_owned);
    Ok(Dependency {
        name,
        key,
        section,
        folder,
        target,
    })
}

fn list_at<'v>(value: &'v Value, key: &str) -> Result<&'v Vec<Value>, String> {
    value
        .get(key)
        .and_then(Value::as_array)
        .ok_or_else(|| format!("no `{key}`"))
}

/// Returns each entry of `members` in a root manifest, with its line.
///
/// # Errors
///
/// Returns the reason when the manifest is not TOML that can be read.
pub fn entries(manifest: &str) -> Result<Vec<(String, u32)>, String> {
    let document = DeTable::parse(manifest).map_err(|error| error.message().trim().to_owned())?;
    let Some(DeValue::Array(members)) = document
        .get_ref()
        .get("workspace")
        .and_then(|workspace| workspace.get_ref().as_table())
        .and_then(|workspace| workspace.get("members"))
        .map(toml::Spanned::get_ref)
    else {
        return Ok(Vec::new());
    };
    Ok(members
        .into_iter()
        .filter_map(|entry| {
            let text = entry.get_ref().as_str()?;
            Some((text.to_owned(), line_of(manifest, entry.span().start)))
        })
        .collect())
}

/// Returns the line of a manifest that declares `dependency`: its key in its
/// section, under the `[target.<target>]` table that cargo names for it when
/// it names one, and else at the top; 1 when the key is not found there.
#[must_use]
pub fn declared_at(manifest: &str, dependency: &Dependency) -> u32 {
    let Ok(document) = DeTable::parse(manifest) else {
        return 1;
    };
    let top = document.get_ref();
    let under = dependency.target.as_ref().and_then(|wanted| {
        top.get("target")
            .and_then(|targets| targets.get_ref().as_table())
            .and_then(|targets| targets.get(wanted.as_str()))
            .and_then(|target| target.get_ref().as_table())
    });
    let table = match (&dependency.target, under) {
        (None, _) => Some(top),
        (Some(_), found) => found,
    };
    table
        .into_iter()
        .filter_map(|table| table.get(dependency.section.table()))
        .filter_map(|section| section.get_ref().as_table())
        .find_map(|section| {
            section
                .keys()
                .find(|key| key.get_ref() == dependency.key.as_str())
        })
        .map_or(1, |key| line_of(manifest, key.span().start))
}

/// Returns the folder, from the root, of every crate on disk under
/// [`CRATE_FOLDERS`]. A crate's own folder is not searched further, nor a
/// folder named `target` or one whose name opens with a dot.
#[must_use]
pub fn on_disk(system: &dyn System, root: &Path) -> Vec<String> {
    let mut found = Vec::new();
    let mut pending: Vec<_> = CRATE_FOLDERS
        .iter()
        .map(|folder| root.join(folder))
        .collect();
    while let Some(folder) = pending.pop() {
        let entries = system.list(&folder);
        if entries
            .iter()
            .any(|entry| entry.file_name().is_some_and(|name| name == "Cargo.toml"))
        {
            found.push(relative(&folder.to_string_lossy(), root));
            continue;
        }
        pending.extend(entries.into_iter().filter(|entry| {
            entry
                .file_name()
                .and_then(|name| name.to_str())
                .is_some_and(|name| name != "target" && !name.starts_with('.'))
        }));
    }
    found.sort();
    found
}

#[cfg(test)]
mod tests {
    use super::{Dependency, Section, declared_at, entries, members, published, word};
    use std::path::Path;

    fn dependency(key: &str, section: Section) -> Dependency {
        Dependency {
            name: key.to_owned(),
            key: key.to_owned(),
            section,
            folder: None,
            target: None,
        }
    }

    /// A crate's word is its name less the product's prefix, and a folder gives the name back.
    ///
    /// Scenario: the names `importa-formats`, `importa` and `xtask` are each cut to a word, and the folders `formats` and `importa` each give a name.
    ///
    /// Expected behavior:
    /// - the words are `formats`, `importa` and `xtask`;
    /// - the folder `formats` is named `importa-formats`, and the folder `importa`, the program's, `importa` alone.
    #[test]
    fn a_word_is_a_name_less_the_prefix_and_a_folder_gives_the_name() {
        assert_eq!(word("importa-formats"), "formats");
        assert_eq!(word("importa"), "importa");
        assert_eq!(word("xtask"), "xtask");
        assert_eq!(published("formats"), "importa-formats");
        assert_eq!(published("importa"), "importa");
    }

    /// A dependency is found on the line of its own section.
    ///
    /// Scenario: a manifest declares `facts` for its tests on line 5 and for its own code on line 8, and declares nothing for its build script.
    ///
    /// Expected behavior:
    /// - the normal dependency is on line 8, the tests' on line 5;
    /// - the build script's, which the manifest does not declare, falls on line 1.
    #[test]
    fn a_dependency_is_found_in_its_own_section() {
        let manifest = "[package]\nname = \"graph\"\n\n[dev-dependencies]\nfacts = { path = \"x\" }\n\n[dependencies]\nfacts.workspace = true\n";

        assert_eq!(
            declared_at(manifest, &dependency("facts", Section::Normal)),
            8
        );
        assert_eq!(
            declared_at(manifest, &dependency("facts", Section::Tests)),
            5
        );
        assert_eq!(
            declared_at(manifest, &dependency("facts", Section::Build)),
            1
        );
    }

    /// A renamed dependency is found at the key that declares it.
    ///
    /// Scenario: line 6 of a manifest declares the crate `importa-formats` under the key `formats`.
    ///
    /// Expected behavior:
    /// - the dependency is on line 6, where its key is, whatever its crate is named.
    #[test]
    fn a_renamed_dependency_is_found_at_its_key_not_its_name() {
        let manifest = "[package]\nname = \"cli\"\n\n[dependencies]\nrun = { path = \"z\" }\nformats = { path = \"y\", package = \"importa-formats\" }\n";
        let renamed = Dependency {
            name: "importa-formats".to_owned(),
            key: "formats".to_owned(),
            section: Section::Normal,
            folder: None,
            target: None,
        };

        assert_eq!(declared_at(manifest, &renamed), 6);
    }

    /// A dependency declared as a table of its own, or under a target, is found where cargo says it is declared.
    ///
    /// Scenario: a manifest declares `facts` as `[dependencies.facts]` on line 4, `formats` for the tests of `cfg(unix)` on line 8, and `fold` twice: for `cfg(unix)` on line 11 and for `cfg(windows)` on line 14.
    ///
    /// Expected behavior:
    /// - `facts` is on line 4, and `formats`, with its target, on line 8;
    /// - each declaration of `fold` is on its own line, by its target;
    /// - with no target, or with a target that the manifest does not hold, a dependency declared under a target alone falls on line 1.
    #[test]
    fn a_dependency_declared_as_a_table_or_under_a_target_is_found() {
        let manifest = "[package]\nname = \"graph\"\n\n[dependencies.facts]\npath = \"x\"\n\n[target.'cfg(unix)'.dev-dependencies]\nformats = { path = \"y\" }\n\n[target.'cfg(unix)'.dependencies]\nfold = { path = \"z\" }\n\n[target.'cfg(windows)'.dependencies]\nfold = { path = \"z\" }\n";
        let under = |key: &str, section, target: &str| Dependency {
            target: Some(target.to_owned()),
            ..dependency(key, section)
        };

        assert_eq!(
            declared_at(manifest, &dependency("facts", Section::Normal)),
            4
        );
        assert_eq!(
            declared_at(manifest, &under("formats", Section::Tests, "cfg(unix)")),
            8
        );
        assert_eq!(
            declared_at(manifest, &under("fold", Section::Normal, "cfg(unix)")),
            11
        );
        assert_eq!(
            declared_at(manifest, &under("fold", Section::Normal, "cfg(windows)")),
            14
        );
        assert_eq!(
            declared_at(manifest, &dependency("fold", Section::Normal)),
            1
        );
        assert_eq!(
            declared_at(
                manifest,
                &under("fold", Section::Normal, "cfg(target_os = \"none\")")
            ),
            1
        );
    }

    /// Each entry of `members` is read with its line.
    ///
    /// Scenario: a root manifest names `crates/formats` on line 3 and again on line 4; then a manifest of one crate, and a text that is not TOML, are read.
    ///
    /// Expected behavior:
    /// - both entries are returned, in order, each with its own line;
    /// - a manifest with no workspace has no entry, and one that is not TOML is refused.
    #[test]
    fn each_entry_of_members_comes_with_its_line() {
        let manifest =
            "[workspace]\nmembers = [\n  \"crates/formats\",\n  \"crates/formats\",\n]\n";

        assert_eq!(
            entries(manifest),
            Ok(vec![
                ("crates/formats".to_owned(), 3),
                ("crates/formats".to_owned(), 4)
            ])
        );
        assert_eq!(entries("[package]\nname = \"a\"\n"), Ok(Vec::new()));
        assert!(entries("[workspace").is_err());
    }

    /// Cargo's description gives each dependency's section, key and folder, and each example.
    ///
    /// Scenario: the description of `importa-cli` declares `importa-formats` for its tests under the target `cfg(unix)`, the same crate for its build script under the key `f2`, a third-party crate with no path, a library, an example named `ex` and a bench named `speed`.
    ///
    /// Expected behavior:
    /// - the member's folder is `crates/faces/cli` and its word `cli`;
    /// - its example and its bench are listed as a reader names them, and its library is not;
    /// - the three dependencies come in order, each with its section, its key and, for the two by path, its folder from the root;
    /// - the first keeps the target that cargo names for it, `cfg(unix)`, and the others have none.
    #[test]
    fn the_metadata_gives_each_section_rename_folder_and_example() {
        let text = r#"{"packages":[{"name":"importa-cli","manifest_path":"/r/crates/faces/cli/Cargo.toml",
            "dependencies":[{"name":"importa-formats","kind":"dev","rename":null,"path":"/r/crates/formats","target":"cfg(unix)"},
                            {"name":"importa-formats","kind":"build","rename":"f2","path":"/r/crates/formats","target":null},
                            {"name":"memchr","kind":null,"rename":null}],
            "targets":[{"name":"cli","kind":["lib"]},{"name":"ex","kind":["example"]},{"name":"speed","kind":["bench"]}]}]}"#;

        let read = members(text, Path::new("/r")).expect("the metadata is whole");

        assert_eq!(read[0].folder, "crates/faces/cli");
        assert_eq!(read[0].word, "cli");
        assert_eq!(
            read[0].examples_and_benches,
            ["example `ex`", "bench `speed`"]
        );
        let sections: Vec<(Section, &str, Option<&str>)> = read[0]
            .dependencies
            .iter()
            .map(|found| (found.section, found.key.as_str(), found.folder.as_deref()))
            .collect();
        assert_eq!(
            sections,
            [
                (Section::Tests, "importa-formats", Some("crates/formats")),
                (Section::Build, "f2", Some("crates/formats")),
                (Section::Normal, "memchr", None),
            ]
        );
        let targets: Vec<Option<&str>> = read[0]
            .dependencies
            .iter()
            .map(|found| found.target.as_deref())
            .collect();
        assert_eq!(targets, [Some("cfg(unix)"), None, None]);
    }

    /// A description that lacks a member's dependencies, or holds a kind of dependency that cargo does not have, is refused.
    ///
    /// Scenario: the description of one member holds its targets and no `dependencies`; that of another holds a dependency of the kind `test`; a third is no JSON, and a fourth has no `packages`.
    ///
    /// Expected behavior:
    /// - each reading fails, and says what is missing or unknown.
    #[test]
    fn metadata_without_dependencies_or_with_an_unknown_kind_is_refused() {
        let text = r#"{"packages":[{"name":"a","manifest_path":"/r/a/Cargo.toml","targets":[]}]}"#;
        let kind = r#"{"packages":[{"name":"a","manifest_path":"/r/a/Cargo.toml","dependencies":[{"name":"b","kind":"test"}],"targets":[]}]}"#;

        assert_eq!(
            members(text, Path::new("/r")),
            Err("no `dependencies`".to_owned())
        );
        assert_eq!(
            members(kind, Path::new("/r")),
            Err("a dependency of the unknown kind `test`".to_owned())
        );
        assert!(members("warning", Path::new("/r")).is_err_and(|why| why.starts_with("no JSON")));
        assert_eq!(
            members(r#"{"workspace_root":"/r"}"#, Path::new("/r")),
            Err("no `packages`".to_owned())
        );
    }
}
