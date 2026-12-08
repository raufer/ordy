// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a set of drawn facts holds, as one word for each thing seen: each
//! alternative of each sum, by a match in full, each list that holds an
//! item, each width of UTF-8, each number, a wide column on its own, a file
//! whose text was not read both saying nothing and saying something, an
//! index past the enclosures, an anchor past the imports, known strings
//! out of order and a clause said to catch that is no `try` clause held. The
//! fuzz holds it whole, so that a generator that stops drawing a shape is
//! red.

use std::collections::BTreeSet;

use crate::{
    Anchor, Autouse, Body, Cap, Change, Clause, Defined, Definition, Enclosure, Extent, Facts,
    Fixture, FixtureName, FixtureValue, Folded, Guard, Import, Imported, Names, Origin,
    ParseStatus, Pragma, Request, Requested, Values, Within,
};

/// The words seen so far.
#[derive(Default)]
struct Seen(BTreeSet<String>);

impl Seen {
    /// Adds `word`.
    fn saw(&mut self, word: &str) {
        self.0.insert(word.to_owned());
    }

    /// Adds `list` when it holds an item.
    fn list<T>(&mut self, list: &[T], word: &str) {
        if !list.is_empty() {
            self.saw(word);
        }
    }

    /// Adds the widths of `text`'s characters, and whether it is empty or past 127 bytes.
    fn text(&mut self, text: &str) {
        if text.is_empty() {
            self.saw("a text with no character");
        }
        if text.len() > 127 {
            self.saw("a text of more than 127 bytes");
        }
        for character in text.chars() {
            self.saw(&format!("a character of width {}", character.len_utf8()));
        }
    }

    /// Adds a number of 32 bits.
    fn number(&mut self, number: u32) {
        self.saw(&format!("number {number}"));
    }

    /// Adds a column, and on its own a wide one, past the 127 that a varint
    /// of one byte holds: a line gives the same numbers, so that the
    /// numbers alone would not miss a generator whose every column is 1.
    fn column(&mut self, column: u32) {
        self.number(column);
        if column > 127 {
            self.saw("a column of more than 127");
        }
    }

