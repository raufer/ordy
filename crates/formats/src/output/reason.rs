// SPDX-License-Identifier: MIT OR Apache-2.0
//! The registry of reasons: every refusal that a command can give, in one closed list.
//!
//! A reason is added by an edit here and one in `refusal.rs`: a member of
//! [`Reason`], its place in [`Reason::ALL`] and an arm in each `match`
//! below, which the compiler then asks for; and its constructor on
//! [`Refusal`](crate::Refusal). `cargo xtask gen` then writes the registry
//! as data, and `docs/spec/output.md` gains its row.

use crate::Code;

/// The key of the folder asked about, which most refusals carry.
const FOLDER: (&str, &str) = ("folder", "The path that was asked about, as it was given.");

/// The keys of the details of `invalid_selector`.
const OF_A_SELECTOR: &[(&str, &str)] = &[
    (
        "option",
        "Where the selector was given, as the command's template writes it.",
    ),
    (
        "at",
        "The byte of the selector at which it is refused, counted from 0.",
    ),
    ("why", "Why it does not read."),
];

/// The keys of the details of `no_such_revision` and `shallow_history`.
const OF_A_NAME: &[(&str, &str)] = &[
    FOLDER,
    ("revision", "The name of the revision, as it was given."),
];

/// The keys of the details of `missing_objects`.
const OF_AN_OBJECT: &[(&str, &str)] = &[
    FOLDER,
    ("revision", "The history's own id of the revision."),
    (
        "path",
        "The path whose object the repository does not hold, `.` for the revision's top; a byte that is no UTF-8 is written as `\\x` and its two hexadecimal digits, and a backslash as two.",
    ),
];

/// The keys of the details of `invalid_path`.
const OF_A_PATH: &[(&str, &str)] = &[
    FOLDER,
    ("revision", "The history's own id of the revision."),
    (
        "path",
        "The path that no checkout can hold, from the revision's top; a byte that is no UTF-8 is written as `\\x` and its two hexadecimal digits, and a backslash as two.",
    ),
    (
        "why",
        "Why no checkout can hold it, as the program says it.",
    ),
];

/// A refusal that a command can give, spelt in the line as its name.
///
/// Each member has exactly one [`Code`], which sets the exit class, and
/// carries its message, its fix and the keys of its details. A fix never
/// repeats its message.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Reason {
    /// No command of the tree has this path.
    UnknownCommand,
    /// The command takes no option of this name.
    UnknownOption,
    /// No leaf of the tree has the path that was asked about.
    UnknownName,
    /// A setting's value is not one that the setting takes.
    InvalidSetting,
    /// A word of the command line is not text.
    InvalidWord,
    /// The path that was asked about names no folder.
    UnknownFolder,
    /// The folder that was asked about is in no repository.
    NoRepository,
    /// The folder that was asked about lies inside a repository and is not its top.
    InsideRepository,
    /// The folder that was asked about is a repository with no working tree, or lies inside one.
    BareRepository,
    /// The folder that was asked about, or what it holds, could not be read.
    UnreadableFolder,
    /// The entries that were listed of the folder that was asked about are no tree's.
    NotATree,
    /// The graph of the files that were read could not be built.
    UnbuiltGraph,
    /// An option of a leaf's own is given twice, or with no value.
    InvalidOptionUse,
    /// A part that the leaf asks for is not given.
    MissingOption,
    /// The value of `--when` is no point.
    InvalidPoint,
    /// A selector that a question is given does not read.
    InvalidSelector,
    /// A set that a question is asked with names nothing of the graph.
    NamesNothing,
    /// The repository's history, which is whole, holds no revision of the name asked.
    NoSuchRevision,
    /// The repository's history is cut, as a shallow clone's is, and holds no revision of the name asked.
    ShallowHistory,
    /// The repository holds the revision asked, and not every object beneath it.
    MissingObjects,
    /// The revision asked records a path that no checkout can hold.
    InvalidPath,
    /// No file of import-linter's contracts is found where `check` looks.
    NoContractFile,
    /// The file of import-linter's contracts does not read as import-linter reads it.
    InvalidContractFile,
    /// `check` is asked with no reading of the contracts chosen.
    NoReading,
}

