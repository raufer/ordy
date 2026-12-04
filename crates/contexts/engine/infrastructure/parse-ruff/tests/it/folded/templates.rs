// SPDX-License-Identifier: MIT OR Apache-2.0
//! The two templates, `%` and `.format`, read as Python reads them.

use super::{known, open, values};

/// `%s` takes the next argument's value, `%%` is `%`, and any other conversion takes an argument and is any string.
///
/// Scenario: a module binds `A = "pkg"` and `B = "mod"`, and writes `"%s.%s" % (A, B)`, `"%s.x" % A`, `"%s.%d.%s" % (A, 1, B)`, `"a.%5s" % A`, `"a.%(k)s.%s" % d`, `"a.%*s.%s" % (2, A, B)`, `"%%s.%s" % A` and `"%s.%s" % (A, *rest)`.
///
/// Expected behavior:
/// - `"%s.%s" % (A, B)` is `pkg.mod`, and `"%s.x" % A`, of one argument written alone, `pkg.x`;
/// - `%d` takes its argument and is any string, so that the `%s` after it takes the third: the prefix `pkg.` and the suffix `.mod`;
/// - `%5s`, a key and a `*` leave the rest any string: each is the open value of the prefix `a.`, kept once;
/// - `"%%s.%s" % A` is `%s.pkg`, which is no dotted name, and is not kept;
/// - a starred argument leaves each hole any string: the value has no dot before its first hole, and is not kept.
#[test]
fn a_percent_template_fills_each_s_with_its_argument_and_nothing_else() {
    let source = "A = \"pkg\"\nB = \"mod\"\n\"%s.%s\" % (A, B)\n\"%s.x\" % A\n\"%s.%d.%s\" % (A, 1, B)\n\"a.%5s\" % A\n\"a.%(k)s.%s\" % d\n\"a.%*s.%s\" % (2, A, B)\n\"%%s.%s\" % A\n\"%s.%s\" % (A, *rest)\n";

    let found = values(source);

    assert_eq!(
        found,
        [
            (None, known(&["pkg.mod"])),
            (None, known(&["pkg.x"])),
            (None, open("pkg.", ".mod")),
            (None, open("a.", "")),
        ]
    );
}

/// A `.format` field `{}`, `{n}` or `{name}` takes its argument's value, braces doubled are braces, and a field read otherwise is any string.
///
/// Scenario: a module binds `A = "pkg"` and `B = "mod"`, and writes `"{}.{}".format(A, B)`, `"{1}.{0}.{1}".format(A, B)`, `"{a}.{b}".format(a=A, b=B)`, `"{}.{!r}".format(A, B)`, `"{0.real}.x".format(A)`, `"{}.{:>4}.{}".format(A, B, A)`, `"{}.{0}".format(A)`, `"a.{[0]}".format(A)`, `"{}.x".format(*parts)` and `"{{}}.{}".format(A)`.
///
/// Expected behavior:
/// - the first three are `pkg.mod`, `mod.pkg.mod` and `pkg.mod`, the third kept once beside the first;
/// - a conversion `!r` and an attribute are any string: `pkg.` followed by any string, and any string followed by `.x`, which is not kept;
/// - a format is any string and is counted as a field: `{:>4}` takes `B`, and the `{}` after it `A`, so that the value ends with `.pkg`;
/// - numbering by count and by position, and an item, leave the rest any string: `pkg.` followed by any string, kept once, and the open value of the prefix `a.`;
/// - a starred argument makes the whole any string, which is not kept;
/// - `"{{}}.{}".format(A)` is `{}.pkg`, which is no dotted name, and is not kept.
#[test]
fn a_format_template_fills_each_plain_field_with_its_argument() {
    let source = "A = \"pkg\"\nB = \"mod\"\n\"{}.{}\".format(A, B)\n\"{1}.{0}.{1}\".format(A, B)\n\"{a}.{b}\".format(a=A, b=B)\n\"{}.{!r}\".format(A, B)\n\"{0.real}.x\".format(A)\n\"{}.{:>4}.{}\".format(A, B, A)\n\"{}.{0}\".format(A)\n\"a.{[0]}\".format(A)\n\"{}.x\".format(*parts)\n\"{{}}.{}\".format(A)\n";

    let found = values(source);

    assert_eq!(
        found,
        [
            (None, known(&["pkg.mod"])),
            (None, known(&["mod.pkg.mod"])),
            (None, open("pkg.", "")),
            (None, open("pkg.", ".pkg")),
            (None, open("a.", "")),
        ]
    );
}
