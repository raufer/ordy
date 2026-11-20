// SPDX-License-Identifier: MIT OR Apache-2.0
//! The five classes of hub, their allowances, and the table that gives a hub
//! its class by its folder's place; and where a hub is owed: every crate,
//! every folder between a crate and the repository's top, and every member.
//!
//! A folder inside a crate may hold a hub of its own, of the class "a hub",
//! where that part carries rules of its own. It is never owed, and when it is
//! there it is held like any other. A folder between a crate and the top that
//! the table does not list only groups, and its hub is a map hub.

use std::collections::BTreeSet;

/// The most tokens that the allowances of the hubs along one chain add up to.
pub const CHAIN_TOKENS: usize = 7_800;

/// The most bytes that the hubs along one chain may hold: 32 KiB, where a
/// reader that adds hubs up stops adding them.
pub const CHAIN_BYTES: usize = 32 * 1024;

/// Names a class of hub.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Class {
    /// The root hub.
    Root,
    /// The workspace hub, `crates/`.
    Workspace,
    /// A row, a member or a crate with no words of its own, or a folder
    /// inside a crate.
    Hub,
    /// A folder that only groups.
    MapHub,
    /// A context, or a row, a member or a crate with words of its own.
    LanguageHub,
}

impl Class {
    /// Returns the class as a hub's finding names it.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Root => "the root hub",
            Self::Workspace => "the workspace hub",
            Self::Hub => "a hub",
            Self::MapHub => "a map hub",
            Self::LanguageHub => "a language hub",
        }
    }

    /// Returns the most lines a hub of this class holds.
    #[must_use]
    pub const fn lines(self) -> usize {
        match self {
            Self::Root => 100,
            Self::Workspace => 80,
            Self::Hub => 60,
            Self::MapHub => 30,
            Self::LanguageHub => 200,
        }
    }

    /// Returns the most tokens a hub of this class holds.
    #[must_use]
    pub const fn tokens(self) -> usize {
        match self {
            Self::Root => 1_200,
            Self::Workspace => 800,
            Self::Hub => 600,
            Self::MapHub => 250,
            Self::LanguageHub => 2_400,
        }
    }

    /// Returns whether a hub of this class carries `## Language`: the
    /// workspace hub and a language hub always, the others never.
    #[must_use]
    pub const fn speaks(self) -> bool {
        match self {
            Self::Workspace | Self::LanguageHub => true,
            Self::Root | Self::Hub | Self::MapHub => false,
        }
    }
}

/// The members: the folders at the repository's top that each hold their own
/// kind of thing. One that is on disk owes a hub.
pub const MEMBERS: [&str; 10] = [
    "crates", "python", "docs", "site", "spec", "upstream", "corpus", "examples", "harness",
    "tools",
];

/// The row of the contexts, from the top. Under it the table's patterns fit
/// any folder, and the tree gives a class only to a folder that the map
/// names, or that is a crate, lies in one or owes a hub.
pub const CONTEXTS: &str = "crates/contexts";

/// The crates with words of their own, each by its folder from the top.
const SPEAKING: [&str; 11] = [
    "crates/contexts/engine/domain/facts",
    "crates/contexts/engine/domain/graph",
    "crates/contexts/engine/domain/measures",
    "crates/contexts/engine/domain/rules",
    "crates/contexts/engine/domain/impact",
    "crates/contexts/engine/application/run",
    "crates/contexts/engine/application/compat",
    "crates/contexts/engine/infrastructure/parse-ruff",
    "crates/formats",
    "crates/mechanisms/fold",
    "tools/xtask",
];

/// The class of each folder that is not a crate, as a path from the top in
/// which `*` stands for any one folder. The first entry that matches wins.
const LISTED: [(&str, Class); 17] = [
    ("crates", Class::Workspace),
    ("crates/hosts", Class::Hub),
    ("crates/faces", Class::LanguageHub),
    ("crates/contexts", Class::MapHub),
    ("crates/contexts/*", Class::LanguageHub),
    ("crates/contexts/*/*", Class::MapHub),
    ("crates/mechanisms", Class::MapHub),
    ("crates/utils", Class::Hub),
    ("python", Class::LanguageHub),
    ("docs", Class::LanguageHub),
    ("spec", Class::LanguageHub),
    ("upstream", Class::LanguageHub),
    ("tools", Class::Hub),
    ("site", Class::Hub),
    ("corpus", Class::Hub),
    ("examples", Class::Hub),
    ("harness", Class::Hub),
];

