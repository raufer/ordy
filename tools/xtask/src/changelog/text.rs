// SPDX-License-Identifier: MIT OR Apache-2.0
//! A change's text as Markdown reads it: its code spans, what lies outside
//! them, and a bare address there.
//!
//! A code span opens with a run of backticks and closes with the next run
//! of the same length; a run that no run closes is no span. [`pieces`] cuts
//! a text so, for the page that shows it and for the form that refuses a
//! bare address ([`address`]).
//!
//! A renderer of the changelog makes a link of an address that stands
//! outside a code span, whatever is escaped around it: one with a scheme,
//! as `https://…`, one that opens `www.`, and an e-mail address. So a text
//! holds none there, and writes an address in a code span.

/// Names one piece of a text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Piece<'t> {
    /// A code span, with its backticks, as it was written.
    Code(&'t str),
    /// A run of backticks that no run closes.
    Ticks(&'t str),
    /// What lies outside a code span, and holds no backtick.
    Prose(&'t str),
}

/// Returns how many backticks the run that opens `text` holds.
fn run(text: &str) -> usize {
    text.chars()
        .take_while(|character| *character == '`')
        .count()
}

/// Returns `text` cut into its pieces, in order: every byte of it is in
/// one piece.
#[must_use]
pub fn pieces(text: &str) -> Vec<Piece<'_>> {
    let mut pieces = Vec::new();
    let mut rest = text;
    while !rest.is_empty() {
        let ticks = run(rest);
        let (cut, code) = if ticks == 0 {
            (rest.find('`').unwrap_or(rest.len()), None)
        } else {
            let after = rest.get(ticks..).unwrap_or_default();
            let closing = (0..after.len()).find(|start| {
                after.get(*start..).is_some_and(|tail| run(tail) == ticks)
                    && !after
                        .get(..*start)
                        .is_some_and(|before| before.ends_with('`'))
            });
            (
                closing.map_or(ticks, |closing| ticks + closing + ticks),
                Some(closing.is_some()),
            )
        };
        let (piece, tail) = rest.split_at_checked(cut).unwrap_or((rest, ""));
        pieces.push(match code {
            None => Piece::Prose(piece),
            Some(true) => Piece::Code(piece),
            Some(false) => Piece::Ticks(piece),
        });
        rest = tail;
    }
    pieces
}

/// What closes a clause after a word, and is no part of an address.
const CLOSING: [char; 10] = ['.', ',', ';', ':', '!', '?', ')', ']', '\'', '"'];

/// Returns where the address with a scheme starts in `word`: at the
/// letters before `://`, when something follows it.
fn scheme(word: &str) -> Option<usize> {
    let at = word.find("://")?;
    let letters = word
        .get(..at)?
        .chars()
        .rev()
        .take_while(char::is_ascii_alphabetic)
        .count();
    (letters > 0 && word.len() > at + 3).then(|| at - letters)
}

/// Returns where `www.` opens an address in `word`: at the start of the
/// word or after a character that is no letter and no digit, with a letter
/// or a digit after it.
fn www(word: &str) -> Option<usize> {
    let lower = word.to_ascii_lowercase();
    lower.match_indices("www.").map(|(at, _)| at).find(|at| {
        let before = lower
            .get(..*at)
            .and_then(|before| before.chars().next_back());
        let after = lower.get(at + 4..).and_then(|after| after.chars().next());
        before.is_none_or(|character| !character.is_alphanumeric())
            && after.is_some_and(char::is_alphanumeric)
    })
}

/// Returns where an e-mail address starts in `word`: at the name before an
/// `@` that a letter or a digit stands on each side of, when a full stop
/// and a letter or a digit follow in what comes after it.
fn mail(word: &str) -> Option<usize> {
    let at = word.find('@')?;
    let (name, domain) = (word.get(..at)?, word.get(at + 1..)?);
    let named = name.chars().next_back().is_some_and(char::is_alphanumeric);
    let placed = domain.chars().next().is_some_and(char::is_alphanumeric)
        && domain
            .split_once('.')
            .is_some_and(|(_, top)| top.chars().next().is_some_and(char::is_alphanumeric));
    let length: usize = name
        .chars()
        .rev()
        .take_while(|character| {
            character.is_alphanumeric() || matches!(character, '.' | '_' | '+' | '-')
        })
        .map(char::len_utf8)
        .sum();
    (named && placed).then(|| at - length)
}

/// Returns the first bare address of `text`: one outside a code span, from
/// where it starts in its word to the word's end, less what closes a
/// clause after it.
#[must_use]
pub fn address(text: &str) -> Option<&str> {
    pieces(text).into_iter().find_map(|piece| match piece {
        Piece::Prose(prose) => prose.split_whitespace().find_map(|word| {
            let word = word.trim_end_matches(CLOSING);
            let start = scheme(word).or_else(|| www(word)).or_else(|| mail(word))?;
            word.get(start..)
        }),
        Piece::Code(_) | Piece::Ticks(_) => None,
    })
}

#[cfg(test)]
mod tests {
    use super::{Piece, address, pieces};

    /// A text is cut into its code spans, its runs of backticks that nothing closes, and what lies between them.
    ///
    /// Scenario: five texts are cut: one with no backtick; one with a code span between words; one with a span of two backticks that holds one; one with a backtick that nothing closes; and one whose run of two is closed by no run of two.
    ///
    /// Expected behavior:
    /// - the first is one piece of prose;
    /// - the second is prose, a code span with its backticks, and prose;
    /// - the third keeps the span of two backticks whole, the backtick inside it too;
    /// - the fourth is prose, the one backtick as a run that nothing closes, and prose;
    /// - the fifth takes the run of two as one that nothing closes, and then finds the span of one backtick after it.
    #[test]
    fn a_text_is_cut_into_its_code_spans_and_what_lies_between_them() {
        assert_eq!(pieces("A plain text."), [Piece::Prose("A plain text.")]);
        assert_eq!(
            pieces("Run `importa describe` now."),
            [
                Piece::Prose("Run "),
                Piece::Code("`importa describe`"),
                Piece::Prose(" now.")
            ]
        );
        assert_eq!(
            pieces("See ``a ` b`` here."),
            [
                Piece::Prose("See "),
                Piece::Code("``a ` b``"),
                Piece::Prose(" here.")
            ]
        );
        assert_eq!(
            pieces("An odd ` tick."),
            [
                Piece::Prose("An odd "),
                Piece::Ticks("`"),
                Piece::Prose(" tick.")
            ]
        );
        assert_eq!(
            pieces("``a `b` c"),
            [
                Piece::Ticks("``"),
                Piece::Prose("a "),
                Piece::Code("`b`"),
                Piece::Prose(" c")
            ]
        );
    }

    /// A bare address is one with a scheme, one that opens `www.`, or an e-mail address, outside a code span.
    ///
    /// Scenario: the first address is asked of fifteen texts: five that hold one, with a scheme, in capitals, after a bracket, with `www.` after a bracket, and as an e-mail address with a tag; and ten that hold none: an address in a code span, `://` with nothing before or nothing after it, `www.` inside a word, at a word's end and before a hyphen, an at-sign alone, one with no full stop after it, one after a full stop, and a full stop between two words.
    ///
    /// Expected behavior:
    /// - each of the five gives its address, without the bracket before it and without what closes the clause after it;
    /// - each of the ten gives none.
    #[test]
    fn a_bare_address_has_a_scheme_or_opens_www_or_is_an_e_mail_address() {
        for (text, found) in [
            ("See https://example.org/a.", "https://example.org/a"),
            ("See HTTP://EXAMPLE.ORG!", "HTTP://EXAMPLE.ORG"),
            ("See (ftp://example.org), then.", "ftp://example.org"),
            ("See (WWW.example.org).", "WWW.example.org"),
            ("Write to a.b+tag@example.org; soon.", "a.b+tag@example.org"),
        ] {
            assert_eq!(address(text), Some(found), "{text}");
        }
        for text in [
            "See `https://example.org` and `a@example.org`.",
            "A :// alone, and one at an end a://",
            "://b",
            "The folder awww.old is gone.",
            "It ends in www.",
            "A www.- with no name.",
            "An @ alone.",
            "A name@host with no stop.",
            "A stop.@host.org before it.",
            "A name.with a stop.",
        ] {
            assert_eq!(address(text), None, "{text}");
        }
    }
}