    /// Adds a guard and, for a `try`, its clause, and returns the guard's word.
    fn guard(&mut self, guard: Guard) -> &'static str {
        let word = match guard {
            Guard::TypeChecking => "guard TypeChecking",
            Guard::Try(clause) => {
                self.saw(match clause {
                    Clause::Try { finally: true } => "clause Try with a finally",
                    Clause::Try { finally: false } => "clause Try with no finally",
                    Clause::Except { finally: true } => "clause Except with a finally",
                    Clause::Except { finally: false } => "clause Except with no finally",
                    Clause::Else { finally: true } => "clause Else with a finally",
                    Clause::Else { finally: false } => "clause Else with no finally",
                    Clause::Finally => "clause Finally",
                });
                "guard Try"
            }
            Guard::If => "guard If",
            Guard::With => "guard With",
            Guard::For => "guard For",
            Guard::While => "guard While",
            Guard::Match => "guard Match",
        };
        self.saw(word);
        word
    }

    /// Adds each enclosure: its body or its guard, and whether it stands
    /// at the top or inside another.
    fn enclosures(&mut self, enclosures: &[Enclosure]) {
        self.list(enclosures, "some enclosures");
        for enclosure in enclosures {
            match &enclosure.within {
                Within::Body(body) => {
                    self.saw("within Body");
                    let (word, name) = match body {
                        Body::Class { name } => ("body Class", name),
                        Body::Function { name } => ("body Function", name),
                        Body::Method { name } => ("body Method", name),
                    };
                    self.saw(word);
                    self.text(name);
                }
                Within::Guard(guard) => {
                    self.saw("within Guard");
                    let word = self.guard(*guard);
                    self.saw(&format!("within {word}"));
                }
            }
            self.saw(match enclosure.inside {
                Some(_) => "an enclosure inside another",
                None => "an enclosure at the top",
            });
        }
    }

    /// Adds whether a definition or an import stands at the top or in an
    /// enclosure.
    fn stands(&mut self, within: Option<u32>) {
        self.saw(match within {
            Some(_) => "stands in an enclosure",
            None => "stands at the top",
        });
    }

    /// Adds an alias, or its absence.
    fn alias(&mut self, alias: Option<&String>) {
        match alias {
            Some(alias) => {
                self.saw("an alias");
                self.text(alias);
            }
            None => self.saw("no alias"),
        }
    }

    /// Adds an origin of a `from` statement.
    fn origin(&mut self, origin: &Origin) {
        match origin {
            Origin::Absolute { module } => {
                self.saw("origin Absolute");
                self.text(module);
            }
            Origin::Relative { level, module } => {
                self.saw("origin Relative");
                self.number(level.get());
                match module {
                    Some(module) => {
                        self.saw("a relative origin with a module");
                        self.text(module);
                    }
                    None => self.saw("a relative origin with no module"),
                }
            }
        }
    }

    /// Adds an import.
    fn import(&mut self, import: &Import) {
        match &import.imported {
            Imported::Module { module, alias } => {
                self.saw("imported Module");
                self.text(module);
                self.alias(alias.as_ref());
            }
            Imported::Name {
                origin,
                name,
                alias,
            } => {
                self.saw("imported Name");
                self.origin(origin);
                self.text(name);
                self.alias(alias.as_ref());
            }
            Imported::Star { origin } => {
                self.saw("imported Star");
                self.origin(origin);
            }
        }
        self.number(import.place.line.get());
        self.column(import.place.column.get());
        self.stands(import.within);
        self.saw(if import.lazy { "lazy" } else { "not lazy" });
        match import.used_while_loading {
            Some(place) => {
                self.saw("used while loading");
                self.number(place.line.get());
                self.column(place.column.get());
            }
            None => self.saw("not used while loading"),
        }
    }

    /// Adds a definition.
    fn definition(&mut self, definition: &Definition) {
        self.saw(match definition.defined {
            Defined::Class => "defined Class",
            Defined::Function => "defined Function",
            Defined::Assignment => "defined Assignment",
        });
        self.text(&definition.name);
        self.number(definition.place.line.get());
        self.column(definition.place.column.get());
        self.stands(definition.within);
    }

    /// Adds a statement of a list of names.
    fn names(&mut self, names: &Names) {
        self.column(names.place.column.get());
        self.list(&names.guards, "some guards of a name list");
        for guard in &names.guards {
            let word = self.guard(*guard);
            self.saw(&format!("name list {word}"));
        }
        self.saw(match names.change {
            Change::Sets => "change Sets",
            Change::Extends => "change Extends",
            Change::Removes => "change Removes",
            Change::Deletes => "change Deletes",
        });
        self.list(&names.names, "some names of a name list");
        for name in &names.names {
            self.text(name);
        }
        self.saw(match names.extent {
            Extent::Whole => "extent Whole",
            Extent::Partial => "extent Partial",
        });
    }

    /// Adds a fixture.
    fn fixture(&mut self, fixture: &Fixture) {
        self.text(&fixture.function);
        self.saw(if fixture.decorator.is_some() {
            "a fixture's decorator"
        } else {
            "no fixture's decorator"
        });
        self.saw(match &fixture.name {
            FixtureName::Function => "fixture name Function",
            FixtureName::Given(_) => "fixture name Given",
            FixtureName::Computed => "fixture name Computed",
        });
        self.saw(match fixture.autouse {
            Autouse::Absent => "autouse Absent",
            Autouse::False => "autouse False",
            Autouse::True => "autouse True",
            Autouse::Computed => "autouse Computed",
        });
        self.stands(fixture.within);
    }

    /// Adds a request.
    fn request(&mut self, request: &Request) {
        match &request.requested {
            Requested::Parameter { name, defaulted } => {
                self.saw("requested Parameter");
                self.text(name);
                self.saw(if *defaulted {
                    "a defaulted parameter"
                } else {
                    "a parameter with no default"
                });
            }
            Requested::UseFixtures { names, .. } => {
                self.saw("requested UseFixtures");
                self.list(names, "some names of a usefixtures");
            }
            Requested::Value { value, .. } => self.saw(match value {
                FixtureValue::Named(_) => "requested Value Named",
                FixtureValue::Computed => "requested Value Computed",
            }),
        }
        self.stands(request.within);
    }

    /// Adds a pragma.
    fn pragma(&mut self, pragma: &Pragma) {
        self.text(&pragma.tool);
        self.text(&pragma.verb);
        self.list(&pragma.arguments, "some arguments of a pragma");
    }

    /// Adds a folded string.
    fn folded(&mut self, folded: &Folded) {
        self.saw(match folded.start {
            None => "start None",
            Some(Anchor::Module) => "start Module",
            Some(Anchor::Package) => "start Package",
            Some(Anchor::Imported(_)) => "start Imported",
        });
        match &folded.value {
            Values::Known(strings) => {
                self.saw("values Known");
                self.list(strings, "some known strings of a folded string");
                for text in strings {
                    self.text(text);
                }
            }
            Values::Open { prefix, suffix } => {
                self.saw("values Open");
                self.text(prefix);
                self.text(suffix);
            }
        }
        self.stands(folded.within);
    }

    /// Adds the header.
    fn header(&mut self, facts: &Facts) {
        self.number(facts.header.extractor.number());
        match &facts.header.parse {
            ParseStatus::Valid => self.saw("parse Valid"),
            ParseStatus::NotUtf8 { offset } => {
                self.saw("parse NotUtf8");
                self.saw(&format!("offset {offset}"));
                self.saw(if says_something(facts) {
                    "a file that is not UTF-8 and says something"
                } else {
                    "a file that is not UTF-8 and says nothing"
                });
            }
            ParseStatus::Encoded { encoding } => {
                self.saw("parse Encoded");
                self.text(encoding);
                self.saw(if says_something(facts) {
                    "a file of another encoding that says something"
                } else {
                    "a file of another encoding that says nothing"
                });
            }
            ParseStatus::Invalid(places) => {
                self.saw("parse Invalid");
                self.list(places, "some places refused");
                for place in places {
                    self.number(place.line.get());
                    self.text(&place.message);
                }
            }
        }
        self.list(&facts.header.caps, "some caps");
        for cap in &facts.header.caps {
            match cap {
                Cap::Depth { bound, line } => {
                    self.saw("cap Depth");
                    self.number(*bound);
                    self.number(line.get());
                }
            }
        }
    }
}

