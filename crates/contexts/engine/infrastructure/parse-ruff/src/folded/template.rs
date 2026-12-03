// SPDX-License-Identifier: MIT OR Apache-2.0
//! The two templates of a string, read as Python reads them, each hole
//! filled with its argument's value where Python gives it as `str` does.
//!
//! `t % args`: `%s` takes the next argument's value and `%%` is `%`; any
//! other conversion, or one with a flag, a width or a precision, takes an
//! argument and is any string; a key, `(name)`, or a width or a precision
//! of `*` leaves the rest of the string any string. The arguments are the
//! items of a tuple written as one, and else the one right side; a starred
//! item leaves each hole any string.
//!
//! `t.format(…)`: `{{` and `}}` are braces, and a field `{}`, `{n}` or
//! `{name}`, with no conversion or `!s`, takes the positional or the
//! keyword argument's value; a field with another conversion, a format, an
//! attribute or an item is any string, and is counted as Python counts it.
//! A call with `*` or `**` is any string. A field that holds `[` or `{`, a
//! lone `{` or `}`, and numbering both by position and by count leave the
//! rest of the string any string: Python refuses some, and reads the
//! others in ways that this reading does not follow.

use ruff_python_ast::{Arguments, Expr};

use super::anchor::Folding;
use super::forms::Folder;

impl<'a> Folder<'a, '_> {
    /// Returns the value of `template % right`.
    pub(super) fn percent(
        &mut self,
        template: &str,
        right: &'a Expr,
        scope: usize,
        depth: usize,
    ) -> Folding {
        let arguments: &[Expr] = if let Expr::Tuple(items) = right {
            &items.elts
        } else {
            std::slice::from_ref(right)
        };
        let counted = !arguments.iter().any(Expr::is_starred_expr);
        let (mut made, mut next) = (self.empty(), 0);
        let mut rest = template;
        while let Some((before, after)) = rest.split_once('%') {
            made = self.text_of(made, before);
            let Some(spec) = conversion(after) else {
                return self.open(made);
            };
            rest = after.get(spec.length..).unwrap_or_default();
            if spec.reads == Reads::Percent {
                made = self.text(made, "%");
                continue;
            }
            if spec.reads == Reads::Rest {
                return self.open(made);
            }
            let argument = arguments.get(next).filter(|_| counted);
            next += 1;
            let value = match argument {
                Some(argument) if spec.reads == Reads::String => self.fold(argument, scope, depth),
                Some(_) | None => Folding::anything(),
            };
            made = made.then(value, &mut self.fuel);
        }
        self.text_of(made, rest)
    }

    /// Returns the value of `template.format(…)`, called with `arguments`.
    pub(super) fn format(
        &mut self,
        template: &str,
        arguments: &'a Arguments,
        scope: usize,
        depth: usize,
    ) -> Folding {
        let spread = arguments.args.iter().any(Expr::is_starred_expr)
            || arguments
                .keywords
                .iter()
                .any(|keyword| keyword.arg.is_none());
        if spread {
            return Folding::any_string();
        }
        let (mut made, mut text) = (self.empty(), String::new());
        let mut numbering = Numbering::default();
        let mut characters = template.chars().peekable();
        while let Some(character) = characters.next() {
            match character {
                '{' if characters.next_if_eq(&'{').is_some() => text.push('{'),
                '}' if characters.next_if_eq(&'}').is_some() => text.push('}'),
                '{' => {
                    made = self.text_of(made, &text);
                    text.clear();
                    let (mut field, mut closed) = (String::new(), false);
                    for inside in characters.by_ref() {
                        if inside == '}' {
                            closed = true;
                            break;
                        }
                        field.push(inside);
                    }
                    let found = if closed {
                        numbering.argument(&field, arguments)
                    } else {
                        Err(())
                    };
                    let Ok(argument) = found else {
                        return self.open(made);
                    };
                    let value = match argument {
                        Some(argument) => self.fold(argument, scope, depth),
                        None => Folding::anything(),
                    };
                    made = made.then(value, &mut self.fuel);
                }
                '}' => {
                    let made = self.text_of(made, &text);
                    return self.open(made);
                }
                other => text.push(other),
            }
        }
        self.text_of(made, &text)
    }

    /// Returns `made` followed by `text`, where `text` holds a character.
    pub(super) fn text_of(&mut self, made: Folding, text: &str) -> Folding {
        if text.is_empty() {
            made
        } else {
            self.text(made, text)
        }
    }
}

