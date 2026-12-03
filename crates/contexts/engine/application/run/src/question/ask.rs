// SPDX-License-Identifier: MIT OR Apache-2.0
//! A question asked of a frozen graph: its sets named, a set that names nothing refused, and the witness or the members found (sections 2 to 4 of `docs/spec/questions.md`).

use std::collections::BTreeSet;

use graph::{
    Certainty, Direction, Followed, Graph, Head, Hop as Hopped, Loads, Node, Selector, Set,
    Witness as Witnessed,
};
use spelling::distance;

use super::answer::{Chain, Found, Hop, HopWord, Members, Sure, Witness};
use super::asked::{Part, Unasked};
use super::read::{Read, spelled, strict};

/// How many of the nearest files a set that names nothing offers, at most.
const NEAREST: usize = 3;

/// Returns how surely `certainty` holds, in the question's words.
const fn sure(certainty: Certainty) -> Sure {
    match certainty {
        Certainty::Certain => Sure::Certain,
        Certainty::Possible => Sure::Possible,
    }
}

/// Returns `loads` as a hop word.
const fn word(loads: Loads) -> HopWord {
    match loads {
        Loads::AtImport => HopWord::AtImport,
        Loads::Later => HopWord::Later,
        Loads::ForTypes => HopWord::ForTypes,
    }
}

/// Returns the name of `node` on `graph`: a file's path from the top, or
/// `ext:` and a package's dotted name.
fn named(graph: &Graph<'_, Head>, node: Node<Head>) -> String {
    match node {
        Node::File(file) => graph.path(file).unwrap_or_default().to_owned(),
        Node::External(package) => {
            format!("ext:{}", graph.external_name(package).unwrap_or_default())
        }
    }
}

/// Returns `hop` in the question's words: the edge that it shows, with its
/// line where it keeps one.
fn hop(graph: &Graph<'_, Head>, hop: &Hopped<Head>) -> Hop {
    let (line, mechanism) = match hop {
        Hopped::File(edge) => (
            graph.line(*edge),
            graph.label(edge.mechanism).unwrap_or_default(),
        ),
        Hopped::External(edge) => (graph.external_line(*edge), graph::IMPORT_STATEMENT),
    };
    Hop {
        file: named(graph, Node::File(hop.from())),
        line: line.map(std::num::NonZeroU32::get),
        imports: named(graph, hop.to()),
        sure: sure(hop.certainty()),
        when: word(hop.loads()),
        mechanism: mechanism.to_owned(),
    }
}

/// Returns `witness` in the question's words.
fn witness(graph: &Graph<'_, Head>, witness: &Witnessed<Head>) -> Witness {
    Witness {
        sure: sure(witness.certainty()),
        weakest: witness.weakest().map(word),
        start: named(graph, witness.start),
        end: named(graph, witness.end()),
        hops: witness.hops.iter().map(|each| hop(graph, each)).collect(),
    }
}

/// Returns the paths of the files of `graph` nearest to `path`, at most
/// [`NEAREST`], the nearest first, and those equally near in the order of
/// their paths.
fn nearest(graph: &Graph<'_, Head>, path: &str) -> Vec<String> {
    let mut measured: Vec<(usize, &str)> = graph
        .files()
        .filter_map(|file| graph.path(file))
        .map(|each| (distance(path, each), each))
        .collect();
    measured.sort_unstable();
    measured
        .into_iter()
        .take(NEAREST)
        .map(|(_, each)| each.to_owned())
        .collect()
}

/// Returns the one node that `set` names on `graph`, written `//` and its
/// path or `ext:` and its name, where it names one and nothing else.
fn one(graph: &Graph<'_, Head>, set: &Set<Head>) -> Option<String> {
    let files: Vec<_> = set.files(graph).take(2).collect();
    let externals: Vec<_> = set.externals().take(2).collect();
    match (files.as_slice(), externals.as_slice()) {
        ([file], []) => Some(format!("//{}", graph.path(*file)?)),
        ([], [package]) => Some(format!("ext:{}", graph.external_name(*package)?)),
        _ => None,
    }
}

/// Returns the one file that `set` names on `graph`, written `//` and its
/// path, where it names one file and nothing else.
fn one_file(graph: &Graph<'_, Head>, set: &Set<Head>) -> Option<String> {
    one(graph, set).filter(|node| node.starts_with("//"))
}

/// The graph that a question is asked of, with what it follows.
struct On<'g, 'bytes> {
    /// The graph.
    graph: &'g Graph<'bytes, Head>,
    /// What is followed: every edge up to the point.
    followed: Followed,
}

impl On<'_, '_> {
    /// Returns the set that `selector` names, at a positive place.
    fn positive(&self, selector: &Selector) -> Set<Head> {
        selector
            .set(self.graph, strict(&self.followed), None)
            .unwrap_or_else(|_| Set::of_files([], []))
    }

    /// Returns the set that `selector` names, at a negative place: a set
    /// to avoid, or one taken away.
    fn negative(&self, selector: Option<&Selector>) -> Set<Head> {
        selector
            .and_then(|selector| {
                selector
                    .set(self.graph, strict(&self.followed).flipped(), None)
                    .ok()
            })
            .unwrap_or_else(|| Set::of_files([], []))
    }

