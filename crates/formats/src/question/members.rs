// SPDX-License-Identifier: MIT OR Apache-2.0
//! The result of `reach` and `dependents`: the selector of the set answered, the point, and its files and its external packages, each with how surely (section 3 of `docs/spec/questions.md`).

use serde_json::{Map, Value, json};

use crate::{Edge, LISTED, Revision};

/// The version of the format of `reach`'s and `dependents`' result, which every such result carries as `format_version`.
///
/// It is also the number in the name of its committed schema.
pub const SET_VERSION: u32 = 0;

/// What `reach` and `dependents` return: what wrote it, which state of the files it read, the canonical form of the set answered, the point, and the set's files and external packages.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Selection {
    /// What wrote the result: the program's name and its version, one space apart.
    pub producer: String,
    /// Which state of the files was read.
    pub revision: Revision,
    /// The canonical form of the set answered.
    pub selector: String,
    /// The point that the edges were followed up to.
    pub when: String,
    /// The set's files, each by its path.
    pub files: Members,
    /// The set's external packages, each by its dotted name.
    pub packages: Members,
}

/// One member of a set: its path or its name, and whether a chain of certain edges joins it.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Member {
    /// The path of a file, or the dotted name of a package.
    pub name: String,
    /// `Certain` where a chain of certain edges joins it, and `Possible` otherwise.
    pub certainty: Edge,
}

/// The members of one sort of a set: how many there are, how many are certain, and every one, in the order of their names.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Members {
    /// Every member, each once, in the order of their names by code point.
    members: Vec<Member>,
}

impl Members {
    /// Returns the members `members`, each once, in the order of their names whatever order they are given in.
    #[must_use]
    pub fn of(mut members: Vec<Member>) -> Self {
        members.sort();
        members.dedup_by(|one, other| one.name == other.name);
        Self { members }
    }

    /// Returns every member, in the order of their names.
    #[must_use]
    pub fn all(&self) -> &[Member] {
        &self.members
    }

    /// Returns how many members are certain.
    #[must_use]
    pub fn certain(&self) -> usize {
        self.members
            .iter()
            .filter(|member| member.certainty == Edge::Certain)
            .count()
    }

    /// Returns the list as a JSON value: its counts, and its first [`LISTED`] members, each under `key` with its certainty.
    fn value(&self, key: &str) -> Value {
        let shown: Vec<Value> = self
            .members
            .iter()
            .take(LISTED)
            .map(|member| json!({ key: member.name, "certainty": member.certainty.name() }))
            .collect();
        json!({
            "count": shown.len(),
            "total": self.members.len(),
            "certain": self.certain(),
            "truncated": self.members.len() > LISTED,
            "members": shown,
        })
    }
}

impl Selection {
    /// Returns the result as a JSON value: the fields that the page lists.
    ///
    /// # Examples
    ///
    /// ```
    /// use ordy_formats::{Edge, Member, Members, Revision, Selection};
    ///
    /// let member = |name: &str, certainty| Member { name: name.to_owned(), certainty };
    /// let selection = Selection {
    ///     producer: "ordy 0.1.0".to_owned(),
    ///     revision: Revision::Working,
    ///     selector: "reach(//a.py)".to_owned(),
    ///     when: "mentioned".to_owned(),
    ///     files: Members::of(vec![member("b.py", Edge::Possible), member("a.py", Edge::Certain)]),
    ///     packages: Members::of(Vec::new()),
    /// };
    ///
    /// assert_eq!(
    ///     selection.value().to_string(),
    ///     r#"{"format_version":0,"producer":"ordy 0.1.0","revision":{"working":{}},"selector":"reach(//a.py)","when":"mentioned","files":{"count":2,"total":2,"certain":1,"truncated":false,"members":[{"path":"a.py","certainty":"certain"},{"path":"b.py","certainty":"possible"}]},"packages":{"count":0,"total":0,"certain":0,"truncated":false,"members":[]}}"#
    /// );
    /// ```
    #[must_use]
    pub fn value(&self) -> Value {
        let mut fields = Map::new();
        fields.insert("format_version".to_owned(), Value::from(SET_VERSION));
        fields.insert("producer".to_owned(), Value::from(self.producer.as_str()));
        fields.insert("revision".to_owned(), self.revision.value());
        fields.insert("selector".to_owned(), Value::from(self.selector.as_str()));
        fields.insert("when".to_owned(), Value::from(self.when.as_str()));
        fields.insert("files".to_owned(), self.files.value("path"));
        fields.insert("packages".to_owned(), self.packages.value("name"));
        Value::Object(fields)
    }
}