/// How the fields of one `.format` template were numbered so far.
#[derive(Default)]
struct Numbering {
    /// Whether a field was numbered by count, `{}`.
    counted: bool,
    /// Whether a field was numbered by position, `{0}`.
    numbered: bool,
    /// The count of the next field numbered by count.
    next: usize,
}

impl Numbering {
    /// Returns the argument whose value fills `field`, the text between a
    /// field's braces, where it is filled by one; and `Err` where the rest
    /// of the template is any string: the field was not closed, holds `[`
    /// or `{`, or numbers by both ways.
    fn argument<'a>(
        &mut self,
        field: &str,
        arguments: &'a Arguments,
    ) -> Result<Option<&'a Expr>, ()> {
        if field.contains(['{', '[']) {
            return Err(());
        }
        let end = field.find(['!', ':', '.']).unwrap_or(field.len());
        let name = field.get(..end).unwrap_or_default();
        let tail = field.get(end..).unwrap_or_default();
        let position = if name.is_empty() {
            self.counted = true;
            self.next += 1;
            Some(self.next - 1)
        } else if name.bytes().all(|byte| byte.is_ascii_digit()) {
            self.numbered = true;
            Some(name.parse::<usize>().unwrap_or(usize::MAX))
        } else {
            None
        };
        if self.counted && self.numbered {
            return Err(());
        }
        if !(tail.is_empty() || tail == "!s") {
            return Ok(None);
        }
        Ok(match position {
            Some(position) => arguments.args.get(position),
            None => arguments
                .keywords
                .iter()
                .find(|keyword| {
                    keyword
                        .arg
                        .as_ref()
                        .is_some_and(|given| given.id.as_str() == name)
                })
                .map(|keyword| &keyword.value),
        })
    }
}

/// What a conversion of `%` reads.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Reads {
    /// `%%`: the character `%`.
    Percent,
    /// `%s`, with nothing between: the next argument's value.
    String,
    /// Any other conversion: the next argument, read otherwise.
    Other,
    /// A key or a `*`: arguments that this reading does not count.
    Rest,
}

/// A conversion of `%`: how many bytes it takes after the `%`, and what it
/// reads.
struct Spec {
    /// How many bytes it takes after the `%`.
    length: usize,
    /// What it reads.
    reads: Reads,
}

/// Returns the conversion that `after`, the text after a `%`, starts with;
/// none where the text ends before its type, which Python refuses.
fn conversion(after: &str) -> Option<Spec> {
    let mut characters = after.chars();
    let mut character = characters.next()?;
    let reads = match character {
        '%' => Some(Reads::Percent),
        '(' => Some(Reads::Rest),
        _ => None,
    };
    if let Some(reads) = reads {
        return Some(Spec { length: 1, reads });
    }
    let (mut length, mut plain) = (0, true);
    while matches!(
        character,
        '#' | '0'..='9' | '-' | ' ' | '+' | '.' | 'h' | 'l' | 'L' | '*'
    ) {
        if character == '*' {
            return Some(Spec {
                length,
                reads: Reads::Rest,
            });
        }
        plain = false;
        length += character.len_utf8();
        character = characters.next()?;
    }
    let reads = if plain && character == 's' {
        Reads::String
    } else {
        Reads::Other
    };
    Some(Spec {
        length: length + character.len_utf8(),
        reads,
    })
}