    /// Returns the set that `selector`, the part `part`, names, refused
    /// where it names no file and no package.
    fn named(&self, selector: &Selector, part: Part) -> Result<Set<Head>, Unasked> {
        let set = self.positive(selector);
        if set.files(self.graph).next().is_some() || set.externals().next().is_some() {
            return Ok(set);
        }
        Err(Unasked::NamesNothing {
            part,
            selector: selector.to_string(),
            nearest: selector
                .path()
                .map_or_else(Vec::new, |path| nearest(self.graph, path)),
        })
    }
}

/// Returns the selector that the text `set`, a canonical form, writes,
/// narrowed: intersected with `only` and with `exclude` taken away, each
/// where it is given.
///
/// # Errors
///
/// [`Unasked::NoSelector`], where the text so made does not read, which a
/// canonical form always does (8.26 of `docs/spec/selector.md`).
fn narrowed(
    set: &str,
    only: Option<&Selector>,
    exclude: Option<&Selector>,
) -> Result<Selector, Unasked> {
    let mut text = format!("({set})");
    if let Some(only) = only {
        text = format!("({text} intersect ({only}))");
    }
    if let Some(exclude) = exclude {
        text = format!("({text} except ({exclude}))");
    }
    Selector::read(&text, "").map_err(|refusal| Unasked::NoSelector {
        part: if exclude.is_some() {
            Part::Exclude
        } else {
            Part::Only
        },
        at: refusal.at,
        why: refusal.reason.to_string(),
    })
}

/// Returns what `why` answers on `graph` of `read`: the witness from the
/// first set to the second, narrowed, avoiding the set to avoid.
///
/// # Errors
///
/// [`Unasked::NamesNothing`], where the first set, or the second before it
/// is narrowed, names nothing of the graph.
pub(crate) fn why(graph: &Graph<'_, Head>, read: &Read) -> Result<Chain, Unasked> {
    let on = On {
        graph,
        followed: Followed::up_to(read.point),
    };
    let Some(to) = &read.to else {
        return Err(Unasked::NoSelector {
            part: Part::To,
            at: 0,
            why: "`why` asks for a second set.".to_owned(),
        });
    };
    let from_set = on.named(&read.asked, Part::Asked)?;
    let to_set = on.named(to, Part::To)?;
    let to = narrowed(&to.to_string(), read.only.as_ref(), read.exclude.as_ref())?;
    let ends = on.positive(&to);
    let avoided = on.negative(read.avoiding.as_ref());
    let found = graph
        .witness(&from_set, &ends, &on.followed, &avoided)
        .map(|chain| witness(graph, &chain));
    Ok(Chain {
        from: read.asked.to_string(),
        to: to.to_string(),
        when: spelled(read.point).to_owned(),
        avoiding: read.avoiding.as_ref().map(Selector::to_string),
        witness: found,
        found: Found {
            asked: one_file(graph, &from_set),
            to: one(graph, &to_set),
        },
    })
}

/// Returns what `reach`, or `dependents`, answers on `graph` of `read`, as
/// `direction` says: every file and package of the possible graph's
/// answer, each with how surely, narrowed.
///
/// # Errors
///
/// [`Unasked::NamesNothing`], where the set asked of names nothing of the
/// graph.
pub(crate) fn reached(
    graph: &Graph<'_, Head>,
    read: &Read,
    direction: Direction,
) -> Result<Members, Unasked> {
    let on = On {
        graph,
        followed: Followed::up_to(read.point),
    };
    let asked = on.named(&read.asked, Part::Asked)?;
    let avoided = on.negative(read.avoiding.as_ref());
    let all = graph.reached(&asked, &on.followed, &avoided, direction);
    let kept = read.only.as_ref().map(|only| on.positive(only));
    let dropped = on.negative(read.exclude.as_ref());
    let (kept_files, kept_packages) = kept.as_ref().map_or((None, None), |kept| {
        (
            Some(kept.files(graph).collect::<BTreeSet<_>>()),
            Some(kept.externals().collect::<BTreeSet<_>>()),
        )
    });
    let dropped_files: BTreeSet<_> = dropped.files(graph).collect();
    let dropped_packages: BTreeSet<_> = dropped.externals().collect();
    let files = all
        .files
        .iter()
        .filter(|(file, _)| kept_files.as_ref().is_none_or(|kept| kept.contains(file)))
        .filter(|(file, _)| !dropped_files.contains(file))
        .map(|(file, certainty)| (named(graph, Node::File(*file)), sure(*certainty)))
        .collect();
    let packages = all
        .externals
        .iter()
        .filter(|(package, _)| {
            kept_packages
                .as_ref()
                .is_none_or(|kept| kept.contains(package))
        })
        .filter(|(package, _)| !dropped_packages.contains(package))
        .map(|(package, certainty)| {
            (
                graph.external_name(*package).unwrap_or_default().to_owned(),
                sure(*certainty),
            )
        })
        .collect();
    let call = match direction {
        Direction::Reach => "reach",
        Direction::Dependents => "dependents",
    };
    let mut parts = vec![read.asked.to_string()];
    parts.extend(read.when.map(|when| format!("when={}", spelled(when))));
    parts.extend(
        read.avoiding
            .as_ref()
            .map(|avoiding| format!("avoiding=({avoiding})")),
    );
    let set = format!("{call}({})", parts.join(", "));
    Ok(Members {
        selector: narrowed(&set, read.only.as_ref(), read.exclude.as_ref())?.to_string(),
        when: spelled(read.point).to_owned(),
        files,
        packages,
        found: Found {
            asked: one_file(graph, &asked),
            to: None,
        },
    })
}
