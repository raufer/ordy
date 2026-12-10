// SPDX-License-Identifier: MIT OR Apache-2.0
//! The one reading of a committed YAML file's text into its document: the
//! text is checked before it is parsed, and a text that holds a character
//! that two readers of YAML may read apart is refused, with its place.

use serde_json::Value;

/// Reads a workflow as one YAML document, its booleans strict, so that `on`
/// stays a key, and its indentation strict, so that a text in quotes that
/// goes on less deep than its key, or after a tab, is no document. A text
/// that is no YAML document reads as nothing, which
/// keeps nothing of the structure.
pub(super) fn parse(text: &str) -> Value {
    serde_saphyr::from_str_with_options::<Value>(
        text,
        serde_saphyr::options! { strict_booleans: true, strict_indentation: true },
    )
    .unwrap_or_default()
}

/// Returns why `character` is refused in a text that a reader of YAML
/// reads, or nothing where it is not: U+0085, U+2028 and U+2029 end a line
/// for YAML 1.1 and stand inside one for YAML 1.2, which this reading
/// follows, so that a comment here can hold a key there; a byte-order mark
/// is refused anywhere; and every control character, the carriage return
/// among them, but the tab and the line feed.
fn refusal(character: char) -> Option<&'static str> {
    match character {
        '\t' | '\n' => None,
        '\u{85}' | '\u{2028}' | '\u{2029}' => {
            Some("which YAML 1.1 reads as a line break and YAML 1.2 as a character of its line")
        }
        '\u{feff}' => Some("a byte-order mark"),
        _ if character.is_control() => Some("a control character other than a tab or a line feed"),
        _ => None,
    }
}

/// Returns the sentence for the first character of `text`, the file at
/// `file` from the root, that is refused, or for the first byte where it is
/// no longer UTF-8: the file, the line and the column as line feeds count
/// them, from one, and the code point with the reason. Nothing for a text
/// that holds none.
pub(super) fn refused(file: &str, text: &[u8]) -> Option<String> {
    let (valid, broken) = match std::str::from_utf8(text) {
        Ok(valid) => (valid, false),
        Err(error) => (
            text.get(..error.valid_up_to())
                .and_then(|valid| std::str::from_utf8(valid).ok())
                .unwrap_or_default(),
            true,
        ),
    };
    let (mut line, mut column) = (1, 1);
    for character in valid.chars() {
        if let Some(why) = refusal(character) {
            let point = u32::from(character);
            return Some(format!(
                "`{file}`, line {line}, column {column}: U+{point:04X}, {why}"
            ));
        }
        if character == '\n' {
            (line, column) = (line + 1, 1);
        } else {
            column += 1;
        }
    }
    broken.then(|| format!("`{file}`, line {line}, column {column}: a byte that is not UTF-8"))
}

/// Reads `text`, the file at `file` from the root, as its YAML document,
/// once [`refused`] finds nothing in it; otherwise returns the sentence that
/// it gives, and parses nothing. Every holder of a workflow reads it here.
pub(crate) fn read(file: &str, text: impl AsRef<[u8]>) -> Result<Value, String> {
    let text = text.as_ref();
    match refused(file, text) {
        Some(sentence) => Err(sentence),
        None => Ok(parse(std::str::from_utf8(text).unwrap_or_default())),
    }
}

/// Each character that two readers of YAML may read apart is refused at its
/// place, and every other character is read.
///
/// Scenario: short texts of a file `a.yml`, each holding one character or
/// byte in a known place: a tab and a line feed, a letter of two bytes and
/// a space that does not break, which pass; and U+0085, U+2028, U+2029, a
/// carriage return, a null, an escape, a delete, the first and last of the
/// second set of controls, a byte-order mark at the start and inside, and a
/// byte that is no UTF-8.
///
/// Expected behavior:
/// - the passing texts give nothing, and read as their documents;
/// - each other text gives the sentence for its character, at its line and
///   column as line feeds count them, a letter of two bytes one column, and
///   reads as that sentence, with nothing parsed.
#[test]
fn each_character_that_two_readers_of_yaml_may_read_apart_is_refused_at_its_place() {
    let line_break = "which YAML 1.1 reads as a line break and YAML 1.2 as a character of its line";
    let control = "a control character other than a tab or a line feed";
    let refused_texts: [(&[u8], String); 14] = [
        (
            "a: 1\n# x\u{85}b: 2\n".as_bytes(),
            format!("line 2, column 4: U+0085, {line_break}"),
        ),
        (
            "a: 1\u{2028}\n".as_bytes(),
            format!("line 1, column 5: U+2028, {line_break}"),
        ),
        (
            "a: é\u{2029}\n".as_bytes(),
            format!("line 1, column 5: U+2029, {line_break}"),
        ),
        (
            b"a: 1\r\nb: 2\n",
            format!("line 1, column 5: U+000D, {control}"),
        ),
        (
            b"a: 1\nb: \x00\n",
            format!("line 2, column 4: U+0000, {control}"),
        ),
        (
            b"\x1b[0m: 1\n",
            format!("line 1, column 1: U+001B, {control}"),
        ),
        (
            b"a: 1\n\n\x7f\n",
            format!("line 3, column 1: U+007F, {control}"),
        ),
        (
            "a: \u{80}\n".as_bytes(),
            format!("line 1, column 4: U+0080, {control}"),
        ),
        (
            "a: \u{9f}\n".as_bytes(),
            format!("line 1, column 4: U+009F, {control}"),
        ),
        (
            "\u{feff}a: 1\n".as_bytes(),
            "line 1, column 1: U+FEFF, a byte-order mark".to_owned(),
        ),
        (
            "a: 1\nb: \u{feff}2\n".as_bytes(),
            "line 2, column 4: U+FEFF, a byte-order mark".to_owned(),
        ),
        (
            b"a: 1\nb: \xff\n",
            "line 2, column 4: a byte that is not UTF-8".to_owned(),
        ),
        (
            b"a: \xc3",
            "line 1, column 4: a byte that is not UTF-8".to_owned(),
        ),
        (
            "a: é\nb: \u{85}\n".as_bytes(),
            format!("line 2, column 4: U+0085, {line_break}"),
        ),
    ];

    for passing in ["a: \"\t1\"\nb: é\n", "a: 1\u{a0}\n"] {
        assert_eq!(refused("a.yml", passing.as_bytes()), None, "{passing:?}");
        assert_eq!(read("a.yml", passing), Ok(parse(passing)), "{passing:?}");
        assert_ne!(parse(passing), Value::Null, "{passing:?}");
    }
    for (text, sentence) in refused_texts {
        let sentence = format!("`a.yml`, {sentence}");

        assert_eq!(refused("a.yml", text), Some(sentence.clone()), "{text:?}");
        assert_eq!(read("a.yml", text), Err(sentence), "{text:?}");
    }
}
