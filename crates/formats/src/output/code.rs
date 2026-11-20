// SPDX-License-Identifier: MIT OR Apache-2.0
//! The exit classes and the codes: the two closed sums that a script and a program branch on.

/// One of the seven classes that the process exits with, each with its number, its name and its meaning.
///
/// The sum is closed: another class would change what every script that
/// reads the exit status sees. The number `5` is not used.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ExitClass {
    /// `0`: the command ran.
    Success,
    /// `1`: a failure that no other class describes.
    Generic,
    /// `2`: the command was called in a form that it does not take.
    Usage,
    /// `3`: what the command was asked about does not exist.
    NotFound,
    /// `4`: what was asked is not allowed as things stand.
    Refused,
    /// `6`: a file or a value that the command was given does not have the form that it reads.
    InvalidInput,
    /// `7`: the command could not finish, and the same call may succeed later.
    Transient,
}

impl ExitClass {
    /// Every exit class, in the order of the numbers.
    pub const ALL: [Self; 7] = [
        Self::Success,
        Self::Generic,
        Self::Usage,
        Self::NotFound,
        Self::Refused,
        Self::InvalidInput,
        Self::Transient,
    ];

    /// Returns the number that the process exits with.
    #[must_use]
    pub const fn number(self) -> u8 {
        match self {
            Self::Success => 0,
            Self::Generic => 1,
            Self::Usage => 2,
            Self::NotFound => 3,
            Self::Refused => 4,
            Self::InvalidInput => 6,
            Self::Transient => 7,
        }
    }

    /// Returns the name of the class, in plain words.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Success => "success",
            Self::Generic => "generic",
            Self::Usage => "usage",
            Self::NotFound => "not found",
            Self::Refused => "refused",
            Self::InvalidInput => "invalid input",
            Self::Transient => "transient",
        }
    }

    /// Returns what the class means, in a sentence.
    #[must_use]
    pub const fn meaning(self) -> &'static str {
        match self {
            Self::Success => "The command ran.",
            Self::Generic => "A failure that no other class describes.",
            Self::Usage => Code::Usage.meaning(),
            Self::NotFound => Code::NotFound.meaning(),
            Self::Refused => Code::Refused.meaning(),
            Self::InvalidInput => Code::InvalidInput.meaning(),
            Self::Transient => Code::Transient.meaning(),
        }
    }
}

/// The class of a refusal, which sets the exit class.
///
/// The sum is closed, in the line too: each code is one exit class other
/// than success.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Code {
    /// A failure that no other code describes.
    Generic,
    /// The command was called in a form that it does not take.
    Usage,
    /// What the command was asked about does not exist.
    NotFound,
    /// What was asked is not allowed as things stand.
    Refused,
    /// A file or a value that the command was given does not have the form that it reads.
    InvalidInput,
    /// The command could not finish, and the same call may succeed later.
    Transient,
}

impl Code {
    /// Every code, in the order of the exit classes they set.
    pub const ALL: [Self; 6] = [
        Self::Generic,
        Self::Usage,
        Self::NotFound,
        Self::Refused,
        Self::InvalidInput,
        Self::Transient,
    ];

    /// Returns the code's name, which is how the line spells it.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Generic => "generic",
            Self::Usage => "usage",
            Self::NotFound => "not_found",
            Self::Refused => "refused",
            Self::InvalidInput => "invalid_input",
            Self::Transient => "transient",
        }
    }

    /// Returns the code that the line spells `name`, or `None` when no code is spelt so.
    #[must_use]
    pub fn named(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|code| code.name() == name)
    }

    /// Returns what the code means, in a sentence.
    #[must_use]
    pub const fn meaning(self) -> &'static str {
        match self {
            Self::Generic => "A failure that no other code describes.",
            Self::Usage => "The command was called in a form that it does not take.",
            Self::NotFound => "What the command was asked about does not exist.",
            Self::Refused => "What was asked is not allowed as things stand.",
            Self::InvalidInput => {
                "A file or a value that the command was given does not have the form that it reads."
            }
            Self::Transient => "The command could not finish, and the same call may succeed later.",
        }
    }

    /// Returns the exit class that the code sets.
    #[must_use]
    pub const fn exit_class(self) -> ExitClass {
        match self {
            Self::Generic => ExitClass::Generic,
            Self::Usage => ExitClass::Usage,
            Self::NotFound => ExitClass::NotFound,
            Self::Refused => ExitClass::Refused,
            Self::InvalidInput => ExitClass::InvalidInput,
            Self::Transient => ExitClass::Transient,
        }
    }
}
