// SPDX-License-Identifier: MIT OR Apache-2.0
//! The words of a lint id's form in a text, and the text of one block
//! gathered as it renders, so that such a word is read whole however its
//! source is split.

/// Holds the text of one block as it renders, piece by piece.
#[derive(Default)]
pub(super) struct Gathered {
    /// The text.
    text: String,
    /// Where each piece starts in the text, with its line.
    pieces: Vec<(usize, u32)>,
}

impl Gathered {
    /// Adds a piece of text, which stands on `line`.
    pub(super) fn push(&mut self, piece: &str, line: u32) {
        self.pieces.push((self.text.len(), line));
        self.text.push_str(piece);
    }

    /// Parts what was gathered from what follows, as a line break does.
    pub(super) fn part(&mut self) {
        self.text.push(' ');
    }

    /// Returns each word of a lint id's form in the text, with the line on
    /// which the word starts: that of the piece it starts in, and as many
    /// lines further as the piece holds line ends before it, since a block
    /// of front matter is one piece of several lines.
    pub(super) fn ids(self) -> Vec<(u32, String)> {
        ids_at(&self.text)
            .into_iter()
            .filter_map(|(at, id)| {
                let (start, line) = self.pieces.iter().rev().find(|(start, _)| *start <= at)?;
                let before = self.text.get(*start..at).unwrap_or_default();
                let further = u32::try_from(before.matches('\n').count()).unwrap_or(u32::MAX);
                Some((line.saturating_add(further), id))
            })
            .collect()
    }
}

/// Returns each word of a lint id's form in a piece of text: a capital, then
/// capitals or digits, a `-` and three digits, standing alone.
#[must_use]
pub fn ids_in(text: &str) -> Vec<String> {
    ids_at(text).into_iter().map(|(_, id)| id).collect()
}

/// Returns each word of a lint id's form in `text`, with the byte at which
/// it starts. A word is a run of ASCII letters, digits, `_` and `-`.
fn ids_at(text: &str) -> Vec<(usize, String)> {
    let mut found = Vec::new();
    let mut start = None;
    // One character past the end closes a word that the text ends with.
    for (at, character) in text.char_indices().chain([(text.len(), ' ')]) {
        let inside = character.is_ascii_alphanumeric() || character == '_' || character == '-';
        match (inside, start) {
            (true, None) => start = Some(at),
            (false, Some(from)) => {
                let word = text.get(from..at).filter(|word| is_id(word));
                found.extend(word.map(|word| (from, word.to_owned())));
                start = None;
            }
            (true, Some(_)) | (false, None) => {}
        }
    }
    found
}

/// Whether `token` has the form of a lint id.
fn is_id(token: &str) -> bool {
    let Some((name, digits)) = token.split_once('-') else {
        return false;
    };
    name.chars().next().is_some_and(|c| c.is_ascii_uppercase())
        && name
            .chars()
            .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit())
        && digits.len() == 3
        && digits.chars().all(|c| c.is_ascii_digit())
}