/// Returns the class that the table gives the hub in `folder`, a path from
/// the top (`""` for the root), given the folders of the workspace's crates;
/// `None` where the table gives none.
#[must_use]
pub fn class(folder: &str, crates: &[String]) -> Option<Class> {
    if folder.is_empty() {
        return Some(Class::Root);
    }
    if let Some(home) = innermost(folder, crates) {
        return Some(if folder == home && SPEAKING.contains(&home) {
            Class::LanguageHub
        } else {
            Class::Hub
        });
    }
    LISTED
        .iter()
        .find(|(pattern, _)| matches(pattern, folder))
        .map(|(_, class)| *class)
}

/// Returns the folder of the crate that `folder` is, or lies inside: the
/// longest one, where one crate's folder holds another's.
#[must_use]
pub fn innermost<'c>(folder: &str, crates: &'c [String]) -> Option<&'c str> {
    crates
        .iter()
        .map(String::as_str)
        .filter(|home| within(folder, home))
        .max_by_key(|home| home.len())
}

/// Returns every folder that owes a hub: the root, each crate and each member
/// on disk, with every folder between it and the top. `folders` holds every
/// folder on disk.
#[must_use]
pub fn owed(crates: &[String], folders: &BTreeSet<String>) -> BTreeSet<String> {
    let mut wanted = BTreeSet::from([String::new()]);
    let parts = crates.iter().map(String::as_str).chain(
        MEMBERS
            .iter()
            .copied()
            .filter(|member| folders.contains(*member)),
    );
    for part in parts {
        let mut folder = part;
        loop {
            wanted.insert(folder.to_owned());
            match folder.rsplit_once('/') {
                Some((above, _)) => folder = above,
                None => break,
            }
        }
    }
    wanted
}

/// Returns whether `folder` is `home` or lies inside it.
#[must_use]
pub fn within(folder: &str, home: &str) -> bool {
    folder == home
        || folder
            .strip_prefix(home)
            .is_some_and(|rest| rest.starts_with('/'))
}

/// Whether `folder` matches `pattern`, folder by folder.
fn matches(pattern: &str, folder: &str) -> bool {
    let wanted: Vec<&str> = pattern.split('/').collect();
    let parts: Vec<&str> = folder.split('/').collect();
    wanted.len() == parts.len()
        && wanted
            .iter()
            .zip(&parts)
            .all(|(want, part)| *want == "*" || want == part)
}

#[cfg(test)]
mod tests {
    use super::{CHAIN_TOKENS, Class, MEMBERS, class, innermost, owed, within};
    use std::collections::BTreeSet;

    fn crates() -> Vec<String> {
        [
            "crates/formats",
            "crates/faces/cli",
            "crates/hosts/importa",
            "crates/contexts/engine/domain/facts",
            "crates/contexts/engine/ports/ports",
            "crates/contexts/session/domain/facts",
            "crates/mechanisms/fold",
            "crates/utils/paths",
            "tools/xtask",
            "tools/replay",
        ]
        .map(str::to_owned)
        .to_vec()
    }