/// Returns whether `facts` hold an enclosure, a definition, an import, a
/// name list, a cap, a string, a chain, a fixture, a request, a pragma, a
/// folded string or a clause that catches.
fn says_something(facts: &Facts) -> bool {
    let held = [
        facts.enclosures.len(),
        facts.definitions.len(),
        facts.imports.len(),
        facts.lazy_modules.len(),
        facts.all.len(),
        facts.header.caps.len(),
        facts.strings.len(),
        facts.chains.len(),
        facts.fixtures.len(),
        facts.requests.len(),
        facts.pytest_plugins.len(),
        facts.pragmas.len(),
        facts.folded.len(),
        facts.catching.len(),
    ];
    held.iter().any(|some| *some > 0)
}

/// Returns whether a definition, an import, a string, a chain, a fixture, a
/// request, a folded string or an enclosure of `facts` names an enclosure
/// that the facts do not hold before it, or a fixture's body is none of
/// them.
fn stands_nowhere(facts: &Facts) -> bool {
    let past = |within: Option<u32>, below: usize| {
        within.is_some_and(|index| usize::try_from(index).map_or(true, |index| index >= below))
    };
    let all = facts.enclosures.len();
    facts
        .enclosures
        .iter()
        .enumerate()
        .any(|(at, enclosure)| past(enclosure.inside, at))
        || facts.definitions.iter().any(|each| past(each.within, all))
        || facts.imports.iter().any(|each| past(each.within, all))
        || facts.strings.iter().any(|each| past(each.within, all))
        || facts.chains.iter().any(|each| past(each.within, all))
        || facts.requests.iter().any(|each| past(each.within, all))
        || facts.folded.iter().any(|each| past(each.within, all))
        || facts
            .fixtures
            .iter()
            .any(|each| past(each.within, all) || past(Some(each.body), all))
}

