// SPDX-License-Identifier: MIT OR Apache-2.0
//! The answers of the questions, in the engine's own words: the chain that `why` finds, and the members that `reach` and `dependents` list.

/// How surely a chain, an edge or a member holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Sure {
    /// Certain edges alone make it.
    Certain,
    /// A possible edge takes part.
    Possible,
}

/// When the target of an edge loads.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum HopWord {
    /// At import.
    AtImport,
    /// Later.
    Later,
    /// For types only.
    ForTypes,
}

/// One hop of a witness: the file that it leaves and the line there, the
/// file or the package that it reaches, and the certainty, hop word and
/// mechanism of the edge that it shows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Hop {
    /// The path of the file that it leaves, from the top.
    pub file: String,
    /// The line that it shows, where its edge keeps one.
    pub line: Option<u32>,
    /// The path of the file that it reaches, or `ext:` and a package's
    /// dotted name.
    pub imports: String,
    /// Whether the edge that it shows is certain.
    pub sure: Sure,
    /// When that edge's target loads.
    pub when: HopWord,
    /// The label of that edge's mechanism.
    pub mechanism: String,
}

/// The witness of a `why`: whether it is certain, its weakest hop word,
/// its first and last nodes, and its hops in the route's order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Witness {
    /// Whether every hop shows a certain edge.
    pub sure: Sure,
    /// The weakest hop word of its hops; none for a witness of no hop.
    pub weakest: Option<HopWord>,
    /// The path of its first file, or `ext:` and a package's name.
    pub start: String,
    /// The path of its last file, or `ext:` and a package's name.
    pub end: String,
    /// Its hops.
    pub hops: Vec<Hop>,
}

/// What the sets of a question name, where each is one node: what a next
/// action may name, as the program found it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Found {
    /// The one file that the set asked of names, where it names one file
    /// and nothing else, written `//` and its path.
    pub asked: Option<String>,
    /// The one file or package that the second set of a `why` names, where
    /// it names one and nothing else, written `//` and its path or `ext:`
    /// and its name.
    pub to: Option<String>,
}

/// What `why` answers: the canonical forms of its sets, its point, and the
/// witness where there is one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Chain {
    /// The first set's canonical form.
    pub from: String,
    /// The second set's canonical form, narrowed as it was asked.
    pub to: String,
    /// The point, as a selector writes it.
    pub when: String,
    /// The set avoided's canonical form, where one was given.
    pub avoiding: Option<String>,
    /// The witness, where there is one.
    pub witness: Option<Witness>,
    /// What the sets name, where each is one node.
    pub found: Found,
}

/// What `reach` and `dependents` answer: the canonical form of the set
/// listed, its point, and its files and packages, each with how surely.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Members {
    /// The canonical form of the set listed.
    pub selector: String,
    /// The point, as a selector writes it.
    pub when: String,
    /// Each file, by its path from the top, in the order of the paths.
    pub files: Vec<(String, Sure)>,
    /// Each external package, by its dotted name, in the order of the
    /// names.
    pub packages: Vec<(String, Sure)>,
    /// What the set asked of names, where it is one file.
    pub found: Found,
}