    /// Each class has the allowance, the name and the `## Language` of the table.
    ///
    /// Scenario: the five classes are each asked for their lines, their tokens, whether they carry `## Language`, and their name in a finding.
    ///
    /// Expected behavior:
    /// - the root holds 100 lines and 1,200 tokens, the workspace hub 80 and 800, a hub 60 and 600, a map hub 30 and 250, a language hub 200 and 2,400;
    /// - the workspace hub and a language hub carry `## Language`, and the other three do not;
    /// - each has the name that a finding gives it: the root hub, the workspace hub, a hub, a map hub, a language hub;
    /// - a chain holds 7,800 tokens.
    #[test]
    fn each_class_has_its_allowance_its_name_and_its_language() {
        let table = [
            (Class::Root, 100, 1_200, false, "the root hub"),
            (Class::Workspace, 80, 800, true, "the workspace hub"),
            (Class::Hub, 60, 600, false, "a hub"),
            (Class::MapHub, 30, 250, false, "a map hub"),
            (Class::LanguageHub, 200, 2_400, true, "a language hub"),
        ];
        for (class, lines, tokens, speaks, name) in table {
            assert_eq!(class.lines(), lines, "{name}");
            assert_eq!(class.tokens(), tokens, "{name}");
            assert_eq!(class.speaks(), speaks, "{name}");
            assert_eq!(class.name(), name);
        }
        assert_eq!(CHAIN_TOKENS, 7_800);
    }

    /// Each folder that is not a crate has the class that the table gives its place.
    ///
    /// Scenario: the root, each folder of the table, a second context and a layer of it, and three folders that the table does not list are each asked for their class.
    ///
    /// Expected behavior:
    /// - the root is the root hub and `crates` the workspace hub;
    /// - the rows `hosts` and `utils` and the members `tools`, `site`, `corpus`, `examples` and `harness` are hubs;
    /// - `contexts`, `mechanisms` and each layer of each context are map hubs;
    /// - the row `faces`, each context and the members `python`, `docs`, `spec` and `upstream` are language hubs;
    /// - a folder of a member, a folder at the top that is no member, and a folder four deep in `contexts` that is no crate have none.
    #[test]
    fn each_folder_has_the_class_of_its_place() {
        let cases = [
            ("", Some(Class::Root)),
            ("crates", Some(Class::Workspace)),
            ("crates/hosts", Some(Class::Hub)),
            ("crates/faces", Some(Class::LanguageHub)),
            ("crates/contexts", Some(Class::MapHub)),
            ("crates/contexts/engine", Some(Class::LanguageHub)),
            ("crates/contexts/session", Some(Class::LanguageHub)),
            ("crates/contexts/engine/domain", Some(Class::MapHub)),
            (
                "crates/contexts/session/infrastructure",
                Some(Class::MapHub),
            ),
            ("crates/mechanisms", Some(Class::MapHub)),
            ("crates/utils", Some(Class::Hub)),
            ("python", Some(Class::LanguageHub)),
            ("docs", Some(Class::LanguageHub)),
            ("spec", Some(Class::LanguageHub)),
            ("upstream", Some(Class::LanguageHub)),
            ("tools", Some(Class::Hub)),
            ("site", Some(Class::Hub)),
            ("corpus", Some(Class::Hub)),
            ("examples", Some(Class::Hub)),
            ("harness", Some(Class::Hub)),
            ("docs/spec", None),
            ("LICENSES", None),
            ("crates/contexts/engine/domain/graph", None),
        ];
        for (folder, expected) in cases {
            assert_eq!(class(folder, &crates()), expected, "{folder}");
        }
    }

    /// A crate is a language hub where it has words of its own, and a hub elsewhere; a folder inside a crate is a hub.
    ///
    /// Scenario: each of the eleven crates with words of their own is the workspace's one crate and is asked for its class; then, in a workspace of ten crates, crates with no words, a crate named `facts` in the other context, and folders inside crates.
    ///
    /// Expected behavior:
    /// - each of the eleven is a language hub, by its folder and not by its last folder's name: `facts` of the session is a hub;
    /// - the program, a face, a port, a crate of `utils` and a tool with no words are hubs;
    /// - a folder inside a crate is a hub, inside a crate with words too.
    #[test]
    fn a_crate_is_a_language_hub_where_it_has_words_and_a_folder_inside_a_crate_is_a_hub() {
        for home in [
            "crates/contexts/engine/domain/facts",
            "crates/contexts/engine/domain/graph",
            "crates/contexts/engine/domain/measures",
            "crates/contexts/engine/domain/rules",
            "crates/contexts/engine/domain/impact",
            "crates/contexts/engine/application/run",
            "crates/contexts/engine/application/compat",
            "crates/contexts/engine/infrastructure/parse-ruff",
            "crates/formats",
            "crates/mechanisms/fold",
            "tools/xtask",
        ] {
            assert_eq!(
                class(home, &[home.to_owned()]),
                Some(Class::LanguageHub),
                "{home}"
            );
        }
        for folder in [
            "crates/contexts/session/domain/facts",
            "crates/hosts/importa",
            "crates/faces/cli",
            "crates/contexts/engine/ports/ports",
            "crates/utils/paths",
            "tools/replay",
            "tools/xtask/src/map",
            "crates/formats/src/output",
            "crates/faces/cli/tests/it",
        ] {
            assert_eq!(class(folder, &crates()), Some(Class::Hub), "{folder}");
        }
    }