/// Returns whether a folded string of `facts` starts with an import past
/// those that the facts hold.
fn anchored_past(facts: &Facts) -> bool {
    let imports = facts.imports.len();
    facts.folded.iter().any(|each| match each.start {
        Some(Anchor::Imported(index)) => {
            usize::try_from(index).map_or(true, |index| index >= imports)
        }
        Some(Anchor::Module | Anchor::Package) | None => false,
    })
}

/// Returns whether a folded string of `facts` lists its known strings out
/// of order, or one twice.
fn out_of_order(facts: &Facts) -> bool {
    facts.folded.iter().any(|each| match &each.value {
        Values::Known(strings) => strings.windows(2).any(|pair| pair[0] >= pair[1]),
        Values::Open { .. } => false,
    })
}

/// Returns whether a clause that `facts` say catches is no `try` clause
/// that they hold, or whether the clauses are not each once and in order.
fn catches_astray(facts: &Facts) -> bool {
    let astray = |index: &u32| {
        let held = usize::try_from(*index)
            .ok()
            .and_then(|index| facts.enclosures.get(index));
        !held.is_some_and(|enclosure| {
            matches!(
                enclosure.within,
                Within::Guard(Guard::Try(Clause::Try { .. }))
            )
        })
    };
    facts.catching.iter().any(astray) || facts.catching.windows(2).any(|pair| pair[0] >= pair[1])
}

/// Returns whether `facts` say what cannot be, which the writer and the
/// reader refuse: those of a file whose text was not read that say
/// something, those that name an enclosure that they do not hold, those
/// whose folded string names an import that they do not hold or lists its
/// known strings out of order, and those that say a clause catches that is
/// no `try` clause that they hold. The tests' own reading, which calls
/// nothing of the codec.
pub(super) fn says_what_cannot_be(facts: &Facts) -> bool {
    let not_read = matches!(
        facts.header.parse,
        ParseStatus::NotUtf8 { .. } | ParseStatus::Encoded { .. }
    );
    (not_read && says_something(facts))
        || stands_nowhere(facts)
        || anchored_past(facts)
        || out_of_order(facts)
        || catches_astray(facts)
}

/// Returns the words for what `drawn` holds, in their order.
pub(super) fn census(drawn: &[Facts]) -> Vec<String> {
    let mut seen = Seen::default();
    for facts in drawn {
        seen.header(facts);
        seen.enclosures(&facts.enclosures);
        if stands_nowhere(facts) {
            seen.saw("an index past the enclosures");
        }
        if anchored_past(facts) {
            seen.saw("an anchor past the imports");
        }
        if out_of_order(facts) {
            seen.saw("known strings out of order");
        }
        if catches_astray(facts) {
            seen.saw("a clause said to catch that is no try clause held");
        }
        seen.list(&facts.definitions, "some definitions");
        seen.list(&facts.imports, "some imports");
        seen.list(&facts.lazy_modules, "some lazy modules");
        seen.list(&facts.all, "some public names");
        seen.list(&facts.strings, "some strings");
        seen.list(&facts.chains, "some chains");
        seen.list(&facts.fixtures, "some fixtures");
        seen.list(&facts.requests, "some requests");
        seen.list(&facts.pytest_plugins, "some plugin lists");
        seen.list(&facts.pragmas, "some pragmas");
        seen.list(&facts.folded, "some folded strings");
        seen.list(&facts.catching, "some clauses that catch");
        facts.folded.iter().for_each(|each| seen.folded(each));
        facts.fixtures.iter().for_each(|each| seen.fixture(each));
        facts.requests.iter().for_each(|each| seen.request(each));
        facts.pragmas.iter().for_each(|each| seen.pragma(each));
        facts
            .definitions
            .iter()
            .for_each(|each| seen.definition(each));
        facts.imports.iter().for_each(|each| seen.import(each));
        facts
            .lazy_modules
            .iter()
            .chain(&facts.all)
            .chain(&facts.pytest_plugins)
            .for_each(|each| seen.names(each));
    }
    seen.0.into_iter().collect()
}