impl Reason {
    /// Every member of the registry, in the order of the sum.
    pub const ALL: [Self; 24] = [
        Self::UnknownCommand,
        Self::UnknownOption,
        Self::UnknownName,
        Self::InvalidSetting,
        Self::InvalidWord,
        Self::UnknownFolder,
        Self::NoRepository,
        Self::InsideRepository,
        Self::BareRepository,
        Self::UnreadableFolder,
        Self::NotATree,
        Self::UnbuiltGraph,
        Self::InvalidOptionUse,
        Self::MissingOption,
        Self::InvalidPoint,
        Self::InvalidSelector,
        Self::NamesNothing,
        Self::NoSuchRevision,
        Self::ShallowHistory,
        Self::MissingObjects,
        Self::InvalidPath,
        Self::NoContractFile,
        Self::InvalidContractFile,
        Self::NoReading,
    ];

    /// Returns the reason's name, which is how the line spells it.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::UnknownCommand => "unknown_command",
            Self::UnknownOption => "unknown_option",
            Self::UnknownName => "unknown_name",
            Self::InvalidSetting => "invalid_setting",
            Self::InvalidWord => "invalid_word",
            Self::UnknownFolder => "unknown_folder",
            Self::NoRepository => "no_repository",
            Self::InsideRepository => "inside_repository",
            Self::BareRepository => "bare_repository",
            Self::UnreadableFolder => "unreadable_folder",
            Self::NotATree => "not_a_tree",
            Self::UnbuiltGraph => "unbuilt_graph",
            Self::InvalidOptionUse => "invalid_option_use",
            Self::MissingOption => "missing_option",
            Self::InvalidPoint => "invalid_point",
            Self::InvalidSelector => "invalid_selector",
            Self::NamesNothing => "names_nothing",
            Self::NoSuchRevision => "no_such_revision",
            Self::ShallowHistory => "shallow_history",
            Self::MissingObjects => "missing_objects",
            Self::InvalidPath => "invalid_path",
            Self::NoContractFile => "no_contract_file",
            Self::InvalidContractFile => "invalid_contract_file",
            Self::NoReading => "no_reading",
        }
    }

    /// Returns the reason that the line spells `name`, or `None` when the registry holds no such name.
    #[must_use]
    pub fn named(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|reason| reason.name() == name)
    }

    /// Returns the code that a refusal for this reason carries.
    #[must_use]
    pub const fn code(self) -> Code {
        match self {
            Self::UnknownCommand
            | Self::UnknownOption
            | Self::InvalidSetting
            | Self::InvalidWord
            | Self::InvalidOptionUse
            | Self::MissingOption
            | Self::NoReading => Code::Usage,
            Self::UnknownName
            | Self::UnknownFolder
            | Self::NoRepository
            | Self::NoSuchRevision
            | Self::ShallowHistory
            | Self::NoContractFile => Code::NotFound,
            Self::InsideRepository
            | Self::BareRepository
            | Self::InvalidPoint
            | Self::InvalidSelector
            | Self::NamesNothing
            | Self::InvalidPath
            | Self::InvalidContractFile => Code::InvalidInput,
            Self::UnreadableFolder | Self::NotATree | Self::UnbuiltGraph | Self::MissingObjects => {
                Code::Generic
            }
        }
    }

    /// Returns what happened, as a refusal for this reason says it.
    #[must_use]
    pub const fn message(self) -> &'static str {
        match self {
            Self::UnknownCommand => "No command of the tree has this path.",
            Self::UnknownOption => "The command takes no option of this name.",
            Self::UnknownName => "No leaf of the tree has the path that was asked about.",
            Self::InvalidSetting => "A setting's value is not one that the setting takes.",
            Self::InvalidWord => "A word of the command line is not text.",
            Self::UnknownFolder => "The path that was asked about names no folder.",
            Self::NoRepository => "The folder that was asked about is in no repository.",
            Self::InsideRepository => {
                "The folder that was asked about lies inside a repository and is not its top."
            }
            Self::BareRepository => {
                "The folder that was asked about is a repository with no working tree, or lies inside one."
            }
            Self::UnreadableFolder => {
                "The folder that was asked about, or what it holds, could not be read."
            }
            Self::NotATree => {
                "The entries that were listed of the folder that was asked about are no tree's."
            }
            Self::UnbuiltGraph => "The graph of the files that were read could not be built.",
            Self::InvalidOptionUse => "An option is given twice, or with no value.",
            Self::MissingOption => "A part that the command asks for is not given.",
            Self::InvalidPoint => "The value of `--when` is no point.",
            Self::InvalidSelector => "A selector that the command was given does not read.",
            Self::NamesNothing => {
                "A set that the question is asked with names nothing of the graph."
            }
            Self::NoContractFile => {
                "No file of import-linter's contracts was found where the command looked."
            }
            Self::InvalidContractFile => {
                "The file of import-linter's contracts does not read as import-linter reads it."
            }
            Self::NoReading => "No reading of the contracts was chosen.",
            Self::NoSuchRevision => "The repository's history holds no revision of this name.",
            Self::ShallowHistory => {
                "The repository's history is cut, as a shallow clone's is, and holds no revision of this name."
            }
            Self::MissingObjects => {
                "The repository holds the revision, and not every object beneath it."
            }
            Self::InvalidPath => "The revision records a path that no checkout can hold.",
        }
    }

    /// Returns what to do, as an instruction: the fix of a refusal for this reason.
    #[must_use]
    pub const fn fix(self) -> &'static str {
        match self {
            Self::UnknownCommand => {
                "Call a command of the tree: the next actions describe the nearest leaf and list every leaf."
            }
            Self::UnknownOption => {
                "Give only options that the command takes: its description lists its own, and the list of every leaf gives those that every command takes."
            }
            Self::UnknownName => {
                "Ask about a path of the tree: the next actions describe the nearest leaf and list every leaf."
            }
            Self::InvalidSetting => {
                "Set the setting to one of the values that `expected` gives, or unset it."
            }
            Self::InvalidWord => {
                "Give each word of the command line as text, in UTF-8: the word at `place` is not."
            }
            Self::UnknownFolder => {
                "Give the path of a folder that is there, or give none to ask about the current folder."
            }
            Self::NoRepository => {
                "Give the top folder of a repository's working tree, or make the folder one."
            }
            Self::InsideRepository => {
                "Ask about the repository's top, the folder that `top` gives, whose files hold this folder's."
            }
            Self::BareRepository => "Give the top folder of a working tree of the repository.",
            Self::UnreadableFolder => {
                "Make the folder and what it holds readable, as `why` says, and ask again."
            }
            Self::NotATree => {
                "Mend what lists `path` twice or beneath a file, a link or a nested tree, as `why` says, and ask again."
            }
            Self::UnbuiltGraph => {
                "Report it to the program's maintainers with this line: the program failed, and the files are not at fault."
            }
            Self::InvalidOptionUse => {
                "Give the option once, with its value after it or after `=`, as the command's description says."
            }
            Self::MissingOption => {
                "Give the part that `option` names, as the command's template writes it."
            }
            Self::InvalidPoint => {
                "Give `at-import`, `loaded` or `mentioned`, or leave `--when` out."
            }
            Self::InvalidSelector => {
                "Write the selector as the specification's written form says, mending it at the byte `at`; quote it for the shell where it holds a space or a `*`."
            }
            Self::NamesNothing => {
                "Name a file or a package of the codebase: the next actions ask the same question of the names nearest to it."
            }
            Self::NoSuchRevision => {
                "Name a revision that the history holds, as git names it: a branch, a tag, an id or one of their ancestors."
            }
            Self::ShallowHistory => {
                "Fetch the history back to the revision, the whole of it with `git fetch --unshallow` or as far as it with `git fetch --deepen=<n>`, or check the name."
            }
            Self::MissingObjects => {
                "Fetch every object of the repository, with `git fetch --refetch --no-filter` in a clone made with a filter, and ask again."
            }
            Self::InvalidPath => "Name another revision, one whose every path git can check out.",
            Self::NoContractFile => {
                "Write the contracts in `setup.cfg`, `.importlinter` or `pyproject.toml` at the repository's top, as import-linter reads them, or name their file with `--config`."
            }
            Self::InvalidContractFile => "Mend the file as `why` says, and check again.",
            Self::NoReading => {
                "Give `--compat` to check the contracts as import-linter 2.15 judges them: this version has no other reading."
            }
        }
    }

    /// Returns the keys that the details of a refusal for this reason carry, each with its meaning, in order.
    #[must_use]
    pub const fn details(self) -> &'static [(&'static str, &'static str)] {
        match self {
            Self::UnknownCommand => &[(
                "command",
                "The words that were read as a path, as they were given.",
            )],
            Self::UnknownOption => &[("option", "The option, as it was given.")],
            Self::UnknownName => &[("name", "The path that was asked about, as it was given.")],
            Self::InvalidSetting => &[
                ("setting", "The setting, as it is named."),
                (
                    "value",
                    "The value, as it was set; a byte that is no UTF-8 is written as `\\x` and its two hexadecimal digits, and a backslash as two.",
                ),
                ("expected", "The values that the setting takes."),
            ],
            Self::InvalidWord => &[(
                "place",
                "The word's place on the command line, counted from 1 after the program's name.",
            )],
            Self::UnknownFolder | Self::NoRepository | Self::BareRepository => {
                &[("folder", "The path that was asked about, as it was given.")]
            }
            Self::InsideRepository => &[
                ("folder", "The path that was asked about, as it was given."),
                (
                    "top",
                    "The top folder of the repository that the folder lies inside; a byte that is no UTF-8 is written as `\\x` and its two hexadecimal digits, and a backslash as two.",
                ),
            ],
            Self::UnreadableFolder => &[
                ("folder", "The path that was asked about, as it was given."),
                (
                    "why",
                    "Why it could not be read, in the words of what refused.",
                ),
            ],
            Self::NotATree => &[
                ("folder", "The path that was asked about, as it was given."),
                (
                    "path",
                    "The first path, in the order of paths, that is listed twice or beneath a path at which an entry stands; a byte that is no UTF-8 is written as `\\x` and its two hexadecimal digits, and a backslash as two.",
                ),
                ("why", "Which of the two it is: `twice`, or `beneath`."),
            ],
            Self::UnbuiltGraph => &[
                ("folder", "The path that was asked about, as it was given."),
                ("why", "What made no graph, as the program says it."),
            ],
            Self::InvalidOptionUse
            | Self::MissingOption
            | Self::InvalidPoint
            | Self::InvalidSelector
            | Self::NamesNothing
            | Self::NoSuchRevision
            | Self::ShallowHistory
            | Self::MissingObjects
            | Self::InvalidPath
            | Self::NoContractFile
            | Self::InvalidContractFile
            | Self::NoReading => self.asked_details(),
        }
    }

    /// Returns the keys of the details of a refusal for a reason that a leaf's own parts give: its options, its sets, its revision and its file of contracts.
    const fn asked_details(self) -> &'static [(&'static str, &'static str)] {
        match self {
            Self::InvalidOptionUse => &[
                ("option", "The option, as the command's template writes it."),
                ("why", "Which it is: `twice`, or `no_value`."),
            ],
            Self::MissingOption => &[(
                "option",
                "What is missing, as the command's template writes it: `<from>`, `<to>` or `--to`.",
            )],
            Self::InvalidPoint => &[
                ("option", "The option, `--when`."),
                ("value", "The value, as it was given."),
            ],
            Self::InvalidSelector => OF_A_SELECTOR,
            Self::NamesNothing => &[
                (
                    "option",
                    "Where the set was given, as the command's template writes it.",
                ),
                ("selector", "The set's canonical form."),
            ],
            Self::NoSuchRevision | Self::ShallowHistory => OF_A_NAME,
            Self::MissingObjects => OF_AN_OBJECT,
            Self::InvalidPath => OF_A_PATH,
            Self::NoContractFile => &[
                ("folder", "The path that was asked about, as it was given."),
                (
                    "file",
                    "The file that `--config` named, as it was given, or the files looked for, one space apart, in the order looked for.",
                ),
            ],
            Self::InvalidContractFile => &[
                (
                    "file",
                    "The file of contracts, by its path from the repository's top.",
                ),
                (
                    "why",
                    "Why it does not read, in import-linter's words where it has them.",
                ),
            ],
            Self::NoReading => &[("option", "The option that chooses the reading, `--compat`.")],
            Self::UnknownCommand
            | Self::UnknownOption
            | Self::UnknownName
            | Self::InvalidSetting
            | Self::InvalidWord
            | Self::UnknownFolder
            | Self::NoRepository
            | Self::InsideRepository
            | Self::BareRepository
            | Self::UnreadableFolder
            | Self::NotATree
            | Self::UnbuiltGraph => &[],
        }
    }
}