    /// A hub is owed at each crate, at each folder above it and at each member on disk.
    ///
    /// Scenario: a workspace of the program, a crate of the engine's domain and the tool; on disk, the members `docs`, `tools` and `crates`, and `LICENSES`, which is no member.
    ///
    /// Expected behavior:
    /// - the root, each crate, a tool among them, and each folder between a crate and the top owe a hub;
    /// - `docs`, a member on disk that holds no crate, owes one;
    /// - `python`, a member that is not on disk, `LICENSES`, and a folder inside a crate owe none.
    #[test]
    fn a_hub_is_owed_at_each_crate_each_folder_above_it_and_each_member_on_disk() {
        let crates = [
            "crates/hosts/importa",
            "crates/contexts/engine/domain/facts",
            "tools/xtask",
        ]
        .map(str::to_owned);
        let folders: BTreeSet<String> = ["docs", "tools", "crates", "LICENSES", "tools/xtask/src"]
            .map(str::to_owned)
            .into();

        let wanted: Vec<String> = owed(&crates, &folders).into_iter().collect();

        assert_eq!(
            wanted,
            [
                "",
                "crates",
                "crates/contexts",
                "crates/contexts/engine",
                "crates/contexts/engine/domain",
                "crates/contexts/engine/domain/facts",
                "crates/hosts",
                "crates/hosts/importa",
                "docs",
                "tools",
                "tools/xtask",
            ]
        );
    }

    /// Every member on disk owes a hub, and one that is not on disk owes none.
    ///
    /// Scenario: a workspace with no crate; first every member is on disk, then none.
    ///
    /// Expected behavior:
    /// - with all ten on disk, the root and the ten members owe a hub;
    /// - with none on disk, the root alone does.
    #[test]
    fn every_member_on_disk_owes_a_hub() {
        let all: BTreeSet<String> = MEMBERS.map(str::to_owned).into();

        let wanted: Vec<String> = owed(&[], &all).into_iter().collect();

        assert_eq!(
            wanted,
            [
                "", "corpus", "crates", "docs", "examples", "harness", "python", "site", "spec",
                "tools", "upstream",
            ]
        );
        assert_eq!(
            owed(&[], &BTreeSet::new()).into_iter().collect::<Vec<_>>(),
            [""]
        );
    }

    /// A folder belongs to the innermost crate whose folder holds it, and a folder whose name only begins like a crate's to none.
    ///
    /// Scenario: one crate's folder holds another's; a folder of the inner one, a folder of the outer one, and a folder beside it whose name begins with the outer one's are each asked for their crate.
    ///
    /// Expected behavior:
    /// - the inner crate's folder is the inner crate's, and a folder of the outer one outside it the outer one's;
    /// - `crates/graphs` is in no crate, since `crates/graph` only begins its name;
    /// - a crate's folder lies within itself, and the folder above a crate does not lie within it.
    #[test]
    fn a_folder_belongs_to_the_innermost_crate_that_holds_it() {
        let crates = ["crates/graph", "crates/graph/inner"].map(str::to_owned);

        assert_eq!(
            innermost("crates/graph/inner/src", &crates),
            Some("crates/graph/inner")
        );
        assert_eq!(innermost("crates/graph/src", &crates), Some("crates/graph"));
        assert_eq!(innermost("crates/graphs", &crates), None);
        assert!(within("crates/graph", "crates/graph"));
        assert!(!within("crates", "crates/graph"));
    }
}
