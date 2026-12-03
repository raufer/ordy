// SPDX-License-Identifier: MIT OR Apache-2.0
//! A command line as a leaf writes one: its setting, then its words, each its text, in single quotes where it holds a space, or its bytes as a shell spells them.

use std::ffi::OsString;

use ordy_cli::OUTPUT;

/// Returns the bytes that `token` spells: a word written `$'…'`, as a shell writes one, with `\xNN` for a byte by its two hexadecimal digits; any other word as it is.
fn spelt(token: &str) -> Option<Vec<u8>> {
    let Some(quoted) = token
        .strip_prefix("$'")
        .and_then(|rest| rest.strip_suffix('\''))
    else {
        return Some(token.as_bytes().to_vec());
    };
    let mut bytes = Vec::new();
    let mut rest = quoted;
    while let Some(at) = rest.find("\\x") {
        bytes.extend_from_slice(rest.get(..at)?.as_bytes());
        let digits = rest.get(at + 2..at + 4)?;
        bytes.push(u8::from_str_radix(digits, 16).ok()?);
        rest = rest.get(at + 4..)?;
    }
    bytes.extend_from_slice(rest.as_bytes());
    Some(bytes)
}

/// Returns the word that `token` spells, as [`spelt`] reads it; `None` where its bytes are no text on a system whose words are not bytes.
pub(crate) fn word(token: &str) -> Option<OsString> {
    let bytes = spelt(token)?;
    #[cfg(unix)]
    {
        use std::os::unix::ffi::OsStringExt as _;
        Some(OsString::from_vec(bytes))
    }
    #[cfg(not(unix))]
    {
        String::from_utf8(bytes).ok().map(OsString::from)
    }
}

/// Returns the tokens of `line`, one space apart, as a shell reads them: a
/// text in single quotes is one token, spaces and all, its quotes taken
/// away; a word written `$'…'` is kept as written, for [`word`] to read.
/// `None` where a quote is not closed.
pub(crate) fn tokens(line: &str) -> Option<Vec<String>> {
    let mut tokens = Vec::new();
    let mut token = String::new();
    let mut quoted = false;
    let mut begun = false;
    let mut letters = line.chars();
    while let Some(letter) = letters.next() {
        match letter {
            '\'' if !quoted && token == "$" => {
                token.push('\'');
                loop {
                    let inner = letters.next()?;
                    token.push(inner);
                    if inner == '\'' {
                        break;
                    }
                }
            }
            '\'' => {
                quoted = !quoted;
                begun = true;
            }
            ' ' if !quoted => {
                if begun || !token.is_empty() {
                    tokens.push(std::mem::take(&mut token));
                    begun = false;
                }
            }
            other => token.push(other),
        }
    }
    if quoted {
        return None;
    }
    if begun || !token.is_empty() {
        tokens.push(token);
    }
    Some(tokens)
}

/// Returns `line` with each text in single quotes taken away.
pub(crate) fn unquoted(line: &str) -> String {
    line.split('\'').step_by(2).collect()
}

/// Returns the words and the setting of `line`, a command as a leaf writes one: variables first, each `NAME=value`, then the program's name, then the words, one space apart, each as [`tokens`] and then [`word`] read it. `None` when the line is not of that form or sets a variable that the program does not read.
pub(crate) fn stated(line: &str) -> Option<(Vec<OsString>, Option<String>)> {
    let mut setting = None;
    let tokens = tokens(line)?;
    let mut tokens = tokens.iter().map(String::as_str);
    loop {
        let token = tokens.next()?;
        if token == "ordy" {
            return Some((tokens.map(word).collect::<Option<_>>()?, setting));
        }
        let (name, value) = token.split_once('=')?;
        if name != OUTPUT {
            return None;
        }
        setting = Some(value.to_owned());
    }
}
