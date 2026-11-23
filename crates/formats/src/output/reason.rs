// SPDX-License-Identifier: MIT OR Apache-2.0
//! The registry of reasons: every refusal that a command can give, in one closed list.
//!
//! A reason is added by an edit here and one in `refusal.rs`: a member of
//! [`Reason`], its place in [`Reason::ALL`] and an arm in each `match`
//! below, which the compiler then asks for; and its constructor on
//! [`Refusal`](crate::Refusal). `cargo xtask gen` then writes the registry
//! as data, and `docs/spec/output.md` gains its row.

use crate::Code;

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
    /// A root holds no file of the codebase.
    UnknownRoot,
    /// The graph of the files that were read could not be built.
    UnbuiltGraph,
}

impl Reason {
    /// Every member of the registry, in the order of the sum.
    pub const ALL: [Self; 11] = [
        Self::UnknownCommand,
        Self::UnknownOption,
        Self::UnknownName,
        Self::InvalidSetting,
        Self::UnknownFolder,
        Self::NoRepository,
        Self::InsideRepository,
        Self::BareRepository,
        Self::UnreadableFolder,
        Self::UnknownRoot,
        Self::UnbuiltGraph,
    ];

    /// Returns the reason's name, which is how the line spells it.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::UnknownCommand => "unknown_command",
            Self::UnknownOption => "unknown_option",
            Self::UnknownName => "unknown_name",
            Self::InvalidSetting => "invalid_setting",
            Self::UnknownFolder => "unknown_folder",
            Self::NoRepository => "no_repository",
            Self::InsideRepository => "inside_repository",
            Self::BareRepository => "bare_repository",
            Self::UnreadableFolder => "unreadable_folder",
            Self::UnknownRoot => "unknown_root",
            Self::UnbuiltGraph => "unbuilt_graph",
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
            Self::UnknownCommand | Self::UnknownOption | Self::InvalidSetting => Code::Usage,
            Self::UnknownName | Self::UnknownFolder | Self::NoRepository | Self::UnknownRoot => {
                Code::NotFound
            }
            Self::InsideRepository | Self::BareRepository => Code::InvalidInput,
            Self::UnreadableFolder | Self::UnbuiltGraph => Code::Generic,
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
            Self::UnknownRoot => "A root holds no file of the codebase.",
            Self::UnbuiltGraph => "The graph of the files that were read could not be built.",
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
            Self::UnknownRoot => {
                "Give roots under which the codebase's files stand, or give none to have them found."
            }
            Self::UnbuiltGraph => {
                "Report it to the program's maintainers with this line: the program failed, and the files are not at fault."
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
                ("value", "The value, as it was set."),
                ("expected", "The values that the setting takes."),
            ],
            Self::UnknownFolder | Self::NoRepository | Self::BareRepository => {
                &[("folder", "The path that was asked about, as it was given.")]
            }
            Self::InsideRepository => &[
                ("folder", "The path that was asked about, as it was given."),
                (
                    "top",
                    "The top folder of the repository that the folder lies inside.",
                ),
            ],
            Self::UnreadableFolder => &[
                ("folder", "The path that was asked about, as it was given."),
                (
                    "why",
                    "Why it could not be read, in the words of what refused.",
                ),
            ],
            Self::UnknownRoot => &[
                ("root", "The root, by its path from the codebase's top."),
                (
                    "source",
                    "Where the root comes from: `given`, or the path of the `pyproject.toml` that states it.",
                ),
            ],
            Self::UnbuiltGraph => &[
                ("folder", "The path that was asked about, as it was given."),
                ("why", "What made no graph, as the program says it."),
            ],
        }
    }
}
