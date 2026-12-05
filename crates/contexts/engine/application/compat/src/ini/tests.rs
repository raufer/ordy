// SPDX-License-Identifier: MIT OR Apache-2.0
//! The INI reader held to Python 3.15's `configparser.ConfigParser()`, on cases whose readings were recorded from it: each section as `dict(parser[section])` gives it, or the file or the section refused.

use super::Ini;

/// What Python gave of one case: the file refused, or each section with
/// its keys, `None` for a section whose `%` it refused.
type Given = Result<Vec<(&'static str, Option<Keys>)>, ()>;

/// A section's keys and their values, in order.
type Keys = Vec<(&'static str, &'static str)>;

/// What the reader gives of a file: refused, or each section with its
/// keys, `None` for a section whose `%` it refused.
type Read = Result<Vec<(String, Option<Vec<(String, String)>>)>, ()>;

/// Returns the cases of plain files, each its name, its text and what
/// Python 3.15.2 gave of it.
fn plain() -> Vec<(&'static str, &'static str, Given)> {
    vec![
        (
            "plain",
            "[importlinter]\nroot_package = shop\n\n[importlinter:contract:one]\nname = One\ntype: forbidden\n",
            Ok(vec![
                ("importlinter", Some(vec![("root_package", "shop")])),
                (
                    "importlinter:contract:one",
                    Some(vec![("name", "One"), ("type", "forbidden")]),
                ),
            ]),
        ),
        (
            "lists",
            "[importlinter:contract:one]\nsource_modules =\n    shop.a\n    # a comment\n    ; another\n\n    shop.b\nName = x\n",
            Ok(vec![(
                "importlinter:contract:one",
                Some(vec![
                    ("source_modules", "\nshop.a\n\nshop.b"),
                    ("name", "x"),
                ]),
            )]),
        ),
        (
            "percent",
            "[s]\na = 50%%\nb = %(a)s off\nc = %(B)s!\n",
            Ok(vec![(
                "s",
                Some(vec![("a", "50%"), ("b", "50% off"), ("c", "50% off!")]),
            )]),
        ),
        ("missing", "[s]\na = %(nope)s\n", Ok(vec![("s", None)])),
        ("loop", "[s]\na = %(b)s\nb = %(a)s\n", Ok(vec![("s", None)])),
        ("bad_percent", "[s]\na = 5% off\n", Ok(vec![("s", None)])),
        ("unclosed", "[s]\na = %(b\nb = 1\n", Ok(vec![("s", None)])),
        (
            "defaults",
            "[DEFAULT]\nroot = shop\nx = %(y)s\n[s]\ny = 1\nname = %(root)s.a\n[DEFAULT]\nz = 2\n",
            Ok(vec![(
                "s",
                Some(vec![
                    ("y", "1"),
                    ("name", "shop.a"),
                    ("root", "shop"),
                    ("x", "1"),
                    ("z", "2"),
                ]),
            )]),
        ),
    ]
}

/// Returns the cases of interpolations, defaults and refusals, each its
/// name, its text and what Python 3.15.2 gave of it.
fn interpolated() -> Vec<(&'static str, &'static str, Given)> {
    vec![
        ("duplicate_section", "[s]\na = 1\n[s]\nb = 2\n", Err(())),
        ("duplicate_key", "[s]\na = 1\nA = 2\n", Err(())),
        ("before_section", "a = 1\n[s]\n", Err(())),
        ("stray", "[s]\nnot a key\nb = 1\n", Err(())),
        (
            "header_tail",
            "[a]x\nk = v\n[b]]\nk = w\n",
            Ok(vec![
                ("a", Some(vec![("k", "v")])),
                ("b]", Some(vec![("k", "w")])),
            ]),
        ),
        (
            "crlf",
            "[s]\r\nk = v\r\n  w\r\n",
            Ok(vec![("s", Some(vec![("k", "v\nw")]))]),
        ),
        (
            "indented_header",
            "[s]\nk = v\n  [t]\nm = 1\n",
            Ok(vec![("s", Some(vec![("k", "v\n[t]"), ("m", "1")]))]),
        ),
        ("empty_key", "[s]\n= v\n", Err(())),
        (
            "deep",
            "[s]\na0 = %(a1)s\na1 = %(a2)s\na2 = %(a3)s\na3 = %(a4)s\na4 = %(a5)s\na5 = %(a6)s\na6 = %(a7)s\na7 = %(a8)s\na8 = %(a9)s\na9 = %(a10)s\na10 = %%\n",
            Ok(vec![("s", None)]),
        ),
        (
            "too_deep",
            "[s]\na0 = %(a1)s\na1 = %(a2)s\na2 = %(a3)s\na3 = %(a4)s\na4 = %(a5)s\na5 = %(a6)s\na6 = %(a7)s\na7 = %(a8)s\na8 = %(a9)s\na9 = %(a10)s\na10 = %(a11)s\na11 = %%\n",
            Ok(vec![("s", None)]),
        ),
        (
            "trailing_blank",
            "[s]\nk = a\n\n\n  b\n\n\n[t]\n",
            Ok(vec![
                ("s", Some(vec![("k", "a\n\n\nb")])),
                ("t", Some(vec![])),
            ]),
        ),
    ]
}

/// Returns the cases, each its name, its text and what Python 3.15.2 gave
/// of it.
fn cases() -> Vec<(&'static str, &'static str, Given)> {
    [plain(), interpolated()].concat()
}

/// Returns what the reader gives of `text`, in the form of [`Given`].
fn read(text: &str) -> Read {
    let ini = Ini::read(text).map_err(|_| ())?;
    Ok(ini
        .sections()
        .map(|name| (name.to_owned(), ini.section(name).ok().flatten()))
        .collect())
}

/// The reader reads each case as Python 3.15's `configparser` does: its sections, its keys made lower case, values carried on over indented lines with their comment lines dropped and blank lines kept, `DEFAULT`'s keys in every section, `%%`, `%(key)s` and the refusals.
///
/// Scenario: nineteen cases, among them a value carried on with comments and a blank line, `%%` and `%(key)s` with a key in capitals, a key that the section lacks, two values that name each other, a lone `%`, an unclosed `%(`, `DEFAULT` given twice, a section and a key given twice, a key before any section, a stray line, a section's name up to its last `]`, line breaks `\r\n`, an indented section carried on as a value, a key with no name, values that name each other ten and eleven deep, and blank lines at a value's end; each read, and each section asked.
///
/// Expected behavior:
/// - each case gives what Python gave: the same sections in the same order, the same keys and values in the same order, and a refusal where it refused the file or the section.
#[test]
fn each_case_reads_as_cpython_reads_it() {
    for (name, text, given) in cases() {
        let given: Read = given.map(|sections| {
            sections
                .into_iter()
                .map(|(section, keys)| {
                    let keys = keys.map(|keys| {
                        keys.into_iter()
                            .map(|(key, value)| (key.to_owned(), value.to_owned()))
                            .collect()
                    });
                    (section.to_owned(), keys)
                })
                .collect()
        });

        let read = read(text);

        assert_eq!(read, given, "{name}");
    }
}
