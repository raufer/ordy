// SPDX-License-Identifier: MIT OR Apache-2.0
//! The dots of an import's module names, which the parser reads in a loop.
//!
//! The parser reads an import statement where `import` or `from`, or
//! `lazy` before either, is the first token of a logical line or the first
//! after a semicolon that ends a statement. Elsewhere it may read either
//! word as a name, after a syntax error, and the dots after it as
//! attributes, which nest. In such a statement, a dot that stands where the
//! grammar of an import puts one, after a part of a module's name or among
//! the dots of a relative import's level, is read in the loop that reads
//! the name or the level, whatever follows it. From the first token that
//! the grammar does not put where it stands on, the statement is read as
//! any other.

use ruff_python_ast::token::TokenKind;

/// Where an import statement stands, while every token of it so far is
/// where the grammar of an import puts it.
#[derive(Clone, Copy)]
pub(super) enum Dotted {
    /// After `import`, or after a comma between its names: a module's name
    /// comes next.
    Module,
    /// After a part of a module's name that `import` names.
    Part,
    /// After a dot of that name.
    Dot,
    /// After `as`.
    As,
    /// After the name that `as` gives.
    Alias,
    /// After `from`, or after a dot or `...` of the level after it.
    Level,
    /// After a part of the name of the module that `from` names.
    Origin,
    /// After a dot of that name.
    OriginDot,
}

impl Dotted {
    /// Returns where a token of `kind` leaves the statement, and nothing
    /// where the grammar of an import does not put that token here. A name
    /// is an identifier or a soft keyword, which the parser takes for a
    /// name there.
    pub(super) const fn next(self, kind: TokenKind) -> Option<Self> {
        let name = matches!(
            kind,
            TokenKind::Identifier
                | TokenKind::Case
                | TokenKind::Lazy
                | TokenKind::Match
                | TokenKind::Type
        );
        let dot = matches!(kind, TokenKind::Dot);
        match self {
            Self::Module | Self::Dot if name => Some(Self::Part),
            Self::Part if dot => Some(Self::Dot),
            Self::Part if matches!(kind, TokenKind::As) => Some(Self::As),
            Self::Part | Self::Alias if matches!(kind, TokenKind::Comma) => Some(Self::Module),
            Self::As if name => Some(Self::Alias),
            Self::Level if dot || matches!(kind, TokenKind::Ellipsis) => Some(Self::Level),
            Self::Level | Self::OriginDot if name => Some(Self::Origin),
            Self::Origin if dot => Some(Self::OriginDot),
            Self::Module
            | Self::Part
            | Self::Dot
            | Self::As
            | Self::Alias
            | Self::Level
            | Self::Origin
            | Self::OriginDot => None,
        }
    }
}
